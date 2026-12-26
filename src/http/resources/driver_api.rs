use std::collections::{HashMap, HashSet};

use laravel::model::ModelNotFound;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde_json::{Value, json};

use crate::models::{
    CheckpointType, Customer, Driver, DriverShift, HandoverReason, Location, Order, OrderType, OvertimeRegistration,
    RouteStop, ShiftVehicle, StopKind, Trip, TripCheckpoint, TripLeg, TripPhoto, TripStatus, User, Vehicle,
    VehicleAvailability, VehiclePosition,
};

/// Ánh xạ trạng thái chuyến mới sang tên trạng thái cũ mà app mobile hiện tại đang đọc.
#[must_use]
pub fn legacy_trip_status(trip: &Trip, marks: &[TripCheckpoint]) -> &'static str {
    if trip.kind == crate::models::TripKind::Empty && trip.status == TripStatus::Started {
        return "return_trip";
    }

    match trip.status {
        TripStatus::Pending => "pending",
        TripStatus::Started => {
            if marks
                .iter()
                .any(|mark| mark.checkpoint_type == CheckpointType::ArrivedPickup)
            {
                "arrived_pickup"
            } else {
                "started"
            }
        }
        TripStatus::Delivering => {
            if delivery_arrived(marks) {
                "arrived_delivery"
            } else {
                "delivering"
            }
        }
        TripStatus::Delivered => "delivered",
        TripStatus::Handover => "driver_swap",
        TripStatus::Completed => "completed",
        TripStatus::Cancelled => "cancelled",
    }
}

#[must_use]
pub fn legacy_trip_status_label(status: &str) -> &'static str {
    match status {
        "pending" => "Chờ chạy",
        "started" => "Đã bắt đầu",
        "arrived_pickup" => "Đến lấy hàng",
        "delivering" => "Đang giao",
        "arrived_delivery" => "Đến giao hàng",
        "delivered" => "Đã giao",
        "completed" => "Hoàn thành",
        "driver_swap" => "Đảo lái",
        "cancelled" => "Đã huỷ",
        "return_trip" => "Chạy rỗng",
        _ => "",
    }
}

fn delivery_arrived(marks: &[TripCheckpoint]) -> bool {
    let mut ordered: Vec<&TripCheckpoint> = marks.iter().collect();
    ordered.sort_by_key(|mark| (mark.occurred_at.as_second(), mark.id));

    let mut latest: HashMap<Option<u64>, CheckpointType> = HashMap::new();
    for mark in ordered {
        latest.insert(mark.stop_id, mark.checkpoint_type);
    }

    latest.values().any(|kind| *kind == CheckpointType::ArrivedDelivery)
}

pub fn decimal_f64(value: &Decimal) -> f64 {
    value.to_string().parse::<f64>().unwrap_or(0.0)
}

fn opt_decimal_f64(value: Option<&Decimal>) -> Option<f64> {
    value.map(decimal_f64)
}

fn round1(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

fn iso(ts: &Timestamp) -> String {
    ts.to_string()
}

fn opt_iso(ts: Option<&Timestamp>) -> Option<String> {
    ts.map(iso)
}

fn reason_value(reason: &HandoverReason) -> &'static str {
    match reason {
        HandoverReason::ShiftHandover => "shift_handover",
        HandoverReason::CargoNotUnloaded => "cargo_not_unloaded",
        HandoverReason::Other => "other",
    }
}

/// Hồ sơ người dùng trả về cho app lái xe; giữ tên trường cũ và bổ sung thông tin hồ sơ lái xe.
pub async fn user_json(user: &User, driver: Option<&Driver>) -> laravel::Result<Value> {
    let current_vehicle = match driver.and_then(|driver| driver.vehicle_id) {
        Some(vehicle_id) => match Vehicle::find(vehicle_id).await? {
            Some(vehicle) => Some(json!({
                "id": vehicle.id,
                "plate_number": vehicle.plate_number,
                "vehicle_type": vehicle.vehicle_type,
                "owner": vehicle.ownership,
                "status": legacy_vehicle_status(&vehicle.availability),
            })),
            None => None,
        },
        None => None,
    };

    let driver_value = match driver {
        Some(driver) => Some(json!({
            "id": driver.id,
            "user_id": driver.user_id,
            "date_of_birth": driver.date_of_birth.as_ref().map(ToString::to_string),
            "address": driver.address,
            "avatar": driver.avatar,
            "station": driver.station,
            "vehicle_id": driver.vehicle_id,
            "work_shift": driver.work_shift,
        })),
        None => None,
    };

    Ok(json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "phone": user.phone,
        "employee_code": user.employee_code,
        "is_active": user.is_active,
        "cccd": null,
        "license_number": null,
        "license_class": null,
        "license_expiry_date": null,
        "current_vehicle": current_vehicle,
        "driver": driver_value,
    }))
}

