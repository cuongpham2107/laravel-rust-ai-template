use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::{Order, Trip, TripCheckpoint, TripPolicy, User};

#[derive(Clone, Debug, Serialize)]
pub struct TimelineTrip {
    pub id: u64,
    pub trip_code: String,
    pub kind: String,
    pub status: String,
    pub status_label: String,
    pub vehicle_plate: String,
    pub driver_name: String,
    pub order_code: Option<String>,
    pub planned_at: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub note: Option<String>,
    pub start_km: Option<String>,
    pub end_km: Option<String>,
    pub total_km: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct TimelineOrder {
    pub id: u64,
    pub order_code: String,
    pub customer_name: String,
    pub status: String,
    pub cargo_name: Option<String>,
    pub total_packages: Option<i32>,
    pub total_weight: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct TimelineCheckpoint {
    pub id: u64,
    pub checkpoint_type: String,
    pub label: String,
    pub occurred_at: String,
    pub km_reading: Option<String>,
    pub vehicle_geo_status: Option<String>,
    pub location_geo_status: Option<String>,
    pub photo_count: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct TimelinePhoto {
    pub id: u64,
    pub checkpoint_id: u64,
    pub checkpoint_label: String,
    pub occurred_at: String,
    pub photo_path: String,
    pub url: String,
}

fn checkpoint_type_key(kind: crate::models::CheckpointType) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_owned))
        .unwrap_or_default()
}

fn checkpoint_label(kind: crate::models::CheckpointType) -> &'static str {
    match kind {
        crate::models::CheckpointType::Started => "Bắt đầu",
        crate::models::CheckpointType::ArrivedPickup => "Đến lấy",
        crate::models::CheckpointType::LeftPickup => "Rời lấy",
        crate::models::CheckpointType::ArrivedDelivery => "Đến giao",
        crate::models::CheckpointType::Completed => "Hoàn tất",
        crate::models::CheckpointType::DriverSwap => "Đảo lái",
        crate::models::CheckpointType::End => "Kết thúc",
        crate::models::CheckpointType::Cancelled => "Hủy",
    }
}

fn status_label(status: crate::models::TripStatus) -> &'static str {
    match status {
        crate::models::TripStatus::Pending => "Chờ chạy",
        crate::models::TripStatus::Started => "Đã bắt đầu",
        crate::models::TripStatus::Delivering => "Đang giao",
        crate::models::TripStatus::Delivered => "Đã giao",
        crate::models::TripStatus::Handover => "Chờ đổi lái",
        crate::models::TripStatus::Completed => "Hoàn thành",
        crate::models::TripStatus::Cancelled => "Đã hủy",
    }
}

/// Trang chi tiết dòng thời gian mốc, đơn hàng và gallery ảnh của một chuyến.
pub async fn show(Authenticated(user): Authenticated<User>, trip: Trip) -> laravel::Result<Page> {
    user.authorize(TripPolicy::view, &trip).await?;

    let trip = Trip::query()
        .with((
            Trip::vehicle,
            Trip::driver.with(crate::models::Driver::user),
            Trip::order,
            Trip::legs,
            Trip::checkpoints.with(TripCheckpoint::photos),
        ))
        .find_or_fail(trip.id)
        .await?;

    let orders = match trip.order_id {
        Some(order_id) => Order::query()
            .with((Order::customer, Order::area, Order::trip))
            .filter(Order::id.eq(order_id))
            .get()
            .await?
            .into_iter()
            .map(|order| TimelineOrder {
                id: order.id,
                order_code: order.order_code.clone(),
                customer_name: order.customer.name.clone(),
                status: order.status().label_vi().to_owned(),
                cargo_name: order.cargo_name.clone(),
                total_packages: order.total_packages,
                total_weight: order.total_weight.as_ref().map(ToString::to_string),
            })
            .collect(),
        None => Vec::new(),
    };

    let mut legs = trip.legs.iter().collect::<Vec<_>>();
    legs.sort_by_key(|leg| (leg.sequence, leg.id));
    let start_km = legs
        .iter()
        .filter_map(|leg| leg.start_km.as_ref())
        .next()
        .map(ToString::to_string);
    let end_km = legs
        .iter()
        .rev()
        .filter_map(|leg| leg.end_km.as_ref())
        .next()
        .map(ToString::to_string);
    let total_km = legs.iter().fold(Decimal::from(0), |total: Decimal, leg| {
        total + &leg.loaded_km + &leg.empty_km
    });

    let mut checkpoints = trip.checkpoints.iter().collect::<Vec<_>>();
    checkpoints.sort_by_key(|checkpoint| (checkpoint.occurred_at, checkpoint.id));
    let mut photos = Vec::new();
    let timeline_checkpoints: Vec<TimelineCheckpoint> = checkpoints
        .iter()
        .map(|checkpoint| {
            for photo in &checkpoint.photos {
                photos.push(TimelinePhoto {
                    id: photo.id,
                    checkpoint_id: checkpoint.id,
                    checkpoint_label: checkpoint_label(checkpoint.checkpoint_type).to_owned(),
                    occurred_at: checkpoint.occurred_at.to_string(),
                    photo_path: photo.photo_path.clone(),
                    url: format!("/storage/{}", photo.photo_path),
                });
            }
            TimelineCheckpoint {
                id: checkpoint.id,
                checkpoint_type: checkpoint_type_key(checkpoint.checkpoint_type),
                label: checkpoint_label(checkpoint.checkpoint_type).to_owned(),
                occurred_at: checkpoint.occurred_at.to_string(),
                km_reading: checkpoint.km_reading.as_ref().map(ToString::to_string),
                vehicle_geo_status: checkpoint.vehicle_geo_status.map(|status| format!("{status:?}")),
                location_geo_status: checkpoint.location_geo_status.map(|status| format!("{status:?}")),
                photo_count: checkpoint.photos.len(),
            }
        })
        .collect();

    let driver_name = trip
        .driver
        .as_ref()
        .map(|driver| driver.user.name.clone())
        .or_else(|| trip.external_driver_name.clone())
        .unwrap_or_else(|| "—".to_owned());
    let photo_zip_url = format!("/trips/{}/photos/download", trip.id);
    let timeline = TimelineTrip {
        id: trip.id,
        trip_code: trip.trip_code.clone(),
        kind: format!("{:?}", trip.kind).to_lowercase(),
        status: format!("{:?}", trip.status).to_lowercase(),
        status_label: status_label(trip.status).to_owned(),
        vehicle_plate: trip.vehicle.plate_number.clone(),
        driver_name,
        order_code: trip.order.as_ref().map(|order| order.order_code.clone()),
        planned_at: trip.planned_at.map(|at| at.to_string()),
        started_at: trip.started_at.map(|at| at.to_string()),
        completed_at: trip.completed_at.map(|at| at.to_string()),
        note: trip.note.clone(),
        start_km,
        end_km,
        total_km: total_km.to_string(),
    };

    Ok(inertia::render(
        "Admin/TripTimeline",
        props! {
            trip => timeline,
            orders => orders,
            checkpoints => timeline_checkpoints,
            photos => photos,
            photoZipUrl => photo_zip_url,
        },
    ))
}
