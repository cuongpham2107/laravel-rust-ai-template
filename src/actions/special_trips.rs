use laravel::db::{self, DatabaseError};
use laravel::errors::Status;
use laravel::model::{ModelNotFound, create};
use laravel::time::Timestamp;

use crate::actions::orders::DispatchError;
use crate::models::{Driver, Location, RouteStop, StopKind, Trip, TripKind, TripStatus, User, Vehicle, VehicleAvailability, VehicleOwnership};

/// Đầu vào tạo chuyến rỗng hoặc chuyến bảo dưỡng không gắn đơn.
pub struct NewSpecialTrip {
    pub kind: TripKind,
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub start_location_id: Option<u64>,
    pub start_address: Option<String>,
    pub end_location_id: Option<u64>,
    pub end_address: Option<String>,
    pub note: Option<String>,
    pub planned_at: Option<Timestamp>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum SpecialTripError {
    #[error("Loại chuyến đặc biệt không hợp lệ.")]
    #[status(422)]
    InvalidKind,

    #[error("Chuyến đặc biệt đã có chuyến đang chạy cho xe hoặc lái xe.")]
    #[status(409)]
    Conflict,
}

/// Tạo chuyến rỗng/bảo dưỡng ở trạng thái chờ chạy, không gắn đơn, kèm điểm đầu/cuối tùy chọn.
pub async fn create_special_trip(input: NewSpecialTrip, creator: &User) -> laravel::Result<Trip> {
    if !matches!(input.kind, TripKind::Empty | TripKind::Maintenance) {
        return Err(SpecialTripError::InvalidKind.into());
    }
    validate_id(input.vehicle_id, "Vehicle")?;
    if let Some(driver_id) = input.driver_id {
        validate_id(driver_id, "Driver")?;
    }
    if let Some(location_id) = input.start_location_id {
        validate_id(location_id, "Location")?;
    }
    if let Some(location_id) = input.end_location_id {
        validate_id(location_id, "Location")?;
    }
    validate_stop(input.start_location_id, input.start_address.as_deref())?;
    validate_stop(input.end_location_id, input.end_address.as_deref())?;

    let outcome = db::transaction(async |_| {
        let vehicle = Vehicle::find_or_fail(input.vehicle_id).await?;
        if !vehicle.is_active || vehicle.deleted_at.is_some() || vehicle.availability != VehicleAvailability::Available
        {
            return Err(DispatchError::VehicleUnavailable.into());
        }

        let (external_driver_name, driver_id) = match input.driver_id {
            Some(driver_id) => {
                let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
                if !driver.user.is_active {
                    return Err(DispatchError::DriverInactive.into());
                }
                (None, Some(driver_id))
            }
            None => {
                if vehicle.ownership == VehicleOwnership::Company {
                    return Err(DispatchError::DriverRequired.into());
                }
                (vehicle.external_driver_name.clone(), None)
            }
        };

        let planned_at = input.planned_at.unwrap_or_else(|| laravel::now().timestamp());
        let trip = create!(Trip {
            kind: input.kind,
            status: TripStatus::Pending,
            vehicle_id: vehicle.id,
            driver_id: driver_id,
            external_driver_name: external_driver_name,
            planned_at: planned_at,
            note: trim_text(input.note.as_deref()),
            created_by: creator.id,
        })
        .await?;

        if input.start_location_id.is_some() || trim_text(input.start_address.as_deref()).is_some() {
            create_start_or_end_stop(&trip, StopKind::Start, input.start_location_id, input.start_address).await?;
        }
        if input.end_location_id.is_some() || trim_text(input.end_address.as_deref()).is_some() {
            create_start_or_end_stop(&trip, StopKind::End, input.end_location_id, input.end_address).await?;
        }

        Ok(trip)
    })
    .await;

    match outcome {
        Ok(trip) => Trip::query().with(Trip::stops).find_or_fail(trip.id).await,
        Err(error) if is_running_conflict(&error) => Err(SpecialTripError::Conflict.into()),
        Err(error) => Err(error),
    }
}

async fn create_start_or_end_stop(
    trip: &Trip,
    kind: StopKind,
    location_id: Option<u64>,
    address: Option<String>,
) -> laravel::Result<()> {
    let resolved = match (trim_text(address.as_deref()), location_id) {
        (Some(address), _) => Some(address),
        (None, Some(location_id)) => Location::find_or_fail(location_id).await?.address,
        (None, None) => None,
    };
    create!(RouteStop {
        trip_id: trip.id,
        kind: kind,
        sequence: 1_i16,
        location_id: location_id,
        address: resolved,
    })
    .await?;
    Ok(())
}

fn validate_stop(location_id: Option<u64>, address: Option<&str>) -> laravel::Result<()> {
    if location_id.is_none() && trim_text(address).is_none() {
        return Ok(());
    }
    Ok(())
}

fn trim_text(text: Option<&str>) -> Option<String> {
    text.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

fn validate_id(id: u64, model: &'static str) -> laravel::Result<()> {
    if i64::try_from(id).is_err() {
        return Err(ModelNotFound {
            model: model,
            key: Some(id.to_string()),
        }
        .into());
    }
    Ok(())
}

fn is_running_conflict(error: &laravel::Error) -> bool {
    error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
        .is_some_and(|constraint| {
            matches!(
                constraint,
                "trips_one_running_driver_unique" | "trips_one_running_vehicle_unique"
            )
        })
}