/// Một ca làm việc theo định dạng `DriverShiftResource` cũ kèm các trường mới.
pub async fn shift_json(shift: &DriverShift) -> laravel::Result<Value> {
    let driver = Driver::find(shift.driver_id).await?;
    let driver_user_id = driver.as_ref().map(|driver| driver.user_id);
    let driver_value = match driver_user_id {
        Some(user_id) => match User::find(user_id).await? {
            Some(user) => Some(json!({
                "id": user.id,
                "name": user.name,
                "email": user.email,
                "phone": user.phone,
            })),
            None => None,
        },
        None => None,
    };

    let held = ShiftVehicle::query()
        .filter(ShiftVehicle::shift_id.eq(shift.id))
        .filter(ShiftVehicle::ended_at.is_null())
        .order_by(ShiftVehicle::id.desc())
        .first()
        .await?;
    let vehicle_id = held.as_ref().map(|row| row.vehicle_id);
    let vehicle = match vehicle_id {
        Some(vehicle_id) => Vehicle::find(vehicle_id).await?,
        None => None,
    };

    let legs = TripLeg::query()
        .filter(TripLeg::shift_id.eq(shift.id))
        .get()
        .await?;
    let total_km: f64 = legs.iter().map(|leg| decimal_f64(&leg.total_km)).sum();
    let total_loaded: f64 = legs.iter().map(|leg| decimal_f64(&leg.loaded_km)).sum();
    let total_empty: f64 = legs.iter().map(|leg| decimal_f64(&leg.empty_km)).sum();
    let has_legs = !legs.is_empty();

    let trip_ids: Vec<u64> = legs
        .iter()
        .map(|leg| leg.trip_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let mut trips = if trip_ids.is_empty() {
        Vec::new()
    } else {
        Trip::query()
            .filter(Trip::id.is_in(&trip_ids))
            .filter(Trip::status.ne(TripStatus::Cancelled))
            .get()
            .await?
    };
    trips.sort_by_key(|trip| (trip.started_at.map(|ts| ts.as_second()), trip.id));
    let mut trip_values = Vec::with_capacity(trips.len());
    for trip in &trips {
        let vehicle = Vehicle::find(trip.vehicle_id).await?;
        trip_values.push(json!({
            "id": trip.id,
            "trip_code": trip.trip_code,
            "vehicle_id": trip.vehicle_id,
            "status": legacy_trip_status(trip, &[]),
            "vehicle": vehicle.map(|vehicle| json!({
                "id": vehicle.id,
                "plate_number": vehicle.plate_number,
            })),
            "started_at": opt_iso(trip.started_at.as_ref()),
            "completed_at": opt_iso(trip.completed_at.as_ref()),
            "total_km": null,
            "total_km_loaded": null,
            "total_km_empty": null,
        }));
    }

    Ok(json!({
        "id": shift.id,
        "driver_id": driver_user_id.unwrap_or(shift.driver_id),
        "driver_profile_id": shift.driver_id,
        "driver": driver_value,
        "vehicle_id": vehicle_id,
        "vehicle": vehicle.map(|vehicle| json!({
            "id": vehicle.id,
            "plate_number": vehicle.plate_number,
            "vehicle_type": vehicle.vehicle_type,
            "load_capacity": vehicle.load_capacity,
        })),
        "shift_type": shift.shift_type,
        "work_date": shift.work_date.to_string(),
        "start_time": iso(&shift.started_at),
        "end_time": opt_iso(shift.ended_at.as_ref()),
        "started_at": iso(&shift.started_at),
        "ended_at": opt_iso(shift.ended_at.as_ref()),
        "start_gps_lat": shift.start_lat,
        "start_gps_lng": shift.start_lng,
        "start_lat": shift.start_lat,
        "start_lng": shift.start_lng,
        "end_gps_lat": shift.end_lat,
        "end_gps_lng": shift.end_lng,
        "end_lat": shift.end_lat,
        "end_lng": shift.end_lng,
        "total_km": has_legs.then(|| round1(total_km)),
        "total_km_loaded": has_legs.then(|| round1(total_loaded)),
        "total_km_empty": has_legs.then(|| round1(total_empty)),
        "trips": trip_values,
        "created_at": iso(&shift.created_at),
    }))
}

pub fn shift_vehicle_json(row: &ShiftVehicle) -> Value {
    json!({
        "id": row.id,
        "shift_id": row.shift_id,
        "vehicle_id": row.vehicle_id,
        "start_km": row.start_km,
        "end_km": row.end_km,
        "started_at": iso(&row.started_at),
        "ended_at": opt_iso(row.ended_at.as_ref()),
        "created_at": iso(&row.created_at),
    })
}

/// Một xe theo cấu trúc cũ `VehicleSearchController`/`show`, dùng `availability` ánh xạ sang `status`.
pub async fn vehicle_json(vehicle: &Vehicle) -> laravel::Result<Value> {
    let owner = crate::models::VehicleOwner::find(vehicle.owner_id).await?;
    let driver = Driver::query()
        .filter(Driver::vehicle_id.eq(vehicle.id))
        .order_by(Driver::id.asc())
        .first()
        .await?;
    let current_driver_id = driver.as_ref().map(|driver| driver.user_id);

    Ok(json!({
        "id": vehicle.id,
        "plate_number": vehicle.plate_number,
        "registration_number": vehicle.registration_number,
        "vehicle_type": vehicle.vehicle_type,
        "vehicle_type_label": vehicle_type_label(&vehicle.vehicle_type),
        "owner_id": vehicle.owner_id,
        "owner": owner.map(|owner| owner.name),
        "ownership": vehicle.ownership,
        "availability": vehicle.availability,
        "current_driver_id": current_driver_id,
        "current_driver_profile_id": driver.as_ref().map(|driver| driver.id),
        "status": legacy_vehicle_status(&vehicle.availability),
        "status_label": legacy_vehicle_status_label(&vehicle.availability),
        "type": vehicle.vehicle_type,
        "type_label": vehicle_type_label(&vehicle.vehicle_type),
        "make": vehicle.make,
        "model_year": vehicle.model_year,
        "load_capacity": vehicle.load_capacity,
        "door_count": vehicle.door_count,
        "cargo_volume": vehicle.cargo_volume,
        "odometer_km": vehicle.odometer_km,
        "km_limit": vehicle.km_limit,
        "external_driver_name": vehicle.external_driver_name,
        "notes": vehicle.notes,
        "is_active": vehicle.is_active,
    }))
}

fn legacy_vehicle_status(availability: &VehicleAvailability) -> &'static str {
    match availability {
        VehicleAvailability::Available => "on",
        VehicleAvailability::Off => "off",
        VehicleAvailability::Maintenance => "bdsc",
    }
}

