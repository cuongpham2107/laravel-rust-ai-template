use std::collections::HashSet;
use std::io::{Cursor, Write};

use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{ModelNotFound, update};
use laravel::time::{Timestamp, ToSpan};

use crate::actions::maintenance;
use crate::jobs::charges::CalculateTripCharge;
use crate::models::{
    CheckpointType, Driver, Order, RouteStop, StopKind, Trip, TripCheckpoint, TripKind, TripLeg, TripPhoto, TripStatus,
    Vehicle, VehicleOwnership,
};
use crate::services::notifications::{self, NewNotification};
use crate::support::km::{self, Crew, Handover, Mark, ShiftDriver, TripRun};

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum TripStatusError {
    #[error("Không thể chuyển chuyến từ trạng thái {from:?} sang {to:?}.")]
    #[status(409)]
    NotAllowed { from: TripStatus, to: TripStatus },

    #[error("Lái xe hoặc xe đang chạy chuyến khác.")]
    #[status(409)]
    AlreadyRunning,
}

/// Hàm duy nhất ghi `trips.status` sau khi chuyến đã tạo.
pub async fn change_status(trip_id: u64, to: TripStatus, at: Timestamp) -> laravel::Result<Trip> {
    Box::pin(change_status_inner(trip_id, to, at)).await
}

async fn change_status_inner(trip_id: u64, to: TripStatus, at: Timestamp) -> laravel::Result<Trip> {
    if i64::try_from(trip_id).is_err() {
        return Err(ModelNotFound {
            model: "Trip",
            key: Some(trip_id.to_string()),
        }
        .into());
    }

    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        let from = trip.status;
        let needs_sent_at = trip.sent_at.is_none();
        let was_first_delivery = trip.delivered_at.is_none();

        if !from.can_become(to, trip.kind) {
            return Err(TripStatusError::NotAllowed { from, to }.into());
        }

        let mut save = trip.update().status(to);
        match to {
            TripStatus::Started if from == TripStatus::Pending => {
                save = save.started_at(at);
                if needs_sent_at {
                    save = save.sent_at(at);
                }
            }
            TripStatus::Delivering if from == TripStatus::Delivered => {
                save = save.delivered_at(None::<Timestamp>);
            }
            TripStatus::Delivered => {
                save = save.delivered_at(at);
            }
            TripStatus::Completed => {
                save = save.completed_at(at);
            }
            TripStatus::Cancelled => {
                save = save.cancelled_at(at);
            }
            TripStatus::Pending => {
                save = save.started_at(None::<Timestamp>);
            }
            TripStatus::Started | TripStatus::Delivering | TripStatus::Handover => {}
        }

        if let Err(error) = save.await {
            if is_running_conflict(&error) {
                return Err(TripStatusError::AlreadyRunning.into());
            }
            return Err(error);
        }

        if trip.kind == TripKind::Maintenance && trip.maintenance_job_id.is_some() {
            Box::pin(maintenance::sync_from_trip_status(&trip)).await?;
        }

        if to == TripStatus::Delivered && was_first_delivery && trip.kind == TripKind::Cargo {
            CalculateTripCharge { trip_id }.dispatch().await?;
        }

        if matches!(to, TripStatus::Delivered | TripStatus::Handover) {
            Box::pin(notify_trip_status_change(&trip, to, at)).await?;
        }

        Ok(trip)
    })
    .await
}

/// Các trường điều phối có thể sửa trực tiếp trên chuyến ở bảng Kiểm soát.
pub struct DispatchTripFields {
    pub note: Option<String>,
    pub planned_at: Option<Timestamp>,
    pub driver_id: Option<u64>,
    pub vehicle_id: Option<u64>,
    pub external_driver_name: Option<String>,
}

