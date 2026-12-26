use std::collections::HashSet;

use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::ToSpan;

use crate::actions::handovers;
use crate::actions::shifts;
use crate::actions::trips::{self, TripStatusError};
use crate::models::{
    CheckpointType, DriverShift, KmReportStatus, Location, RouteStop, StopKind, Trip, TripCheckpoint, TripKind,
    TripKmReport, TripLeg, TripPhoto, TripStatus, User, Vehicle,
};
use crate::support::km::{DELTA_LONG_KM, DELTA_SHORT_KM};

/// Thông tin một mốc hành trình lái xe gửi lên (không bao gồm GPS).
pub struct RecordCheckpoint {
    pub trip_id: u64,
    pub driver_id: u64,
    pub checkpoint_type: CheckpointType,
    pub stop_id: Option<u64>,
    pub km_reading: Option<Decimal>,
    pub occurred_at: Option<Timestamp>,
    pub voice_note: Option<String>,
    pub photo_paths: Vec<String>,
}

/// Điểm trả do lái xe tự thêm khi đơn không có điểm trả định sẵn; phải có ít nhất một trong hai
/// trường.
pub struct DriverDeliveryStop {
    pub location_id: Option<u64>,
    pub address: Option<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum CheckpointError {
    #[error("Bạn không phải lái xe của chuyến này.")]
    #[status(403)]
    NotTripDriver,

    #[error("Cần mở ca trước khi ghi mốc.")]
    #[status(409)]
    ShiftRequired,

    #[error("Chuyến đang tạm dừng chờ xử lý báo sai km.")]
    #[status(409)]
    TripPaused,

    #[error("Xe đang có chuyến chờ bàn giao, phải xử lý xong trước.")]
    #[status(409)]
    VehicleHasPendingHandover,

    #[error("Đang có điểm trả khác chưa hoàn thành.")]
    #[status(409)]
    AnotherDeliveryInProgress,

    #[error("Phải hoàn thành mọi điểm trả hoặc bàn giao chuyến.")]
    #[status(409)]
    UnfinishedDeliveries,

    #[error("Không thể thêm điểm trả cho chuyến này.")]
    #[status(409)]
    CannotAddDeliveryStop,

    #[error("Loại mốc này không được gắn điểm dừng.")]
    #[status(422)]
    StopNotAllowedForType,

    #[error("Điểm dừng không thuộc đơn của chuyến hoặc sai thứ tự.")]
    #[status(422)]
    StopNotInOrder,

    #[error("Thiếu số km.")]
    #[status(422)]
    MissingKm,

    #[error("Km {entered} nhỏ hơn mốc gần nhất hoặc đồng hồ xe {baseline}.")]
    #[status(422)]
    KmBelowBaseline { entered: Decimal, baseline: Decimal },

    #[error("Km {entered} vượt quá mức tối đa {max_allowed}.")]
    #[status(422)]
    KmExceedsLimit { entered: Decimal, max_allowed: Decimal },

    #[error("Km giao {entered} phải lớn hơn km rời điểm lấy {left_pickup_km}.")]
    #[status(422)]
    DeliveryKmNotAfterLeftPickup { entered: Decimal, left_pickup_km: Decimal },

    #[error("Giờ mốc không hợp lệ.")]
    #[status(422)]
    InvalidTimestamp,
}

/// Ghi mốc hành trình (tự bắt đầu chuyến `pending` hoặc tự nhận chuyến `handover` nếu cần), kiểm
/// tra thứ tự/km/thời gian, tính lại bước chuyến và chặng lái.
pub async fn record(input: RecordCheckpoint) -> laravel::Result<TripCheckpoint> {
    Box::pin(record_in_transaction(input)).await
}

async fn record_in_transaction(input: RecordCheckpoint) -> laravel::Result<TripCheckpoint> {
    db::transaction_with_attempts(3, async |_| {
        let open_shift = DriverShift::query()
            .filter(DriverShift::driver_id.eq(input.driver_id))
            .filter(DriverShift::ended_at.is_null())
            .lock_for_update()
            .first()
            .await?;

        let trip = Trip::query().lock_for_update().find_or_fail(input.trip_id).await?;
        if trip.driver_id != Some(input.driver_id) {
            return Err(CheckpointError::NotTripDriver.into());
        }
        if matches!(trip.status, TripStatus::Completed | TripStatus::Cancelled) {
            return Err(TripStatusError::NotAllowed {
                from: trip.status,
                to: trip.status,
            }
            .into());
        }

        if trip.status == TripStatus::Handover {
            Box::pin(handovers::receive(trip.id, input.driver_id)).await?;
        }
        let mut trip = Trip::query().lock_for_update().find_or_fail(input.trip_id).await?;

        ensure_not_paused(trip.id).await?;

        if trip.status == TripStatus::Pending {
            let shift = open_shift.as_ref().ok_or(CheckpointError::ShiftRequired)?;
            let started = Box::pin(start_pending_trip(&trip, shift, &input)).await?;
            if input.checkpoint_type == CheckpointType::Started {
                return Ok(started);
            }
            trip = Trip::query().lock_for_update().find_or_fail(input.trip_id).await?;
        }

        validate_stop_shape(input.checkpoint_type, input.stop_id)?;
        if let Some(stop_id) = input.stop_id {
            validate_stop(&trip, input.checkpoint_type, stop_id).await?;
        }

        // The trip row's lock already serializes concurrent calls for the same trip, so by now any
        // earlier duplicate has committed and become visible; check first to avoid poisoning the
        // transaction with a unique-violation on the insert itself.
        if let Some(existing) = existing_checkpoint(trip.id, input.checkpoint_type, input.stop_id).await? {
            return Ok(existing);
        }

        let occurred_at = input.occurred_at.unwrap_or_else(|| laravel::now().timestamp());
        let latest = latest_checkpoint(trip.id).await?;
        validate_timestamp(occurred_at, latest.as_ref())?;

        if matches!(
            input.checkpoint_type,
            CheckpointType::ArrivedPickup
                | CheckpointType::LeftPickup
                | CheckpointType::ArrivedDelivery
                | CheckpointType::Completed
        ) {
            let km = input.km_reading.clone().ok_or(CheckpointError::MissingKm)?;
            let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;
            let baseline = baseline_km(latest.as_ref(), vehicle.odometer_km.as_ref())?;
            check_km_within(&km, &baseline, delta_for(input.checkpoint_type))?;
            if matches!(
                input.checkpoint_type,
                CheckpointType::ArrivedDelivery | CheckpointType::Completed
            ) {
                check_after_left_pickup(trip.id, &km).await?;
                reject_if_another_delivery_pending(trip.id, input.stop_id).await?;
            }
        }

        let shift_id = open_shift.as_ref().map(|shift| shift.id);
        let checkpoint = create!(TripCheckpoint {
            trip_id: trip.id,
            checkpoint_type: input.checkpoint_type,
            stop_id: input.stop_id,
            occurred_at: occurred_at,
            km_reading: input.km_reading.clone(),
            voice_note: input.voice_note.clone(),
            driver_id: input.driver_id,
            shift_id: shift_id,
            vehicle_id: trip.vehicle_id,
        })
        .await?;
        save_photos(checkpoint.id, &input.photo_paths).await?;

        if let Some(km) = &checkpoint.km_reading {
            raise_odometer(trip.vehicle_id, km.clone()).await?;
        }

        Box::pin(recompute_trip(&trip)).await?;

        Ok(checkpoint)
    })
    .await
}

async fn start_pending_trip(
    trip: &Trip,
    shift: &DriverShift,
    input: &RecordCheckpoint,
) -> laravel::Result<TripCheckpoint> {
    let pending_handover = Trip::query()
        .filter(Trip::vehicle_id.eq(trip.vehicle_id))
        .filter(Trip::id.ne(trip.id))
        .filter(Trip::status.eq(TripStatus::Handover))
        .exists()
        .await?;
    if pending_handover {
        return Err(CheckpointError::VehicleHasPendingHandover.into());
    }

    let now = laravel::now().timestamp();
    let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;
    let (start_km, started_at) = if input.checkpoint_type == CheckpointType::Started {
        let km = input
            .km_reading
            .clone()
            .or_else(|| vehicle.odometer_km.clone())
            .ok_or(CheckpointError::MissingKm)?;
        let at = input.occurred_at.unwrap_or(now);
        if at > now {
            return Err(CheckpointError::InvalidTimestamp.into());
        }
        if let Some(odometer) = vehicle.odometer_km.as_ref() {
            check_km_within(&km, odometer, DELTA_LONG_KM)?;
        }
        (km, at)
    } else {
        let km = vehicle.odometer_km.clone().ok_or(CheckpointError::MissingKm)?;
        let arrival_at = input.occurred_at.unwrap_or(now);
        if arrival_at > now {
            return Err(CheckpointError::InvalidTimestamp.into());
        }
        let at = arrival_at
            .checked_sub(1.seconds())
            .map_err(|_| laravel::Error::msg("timestamp underflow"))?;
        (km, at)
    };

    Box::pin(shifts::auto_take_vehicle(shift.id, trip.vehicle_id)).await?;
    create!(TripLeg {
        trip_id: trip.id,
        sequence: 1_i16,
        driver_id: input.driver_id,
        shift_id: shift.id,
        start_km: start_km.clone(),
        started_at: started_at,
    })
    .await?;
    let checkpoint = create!(TripCheckpoint {
        trip_id: trip.id,
        checkpoint_type: CheckpointType::Started,
        occurred_at: started_at,
        km_reading: start_km.clone(),
        voice_note: (input.checkpoint_type == CheckpointType::Started)
            .then(|| input.voice_note.clone())
            .flatten(),
        driver_id: input.driver_id,
        shift_id: shift.id,
        vehicle_id: trip.vehicle_id,
    })
    .await?;
    if input.checkpoint_type == CheckpointType::Started {
        save_photos(checkpoint.id, &input.photo_paths).await?;
    }

    let needs_sent_at = trip.sent_at.is_none();
    let mut updated = Box::pin(trips::change_status(trip.id, TripStatus::Started, started_at)).await?;
    if needs_sent_at && updated.sent_at.is_none() {
        update!(updated { sent_at: started_at }).await?;
    }
    raise_odometer(trip.vehicle_id, start_km).await?;

    Ok(checkpoint)
}

fn validate_stop_shape(checkpoint_type: CheckpointType, stop_id: Option<u64>) -> laravel::Result<()> {
    let needs_stop = matches!(
        checkpoint_type,
        CheckpointType::ArrivedPickup
            | CheckpointType::LeftPickup
            | CheckpointType::ArrivedDelivery
            | CheckpointType::Completed
    );

    match (needs_stop, stop_id) {
        (true, None) => Err(CheckpointError::StopNotInOrder.into()),
        (false, Some(_)) => Err(CheckpointError::StopNotAllowedForType.into()),
        _ => Ok(()),
    }
}

async fn validate_stop(trip: &Trip, checkpoint_type: CheckpointType, stop_id: u64) -> laravel::Result<()> {
    let Some(order_id) = trip.order_id else {
        return Err(CheckpointError::StopNotInOrder.into());
    };
    let stop = RouteStop::find_or_fail(stop_id).await?;
    if stop.order_id != Some(order_id) {
        return Err(CheckpointError::StopNotInOrder.into());
    }

    let expected_kind = match checkpoint_type {
        CheckpointType::ArrivedPickup | CheckpointType::LeftPickup => StopKind::Pickup,
        CheckpointType::ArrivedDelivery | CheckpointType::Completed => StopKind::Delivery,
        CheckpointType::Started | CheckpointType::DriverSwap | CheckpointType::End | CheckpointType::Cancelled => {
            return Ok(());
        }
    };
    if stop.kind != expected_kind {
        return Err(CheckpointError::StopNotAllowedForType.into());
    }

    Ok(())
}

async fn reject_if_another_delivery_pending(trip_id: u64, current_stop_id: Option<u64>) -> laravel::Result<()> {
    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .get()
        .await?;

    let arrived: HashSet<u64> = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::ArrivedDelivery)
        .filter_map(|checkpoint| checkpoint.stop_id)
        .collect();
    let completed: HashSet<u64> = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::Completed)
        .filter_map(|checkpoint| checkpoint.stop_id)
        .collect();

    let in_flight = arrived
        .iter()
        .any(|stop_id| !completed.contains(stop_id) && Some(*stop_id) != current_stop_id);
    if in_flight {
        return Err(CheckpointError::AnotherDeliveryInProgress.into());
    }

    Ok(())
}