fn legacy_vehicle_status_label(availability: &VehicleAvailability) -> &'static str {
    match availability {
        VehicleAvailability::Available => "Sẵn sàng",
        VehicleAvailability::Off => "Tắt",
        VehicleAvailability::Maintenance => "Bảo dưỡng sửa chữa",
    }
}

fn vehicle_type_label(vehicle_type: &crate::models::VehicleType) -> &'static str {
    match vehicle_type {
        crate::models::VehicleType::Normal => "Thường",
        crate::models::VehicleType::Cold => "Lạnh",
        crate::models::VehicleType::AntiVibration => "Chống rung",
        crate::models::VehicleType::Container => "Container",
        crate::models::VehicleType::Flatbed => "Sàn",
        crate::models::VehicleType::BatWing => "Cánh dơi",
        crate::models::VehicleType::AviationSecurity => "An ninh hàng không",
        crate::models::VehicleType::Other => "Khác",
    }
}

pub async fn checkpoint_values_for_trip(trip: &Trip) -> laravel::Result<(Vec<TripCheckpoint>, Vec<Value>)> {
    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .order_by(TripCheckpoint::occurred_at.asc())
        .order_by(TripCheckpoint::id.asc())
        .get()
        .await?;

    let checkpoint_ids: Vec<u64> = checkpoints.iter().map(|checkpoint| checkpoint.id).collect();
    let photos = if checkpoint_ids.is_empty() {
        Vec::new()
    } else {
        TripPhoto::query()
            .filter(TripPhoto::trip_checkpoint_id.is_in(&checkpoint_ids))
            .order_by(TripPhoto::id.asc())
            .get()
            .await?
    };
    let mut photos_by_checkpoint: HashMap<u64, Vec<TripPhoto>> = HashMap::new();
    for photo in photos {
        photos_by_checkpoint
            .entry(photo.trip_checkpoint_id)
            .or_default()
            .push(photo);
    }

    let driver_ids: Vec<u64> = checkpoints
        .iter()
        .filter_map(|checkpoint| checkpoint.driver_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let drivers = if driver_ids.is_empty() {
        Vec::new()
    } else {
        Driver::query().filter(Driver::id.is_in(&driver_ids)).get().await?
    };
    let user_ids: Vec<u64> = drivers.iter().map(|driver| driver.user_id).collect();
    let users = if user_ids.is_empty() {
        Vec::new()
    } else {
        User::query().filter(User::id.is_in(&user_ids)).get().await?
    };
    let user_names: HashMap<u64, String> = users.into_iter().map(|user| (user.id, user.name)).collect();
    let driver_info: HashMap<u64, (u64, Option<String>)> = drivers
        .into_iter()
        .map(|driver| {
            let name = user_names.get(&driver.user_id).cloned();
            (driver.id, (driver.user_id, name))
        })
        .collect();

    let values = checkpoints
        .iter()
        .map(|checkpoint| {
            let (driver_user_id, driver_name) = checkpoint
                .driver_id
                .and_then(|driver_id| driver_info.get(&driver_id))
                .map(|(user_id, name)| (Some(*user_id), name.clone()))
                .unwrap_or((None, None));
            checkpoint_json(
                checkpoint,
                trip.order_id,
                &photos_by_checkpoint
                    .get(&checkpoint.id)
                    .cloned()
                    .unwrap_or_default(),
                driver_user_id,
                driver_name.as_deref(),
            )
        })
        .collect();

    Ok((checkpoints, values))
}

pub fn checkpoint_json(
    checkpoint: &TripCheckpoint,
    order_id: Option<u64>,
    photos: &[TripPhoto],
    driver_user_id: Option<u64>,
    driver_name: Option<&str>,
) -> Value {
    let photo_values: Vec<Value> = photos
        .iter()
        .map(|photo| {
            let url = format!("/storage/{}", photo.photo_path);
            json!({
                "id": photo.id,
                "photo_path": photo.photo_path,
                "photo_url": url,
                "url": url,
                "created_at": iso(&photo.created_at),
            })
        })
        .collect();

    json!({
        "id": checkpoint.id,
        "trip_id": checkpoint.trip_id,
        "order_id": order_id,
        "stop_id": checkpoint.stop_id,
        "delivery_point_id": checkpoint.stop_id,
        "checkpoint_type": checkpoint.checkpoint_type,
        "occurred_at": iso(&checkpoint.occurred_at),
        "adjusted_at": opt_iso(checkpoint.adjusted_at.as_ref()),
        "km_reading": checkpoint.km_reading,
        "gps_lat": checkpoint.gps_lat,
        "gps_lng": checkpoint.gps_lng,
        "gps_accuracy": checkpoint.gps_accuracy,
        "eup_lat": checkpoint.eup_lat,
        "eup_lng": checkpoint.eup_lng,
        "eup_recorded_at": opt_iso(checkpoint.eup_recorded_at.as_ref()),
        "eup_speed": checkpoint.eup_speed,
        "vehicle_distance_m": checkpoint.vehicle_distance_m,
        "vehicle_geo_status": checkpoint.vehicle_geo_status,
        "location_distance_m": checkpoint.location_distance_m,
        "location_geo_status": checkpoint.location_geo_status,
        "voice_note": checkpoint.voice_note,
        "driver_id": driver_user_id.or(checkpoint.driver_id),
        "driver_profile_id": checkpoint.driver_id,
        "driver_name": driver_name,
        "shift_id": checkpoint.shift_id,
        "vehicle_id": checkpoint.vehicle_id,
        "photos": photo_values,
        "distance_km": null,
        "is_loaded": null,
        "source": null,
        "is_adjusted": checkpoint.adjusted_at.is_some(),
        "created_at": iso(&checkpoint.created_at),
    })
}

pub async fn trip_json(trip: &Trip) -> laravel::Result<Value> {
    let vehicle = Vehicle::find(trip.vehicle_id).await?;
    let (marks, checkpoints) = checkpoint_values_for_trip(trip).await?;
    let status = legacy_trip_status(trip, &marks);

    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .order_by(TripLeg::sequence.asc())
        .get()
        .await?;

    let has_legs = !legs.is_empty();
    let total_km: f64 = legs.iter().map(|leg| decimal_f64(&leg.total_km)).sum();
    let total_loaded: f64 = legs.iter().map(|leg| decimal_f64(&leg.loaded_km)).sum();
    let total_empty: f64 = legs.iter().map(|leg| decimal_f64(&leg.empty_km)).sum();
    let leg_values: Vec<Value> = legs
        .iter()
        .map(|leg| {
            let total = decimal_f64(&leg.total_km);
            let loaded = decimal_f64(&leg.loaded_km);
            json!({
                "id": leg.id,
                "trip_id": leg.trip_id,
                "sequence": leg.sequence,
                "driver_id": leg.driver_id,
                "shift_id": leg.shift_id,
                "start_km": leg.start_km,
                "end_km": leg.end_km,
                "loaded_km": leg.loaded_km,
                "total_km": leg.total_km,
                "empty_km": leg.empty_km,
                "distance_km": round1(total),
                "is_loaded": loaded > 0.0,
                "started_at": opt_iso(leg.started_at.as_ref()),
                "ended_at": opt_iso(leg.ended_at.as_ref()),
                "handover_reason": leg.handover_reason.as_ref().map(reason_value),
                "note": leg.note,
                "created_at": iso(&leg.created_at),
            })
        })
        .collect();

    let driver_ids: HashSet<u64> = legs.iter().filter_map(|leg| leg.driver_id).collect();
    let is_multi_driver = driver_ids.len() > 1;
    let shift_id = legs
        .iter()
        .rev()
        .find_map(|leg| leg.shift_id)
        .or_else(|| legs.first().and_then(|leg| leg.shift_id));

    let driver_user_id = match trip.driver_id {
        Some(driver_id) => match Driver::find(driver_id).await? {
            Some(driver) => Some(driver.user_id),
            None => None,
        },
        None => None,
    };

    let orders = match trip.order_id {
        Some(order_id) => match Order::find(order_id).await? {
            Some(order) => {
                vec![
                    order_json_with_trip(&order, Some(trip), &marks, Some(&checkpoints), Some(&legs)).await?,
                ]
            }
            None => Vec::new(),
        },
        None => Vec::new(),
    };

    let actions = legacy_available_actions(trip, &status, &legs, &checkpoints);

    Ok(json!({
        "id": trip.id,
        "trip_code": trip.trip_code,
        "kind": trip.kind,
        "driver_id": driver_user_id.or(trip.driver_id),
        "driver_profile_id": trip.driver_id,
        "shift_id": shift_id,
        "order_id": trip.order_id,
        "vehicle_id": trip.vehicle_id,
        "vehicle": vehicle.map(|vehicle| json!({
            "id": vehicle.id,
            "plate_number": vehicle.plate_number,
            "vehicle_type": vehicle.vehicle_type,
        })),
        "status": status,
        "status_label": legacy_trip_status_label(status),
        "available_actions": actions,
        "planned_at": opt_iso(trip.planned_at.as_ref()),
        "sent_at": opt_iso(trip.sent_at.as_ref()),
        "started_at": opt_iso(trip.started_at.as_ref()),
        "delivered_at": opt_iso(trip.delivered_at.as_ref()),
        "completed_at": opt_iso(trip.completed_at.as_ref()),
        "cancelled_at": opt_iso(trip.cancelled_at.as_ref()),
        "cancel_reason": trip.cancel_reason,
        "note": trip.note,
        "total_km": has_legs.then(|| round1(total_km)),
        "total_km_loaded": has_legs.then(|| round1(total_loaded)),
        "total_km_empty": has_legs.then(|| round1(total_empty)),
        "driver_km": has_legs.then(|| round1(total_km)),
        "driver_km_loaded": has_legs.then(|| round1(total_loaded)),
        "driver_km_empty": has_legs.then(|| round1(total_empty)),
        "is_multi_driver": is_multi_driver,
        "is_empty_run": trip.kind == crate::models::TripKind::Empty,
        "route": null,
        "orders": orders,
        "checkpoints": checkpoints,
        "trip_checkpoints": checkpoints,
        "legs": leg_values,
        "created_at": iso(&trip.created_at),
        "updated_at": iso(&trip.updated_at),
    }))
}

fn legacy_available_actions(
    trip: &Trip,
    _status: &str,
    legs: &[TripLeg],
    _checkpoints: &[Value],
) -> Vec<&'static str> {
    if trip.driver_id.is_none() {
        return Vec::new();
    }

    match trip.status {
        TripStatus::Pending => vec!["started", "arrived_pickup"],
        TripStatus::Started => {
            if legs.is_empty() {
                vec!["arrived_pickup", "request_swap"]
            } else {
                vec!["arrived_pickup", "request_swap"]
            }
        }
        TripStatus::Delivering => vec!["arrived_delivery", "completed", "request_swap"],
        TripStatus::Delivered => vec!["end"],
        TripStatus::Handover | TripStatus::Completed | TripStatus::Cancelled => Vec::new(),
    }
}