/// Sửa thông tin chuyến và mốc kế hoạch, từ chối `409` nếu xung đột chuyến đang chạy.
pub async fn update_dispatch_trip(trip_id: u64, fields: DispatchTripFields) -> laravel::Result<Trip> {
    if i64::try_from(trip_id).is_err() {
        return Err(ModelNotFound {
            model: "Trip",
            key: Some(trip_id.to_string()),
        }
        .into());
    }

    db::transaction(async |_| {
        let mut trip = Trip::query().lock_for_update().find_or_fail(trip_id).await?;
        let next_driver_id = fields.driver_id.or(trip.driver_id);
        if let Some(driver_id) = fields.driver_id {
            let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
            if !driver.user.is_active {
                return Err(laravel::abort_with(422, "Tài khoản lái xe đã bị khóa."));
            }
        }
        let next_vehicle_id = fields.vehicle_id.unwrap_or(trip.vehicle_id);
        if let Some(vehicle_id) = fields.vehicle_id {
            let vehicle = Vehicle::find_or_fail(vehicle_id).await?;
            if !vehicle.is_active || vehicle.deleted_at.is_some() {
                return Err(laravel::abort_with(422, "Xe không còn hoạt động."));
            }
        }

        update!(trip {
            note: fields.note.or(trip.note.clone()),
            planned_at: fields.planned_at.or(trip.planned_at),
            driver_id: next_driver_id,
            vehicle_id: next_vehicle_id,
            external_driver_name: fields.external_driver_name.or(trip.external_driver_name.clone()),
        })
        .await
        .map_err(|error| {
            if is_running_conflict(&error) {
                TripStatusError::AlreadyRunning.into()
            } else {
                error
            }
        })?;

        Trip::find_or_fail(trip_id).await
    })
    .await
}

async fn notify_trip_status_change(trip: &Trip, to: TripStatus, at: Timestamp) -> laravel::Result<()> {
    let driver_user_id = match trip.driver_id {
        Some(driver_id) => Driver::find(driver_id).await?.map(|driver| driver.user_id),
        None => None,
    };

    let mut recipients = HashSet::new();
    if let Some(user_id) = driver_user_id {
        recipients.insert(user_id);
    }
    if let Some(dispatcher_id) = trip.created_by {
        recipients.insert(dispatcher_id);
    }
    if recipients.is_empty() {
        return Ok(());
    }

    let order_code = match trip.order_id {
        Some(order_id) => Order::find(order_id).await?.map(|order| order.order_code),
        None => None,
    };
    let reference = order_code.as_deref().unwrap_or(&trip.trip_code);

    let (kind, title, body, dedupe_prefix) = match to {
        TripStatus::Delivered => (
            "trip_delivered",
            "Chuyến đã giao xong",
            format!("Chuyến {reference} đã giao hàng xong"),
            format!("trip_delivered:{}", trip.id),
        ),
        TripStatus::Handover => (
            "trip_handover",
            "Yêu cầu bàn giao chuyến",
            format!("Chuyến {reference} đang chờ bàn giao lái xe"),
            format!("trip_handover:{}:{}", trip.id, at.as_second()),
        ),
        _ => return Ok(()),
    };

    for user_id in recipients {
        notifications::notify(NewNotification {
            user_id,
            kind: kind.to_owned(),
            title: title.to_owned(),
            body: body.clone(),
            data: serde_json::json!({
                "trip_id": trip.id,
                "trip_code": trip.trip_code,
                "order_id": trip.order_id,
                "order_code": order_code,
                "status": to,
            }),
            dedupe_key: format!("{dedupe_prefix}:{user_id}"),
        })
        .await?;
    }

    Ok(())
}

/// Tính bước đích của chuyến từ loại chuyến, số điểm lấy, số điểm trả và toàn bộ mốc đã ghi.
#[must_use]
pub fn derive_status(
    kind: TripKind,
    pickup_stops: usize,
    delivery_stops: usize,
    marks: &[TripCheckpoint],
) -> TripStatus {
    if kind != TripKind::Cargo {
        return TripStatus::Started;
    }

    let completed_stops: HashSet<u64> = marks
        .iter()
        .filter(|mark| mark.checkpoint_type == CheckpointType::Completed)
        .filter_map(|mark| mark.stop_id)
        .collect();
    if delivery_stops > 0 && completed_stops.len() >= delivery_stops {
        return TripStatus::Delivered;
    }

    let left_pickup_stops: HashSet<u64> = marks
        .iter()
        .filter(|mark| mark.checkpoint_type == CheckpointType::LeftPickup)
        .filter_map(|mark| mark.stop_id)
        .collect();
    if pickup_stops > 0 && left_pickup_stops.len() >= pickup_stops {
        return TripStatus::Delivering;
    }

    TripStatus::Started
}

