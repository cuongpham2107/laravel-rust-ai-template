use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::models::{Trip, TripStatus, Vehicle};
use crate::services::public_tracking::{DEFAULT_CENTER_HANOI, PublicTripMap, build_trip_map};
use crate::support::tracking_url::sign_tracking_url;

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
        timeline: Vec::new(),
    })
}

pub async fn show_trip(trip: Trip) -> laravel::Result<Page> {
    let map = build_trip_map(trip.id).await?;
    let timeline = map.timeline.clone();
    let poll_url = sign_tracking_url(
        &format!("/theo-doi/{}/vi-tri", trip.id),
        laravel::now().plus(24.hours()),
    );

    Ok(inertia::render(
        "Public/TripTracking",
        props! {
            map => map,
            timeline => timeline,
            pollUrl => poll_url,
        },
    ))
}

pub async fn show_vehicle(vehicle: Vehicle) -> laravel::Result<Page> {
    let map = vehicle_map(&vehicle).await?;
    let poll_url = sign_tracking_url(
        &format!("/vi-tri-xe/{}/vi-tri", vehicle.id),
        laravel::now().plus(24.hours()),
    );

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

pub async fn vehicle_position(vehicle: Vehicle) -> laravel::Result<Json<Value>> {
    let map = vehicle_map(&vehicle).await?;
    let mut payload = serde_json::to_value(map).map_err(|error| laravel::Error::msg(error.to_string()))?;
    if let Some(obj) = payload.as_object_mut() {
        obj.insert("vehicle_id".to_owned(), json!(vehicle.id));
        obj.insert("plate_number".to_owned(), json!(vehicle.plate_number));
    }
    Ok(Json(payload))
}