pub async fn order_json(order: &Order) -> laravel::Result<Value> {
    let trip = Trip::query()
        .filter(Trip::order_id.eq(order.id))
        .first()
        .await?;
    order_json_with_trip(order, trip.as_ref(), &[], None, None).await
}

pub async fn order_json_with_trip(
    order: &Order,
    trip: Option<&Trip>,
    checkpoints: &[TripCheckpoint],
    checkpoint_values: Option<&[Value]>,
    legs: Option<&[TripLeg]>,
) -> laravel::Result<Value> {
    let customer = Customer::find(order.customer_id).await?;
    let stops = RouteStop::query()
        .filter(RouteStop::order_id.eq(order.id))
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

    let pickup = stops.iter().find(|stop| stop.kind == StopKind::Pickup);
    let pickup_location = pickup.and_then(|stop| stop.location_id).and_then(|id| locations.get(&id));
    let pickup_address = pickup.and_then(|stop| {
        stop.address
            .clone()
            .or_else(|| pickup_location.and_then(|location| location.address.clone()))
    });

    let delivery_points: Vec<Value> = stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .map(|stop| {
            let status = delivery_point_status(stop.id, checkpoints);
            let location = stop.location_id.and_then(|id| locations.get(&id));
            delivery_point_json(stop, location, status)
        })
        .collect();

    let status = order_status(order, trip);
    let has_trip = trip.is_some();
    let order_checkpoints = if let Some(values) = checkpoint_values {
        values.to_vec()
    } else {
        Vec::new()
    };
    let total_km = legs.map(|legs| round1(legs.iter().map(|leg| decimal_f64(&leg.total_km)).sum()));
    let loaded_km = legs.map(|legs| round1(legs.iter().map(|leg| decimal_f64(&leg.loaded_km)).sum()));
    let vehicle = match trip {
        Some(trip) => Vehicle::find(trip.vehicle_id).await?,
        None => None,
    };

    let mut value = json!({
        "id": order.id,
        "order_code": order.order_code,
        "order_type": order.order_type,
        "type": match order.order_type {
            OrderType::Hhhk => "HHHK",
            OrderType::External => "external",
        },
        "type_label": match order.order_type {
            OrderType::Hhhk => "Hàng hóa hàng không",
            OrderType::External => "Hàng ngoài",
        },
        "status": status,
        "status_label": order_status_label(status),
        "available_actions": available_order_actions(status, trip),
        "customer_id": order.customer_id,
        "area_id": order.area_id,
        "shift_id": trip.and_then(|_| {
            legs.and_then(|legs| legs.first().and_then(|leg| leg.shift_id))
        }),
        "trip_id": trip.map(|trip| trip.id),
        "vehicle_id": trip.map(|trip| trip.vehicle_id),
        "vehicle_plate_number": vehicle.as_ref().map(|vehicle| vehicle.plate_number.clone()),
        "vehicle_type": vehicle.as_ref().map(|vehicle| vehicle.vehicle_type),
        "vehicle": vehicle.map(|vehicle| json!({
            "id": vehicle.id,
            "plate_number": vehicle.plate_number,
        })),
        "trip": trip.map(|trip| json!({
            "id": trip.id,
            "status": legacy_trip_status(trip, checkpoints),
        })),
        "customer": customer.map(|customer| json!({
            "id": customer.id,
            "code": customer.code,
            "name": customer.name,
            "phone": customer.phone,
            "email": customer.email,
            "address": customer.address,
        })),
    });
    let cargo = json!({
        "cargo_name": order.cargo_name,
        "cargo_type": order.cargo_type,
        "cargo_type_label": match order.cargo_type {
            crate::models::CargoType::Gcr => "Hàng thường",
            crate::models::CargoType::Dgr => "Hàng nguy hiểm",
        },
        "total_packages": order.total_packages,
        "total_weight": order.total_weight,
        "chargeable_weight": order.chargeable_weight,
        "is_return_load": order.is_return_load,
        "rate_type": order.rate_type,
        "bill_number": order.bill_number,
        "pallet_count": order.pallet_count,
        "notes": order.notes,
        "planned_loading_at": opt_iso(order.planned_loading_at.as_ref()),
        "cancelled_at": opt_iso(order.cancelled_at.as_ref()),
        "cancel_reason": order.cancel_reason,
        "pickup_location_id": pickup.and_then(|stop| stop.location_id),
        "pickup_location": pickup_location.map(location_brief),
        "pickup_stop_id": pickup.map(|stop| stop.id),
        "pickup_address": pickup_address,
        "pickup_contact": null,
        "pickup_phone": null,
    });
    let delivery = json!({
        "delivery_points": delivery_points.clone(),
        "delivery_stops": delivery_points,
        "trip_checkpoints": order_checkpoints.clone(),
        "checkpoints": order_checkpoints,
        "loaded_km": loaded_km,
        "total_km": total_km,
        "last_checkpoint_at": checkpoints.iter().map(|cp| cp.occurred_at).max().map(|ts| iso(&ts)),
        "has_active_order": has_trip && order_has_active_trip(trip),
        "sent_at": trip.and_then(|trip| opt_iso(trip.sent_at.as_ref())),
        "created_at": iso(&order.created_at),
        "updated_at": iso(&order.updated_at),
    });
    if let Some(object) = value.as_object_mut() {
        if let Some(extra) = cargo.as_object() {
            object.extend(extra.clone());
        }
        if let Some(extra) = delivery.as_object() {
            object.extend(extra.clone());
        }
    }
    Ok(value)
}

