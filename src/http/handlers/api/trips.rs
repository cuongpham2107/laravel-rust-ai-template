use std::collections::HashMap;

use laravel::http::UploadedFile;
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::actions::checkpoints as checkpoint_actions;
use crate::actions::handovers::{self, HandOver};
use crate::http::handlers::api::{delete_paths, driver_owns_trip, driver_profile, store_photos, trips_for_driver};
use crate::http::resources::driver_api::{decimal_f64, trip_json};
use crate::models::{HandoverReason, Trip, TripCheckpoint, TripLeg, TripStatus, User, Vehicle};
use crate::support::pricing::vietnam_date;

#[laravel::query]
pub struct TripHistoryQuery {
    per_page: Option<u64>,
    page: Option<u64>,
    from_date: Option<Date>,
    to_date: Option<Date>,
    status: Option<String>,
    vehicle_id: Option<u64>,
}

#[laravel::query]
pub struct TripStatsQuery {
    from_date: Option<Date>,
    to_date: Option<Date>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CompleteTripInput {
    end_km: Option<Decimal>,
    km_reading: Option<Decimal>,
    completed_at: Option<Timestamp>,
    occurred_at: Option<Timestamp>,
    gps_lat: Option<Decimal>,
    gps_lng: Option<Decimal>,
    #[serde(default)]
    photos: Vec<UploadedFile>,
}

pub async fn current(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trips = active_trips_for(&driver.id).await?;
    let Some(trip) = trips.first() else {
        return Ok(Json(json!({ "data": null })));
    };
    let vehicle_mileage = Vehicle::find(trip.vehicle_id)
        .await?
        .and_then(|vehicle| vehicle.odometer_km)
        .map(|km| decimal_f64(&km));

    Ok(Json(json!({
        "data": {
            "trip": trip_json(trip).await?,
            "vehicle_mileage": vehicle_mileage,
        }
    })))
}

pub async fn active(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trips = active_trips_for(&driver.id).await?;
    if trips.is_empty() {
        return Ok(Json(json!({ "data": null })));
    }

    let mut data = Vec::with_capacity(trips.len());
    for trip in &trips {
        data.push(trip_json(trip).await?);
    }
    Ok(Json(json!({ "data": data })))
}

pub async fn history(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TripHistoryQuery>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let status_filter = match query.status.as_deref().map(str::trim).filter(|value| !value.is_empty()) {
        None => None,
        Some("completed") => Some(TripStatus::Completed),
        Some("driver_swap") | Some("handover") => Some(TripStatus::Handover),
        Some("cancelled") => Some(TripStatus::Cancelled),
        Some(_) => invalid!(status => "The selected status is invalid."),
    };

    let mut trips = trips_for_driver(driver.id).await?;
    trips.retain(|trip| {
        matches!(trip.status, TripStatus::Completed | TripStatus::Handover | TripStatus::Cancelled)
    });
    if let Some(status) = status_filter {
        trips.retain(|trip| trip.status == status);
    }
    if let Some(vehicle_id) = query.vehicle_id {
        trips.retain(|trip| trip.vehicle_id == vehicle_id);
    }
    if let Some(from) = query.from_date {
        trips.retain(|trip| trip_reference_date(trip) >= from);
    }
    if let Some(to) = query.to_date {
        trips.retain(|trip| trip_reference_date(trip) <= to);
    }
    trips.sort_by_key(|trip| {
        (
            trip.started_at
                .or(Some(trip.created_at))
                .map(|ts| ts.as_second())
                .unwrap_or(0),
            trip.id,
        )
    });
    trips.reverse();

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(15).clamp(1, 100);
    let total = trips.len() as u64;
    let offset = (page - 1).saturating_mul(per_page) as usize;
    let end = (offset + per_page as usize).min(trips.len());
    let slice: Vec<Trip> = if offset >= trips.len() {
        Vec::new()
    } else {
        trips[offset..end].to_vec()
    };

    let mut data = Vec::with_capacity(slice.len());
    for trip in &slice {
        data.push(trip_json(trip).await?);
    }

    Ok(Json(page_value(data, page, per_page, total)))
}

pub async fn stats(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<TripStatsQuery>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let all_trips = trips_for_driver(driver.id).await?;
    let mut trips: Vec<Trip> = all_trips.clone();
    if let Some(from) = query.from_date {
        trips.retain(|trip| trip_reference_date(trip) >= from);
    }
    if let Some(to) = query.to_date {
        trips.retain(|trip| trip_reference_date(trip) <= to);
    }

    let trip_ids: Vec<u64> = all_trips.iter().map(|trip| trip.id).collect();
    let legs = if trip_ids.is_empty() {
        Vec::new()
    } else {
        TripLeg::query().filter(TripLeg::trip_id.is_in(&trip_ids)).get().await?
    };
    let trip_by_id: HashMap<u64, &Trip> = all_trips.iter().map(|trip| (trip.id, trip)).collect();
    let _ = &trip_by_id;
    let legs_by_trip: HashMap<u64, Vec<&TripLeg>> = legs
        .iter()
        .fold(HashMap::new(), |mut acc, leg| {
            acc.entry(leg.trip_id).or_insert_with(Vec::new).push(leg);
            acc
        });

    let today = vietnam_date(laravel::now().timestamp());
    let today_key = today.to_string();
    let month_key: String = today_key.chars().take(7).collect();

    let mut assigned = 0_u64;
    let mut in_progress = 0_u64;
    let mut completed = 0_u64;
    let mut total_km = 0.0_f64;
    let mut total_loaded = 0.0_f64;
    let mut total_empty = 0.0_f64;
    let mut today_trips = 0_u64;
    let mut month_trips = 0_u64;
    let mut today_km = 0.0_f64;
    let mut month_km = 0.0_f64;

    let trip_km = |trip: &Trip, legs: &[&TripLeg]| -> (f64, f64, f64) {
        let mut km = 0.0;
        let mut loaded = 0.0;
        let mut empty = 0.0;
        for leg in legs {
            let belongs_to_driver = leg.driver_id == Some(driver.id)
                || (leg.driver_id.is_none() && trip.driver_id == Some(driver.id));
            if belongs_to_driver {
                km += decimal_f64(&leg.total_km);
                loaded += decimal_f64(&leg.loaded_km);
                empty += decimal_f64(&leg.empty_km);
            }
        }
        (km, loaded, empty)
    };

    for trip in &all_trips {
        let trip_legs = legs_by_trip.get(&trip.id).map(Vec::as_slice).unwrap_or(&[]);
        let (km, loaded, empty) = trip_km(trip, trip_legs);
        let included_in_range = trips.iter().any(|candidate| candidate.id == trip.id);
        if included_in_range {
            if trip.driver_id == Some(driver.id) && trip.status == TripStatus::Pending {
                assigned += 1;
            } else if matches!(
                trip.status,
                TripStatus::Started | TripStatus::Delivering | TripStatus::Delivered
            ) {
                in_progress += 1;
            }
            if trip.status == TripStatus::Completed {
                completed += 1;
            }
            total_km += km;
            total_loaded += loaded;
            total_empty += empty;
        }

        if trip.status == TripStatus::Completed {
            let finished = trip.completed_at.unwrap_or(trip.updated_at);
            let finished_key = vietnam_date(finished).to_string();
            if finished_key == today_key {
                today_trips += 1;
                today_km += km;
            }
            if finished_key.starts_with(&month_key) {
                month_trips += 1;
                month_km += km;
            }
        }
    }

    let total_empty = total_empty.max(0.0);

    Ok(Json(json!({
        "data": {
            "assigned": assigned,
            "in_progress": in_progress,
            "completed": completed,
            "total_km": round1(total_km),
            "total_km_loaded": round1(total_loaded),
            "total_km_empty": round1(total_empty),
            "today_trips": today_trips,
            "month_trips": month_trips,
            "today_completed": today_trips,
            "month_completed": month_trips,
            "today_km": round1(today_km),
            "month_km": round1(month_km),
            "trips_today": today_trips,
            "trips_this_month": month_trips,
            "today": {
                "trips": today_trips,
                "completed": today_trips,
                "total_km": round1(today_km),
                "km": round1(today_km),
            },
            "month": {
                "trips": month_trips,
                "completed": month_trips,
                "total_km": round1(month_km),
                "km": round1(month_km),
            },
        }
    })))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(trip_id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trip = Trip::find(trip_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if !driver_owns_trip(&trip, driver.id).await? {
        return Err(laravel::abort_with(403, "This trip is not assigned to you"));
    }

    Ok(Json(json!({ "data": trip_json(&trip).await? })))
}

pub async fn complete(
    Authenticated(user): Authenticated<User>,
    Params(trip_id): Params<u64>,
    Valid(input): Valid<CompleteTripInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trip = Trip::find(trip_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if trip.driver_id != Some(driver.id) {
        return Err(laravel::abort_with(403, "Bạn không phải lái xe của chuyến này."));
    }

    let latest_km = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .order_by(TripCheckpoint::occurred_at.desc())
        .order_by(TripCheckpoint::id.desc())
        .get()
        .await?
        .into_iter()
        .filter_map(|checkpoint| checkpoint.km_reading)
        .next();
    let odometer = Vehicle::find(trip.vehicle_id)
        .await?
        .and_then(|vehicle| vehicle.odometer_km);
    let end_km = input
        .end_km
        .or(input.km_reading)
        .or(latest_km)
        .or(odometer)
        .unwrap_or_else(|| Decimal::from(0));

    let photo_paths = store_photos(&input.photos, "trips").await?;
    let occurred_at = input.completed_at.or(input.occurred_at);
    let result = checkpoint_actions::complete(
        trip.id,
        driver.id,
        end_km,
        occurred_at,
        photo_paths.clone(),
    )
    .await;
    if let Err(error) = result {
        delete_paths(&photo_paths).await;
        return Err(error);
    }

    let updated = Trip::find(trip.id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({ "data": trip_json(&updated).await? })))
}

#[laravel::input]
#[validate(authenticated)]
pub struct SwapTripInput {
    reason: HandoverReason,
    #[validate(max_length(1000))]
    note: Option<String>,
}

pub async fn swap(
    Authenticated(user): Authenticated<User>,
    Params(trip_id): Params<u64>,
    Valid(input): Valid<SwapTripInput>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trip = Trip::find(trip_id)
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    if trip.driver_id != Some(driver.id) {
        return Err(laravel::abort_with(403, "Bạn không phải lái xe của chuyến này."));
    }

    let latest_km = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .order_by(TripCheckpoint::occurred_at.desc())
        .order_by(TripCheckpoint::id.desc())
        .get()
        .await?
        .into_iter()
        .filter_map(|checkpoint| checkpoint.km_reading)
        .next();
    let odometer = Vehicle::find(trip.vehicle_id)
        .await?
        .and_then(|vehicle| vehicle.odometer_km);
    let km = latest_km.or(odometer).unwrap_or_else(|| Decimal::from(0));

    let updated = handovers::hand_over(HandOver {
        trip_id: trip.id,
        km,
        reason: input.reason,
        note: input.note,
        receiver_id: None,
        occurred_at: None,
        photo_paths: Vec::new(),
    })
    .await?;

    Ok(Json(json!({ "data": trip_json(&updated).await? })))
}

async fn active_trips_for(driver_id: &u64) -> laravel::Result<Vec<Trip>> {
    let mut trips = Trip::query()
        .filter(Trip::driver_id.eq(*driver_id))
        .filter(Trip::status.is_in([
            TripStatus::Pending,
            TripStatus::Started,
            TripStatus::Delivering,
            TripStatus::Delivered,
        ]))
        .get()
        .await?;
    trips.retain(|trip| {
        trip.status != TripStatus::Pending
            || trip.sent_at.is_some()
            || trip.kind == crate::models::TripKind::Empty
    });
    trips.sort_by_key(|trip| {
        (
            i8::from(trip.kind == crate::models::TripKind::Empty),
            match trip.status {
                TripStatus::Started | TripStatus::Delivering | TripStatus::Delivered => 0_u8,
                TripStatus::Pending => 1_u8,
                _ => 2_u8,
            },
            -trip.created_at.as_second(),
            std::cmp::Reverse(trip.id),
        )
    });
    Ok(trips)
}

fn trip_reference_date(trip: &Trip) -> Date {
    let at = trip.started_at.or(Some(trip.created_at)).unwrap_or(trip.created_at);
    vietnam_date(at)
}

fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn page_value(data: Vec<Value>, page: u64, per_page: u64, total: u64) -> Value {
    let last_page = total.div_ceil(per_page).max(1);
    json!({
        "data": data,
        "meta": {
            "current_page": page,
            "last_page": last_page,
            "per_page": per_page,
            "total": total,
        },
        "current_page": page,
        "last_page": last_page,
        "per_page": per_page,
        "total": total,
    })
}