async fn check_after_left_pickup(trip_id: u64, km: &Decimal) -> laravel::Result<()> {
    let left_pickup_km = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::LeftPickup))
        .order_by(TripCheckpoint::occurred_at.desc())
        .order_by(TripCheckpoint::id.desc())
        .get()
        .await?
        .into_iter()
        .filter_map(|checkpoint| checkpoint.km_reading)
        .next();

    if let Some(left_pickup_km) = left_pickup_km
        && km <= &left_pickup_km
    {
        return Err(CheckpointError::DeliveryKmNotAfterLeftPickup {
            entered: km.clone(),
            left_pickup_km,
        }
        .into());
    }

    Ok(())
}

async fn ensure_not_paused(trip_id: u64) -> laravel::Result<()> {
    let paused = TripKmReport::query()
        .filter(TripKmReport::trip_id.eq(trip_id))
        .filter(TripKmReport::status.eq(KmReportStatus::Pending))
        .exists()
        .await?;
    if paused {
        return Err(CheckpointError::TripPaused.into());
    }

    Ok(())
}

async fn latest_checkpoint(trip_id: u64) -> laravel::Result<Option<TripCheckpoint>> {
    TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .order_by(TripCheckpoint::occurred_at.desc())
        .order_by(TripCheckpoint::id.desc())
        .first()
        .await
}

