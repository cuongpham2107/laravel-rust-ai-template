use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::actions::shifts;
use crate::actions::trips;
use crate::models::{
    CheckpointType, DriverShift, HandoverReason, RouteStop, ShiftVehicle, StopKind, Trip, TripCheckpoint, TripLeg,
    TripPhoto, TripStatus, Vehicle,
};
use crate::support::km::DELTA_SHORT_KM;

/// Dữ liệu đầu vào duy nhất cho bàn giao chuyến từ app, web hoặc kết thúc ca hộ.
pub struct HandOver {
    pub trip_id: u64,
    pub km: Decimal,
    pub reason: HandoverReason,
    pub note: Option<String>,
    pub receiver_id: Option<u64>,
    pub occurred_at: Option<Timestamp>,
    pub photo_paths: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum HandoverError {
    #[error("Chuyến đang ở bước {status:?}, không bàn giao được.")]
    #[status(409)]
    InvalidTripStatus { status: TripStatus },

    #[error("Người nhận đã bắt đầu chạy chặng mới.")]
    #[status(409)]
    ReceiverAlreadyStarted,

    #[error("Bạn không phải người được chỉ định nhận chuyến này.")]
    #[status(409)]
    NotAssignedReceiver,

    #[error("Cần mở ca trước khi nhận chuyến.")]
    #[status(409)]
    ShiftRequired,

    #[error("Người nhận đang là lái xe của chuyến.")]
    #[status(422)]
    SameDriverInSameShift,

    #[error("Km {entered} nhỏ hơn mốc gần nhất hoặc đồng hồ xe {baseline}.")]
    #[status(422)]
    KmBelowBaseline { entered: Decimal, baseline: Decimal },

    #[error("Km {entered} vượt quá mức tối đa {max_allowed}.")]
    #[status(422)]
    KmExceedsLimit { entered: Decimal, max_allowed: Decimal },
}

/// Hàm bàn giao duy nhất: đóng chặng cũ, ghi mốc `driver_swap`, trả xe của người giao, chuyển bước
/// `handover` và mở ngay chặng mới nếu người nhận đã sẵn sàng.
pub async fn hand_over(input: HandOver) -> laravel::Result<Trip> {
    Box::pin(hand_over_in_transaction(input)).await
}

async fn hand_over_in_transaction(input: HandOver) -> laravel::Result<Trip> {
    db::transaction_with_attempts(3, async |_| {
        let preview = Trip::find_or_fail(input.trip_id).await?;
        lock_shifts_for_drivers([preview.driver_id, input.receiver_id].into_iter().flatten()).await?;

        let trip = Trip::query().lock_for_update().find_or_fail(input.trip_id).await?;
        if !matches!(trip.status, TripStatus::Started | TripStatus::Delivering) {
            return Err(HandoverError::InvalidTripStatus { status: trip.status }.into());
        }
        if trip.driver_id != preview.driver_id {
            return Err(HandoverError::InvalidTripStatus { status: trip.status }.into());
        }

        let giving_driver_id = trip
            .driver_id
            .ok_or_else(|| laravel::Error::msg("a running trip is missing a driver"))?;
        if input.receiver_id == Some(giving_driver_id) {
            return Err(HandoverError::SameDriverInSameShift.into());
        }

        let giving_shift = DriverShift::query()
            .filter(DriverShift::driver_id.eq(giving_driver_id))
            .filter(DriverShift::ended_at.is_null())
            .lock_for_update()
            .first_or_fail()
            .await?;

        let latest_km = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .order_by(TripCheckpoint::occurred_at.desc())
            .order_by(TripCheckpoint::id.desc())
            .get()
            .await?
            .into_iter()
            .filter_map(|checkpoint| checkpoint.km_reading)
            .next();
        let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;
        let baseline = match (latest_km, vehicle.odometer_km.clone()) {
            (Some(a), Some(b)) => a.max(b),
            (Some(a), None) => a,
            (None, Some(b)) => b,
            (None, None) => Decimal::from(0),
        };
        check_km_within(&input.km, &baseline, DELTA_SHORT_KM)?;

        let at = input.occurred_at.unwrap_or_else(|| laravel::now().timestamp());

        close_open_leg(trip.id, input.km.clone(), at, input.reason, input.note.clone()).await?;
        let swap_checkpoint = create!(TripCheckpoint {
            trip_id: trip.id,
            checkpoint_type: CheckpointType::DriverSwap,
            occurred_at: at,
            km_reading: input.km.clone(),
            voice_note: input.note.clone(),
            driver_id: giving_driver_id,
            shift_id: giving_shift.id,
            vehicle_id: trip.vehicle_id,
        })
        .await?;
        save_photos(swap_checkpoint.id, &input.photo_paths).await?;
        return_giving_vehicle(giving_shift.id, trip.vehicle_id, input.km.clone(), at).await?;

        let mut receiving_trip = Trip::query().lock_for_update().find_or_fail(trip.id).await?;
        update!(receiving_trip {
            driver_id: input.receiver_id,
        })
        .await?;
        let mut trip = Box::pin(trips::change_status(trip.id, TripStatus::Handover, at)).await?;
        Box::pin(trips::sync_legs(trip.id)).await?;

        if let Some(receiver_id) = input.receiver_id
            && receiver_is_eligible(receiver_id, trip.id).await?
        {
            Box::pin(receive_at(trip.id, receiver_id, at)).await?;
            trip = Trip::find_or_fail(trip.id).await?;
        }

        Ok(trip)
    })
    .await
}

/// Chỉ định hoặc đổi người nhận khi chuyến đang ở bước `handover` và chưa mở chặng mới.
pub async fn assign_receiver(trip_id: u64, receiver_id: u64) -> laravel::Result<Trip> {
    Box::pin(assign_receiver_in_transaction(trip_id, receiver_id)).await
}

async fn assign_receiver_in_transaction(trip_id: u64, receiver_id: u64) -> laravel::Result<Trip> {
    db::transaction_with_attempts(3, async |_| {
        lock_shifts_for_drivers([receiver_id]).await?;

        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.status != TripStatus::Handover {
            return Err(HandoverError::InvalidTripStatus { status: trip.status }.into());
        }
        let has_open_leg = TripLeg::query()
            .filter(TripLeg::trip_id.eq(trip.id))
            .filter(TripLeg::ended_at.is_null())
            .exists()
            .await?;
        if has_open_leg {
            return Err(HandoverError::ReceiverAlreadyStarted.into());
        }

        update!(trip {
            driver_id: Some(receiver_id),
        })
        .await?;

        if receiver_is_eligible(receiver_id, trip.id).await? {
            Box::pin(receive_at(trip.id, receiver_id, laravel::now().timestamp())).await?;
            trip = Trip::find_or_fail(trip.id).await?;
        }

        Ok(trip)
    })
    .await
}

/// Người nhận mở chặng mới tại đúng km bàn giao, ca nhận xe của chuyến và đưa bước chuyến trở về
/// bước trước khi bàn giao.
pub async fn receive(trip_id: u64, driver_id: u64) -> laravel::Result<TripLeg> {
    Box::pin(receive_at(trip_id, driver_id, laravel::now().timestamp())).await
}

async fn receive_at(trip_id: u64, driver_id: u64, requested_at: Timestamp) -> laravel::Result<TripLeg> {
    db::transaction_with_attempts(3, async |_| {
        let shift = DriverShift::query()
            .filter(DriverShift::driver_id.eq(driver_id))
            .filter(DriverShift::ended_at.is_null())
            .lock_for_update()
            .first()
            .await?
            .ok_or(HandoverError::ShiftRequired)?;

        let trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        if trip.status != TripStatus::Handover {
            return Err(HandoverError::InvalidTripStatus { status: trip.status }.into());
        }
        if let Some(assigned) = trip.driver_id
            && assigned != driver_id
        {
            return Err(HandoverError::NotAssignedReceiver.into());
        }

        let last_leg = TripLeg::query()
            .filter(TripLeg::trip_id.eq(trip.id))
            .order_by(TripLeg::sequence.desc())
            .first_or_fail()
            .await?;
        if last_leg.ended_at.is_none() {
            return Err(HandoverError::ReceiverAlreadyStarted.into());
        }
        let km = last_leg
            .end_km
            .clone()
            .ok_or_else(|| laravel::Error::msg("a closed leg is missing its end km"))?;
        let started_at = last_leg
            .ended_at
            .map_or(requested_at, |ended_at| requested_at.max(ended_at));
        let sequence = last_leg.sequence + 1;

        Box::pin(shifts::auto_take_vehicle(shift.id, trip.vehicle_id)).await?;
        let new_leg = create!(TripLeg {
            trip_id: trip.id,
            sequence: sequence,
            driver_id: driver_id,
            shift_id: shift.id,
            start_km: km,
            started_at: started_at,
        })
        .await?;

        let mut trip = Trip::query().lock_for_update().find_or_fail(trip.id).await?;
        update!(trip {
            driver_id: Some(driver_id),
        })
        .await?;

        let marks = TripCheckpoint::query()
            .filter(TripCheckpoint::trip_id.eq(trip.id))
            .get()
            .await?;
        let pickup_stops = stop_count(&trip, StopKind::Pickup).await?;
        let delivery_stops = stop_count(&trip, StopKind::Delivery).await?;
        let target = trips::derive_status(trip.kind, pickup_stops, delivery_stops, &marks);
        Box::pin(trips::change_status(trip.id, target, started_at)).await?;
        Box::pin(trips::sync_legs(trip.id)).await?;

        Ok(new_leg)
    })
    .await
}

async fn lock_shifts_for_drivers(driver_ids: impl IntoIterator<Item = u64>) -> laravel::Result<()> {
    let mut shift_ids = Vec::new();
    for driver_id in driver_ids {
        if let Some(shift) = DriverShift::query()
            .filter(DriverShift::driver_id.eq(driver_id))
            .filter(DriverShift::ended_at.is_null())
            .first()
            .await?
            && !shift_ids.contains(&shift.id)
        {
            shift_ids.push(shift.id);
        }
    }

    shift_ids.sort_unstable();
    for shift_id in shift_ids {
        DriverShift::query().lock_for_update().find_or_fail(shift_id).await?;
    }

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

async fn receiver_is_eligible(receiver_id: u64, trip_id: u64) -> laravel::Result<bool> {
    let has_open_shift = DriverShift::query()
        .filter(DriverShift::driver_id.eq(receiver_id))
        .filter(DriverShift::ended_at.is_null())
        .exists()
        .await?;
    if !has_open_shift {
        return Ok(false);
    }

    let busy = Trip::query()
        .filter(Trip::driver_id.eq(receiver_id))
        .filter(Trip::id.ne(trip_id))
        .filter(Trip::status.is_in([
            TripStatus::Started,
            TripStatus::Delivering,
            TripStatus::Delivered,
            TripStatus::Handover,
        ]))
        .exists()
        .await?;

    Ok(!busy)
}

async fn close_open_leg(
    trip_id: u64,
    end_km: Decimal,
    ended_at: Timestamp,
    reason: HandoverReason,
    note: Option<String>,
) -> laravel::Result<()> {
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
        handover_reason: reason,
        note: note,
    })
    .await?;