fn order_has_active_trip(_trip: Option<&Trip>) -> bool {
    false
}

fn delivery_point_status(stop_id: u64, checkpoints: &[TripCheckpoint]) -> &'static str {
    let mut status = "pending";
    let mut ordered: Vec<&TripCheckpoint> = checkpoints
        .iter()
        .filter(|checkpoint| checkpoint.stop_id == Some(stop_id))
        .collect();
    ordered.sort_by_key(|checkpoint| (checkpoint.occurred_at.as_second(), checkpoint.id));
    for checkpoint in ordered {
        match checkpoint.checkpoint_type {
            CheckpointType::ArrivedDelivery => status = "arrived",
            CheckpointType::Completed => status = "completed",
            _ => {}
        }
    }
    status
}

pub fn delivery_point_json(stop: &RouteStop, location: Option<&Location>, status: &str) -> Value {
    json!({
        "id": stop.id,
        "sequence": stop.sequence,
        "address": stop.address,
        "location_id": stop.location_id,
        "location": location.map(location_brief),
        "code": location.and_then(|location| location.code.clone()),
        "location_name": location.map(|location| location.name.clone()),
        "contact_person": null,
        "contact_phone": null,
        "total_packages": null,
        "total_weight": null,
        "status": status,
        "status_label": match status {
            "arrived" => "Đã đến",
            "completed" => "Đã giao",
            _ => "Chờ giao",
        },
        "arrived_at": null,
        "delivered_at": null,
        "is_driver_added": stop.is_driver_added,
    })
}