async fn existing_checkpoint(
    trip_id: u64,
    checkpoint_type: CheckpointType,
    stop_id: Option<u64>,
) -> laravel::Result<Option<TripCheckpoint>> {
    let mut query = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .filter(TripCheckpoint::checkpoint_type.eq(checkpoint_type));
    query = match stop_id {
        Some(stop_id) => query.filter(TripCheckpoint::stop_id.eq(stop_id)),
        None => query.filter(TripCheckpoint::stop_id.is_null()),
    };

    query.first().await
}

fn validate_timestamp(occurred_at: Timestamp, latest: Option<&TripCheckpoint>) -> laravel::Result<()> {
    if occurred_at > laravel::now().timestamp() {
        return Err(CheckpointError::InvalidTimestamp.into());
    }
    if let Some(latest) = latest
        && occurred_at < latest.occurred_at
    {
        return Err(CheckpointError::InvalidTimestamp.into());
    }

    Ok(())
}

fn baseline_km(latest: Option<&TripCheckpoint>, odometer: Option<&Decimal>) -> laravel::Result<Decimal> {
    let latest_km = latest.and_then(|checkpoint| checkpoint.km_reading.clone());
    match (latest_km, odometer.cloned()) {
        (Some(a), Some(b)) => Ok(a.max(b)),
        (Some(a), None) => Ok(a),
        (None, Some(b)) => Ok(b),
        (None, None) => Err(CheckpointError::MissingKm.into()),
    }
}

