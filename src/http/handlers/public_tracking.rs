use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{Trip, TripStatus, Vehicle};
use crate::services::public_tracking::{DEFAULT_CENTER_HANOI, PublicTripMap, build_trip_map};

async fn vehicle_map(vehicle: &Vehicle) -> laravel::Result<PublicTripMap> {
    let running = Trip::query()
        .filter(
            Trip::vehicle_id.eq(vehicle.id)
                & Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]),
        )
        .order_by(Trip::id.desc())
        .first()
        .await?;

    let trip = match running {
        Some(trip) => Some(trip),
        None => {
            Trip::query()
                .filter(Trip::vehicle_id.eq(vehicle.id))
                .order_by(Trip::id.desc())
                .first()
                .await?
        }
    };

    if let Some(trip) = trip {
        return build_trip_map(trip.id).await;
    }

    Ok(PublicTripMap {
        trip_id: 0,
        trip_code: vehicle.plate_number.clone(),
        status: TripStatus::Pending,
        is_finished: false,
        center: DEFAULT_CENTER_HANOI,
        current_position: None,
        is_gps_stale: false,
        stops: Vec::new(),
    })
}

pub async fn show_trip(trip: Trip) -> laravel::Result<Page> {
    let map = build_trip_map(trip.id).await?;
    let poll_url = laravel::url::signed_route(trip_position, trip.id)?;

    Ok(inertia::render(
        "Public/TripTracking",
        props! {
            map => map,
            pollUrl => poll_url,
        },
    ))
}

pub async fn show_vehicle(vehicle: Vehicle) -> laravel::Result<Page> {
    let map = vehicle_map(&vehicle).await?;
    let poll_url = laravel::url::signed_route(vehicle_position, vehicle.id)?;

    Ok(inertia::render(
        "Public/VehicleTracking",
        props! {
            map => map,
            plateNumber => vehicle.plate_number.clone(),
            pollUrl => poll_url,
        },
    ))
}

pub async fn trip_position(trip: Trip) -> laravel::Result<Json<PublicTripMap>> {
    Ok(Json(build_trip_map(trip.id).await?))
}

pub async fn vehicle_position(vehicle: Vehicle) -> laravel::Result<Json<PublicTripMap>> {
    Ok(Json(vehicle_map(&vehicle).await?))
}
