use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::actions::checkpoints::{self, DriverDeliveryStop, RecordCheckpoint};
use crate::http::handlers::api::{delete_paths, driver_profile, store_photos};
use crate::http::resources::driver_api::{checkpoint_values_for_trip, decimal_f64};
use crate::models::{CheckpointType, GeoCheckStatus, Location, RouteStop, Trip, TripCheckpoint, User, VehiclePosition};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreCheckpointInput {
    checkpoint_type: CheckpointType,
    order_id: Option<u64>,
    stop_id: Option<u64>,
    delivery_point_id: Option<u64>,
    new_delivery_location_id: Option<u64>,
    occurred_at: Option<Timestamp>,
    km_reading: Option<Decimal>,
    gps_lat: Option<Decimal>,
    gps_lng: Option<Decimal>,
    gps_accuracy: Option<i32>,
    #[validate(max_length(1000))]
    voice_note: Option<String>,
    #[serde(default)]
    photos: Vec<laravel::http::UploadedFile>,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(trip_id): Params<u64>,
    Valid(input): Valid<StoreCheckpointInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trip = Trip::find(trip_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if trip.driver_id != Some(driver.id) {
        return Err(laravel::abort_with(403, "Bạn không phải lái xe của chuyến này."));
    }
    if let Some(order_id) = input.order_id
        && trip.order_id.is_some()
        && trip.order_id != Some(order_id)
    {
        return Err(laravel::abort_with(422, "Order không thuộc chuyến này"));
    }

    let mut stop_id = input.stop_id.or(input.delivery_point_id);
    if stop_id.is_none() && input.new_delivery_location_id.is_some() {
        let location_id = input.new_delivery_location_id;
        let stop = checkpoints::add_delivery_stop(
            trip.id,
            driver.id,
            DriverDeliveryStop {
                location_id,
                address: None,
            },
        )
        .await?;
        stop_id = Some(stop.id);
    }

    if stop_id.is_none()
        && matches!(
            input.checkpoint_type,
            CheckpointType::ArrivedDelivery | CheckpointType::Completed
        )
    {
        return Err(laravel::abort_with(422, "Vui lòng chọn điểm giao hàng cụ thể."));
    }

    let photo_paths = store_photos(&input.photos, "trips").await?;
    let was_pending = trip.status == crate::models::TripStatus::Pending;
    let checkpoint = match checkpoints::record(RecordCheckpoint {
        trip_id: trip.id,
        driver_id: driver.id,
        checkpoint_type: input.checkpoint_type,
        stop_id,
        km_reading: input.km_reading.clone(),
        occurred_at: input.occurred_at,
        voice_note: input.voice_note.clone(),
        photo_paths: photo_paths.clone(),
    })
    .await
    {
        Ok(checkpoint) => checkpoint,
        Err(error) => {
            delete_paths(&photo_paths).await;
            return Err(error);
        }
    };

    let updated = apply_gps(
        checkpoint,
        &trip,
        input.gps_lat,
        input.gps_lng,
        input.gps_accuracy,
    )
    .await?;

    let (_, values) = checkpoint_values_for_trip(&trip).await?;
    let mut selected: Vec<Value> = Vec::new();
    if was_pending && input.checkpoint_type != CheckpointType::Started {
        if let Some(started) = values.first() {
            selected.push(started.clone());
        }
    }
    if let Some(created) = values
        .iter()
        .find(|value| value.get("id").and_then(Value::as_u64) == Some(updated.id))
    {
        selected.push(created.clone());
    }

    Ok(Json(json!({ "checkpoints": selected })))
}

async fn apply_gps(
    checkpoint: TripCheckpoint,
    trip: &Trip,
    gps_lat: Option<Decimal>,
    gps_lng: Option<Decimal>,
    gps_accuracy: Option<i32>,
) -> laravel::Result<TripCheckpoint> {
    if gps_lat.is_none() && gps_lng.is_none() && gps_accuracy.is_none() {
        return Ok(checkpoint);
    }

    let (location_distance, location_status) =
        location_geofence(trip, checkpoint.stop_id, gps_lat.as_ref(), gps_lng.as_ref()).await?;
    let (vehicle_distance, vehicle_status) =
        vehicle_geofence(trip, checkpoint.checkpoint_type, gps_lat.as_ref(), gps_lng.as_ref()).await?;

    let mut updated = checkpoint;
    update!(updated {
        gps_lat: gps_lat,
        gps_lng: gps_lng,
        gps_accuracy: gps_accuracy,
        location_distance_m: location_distance,
        location_geo_status: location_status,
        vehicle_distance_m: vehicle_distance,
        vehicle_geo_status: vehicle_status,
    })
    .await?;

    TripCheckpoint::find_or_fail(updated.id).await
}

async fn location_geofence(
    trip: &Trip,
    stop_id: Option<u64>,
    lat: Option<&Decimal>,
    lng: Option<&Decimal>,
) -> laravel::Result<(Option<i32>, Option<GeoCheckStatus>)> {
    let (Some(lat), Some(lng)) = (lat, lng) else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };
    let Some(stop_id) = stop_id else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };
    let Some(stop) = RouteStop::find(stop_id).await? else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };
    let Some(location_id) = stop.location_id else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };
    let Some(location) = Location::find(location_id).await? else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };
    let (Some(loc_lat), Some(loc_lng)) = (location.lat.as_ref(), location.lng.as_ref()) else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };

    let distance = haversine_m(lat, lng, loc_lat, loc_lng).round() as i32;
    let status = if is_within_geofence(&location, lat, lng, distance) {
        GeoCheckStatus::Valid
    } else {
        GeoCheckStatus::OutOfRange
    };
    let _ = trip;
    Ok((Some(distance), Some(status)))
}