fn delta_for(checkpoint_type: CheckpointType) -> i64 {
    match checkpoint_type {
        CheckpointType::LeftPickup | CheckpointType::Completed | CheckpointType::DriverSwap => DELTA_SHORT_KM,
        _ => DELTA_LONG_KM,
    }
}

fn check_km_within(entered: &Decimal, baseline: &Decimal, delta_km: i64) -> laravel::Result<()> {
    if entered < baseline {
        return Err(CheckpointError::KmBelowBaseline {
            entered: entered.clone(),
            baseline: baseline.clone(),
        }
        .into());
    }

    let max_allowed = baseline + Decimal::from(delta_km);
    if entered > &max_allowed {
        return Err(CheckpointError::KmExceedsLimit {
            entered: entered.clone(),
            max_allowed,
        }
        .into());
    }

    Ok(())
}

async fn raise_odometer(vehicle_id: u64, km: Decimal) -> laravel::Result<()> {
    let mut vehicle = Vehicle::query().lock_for_update().find_or_fail(vehicle_id).await?;
    if vehicle.odometer_km.as_ref().is_none_or(|current| &km > current) {
        update!(vehicle { odometer_km: km }).await?;
    }

    Ok(())
}

pub(crate) async fn recompute_trip(trip: &Trip) -> laravel::Result<()> {
    let marks = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .get()
        .await?;
    let pickup_stops = stop_count(trip, StopKind::Pickup).await?;
    let delivery_stops = stop_count(trip, StopKind::Delivery).await?;

    let target = trips::derive_status(trip.kind, pickup_stops, delivery_stops, &marks);
    if target != trip.status {
        Box::pin(trips::change_status(trip.id, target, laravel::now().timestamp())).await?;
    }
    Box::pin(trips::sync_legs(trip.id)).await?;

    Ok(())
}