fn location_brief(location: &Location) -> Value {
    json!({
        "id": location.id,
        "code": location.code,
        "name": location.name,
        "address": location.address,
        "lat": location.lat,
        "lng": location.lng,
    })
}

pub fn location_json(location: &Location, zone: Option<&crate::models::Zone>, area: Option<&crate::models::Area>) -> Value {
    json!({
        "id": location.id,
        "zone_id": location.zone_id,
        "area_id": zone.map(|zone| zone.area_id).or_else(|| area.map(|area| area.id)),
        "code": location.code,
        "name": location.name,
        "address": location.address,
        "statement_address": location.statement_address,
        "old_address": location.old_address,
        "loc_type": location.loc_type,
        "lat": location.lat,
        "lng": location.lng,
        "geofence_type": location.geofence_type,
        "geofence_radius_m": location.geofence_radius_m,
        "is_active": location.is_active,
        "zone": zone.map(|zone| json!({
            "id": zone.id,
            "area_id": zone.area_id,
            "code": zone.code,
            "name": zone.name,
        })),
        "area": area.map(|area| json!({
            "id": area.id,
            "code": area.code,
            "name": area.name,
        })),
    })
}

pub fn overtime_json(registration: &OvertimeRegistration, driver_user_id: u64) -> Value {
    json!({
        "id": registration.id,
        "driver_id": driver_user_id,
        "driver_profile_id": registration.driver_id,
        "shift_type": registration.shift_type,
        "shift_type_label": shift_type_label(&registration.shift_type),
        "overtime_date": registration.overtime_date.to_string(),
        "status": registration.status,
        "status_label": match registration.status {
            crate::models::OvertimeStatus::Pending => "Chờ duyệt",
            crate::models::OvertimeStatus::Confirmed => "Đã xác nhận",
            crate::models::OvertimeStatus::Rejected => "Từ chối",
        },
        "status_color": match registration.status {
            crate::models::OvertimeStatus::Pending => "warning",
            crate::models::OvertimeStatus::Confirmed => "success",
            crate::models::OvertimeStatus::Rejected => "danger",
        },
        "notes": registration.notes,
        "confirmed_at": opt_iso(registration.confirmed_at.as_ref()),
        "created_at": iso(&registration.created_at),
    })
}

