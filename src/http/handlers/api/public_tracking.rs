use laravel::prelude::*;
use serde_json::Value;

use crate::http::resources::driver_api::public_vehicle_json;
use crate::models::{Vehicle, VehiclePosition};
use crate::services::public_tracking;

pub async fn show_trip(Params(trip_id): Params<u64>) -> laravel::Result<Json<Value>> {
    Ok(Json(
        serde_json::to_value(public_tracking::build_trip_map(trip_id).await?).map_err(|error| {
            laravel::Error::msg(error.to_string())
        })?,
    ))
}

pub async fn trip_position(Params(trip_id): Params<u64>) -> laravel::Result<Json<Value>> {
    Ok(Json(
        serde_json::to_value(public_tracking::build_trip_map(trip_id).await?).map_err(|error| {
            laravel::Error::msg(error.to_string())
        })?,
    ))
}

pub async fn show_vehicle(Params(vehicle_id): Params<u64>) -> laravel::Result<Json<Value>> {
    let vehicle = Vehicle::find(vehicle_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let position = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(vehicle.id))
        .first()
        .await?;
    let now = laravel::now().timestamp();
    Ok(Json(public_vehicle_json(&vehicle, position.as_ref(), now)))
}

pub async fn vehicle_position(Params(vehicle_id): Params<u64>) -> laravel::Result<Json<Value>> {
    show_vehicle(Params(vehicle_id)).await
}