async fn stop_count(trip: &Trip, kind: StopKind) -> laravel::Result<usize> {
    let Some(order_id) = trip.order_id else {
        return Ok(0);
    };

    let count = RouteStop::query()
        .filter(RouteStop::order_id.eq(order_id))
        .filter(RouteStop::kind.eq(kind))
        .count()
        .await?;
    Ok(usize::try_from(count).unwrap_or(0))
}

/// Thêm điểm trả do lái xe chọn và mở lại bước `delivering` (xóa `delivered_at`) nếu chuyến vừa ở
/// bước `delivered`.
pub async fn add_delivery_stop(trip_id: u64, driver_id: u64, stop: DriverDeliveryStop) -> laravel::Result<RouteStop> {
    Box::pin(add_delivery_stop_in_transaction(trip_id, driver_id, stop)).await
}

async fn add_delivery_stop_in_transaction(
    trip_id: u64,
    driver_id: u64,
    stop: DriverDeliveryStop,
) -> laravel::Result<RouteStop> {
    db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.driver_id != Some(driver_id) {
            return Err(CheckpointError::NotTripDriver.into());
        }
        if !matches!(trip.status, TripStatus::Delivering | TripStatus::Delivered) {
            return Err(CheckpointError::CannotAddDeliveryStop.into());
        }
        let Some(order_id) = trip.order_id else {
            return Err(CheckpointError::CannotAddDeliveryStop.into());
        };

        let existing_stops = RouteStop::query()
            .filter(RouteStop::order_id.eq(order_id))
            .filter(RouteStop::kind.eq(StopKind::Delivery))
            .get()
            .await?;
        let has_predefined_stop = existing_stops.iter().any(|stop| !stop.is_driver_added);
        if has_predefined_stop {
            return Err(CheckpointError::CannotAddDeliveryStop.into());
        }

        let completed_stop_ids: HashSet<u64> = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip_id))
            .filter(TripCheckpoint::checkpoint_type.eq(CheckpointType::Completed))
            .get()
            .await?
            .into_iter()
            .filter_map(|checkpoint| checkpoint.stop_id)
            .collect();
        let has_unfinished_stop = existing_stops.iter().any(|stop| !completed_stop_ids.contains(&stop.id));
        if has_unfinished_stop {
            return Err(CheckpointError::CannotAddDeliveryStop.into());
        }

        let non_blank_address = stop
            .address
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned);
        if stop.location_id.is_none() && non_blank_address.is_none() {
            return Err(CheckpointError::CannotAddDeliveryStop.into());
        }
        let resolved_address = match (stop.location_id, non_blank_address) {
            (Some(location_id), None) => Location::find_or_fail(location_id).await?.address,
            (_, address) => address,
        };

        let sequence = i16::try_from(existing_stops.len() + 1).unwrap_or(i16::MAX);
        let created = create!(RouteStop {
            order_id: order_id,
            kind: StopKind::Delivery,
            sequence: sequence,
            location_id: stop.location_id,
            address: resolved_address,
            is_driver_added: true,
        })
        .await?;

        if trip.status == TripStatus::Delivered {
            Box::pin(trips::change_status(
                trip.id,
                TripStatus::Delivering,
                laravel::now().timestamp(),
            ))
            .await?;
        }

        Ok(created)
    })
    .await
}

/// Kết thúc chuyến khi mọi điểm trả đã hoàn thành, đóng chặng, chuyển bước sang `completed` và nâng
/// đồng hồ xe nếu km cuối cao hơn.
pub async fn complete(
    trip_id: u64,
    driver_id: u64,
    end_km: Decimal,
    occurred_at: Option<Timestamp>,
    photo_paths: Vec<String>,
) -> laravel::Result<Trip> {
    Box::pin(complete_in_transaction(
        trip_id,
        driver_id,
        end_km,
        occurred_at,
        photo_paths,
    ))
    .await
}

