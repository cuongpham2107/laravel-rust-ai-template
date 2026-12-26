use laravel::db;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::api::driver_profile;
use crate::http::resources::driver_api::vehicle_json;
use crate::models::{Driver, Trip, TripStatus, User, Vehicle, VehicleAvailability};

#[laravel::query]
pub struct VehicleSearchQuery {
    q: Option<String>,
    search: Option<String>,
}

pub async fn search(Query(query): Query<VehicleSearchQuery>) -> laravel::Result<Json<Value>> {
    let needle = normalized_plate(query.q.or(query.search).as_deref().unwrap_or_default());
    let mut vehicles: Vec<Vehicle> = Vehicle::query()
        .filter(Vehicle::is_active.eq(true))
        .filter(Vehicle::deleted_at.is_null())
        .order_by(Vehicle::plate_number.asc())
        .get()
        .await?;
    if !needle.is_empty() {
        vehicles.retain(|vehicle| normalized_plate(&vehicle.plate_number).contains(&needle));
    }
    vehicles.truncate(10);

    let mut data = Vec::with_capacity(vehicles.len());
    for vehicle in &vehicles {
        data.push(vehicle_json(vehicle).await?);
    }

    Ok(Json(json!({ "data": data })))
}

pub async fn available() -> laravel::Result<Json<Value>> {
    let vehicles = active_available_vehicles().await?;
    let mut data = Vec::with_capacity(vehicles.len());
    for vehicle in &vehicles {
        let assigned = Driver::query()
            .filter(Driver::vehicle_id.eq(vehicle.id))
            .exists()
            .await?;
        if !assigned {
            data.push(vehicle_json(vehicle).await?);
        }
    }

    Ok(Json(json!({ "data": data })))
}

pub async fn shift_options(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<VehicleSearchQuery>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let needle = normalized_plate(query.q.or(query.search).as_deref().unwrap_or_default());
    let vehicles = active_available_vehicles().await?;
    let now = laravel::now().timestamp();
    let open_trip_ids: Vec<u64> = Trip::query()
        .filter(Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]))
        .get()
        .await?
        .into_iter()
        .map(|trip| trip.vehicle_id)
        .collect();
    let mut data = Vec::with_capacity(vehicles.len());
    for vehicle in &vehicles {
        if !needle.is_empty() && !normalized_plate(&vehicle.plate_number).contains(&needle) {
            continue;
        }
        let mut value = vehicle_json(vehicle).await?;
        let vehicle_id = i64::try_from(vehicle.id)?;
        let held = db::query!(
            "SELECT EXISTS(
                SELECT 1 FROM shift_vehicles sv
                JOIN driver_shifts ds ON ds.id = sv.shift_id
                WHERE sv.vehicle_id = {vehicle_id} AND sv.ended_at IS NULL AND ds.ended_at IS NULL
            ) AS held"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(false);
        let busy = held || open_trip_ids.contains(&vehicle.id);
        if let Some(object) = value.as_object_mut() {
            object.insert("is_held".to_owned(), json!(held));
            object.insert("is_busy".to_owned(), json!(busy));
            object.insert(
                "is_assigned_to_current_driver".to_owned(),
                json!(driver.vehicle_id == Some(vehicle.id)),
            );
        }
        data.push(value);
    }

    Ok(Json(json!({
        "data": data,
        "as_of": now,
        "suggested_vehicle_id": driver.vehicle_id,
    })))
}

pub async fn show(Params(vehicle_id): Params<u64>) -> laravel::Result<Json<Value>> {
    let vehicle = Vehicle::find(vehicle_id).await?.ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({ "data": vehicle_json(&vehicle).await? })))
}

fn normalized_plate(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !matches!(ch, ' ' | '-' | '.' | '_'))
        .flat_map(char::to_lowercase)
        .collect()
}

async fn active_available_vehicles() -> laravel::Result<Vec<Vehicle>> {
    Vehicle::query()
        .filter(Vehicle::is_active.eq(true))
        .filter(Vehicle::deleted_at.is_null())
        .filter(Vehicle::availability.eq(VehicleAvailability::Available))
        .order_by(Vehicle::plate_number.asc())
        .get()
        .await
}
