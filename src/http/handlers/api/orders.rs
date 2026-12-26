use std::collections::{HashMap, HashSet};

use laravel::prelude::*;
use laravel::time::civil::Date;
use serde_json::{Value, json};

use crate::http::handlers::api::{driver_owns_trip, driver_profile};
use crate::http::resources::driver_api::{delivery_point_json, order_json_with_trip, order_status_value};
use crate::models::{Location, Order, RouteStop, StopKind, Trip, TripCheckpoint, User};
use crate::support::pricing::vietnam_date;

#[laravel::query]
pub struct OrderQuery {
    page: Option<u64>,
    per_page: Option<u64>,
    from_date: Option<Date>,
    to_date: Option<Date>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(_query): Query<OrderQuery>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trips = driver_trips(&driver.id).await?;
    let by_order: HashMap<u64, Trip> = trips
        .iter()
        .filter_map(|trip| trip.order_id.map(|order_id| (order_id, trip.clone())))
        .collect();

    let order_ids: Vec<u64> = by_order.keys().copied().collect();
    if order_ids.is_empty() {
        return Ok(Json(json!({ "data": [] })));
    }

    let mut orders: Vec<Order> = Order::query().filter(Order::id.is_in(&order_ids)).get().await?;
    orders.retain(|order| {
        let trip = by_order.get(&order.id);
        matches!(order_status_value(order, trip), "sent" | "in_transit" | "driver_swap")
    });
    orders.sort_by_key(|order| {
        let trip = by_order.get(&order.id);
        let priority = u8::from(order_status_value(order, trip) != "in_transit");
        let sent_at = trip
            .and_then(|trip| trip.sent_at)
            .unwrap_or(order.created_at)
            .as_second();
        let planned = order.planned_loading_at.as_ref().map_or(i64::MAX, |at| at.as_second());
        (priority, sent_at, planned, order.id)
    });

    let mut data = Vec::with_capacity(orders.len());
    for order in &orders {
        let trip = by_order.get(&order.id);
        let (marks, values) = match trip {
            Some(trip) => crate::http::resources::driver_api::checkpoint_values_for_trip(trip).await?,
            None => (Vec::new(), Vec::new()),
        };
        data.push(order_json_with_trip(order, trip, &marks, Some(&values), None).await?);
    }

    Ok(Json(json!({ "data": data })))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    Params(order_id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let order = Order::find(order_id).await?.ok_or_else(|| laravel::abort(404))?;
    let trip = trip_for_order(order.id).await?;
    let Some(trip) = trip.as_ref() else {
        return Err(laravel::abort_with(403, "This order is not assigned to you"));
    };
    if !driver_owns_trip(trip, driver.id).await? {
        return Err(laravel::abort_with(403, "This order is not assigned to you"));
    }
    let status = order_status_value(&order, Some(trip));
    if matches!(status, "draft" | "assigned") {
        return Err(laravel::abort_with(403, "Order has not been sent yet"));
    }

    let (marks, values) = crate::http::resources::driver_api::checkpoint_values_for_trip(trip).await?;
    let value = order_json_with_trip(&order, Some(trip), &marks, Some(&values), None).await?;

    Ok(Json(json!({ "data": value })))
}

pub async fn delivery_points(
    Authenticated(user): Authenticated<User>,
    Params(order_id): Params<u64>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let order = Order::find(order_id).await?.ok_or_else(|| laravel::abort(404))?;
    let trip = trip_for_order(order.id).await?;
    let Some(trip) = trip.as_ref() else {
        return Err(laravel::abort_with(403, "This order is not assigned to you"));
    };
    if !driver_owns_trip(trip, driver.id).await? {
        return Err(laravel::abort_with(403, "This order is not assigned to you"));
    }
    let status = order_status_value(&order, Some(trip));
    if matches!(status, "draft" | "assigned") {
        return Err(laravel::abort_with(403, "Order has not been sent yet"));
    }

    let stops = RouteStop::query()
        .filter(RouteStop::order_id.eq(order.id))
        .filter(RouteStop::kind.eq(StopKind::Delivery))
        .order_by(RouteStop::sequence.asc())
        .order_by(RouteStop::id.asc())
        .get()
        .await?;
    let location_ids: Vec<u64> = stops
        .iter()
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let locations: HashMap<u64, Location> = if location_ids.is_empty() {
        HashMap::new()
    } else {
        Location::query()
            .filter(Location::id.is_in(&location_ids))
            .get()
            .await?
            .into_iter()
            .map(|location| (location.id, location))
            .collect()
    };
    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .get()
        .await?;

    let data: Vec<Value> = stops
        .iter()
        .map(|stop| {
            let location = stop.location_id.and_then(|id| locations.get(&id));
            let status = delivery_status(stop.id, &checkpoints);
            delivery_point_json(stop, location, status)
        })
        .collect();

    Ok(Json(json!({ "data": data })))
}

pub async fn history(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<OrderQuery>,
) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trips = driver_trips(&driver.id).await?;
    let by_order: HashMap<u64, Trip> = trips
        .iter()
        .filter_map(|trip| trip.order_id.map(|order_id| (order_id, trip.clone())))
        .collect();
    let order_ids: Vec<u64> = by_order.keys().copied().collect();
    if order_ids.is_empty() {
        return Ok(Json(page_response(
            Vec::new(),
            query.page.unwrap_or(1),
            query.per_page.unwrap_or(15),
            0,
        )));
    }