async fn complete_in_transaction(
    trip_id: u64,
    driver_id: u64,
    end_km: Decimal,
    occurred_at: Option<Timestamp>,
    photo_paths: Vec<String>,
) -> laravel::Result<Trip> {
    db::transaction_with_attempts(3, async |_| {
        let open_shift = DriverShift::query()
            .filter(DriverShift::driver_id.eq(driver_id))
            .filter(DriverShift::ended_at.is_null())
            .lock_for_update()
            .first()
            .await?;

        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.driver_id != Some(driver_id) {
            return Err(CheckpointError::NotTripDriver.into());
        }
        ensure_not_paused(trip.id).await?;

        if trip.kind == TripKind::Cargo && trip.status != TripStatus::Delivered {
            return Err(CheckpointError::UnfinishedDeliveries.into());
        }

        let at = occurred_at.unwrap_or_else(|| laravel::now().timestamp());
        let latest = latest_checkpoint(trip.id).await?;
        validate_timestamp(at, latest.as_ref())?;

        let vehicle = Vehicle::query().lock_for_update().find_or_fail(trip.vehicle_id).await?;
        let baseline = baseline_km(latest.as_ref(), vehicle.odometer_km.as_ref())?;
        check_km_within(&end_km, &baseline, DELTA_LONG_KM)?;

        let checkpoint = create!(TripCheckpoint {
            trip_id: trip.id,
            checkpoint_type: CheckpointType::End,
            occurred_at: at,
            km_reading: end_km.clone(),
            driver_id: driver_id,
            shift_id: open_shift.map(|shift| shift.id),
            vehicle_id: trip.vehicle_id,
        })
        .await?;
        save_photos(checkpoint.id, &photo_paths).await?;

        close_open_leg(trip.id, end_km.clone(), at).await?;

        let completed = Box::pin(trips::change_status(trip.id, TripStatus::Completed, at)).await?;

        raise_odometer(trip.vehicle_id, end_km).await?;
        Box::pin(trips::sync_legs(trip.id)).await?;

        Ok(completed)
    })
    .await
}

/// Điều hành hủy chuyến đang chạy (`started`, `delivering`, `delivered`, `handover`) kèm số km bắt
/// buộc, đóng chặng và chuyển bước chuyến sang `cancelled`.
pub async fn cancel_running(
    trip_id: u64,
    cancel_km: Decimal,
    reason: String,
    dispatcher: &User,
) -> laravel::Result<Trip> {
    Box::pin(cancel_running_in_transaction(trip_id, cancel_km, reason, dispatcher)).await
}

async fn cancel_running_in_transaction(
    trip_id: u64,
    cancel_km: Decimal,
    reason: String,
    dispatcher: &User,
) -> laravel::Result<Trip> {
    let _ = dispatcher;

    db::transaction_with_attempts(3, async |_| {
        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if !matches!(
            trip.status,
            TripStatus::Started | TripStatus::Delivering | TripStatus::Delivered | TripStatus::Handover
        ) {
            return Err(TripStatusError::NotAllowed {
                from: trip.status,
                to: TripStatus::Cancelled,
            }
            .into());
        }

        let at = laravel::now().timestamp();
        let latest = latest_checkpoint(trip.id).await?;
        let vehicle = Vehicle::query().lock_for_update().find_or_fail(trip.vehicle_id).await?;
        let baseline = baseline_km(latest.as_ref(), vehicle.odometer_km.as_ref())?;
        check_km_within(&cancel_km, &baseline, DELTA_LONG_KM)?;

        create!(TripCheckpoint {
            trip_id: trip.id,
            checkpoint_type: CheckpointType::Cancelled,
            occurred_at: at,
            km_reading: cancel_km.clone(),
            vehicle_id: trip.vehicle_id,
        })
        .await?;

        close_open_leg(trip.id, cancel_km.clone(), at).await?;

        let mut trip = Box::pin(trips::change_status(trip.id, TripStatus::Cancelled, at)).await?;
        update!(trip { cancel_reason: reason }).await?;

        raise_odometer(trip.vehicle_id, cancel_km).await?;
        Box::pin(trips::sync_legs(trip.id)).await?;

        Ok(trip)
    })
    .await
}

async fn save_photos(checkpoint_id: u64, photo_paths: &[String]) -> laravel::Result<()> {
    let created_at = laravel::now().timestamp();
    for path in photo_paths {
        let trimmed = path.trim();
        if !trimmed.is_empty() {
            create!(TripPhoto {
                trip_checkpoint_id: checkpoint_id,
                photo_path: trimmed.to_owned(),
                created_at: created_at,
            })
            .await?;
        }
    }

    Ok(())
}

async fn close_open_leg(trip_id: u64, end_km: Decimal, ended_at: Timestamp) -> laravel::Result<()> {
    let Some(mut leg) = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip_id))
        .filter(TripLeg::ended_at.is_null())
        .lock_for_update()
        .first()
        .await?
    else {
        return Ok(());
    };

    update!(leg {
        end_km: end_km,
        ended_at: ended_at,
    })
    .await?;

    Ok(())
}
