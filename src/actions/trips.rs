use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::ModelNotFound;
use laravel::time::Timestamp;

use crate::actions::maintenance;
use crate::jobs::charges::CalculateTripCharge;
use crate::models::{Trip, TripKind, TripStatus};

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

        if trip.kind == TripKind::Maintenance && trip.maintenance_job_id.is_some() {
            Box::pin(maintenance::sync_from_trip_status(&trip)).await?;
        }

        if to == TripStatus::Delivered && was_first_delivery && trip.kind == TripKind::Cargo {
            CalculateTripCharge { trip_id }.dispatch().await?;
        }

        Ok(trip)
    })
    .await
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
