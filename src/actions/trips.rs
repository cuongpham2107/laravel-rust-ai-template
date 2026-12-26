use std::collections::HashSet;

use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{ModelNotFound, update};
use laravel::time::Timestamp;

use crate::jobs::charges::CalculateTripCharge;
use crate::models::{
    CheckpointType, RouteStop, StopKind, Trip, TripCheckpoint, TripKind, TripLeg, TripStatus, Vehicle, VehicleOwnership,
};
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

        if to == TripStatus::Delivered && was_first_delivery && trip.kind == TripKind::Cargo {
            CalculateTripCharge { trip_id }.dispatch().await?;
        }

        Ok(trip)
    })
    .await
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
