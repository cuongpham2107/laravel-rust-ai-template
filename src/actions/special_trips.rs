use laravel::db;
use laravel::errors::Status;
use laravel::model::create;

use crate::actions::orders::NewStop;
use crate::models::{
    Driver, Location, RouteStop, StopKind, Trip, TripKind, TripStatus, User, Vehicle, VehicleAvailability,
    VehicleOwnership,
};

/// Loại chuyến điều hành có thể tạo không gắn đơn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpecialTripKind {
    Empty,
    Maintenance,
}

impl From<SpecialTripKind> for TripKind {
    fn from(kind: SpecialTripKind) -> Self {
        match kind {
            SpecialTripKind::Empty => Self::Empty,
            SpecialTripKind::Maintenance => Self::Maintenance,
        }
    }
}

/// Thông tin một chuyến rỗng hoặc chuyến bảo dưỡng mới, kèm điểm đầu/cuối tùy chọn.
pub struct NewSpecialTrip {
    pub kind: SpecialTripKind,
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub note: Option<String>,
    pub start: Option<NewStop>,
    pub end: Option<NewStop>,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum SpecialTripError {
    #[error("Xe không sẵn sàng hoặc không còn hoạt động.")]
    #[status(422)]
    VehicleUnavailable,

    #[error("Xe công ty phải chọn lái xe.")]
    #[status(422)]
    DriverRequired,

    #[error("Tài khoản lái xe đã bị khóa.")]
    #[status(422)]
    DriverInactive,

    #[error("Mỗi điểm phải có địa điểm hoặc địa chỉ.")]
    #[status(422)]
    StopWithoutPlace,
}

/// Tạo chuyến rỗng hoặc chuyến bảo dưỡng không gắn đơn, kèm điểm đầu/cuối tùy chọn.
pub async fn create_special_trip(input: NewSpecialTrip, creator: &User) -> laravel::Result<Trip> {
    db::transaction(async |_| {
        let vehicle = Vehicle::find_or_fail(input.vehicle_id).await?;
        if !vehicle.is_active || vehicle.deleted_at.is_some() || vehicle.availability != VehicleAvailability::Available
        {
            return Err(SpecialTripError::VehicleUnavailable.into());
        }

        let external_driver_name = match input.driver_id {
            Some(driver_id) => {
                let driver = Driver::query().with(Driver::user).find_or_fail(driver_id).await?;
                if !driver.user.is_active {
                    return Err(SpecialTripError::DriverInactive.into());
                }
                None
            }
            None => {
                if vehicle.ownership == VehicleOwnership::Company && input.kind == SpecialTripKind::Empty {
                    return Err(SpecialTripError::DriverRequired.into());
                }
                vehicle.external_driver_name.clone()
            }
        };

        let trip = create!(Trip {
            kind: TripKind::from(input.kind),
            status: TripStatus::Pending,
            vehicle_id: vehicle.id,
            driver_id: input.driver_id,
            external_driver_name: external_driver_name,
            note: input.note,
            created_by: creator.id,
        })
        .await?;

        if let Some(stop) = input.start {
            save_stop(trip.id, StopKind::Start, stop).await?;
        }
        if let Some(stop) = input.end {
            save_stop(trip.id, StopKind::End, stop).await?;
        }

        Trip::query().with(Trip::stops).find_or_fail(trip.id).await
    })
    .await
}

async fn save_stop(trip_id: u64, kind: StopKind, stop: NewStop) -> laravel::Result<()> {
    if stop.location_id.is_none() && non_blank(stop.address.as_deref()).is_none() {
        return Err(SpecialTripError::StopWithoutPlace.into());
    }

    let address = match stop.location_id {
        Some(location_id) => {
            let location = Location::find_or_fail(location_id).await?;
            non_blank(stop.address.as_deref()).or(location.address)
        }
        None => non_blank(stop.address.as_deref()),
    };

    create!(RouteStop {
        trip_id: trip_id,
        kind: kind,
        sequence: 1_i16,
        location_id: stop.location_id,
        address: address,
    })
    .await?;

    Ok(())
}

fn non_blank(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|value| !value.is_empty()).map(str::to_owned)
}