/// Tải mốc và các lần bàn giao của chuyến, gọi `support::km::trip_legs` và lưu lại `start_km`,
/// `end_km`, `loaded_km` cho từng chặng.
pub async fn sync_legs(trip_id: u64) -> laravel::Result<Vec<TripLeg>> {
    let trip = Trip::query().find_or_fail(trip_id).await?;
    let mut legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip_id))
        .order_by(TripLeg::sequence.asc())
        .lock_for_update()
        .get()
        .await?;
    if legs.is_empty() {
        return Ok(legs);
    }

    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .order_by(TripCheckpoint::occurred_at.asc())
        .order_by(TripCheckpoint::id.asc())
        .get()
        .await?;

    let delivery_stops = if trip.kind == TripKind::Cargo {
        let order_id = trip
            .order_id
            .ok_or_else(|| laravel::Error::msg("cargo trip is missing order_id"))?;
        usize::try_from(
            RouteStop::query()
                .filter(RouteStop::order_id.eq(order_id))
                .filter(RouteStop::kind.eq(StopKind::Delivery))
                .count()
                .await?,
        )
        .unwrap_or(0)
    } else {
        0
    };

    let marks: Vec<Mark> = checkpoints
        .iter()
        .map(|checkpoint| Mark {
            kind: checkpoint.checkpoint_type,
            at: checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at),
            km: checkpoint.km_reading.clone(),
        })
        .collect();

    let vehicle = Vehicle::find_or_fail(trip.vehicle_id).await?;
    let crew = if vehicle.ownership == VehicleOwnership::Rent {
        Crew::HiredVehicle
    } else {
        let first = shift_driver(&legs[0]).ok_or_else(|| laravel::Error::msg("the first leg is missing a driver"))?;
        let swaps: Vec<&TripCheckpoint> = checkpoints
            .iter()
            .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::DriverSwap)
            .collect();
        let handovers = swaps
            .iter()
            .enumerate()
            .map(|(index, swap)| Handover {
                at: swap.adjusted_at.unwrap_or(swap.occurred_at),
                km: swap.km_reading.clone(),
                to: legs.get(index + 1).and_then(shift_driver),
            })
            .collect();

        Crew::CompanyVehicle { first, handovers }
    };

    let computed_legs = km::trip_legs(&TripRun {
        kind: trip.kind,
        delivery_stops,
        marks,
        crew,
    })?;

    for (leg, computed) in legs.iter_mut().zip(computed_legs.iter()) {
        update!(leg {
            start_km: computed.start_km.clone(),
            end_km: computed.end_km.clone(),
            loaded_km: computed.loaded_km.clone(),
        })
        .await?;
    }

    Ok(legs)
}

/// Signed public tracking URL valid for three days.
pub fn public_tracking_url(trip_id: u64) -> laravel::Result<String> {
    laravel::url::temporary_signed_route(crate::http::handlers::tracking::show, 72.hours(), trip_id)
}

/// Photos of a trip, ordered by checkpoint and photo id.
pub async fn trip_photos(trip_id: u64) -> laravel::Result<Vec<TripPhoto>> {
    let checkpoint_ids = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip_id))
        .pluck(TripCheckpoint::id)
        .await?;
    if checkpoint_ids.is_empty() {
        return Ok(Vec::new());
    }

    TripPhoto::query()
        .filter(TripPhoto::trip_checkpoint_id.is_in(checkpoint_ids))
        .order_by(TripPhoto::id.asc())
        .get()
        .await
}

/// Builds a zip archive containing every photo file of a trip.
pub async fn trip_photos_zip(trip_id: u64) -> laravel::Result<Vec<u8>> {
    let photos = trip_photos(trip_id).await?;
    if photos.is_empty() {
        return Err(laravel::abort(404));
    }

    let disk = laravel::storage::default_disk();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (index, photo) in photos.iter().enumerate() {
        let data = match &disk {
            Ok(disk) => disk
                .get(&photo.photo_path)
                .await
                .map(|bytes| bytes.to_vec())
                .unwrap_or_default(),
            Err(_) => Vec::new(),
        };
        let name = photo
            .photo_path
            .rsplit('/')
            .next()
            .filter(|name| !name.is_empty())
            .unwrap_or("photo");
        writer
            .start_file(format!("{}-{name}", index + 1), options)
            .map_err(|error| laravel::Error::msg(format!("cannot start zip entry: {error}")))?;
        writer
            .write_all(&data)
            .map_err(|error| laravel::Error::msg(format!("cannot write zip entry: {error}")))?;
    }
    let cursor = writer
        .finish()
        .map_err(|error| laravel::Error::msg(format!("cannot finish zip archive: {error}")))?;

    Ok(cursor.into_inner())
}

fn shift_driver(leg: &TripLeg) -> Option<ShiftDriver> {
    leg.driver_id.map(|driver_id| ShiftDriver {
        driver_id,
        shift_id: leg.shift_id,
    })
}

fn is_running_conflict(error: &laravel::Error) -> bool {
    let Some(constraint) = error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
    else {
        return false;
    };

    matches!(
        constraint,
        "trips_one_running_driver_unique" | "trips_one_running_vehicle_unique"
    )
}