fn is_within_geofence(location: &Location, lat: &Decimal, lng: &Decimal, distance_m: i32) -> bool {
    match location.geofence_type {
        crate::models::GeofenceType::Circle => location
            .geofence_radius_m
            .is_some_and(|radius| distance_m <= radius),
        crate::models::GeofenceType::Rectangle => {
            let north = location.geofence_north.as_ref().map(decimal_f64);
            let south = location.geofence_south.as_ref().map(decimal_f64);
            let east = location.geofence_east.as_ref().map(decimal_f64);
            let west = location.geofence_west.as_ref().map(decimal_f64);
            let lat = decimal_f64(lat);
            let lng = decimal_f64(lng);
            match (north, south, east, west) {
                (Some(n), Some(s), Some(e), Some(w)) => lat <= n && lat >= s && lng <= e && lng >= w,
                _ => false,
            }
        }
    }
}

async fn vehicle_geofence(
    trip: &Trip,
    checkpoint_type: CheckpointType,
    lat: Option<&Decimal>,
    lng: Option<&Decimal>,
) -> laravel::Result<(Option<i32>, Option<GeoCheckStatus>)> {
    if checkpoint_type == CheckpointType::DriverSwap {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    }
    let (Some(lat), Some(lng)) = (lat, lng) else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };
    let Some(position) = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(trip.vehicle_id))
        .first()
        .await?
    else {
        return Ok((None, Some(GeoCheckStatus::Skipped)));
    };
    let distance = haversine_m(lat, lng, &position.lat, &position.lng).round() as i32;
    let status = if distance <= 100 { GeoCheckStatus::Valid } else { GeoCheckStatus::OutOfRange };
    Ok((Some(distance), Some(status)))
}

fn haversine_m(lat_a: &Decimal, lng_a: &Decimal, lat_b: &Decimal, lng_b: &Decimal) -> f64 {
    let lat_a = decimal_f64(lat_a).to_radians();
    let lng_a = decimal_f64(lng_a).to_radians();
    let lat_b = decimal_f64(lat_b).to_radians();
    let lng_b = decimal_f64(lng_b).to_radians();
    let dlat = lat_b - lat_a;
    let dlng = lng_b - lng_a;
    let h = (dlat / 2.0).sin().powi(2) + lat_a.cos() * lat_b.cos() * (dlng / 2.0).sin().powi(2);
    2.0 * 6_371_000.0 * h.sqrt().asin()
}