fn shift_type_label(shift_type: &crate::models::ShiftType) -> &'static str {
    match shift_type {
        crate::models::ShiftType::Full => "Cả ngày",
        crate::models::ShiftType::MorningHalf => "Nửa ngày sáng",
        crate::models::ShiftType::NightHalf => "Nửa ngày tối",
    }
}

fn order_status(order: &Order, trip: Option<&Trip>) -> &'static str {
    if let Some(trip) = trip {
        if trip.delivered_at.is_some() {
            return "completed";
        }

        match trip.status {
            TripStatus::Pending if trip.sent_at.is_some() => "sent",
            TripStatus::Pending => "assigned",
            TripStatus::Started => "sent",
            TripStatus::Delivering => "in_transit",
            TripStatus::Handover => "driver_swap",
            TripStatus::Delivered | TripStatus::Completed => "completed",
            TripStatus::Cancelled => "cancelled",
        }
    } else if order.cancelled_at.is_some() {
        "cancelled"
    } else {
        "draft"
    }
}

fn order_status_label(status: &str) -> &'static str {
    match status {
        "draft" => "Nháp",
        "assigned" => "Đã gán xe",
        "sent" => "Đã gửi",
        "in_transit" => "Đang vận chuyển",
        "driver_swap" => "Đảo lái",
        "completed" => "Hoàn thành",
        "cancelled" => "Hủy",
        _ => "",
    }
}