    let mut orders: Vec<Order> = Order::query()
        .filter(Order::id.is_in(&order_ids))
        .order_by(Order::updated_at.desc())
        .order_by(Order::id.desc())
        .get()
        .await?;
    orders.retain(|order| {
        let trip = by_order.get(&order.id);
        matches!(order_status_value(order, trip), "completed" | "cancelled")
    });
    if let Some(from) = query.from_date {
        orders.retain(|order| vietnam_date(order.updated_at) >= from);
    }
    if let Some(to) = query.to_date {
        orders.retain(|order| vietnam_date(order.updated_at) <= to);
    }

    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(15).clamp(1, 100);
    let total = orders.len() as u64;
    let offset = (page - 1).saturating_mul(per_page) as usize;
    let end = (offset + per_page as usize).min(orders.len());
    let slice: Vec<Order> = if offset >= orders.len() {
        Vec::new()
    } else {
        orders[offset..end].to_vec()
    };

    let mut data = Vec::with_capacity(slice.len());
    for order in &slice {
        let trip = by_order.get(&order.id);
        let (marks, values) = match trip {
            Some(trip) => crate::http::resources::driver_api::checkpoint_values_for_trip(trip).await?,
            None => (Vec::new(), Vec::new()),
        };
        data.push(order_json_with_trip(order, trip, &marks, Some(&values), None).await?);
    }

    Ok(Json(page_response(data, page, per_page, total)))
}

pub async fn stats(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let driver = driver_profile(&user).await?;
    let trips = driver_trips(&driver.id).await?;
    let by_order: HashMap<u64, Trip> = trips
        .iter()
        .filter_map(|trip| trip.order_id.map(|order_id| (order_id, trip.clone())))
        .collect();
    let order_ids: Vec<u64> = by_order.keys().copied().collect();
    let orders: Vec<Order> = if order_ids.is_empty() {
        Vec::new()
    } else {
        Order::query().filter(Order::id.is_in(&order_ids)).get().await?
    };

    let mut assigned = 0_u64;
    let mut in_progress = 0_u64;
    let mut completed = 0_u64;
    let today = vietnam_date(laravel::now().timestamp());
    let today_key = today.to_string();
    let month_key = today_key.chars().take(7).collect::<String>();
    let mut today_orders = 0_u64;
    let mut month_orders = 0_u64;
    let mut today_completed = 0_u64;
    let mut month_completed = 0_u64;

    for order in &orders {
        let trip = by_order.get(&order.id);
        let status = order_status_value(order, trip);
        match status {
            "assigned" => assigned += 1,
            "sent" | "in_transit" | "driver_swap" => in_progress += 1,
            "completed" => completed += 1,
            _ => {}
        }
        let created_key = vietnam_date(order.created_at).to_string();
        if created_key == today_key {
            today_orders += 1;
        }
        if created_key.starts_with(&month_key) {
            month_orders += 1;
        }
        let finished_ts = trip.and_then(|trip| trip.completed_at).unwrap_or(order.updated_at);
        let finished_key = vietnam_date(finished_ts).to_string();
        if status == "completed" {
            if finished_key == today_key {
                today_completed += 1;
            }
            if finished_key.starts_with(&month_key) {
                month_completed += 1;
            }
        }
    }

    Ok(Json(json!({
        "data": {
            "assigned": assigned,
            "in_progress": in_progress,
            "completed": completed,
            "today_orders": today_orders,
            "month_orders": month_orders,
            "today_completed": today_completed,
            "month_completed": month_completed,
            "today": {
                "orders": today_orders,
                "trips": today_orders,
                "completed": today_completed,
            },
            "month": {
                "orders": month_orders,
                "trips": month_orders,
                "completed": month_completed,
            },
        }
    })))
}

async fn driver_trips(driver_id: &u64) -> laravel::Result<Vec<Trip>> {
    let mut trips = Trip::query().filter(Trip::driver_id.eq(*driver_id)).get().await?;
    let leg_trip_ids: Vec<u64> = crate::models::TripLeg::query()
        .filter(crate::models::TripLeg::driver_id.eq(*driver_id))
        .get()
        .await?
        .into_iter()
        .map(|leg| leg.trip_id)
        .collect();
    if !leg_trip_ids.is_empty() {
        let mut seen: HashSet<u64> = trips.iter().map(|trip| trip.id).collect();
        for trip in Trip::query().filter(Trip::id.is_in(&leg_trip_ids)).get().await? {
            if seen.insert(trip.id) {
                trips.push(trip);
            }
        }
    }
    Ok(trips)
}

async fn trip_for_order(order_id: u64) -> laravel::Result<Option<Trip>> {
    Trip::query().filter(Trip::order_id.eq(order_id)).first().await
}

fn delivery_status(stop_id: u64, checkpoints: &[TripCheckpoint]) -> &'static str {
    let mut status = "pending";
    let mut ordered: Vec<&TripCheckpoint> = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.stop_id == Some(stop_id))
        .collect();
    ordered.sort_by_key(|checkpoint| (checkpoint.occurred_at.as_second(), checkpoint.id));
    for checkpoint in ordered {
        match checkpoint.checkpoint_type {
            crate::models::CheckpointType::ArrivedDelivery => status = "arrived",
            crate::models::CheckpointType::Completed => status = "completed",
            _ => {}
        }
    }
    status
}

fn page_response(data: Vec<Value>, page: u64, per_page: u64, total: u64) -> Value {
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
