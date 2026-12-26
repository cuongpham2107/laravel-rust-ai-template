use laravel::model::update;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::actions::checkpoints::{self, DriverDeliveryStop, RecordCheckpoint};
use crate::http::handlers::api::{delete_paths, driver_profile, store_photos};
use crate::http::resources::driver_api::checkpoint_values_for_trip;
use crate::models::{CheckpointType, Trip, TripCheckpoint, User};
use crate::services::gps::{self, GeofenceOutcome};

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

#[laravel::input]
#[validate(authenticated)]
pub struct SinglePhotoCheckpointInput {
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
    photos: Option<laravel::http::UploadedFile>,
}

impl From<SinglePhotoCheckpointInput> for StoreCheckpointInput {
    fn from(input: SinglePhotoCheckpointInput) -> Self {
        Self {
            checkpoint_type: input.checkpoint_type,
            order_id: input.order_id,
            stop_id: input.stop_id,
            delivery_point_id: input.delivery_point_id,
            new_delivery_location_id: input.new_delivery_location_id,
            occurred_at: input.occurred_at,
            km_reading: input.km_reading,
            gps_lat: input.gps_lat,
            gps_lng: input.gps_lng,
            gps_accuracy: input.gps_accuracy,
            voice_note: input.voice_note,
            photos: input.photos.into_iter().collect(),
        }
    }
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Params(trip_id): Params<u64>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    let input = match request.validate::<StoreCheckpointInput>().await {
        Ok(input) => input,
        Err(error) => match request.validate::<SinglePhotoCheckpointInput>().await {
            Ok(input) => StoreCheckpointInput::from(input),
            Err(_) => return Err(error.into()),
        },
    };
    let driver = driver_profile(&user).await?;
    let trip = Trip::find(trip_id).await?.ok_or_else(|| laravel::abort(404))?;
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

    let outcome = gps::check_geofence(
        trip.id,
        input.checkpoint_type,
        stop_id,
        input.gps_lat.clone(),
        input.gps_lng.clone(),
    )
    .await?;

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

    let updated = apply_gps(checkpoint, input.gps_lat, input.gps_lng, input.gps_accuracy, outcome).await?;

    let (_, values) = checkpoint_values_for_trip(&trip).await?;
    let mut selected: Vec<Value> = Vec::new();
    if was_pending
        && input.checkpoint_type != CheckpointType::Started
        && let Some(started) = values.first()
    {
        selected.push(started.clone());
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
    gps_lat: Option<Decimal>,
    gps_lng: Option<Decimal>,
    gps_accuracy: Option<i32>,
    outcome: GeofenceOutcome,
) -> laravel::Result<TripCheckpoint> {
    let mut updated = checkpoint;
    update!(updated {
        gps_lat: gps_lat,
        gps_lng: gps_lng,
        gps_accuracy: gps_accuracy,
        location_distance_m: outcome.location_distance_m,
        location_geo_status: outcome.location_status,
        vehicle_distance_m: outcome.vehicle_distance_m,
        vehicle_geo_status: outcome.vehicle_status,
    })
    .await?;

    TripCheckpoint::find_or_fail(updated.id).await
}