pub fn order_status_value(order: &Order, trip: Option<&Trip>) -> &'static str {
    order_status(order, trip)
}

pub fn available_order_actions(status: &str, trip: Option<&Trip>) -> Vec<&'static str> {
    let Some(trip) = trip else {
        return Vec::new();
    };
    if trip.driver_id.is_none() || status == "cancelled" {
        return Vec::new();
    }

    match trip.status {
        TripStatus::Pending | TripStatus::Started => vec!["arrived_pickup", "request_swap"],
        TripStatus::Delivering => vec!["arrived_delivery", "completed", "request_swap"],
        TripStatus::Delivered => vec!["end"],
        _ => Vec::new(),
    }
}

/// Chuyến của lái xe (theo `driver_id` mới), dùng khi cần kiểm tra quyền.
pub fn trip_not_found(trip_id: u64) -> laravel::Error {
    ModelNotFound {
        model: "Trip",
        key: Some(trip_id.to_string()),
    }
    .into()
}

/// GPS của xe công khai để dùng chung trong payload vị trí.
pub fn public_position_json(position: &VehiclePosition, now: Timestamp) -> Value {
    let age_seconds = now.as_second() - position.recorded_at.as_second();
    let is_stale = age_seconds > 15 * 60;
    json!({
        "lat": decimal_f64(&position.lat),
        "lng": decimal_f64(&position.lng),
        "speed": opt_decimal_f64(position.speed.as_ref()),
        "direction": position.direction,
        "address": position.address,
        "recorded_at": iso(&position.recorded_at),
        "is_stale": is_stale,
    })
}

/// Thông tin xe cho trang theo dõi công khai `/vi-tri-xe/{vehicle}`.
pub fn public_vehicle_json(vehicle: &Vehicle, position: Option<&VehiclePosition>, now: Timestamp) -> Value {
    let position = position.map(|position| public_position_json(position, now));
    let is_stale = position
        .as_ref()
        .and_then(|value| value.get("is_stale"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    json!({
        "vehicle_id": vehicle.id,
        "plate_number": vehicle.plate_number,
        "availability": vehicle.availability,
        "driver_name": null,
        "current_trip_status": null,
        "position": position,
        "is_stale": is_stale,
    })
}