    Ok(())
}

async fn return_giving_vehicle(shift_id: u64, vehicle_id: u64, km: Decimal, at: Timestamp) -> laravel::Result<()> {
    let Some(mut vehicle_row) = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift_id))
        .filter(ShiftVehicle::vehicle_id.eq(vehicle_id))
        .filter(ShiftVehicle::ended_at.is_null())
        .lock_for_update()
        .first()
        .await?
    else {
        return Ok(());
    };

    update!(vehicle_row {
        end_km: km.clone(),
        ended_at: at.max(vehicle_row.started_at),
    })
    .await?;

    let mut vehicle = Vehicle::query().lock_for_update().find_or_fail(vehicle_id).await?;
    if vehicle.odometer_km.as_ref().is_none_or(|current| &km > current) {
        update!(vehicle { odometer_km: km }).await?;
    }

    Ok(())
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

fn check_km_within(entered: &Decimal, baseline: &Decimal, delta_km: i64) -> laravel::Result<()> {
    if entered < baseline {
        return Err(HandoverError::KmBelowBaseline {
            entered: entered.clone(),
            baseline: baseline.clone(),
        }
        .into());
    }

    let max_allowed = baseline + Decimal::from(delta_km);
    if entered > &max_allowed {
        return Err(HandoverError::KmExceedsLimit {
            entered: entered.clone(),
            max_allowed,
        }
        .into());
    }

    Ok(())
}
