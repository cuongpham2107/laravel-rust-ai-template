use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::ModelNotFound;
use laravel::numeric::Decimal;
use laravel::time::{Dates, Timestamp};
use serde::Serialize;

use crate::models::{
    CheckpointType, Driver, Location, Order, RouteStop, StopKind, Trip, TripCheckpoint, TripStatus, User, Vehicle,
    VehicleAvailability, VehiclePosition,
};

pub const GPS_STALE_MINUTES: i64 = 15;
pub const DEFAULT_CENTER_HANOI: (f64, f64) = (21.0285, 105.8542);

const MAX_LOOKUP_LIMIT: usize = 10;
const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Tọa độ GPS công khai của xe kèm cờ cảnh báo quá hạn 15 phút.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicGpsPoint {
    pub lat: f64,
    pub lng: f64,
    pub speed: Option<f64>,
    pub direction: Option<i16>,
    pub address: Option<String>,
    pub recorded_at: Timestamp,
    pub is_stale: bool,
}

/// Thông tin xe công khai trả cho Kakao bot; không chứa dữ liệu nội bộ hay giá cước.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicVehicleCard {
    pub vehicle_id: u64,
    pub plate_number: String,
    pub availability: VehicleAvailability,
    pub driver_name: Option<String>,
    pub current_trip_status: Option<TripStatus>,
    pub position: Option<PublicGpsPoint>,
    pub is_stale: bool,
}

/// Một điểm dừng hiển thị trên bản đồ theo dõi chuyến công khai.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicMapStop {
    pub kind: StopKind,
    pub sequence: i16,
    pub name: Option<String>,
    pub address: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
}

/// Dữ liệu bản đồ theo dõi chuyến công khai cho khách hàng.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicTripMap {
    pub trip_id: u64,
    pub trip_code: String,
    pub status: TripStatus,
    pub is_finished: bool,
    pub center: (f64, f64),
    pub current_position: Option<PublicGpsPoint>,
    pub is_gps_stale: bool,
    pub stops: Vec<PublicMapStop>,
    pub timeline: Vec<PublicOrderTimeline>,
}

/// Một bước trong hành trình đơn hàng công khai; chỉ chứa mốc và địa điểm khách được xem.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicTimelineStep {
    pub key: String,
    pub label: String,
    pub state: String,
    pub location: Option<String>,
    pub address: Option<String>,
    pub occurred_at: Option<String>,
    pub occurred_at_display: Option<String>,
    pub detail: Option<String>,
    pub waiting_started_at: Option<String>,
    pub waiting_label: Option<String>,
    pub duration_minutes: Option<i64>,
    pub duration_text: Option<String>,
    pub duration_label: Option<String>,
}

impl PublicTimelineStep {
    fn pending(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            state: "pending".to_owned(),
            location: None,
            address: None,
            occurred_at: None,
            occurred_at_display: None,
            detail: None,
            waiting_started_at: None,
            waiting_label: None,
            duration_minutes: None,
            duration_text: None,
            duration_label: None,
        }
    }
}

/// Bộ đếm thời gian chờ trực tiếp tại điểm lấy hoặc điểm giao.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicActiveWait {
    pub label: String,
    pub location: String,
    pub location_name: String,
    pub started_at: String,
    pub started_at_display: String,
    pub elapsed_seconds: i64,
    pub minutes: i64,
    pub duration_text: String,
}

/// Hành trình an toàn cho khách của một đơn hàng: không có mốc nội bộ, số km, SĐT hay cước.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PublicOrderTimeline {
    pub order_id: u64,
    pub order_code: String,
    pub planned_loading_at: Option<String>,
    pub planned_loading_display: Option<String>,
    pub stage_label: String,
    pub stage_tone: String,
    pub active_wait: Option<PublicActiveWait>,
    pub steps: Vec<PublicTimelineStep>,
}

/// Tra cứu tối đa 10 xe đang hoạt động theo biển số chuẩn hóa (bỏ khoảng trắng, gạch ngang, dấu chấm,
/// không phân biệt hoa thường) kèm lái xe, trạng thái chuyến hiện tại và GPS.
pub async fn lookup_vehicles(raw_search: &str, limit: usize) -> laravel::Result<Vec<PublicVehicleCard>> {
    let normalized = normalize_plate(raw_search);
    if normalized.is_empty() || limit == 0 {
        return Ok(Vec::new());
    }

    let effective_limit = i64::try_from(limit.min(MAX_LOOKUP_LIMIT)).unwrap_or(10);
    let escaped = escape_like(&normalized);
    let pattern = format!("%{escaped}%");

    let vehicle_ids: Vec<u64> = db::query!(
        "SELECT id FROM vehicles
         WHERE is_active = true
           AND deleted_at IS NULL
           AND lower(regexp_replace(plate_number, '[[:space:]._-]+', '', 'g')) LIKE {pattern} ESCAPE '!'
         ORDER BY plate_number ASC, id ASC
         LIMIT {effective_limit}"
    )
    .select_as::<i64>()
    .await?
    .into_iter()
    .filter_map(|id| u64::try_from(id).ok())
    .collect();

    if vehicle_ids.is_empty() {
        return Ok(Vec::new());
    }

    let vehicles = Vehicle::query()
        .filter(Vehicle::id.is_in(&vehicle_ids))
        .order_by(Vehicle::plate_number.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;

    build_vehicle_cards(vehicles).await
}

/// Toàn bộ xe đang hoạt động kèm vị trí GPS mới nhất cho màn hình theo dõi đội xe.
pub async fn fleet_vehicles() -> laravel::Result<Vec<PublicVehicleCard>> {
    let vehicles = Vehicle::query()
        .filter(Vehicle::is_not_deleted() & Vehicle::is_active.eq(true))
        .order_by(Vehicle::plate_number.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?;

    build_vehicle_cards(vehicles).await
}

async fn build_vehicle_cards(vehicles: Vec<Vehicle>) -> laravel::Result<Vec<PublicVehicleCard>> {
    if vehicles.is_empty() {
        return Ok(Vec::new());
    }
    let vehicle_ids: Vec<u64> = vehicles.iter().map(|vehicle| vehicle.id).collect();

    let positions: HashMap<u64, VehiclePosition> = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.is_in(&vehicle_ids))
        .get()
        .await?
        .into_iter()
        .map(|pos| (pos.vehicle_id, pos))
        .collect();

    let running_trips = Trip::query()
        .filter(
            Trip::vehicle_id.is_in(&vehicle_ids)
                & Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]),
        )
        .get()
        .await?;

    let driver_ids: Vec<u64> = running_trips
        .iter()
        .filter_map(|trip| trip.driver_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let driver_names = load_driver_names(&driver_ids).await?;

    let mut trip_by_vehicle: HashMap<u64, Trip> = HashMap::new();
    for trip in running_trips {
        trip_by_vehicle.entry(trip.vehicle_id).or_insert(trip);
    }

    let now = laravel::now().timestamp();
    let mut cards = Vec::with_capacity(vehicles.len());
    for vehicle in vehicles {
        let trip = trip_by_vehicle.get(&vehicle.id);
        let driver_name = trip.and_then(|running| {
            running
                .driver_id
                .and_then(|driver_id| driver_names.get(&driver_id).cloned())
                .or_else(|| running.external_driver_name.clone())
        });
        let current_trip_status = trip.map(|running| running.status);
        let position = positions.get(&vehicle.id).map(|pos| to_public_gps(pos, now));
        let is_stale = position.as_ref().is_some_and(|point| point.is_stale);

        cards.push(PublicVehicleCard {
            vehicle_id: vehicle.id,
            plate_number: vehicle.plate_number,
            availability: vehicle.availability,
            driver_name,
            current_trip_status,
            position,
            is_stale,
        });
    }

    Ok(cards)
}

/// Dựng dữ liệu bản đồ theo dõi chuyến công khai cho khách hàng; ẩn tọa độ hiện tại của xe
/// khi chuyến đã hoàn thành hoặc đã hủy.
pub async fn build_trip_map(trip_id: u64) -> laravel::Result<PublicTripMap> {
    if i64::try_from(trip_id).is_err() {
        return Err(ModelNotFound {
            model: "Trip",
            key: Some(trip_id.to_string()),
        }
        .into());
    }

    let trip = Trip::find_or_fail(trip_id).await?;
    let data = load_trip_public_data(&trip).await?;
    let timeline = collect_timeline(&trip, &data);
    let TripPublicData {
        stops: raw_stops,
        locations,
        ..
    } = data;

    let stops: Vec<PublicMapStop> = raw_stops
        .into_iter()
        .map(|stop| {
            let location = stop.location_id.and_then(|id| locations.get(&id));
            PublicMapStop {
                kind: stop.kind,
                sequence: stop.sequence,
                name: location.map(|loc| loc.name.clone()),
                address: stop.address.or_else(|| location.and_then(|loc| loc.address.clone())),
                lat: location.and_then(|loc| loc.lat.as_ref()).and_then(decimal_to_f64),
                lng: location.and_then(|loc| loc.lng.as_ref()).and_then(decimal_to_f64),
            }
        })
        .collect();

    let is_finished = matches!(trip.status, TripStatus::Completed | TripStatus::Cancelled);
    if is_finished {
        let center = first_stop_coords(&stops).unwrap_or(DEFAULT_CENTER_HANOI);
        return Ok(PublicTripMap {
            trip_id: trip.id,
            trip_code: trip.trip_code,
            status: trip.status,
            is_finished: true,
            center,
            current_position: None,
            is_gps_stale: false,
            stops,
            timeline,
        });
    }

    let now = laravel::now().timestamp();
    let position = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(trip.vehicle_id))
        .first()
        .await?;

    let (center, current_position, is_gps_stale) = match position {
        Some(pos) => {
            let point = to_public_gps(&pos, now);
            let center = (point.lat, point.lng);
            let stale = point.is_stale;
            (center, Some(point), stale)
        }
        None => (DEFAULT_CENTER_HANOI, None, false),
    };

    Ok(PublicTripMap {
        trip_id: trip.id,
        trip_code: trip.trip_code,
        status: trip.status,
        is_finished: false,
        center,
        current_position,
        is_gps_stale,
        stops,
        timeline,
    })
}

/// Dựng timeline hành trình công khai cho từng đơn hàng của một chuyến.
pub async fn build_timeline(trip_id: u64) -> laravel::Result<Vec<PublicOrderTimeline>> {
    if i64::try_from(trip_id).is_err() {
        return Err(ModelNotFound {
            model: "Trip",
            key: Some(trip_id.to_string()),
        }
        .into());
    }

    let trip = Trip::find_or_fail(trip_id).await?;
    let data = load_trip_public_data(&trip).await?;

    Ok(collect_timeline(&trip, &data))
}

struct TripPublicData {
    stops: Vec<RouteStop>,
    locations: HashMap<u64, Location>,
    checkpoints: Vec<TripCheckpoint>,
    orders: Vec<Order>,
}

struct TimelineContext<'a> {
    locations: &'a HashMap<u64, Location>,
    is_trip_started: bool,
    is_trip_cancelled: bool,
    trip_cancelled_at: Option<Timestamp>,
    now: Timestamp,
}

async fn load_trip_public_data(trip: &Trip) -> laravel::Result<TripPublicData> {
    let stops = match trip.order_id {
        Some(order_id) => {
            RouteStop::query()
                .filter(RouteStop::order_id.eq(order_id))
                .order_by(RouteStop::sequence.asc())
                .order_by(RouteStop::id.asc())
                .get()
                .await?
        }
        None => {
            RouteStop::query()
                .filter(RouteStop::trip_id.eq(trip.id))
                .order_by(RouteStop::sequence.asc())
                .order_by(RouteStop::id.asc())
                .get()
                .await?
        }
    };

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

    let mut orders: Vec<Order> = match trip.order_id {
        Some(order_id) => Order::find(order_id).await?.into_iter().collect(),
        None => Vec::new(),
    };
    orders.sort_by(compare_orders);

    Ok(TripPublicData {
        stops,
        locations,
        checkpoints,
        orders,
    })
}

fn compare_orders(left: &Order, right: &Order) -> Ordering {
    match (left.planned_loading_at, right.planned_loading_at) {
        (Some(left_at), Some(right_at)) => left_at.cmp(&right_at).then_with(|| left.id.cmp(&right.id)),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => left.id.cmp(&right.id),
    }
}

fn collect_timeline(trip: &Trip, data: &TripPublicData) -> Vec<PublicOrderTimeline> {
    if data.orders.is_empty() {
        return Vec::new();
    }

    let mut public_checkpoints: Vec<&TripCheckpoint> = data
        .checkpoints
        .iter()
        .filter(|checkpoint| is_public_checkpoint(checkpoint.checkpoint_type))
        .collect();
    public_checkpoints.sort_by_key(|checkpoint| (effective_time(checkpoint), checkpoint.id));

    let is_trip_cancelled = trip.status == TripStatus::Cancelled;
    let is_trip_started = trip.started_at.is_some()
        || matches!(
            trip.status,
            TripStatus::Started
                | TripStatus::Delivering
                | TripStatus::Delivered
                | TripStatus::Handover
                | TripStatus::Completed
        );
    let trip_cancelled_at = public_checkpoints
        .iter()
        .find(|checkpoint| checkpoint.checkpoint_type == CheckpointType::Cancelled)
        .map(|checkpoint| effective_time(checkpoint))
        .or(trip.cancelled_at);
    let is_single_order = data.orders.len() == 1;
    let context = TimelineContext {
        locations: &data.locations,
        is_trip_started,
        is_trip_cancelled,
        trip_cancelled_at,
        now: laravel::now().timestamp(),
    };

    data.orders
        .iter()
        .map(|order| {
            let order_stops: Vec<&RouteStop> = data
                .stops
                .iter()
                .filter(|stop| stop.order_id == Some(order.id))
                .collect();
            let order_stop_ids: HashSet<u64> = order_stops.iter().map(|stop| stop.id).collect();
            let order_checkpoints: Vec<&TripCheckpoint> = public_checkpoints
                .iter()
                .copied()
                .filter(|checkpoint| match checkpoint.stop_id {
                    Some(stop_id) => order_stop_ids.contains(&stop_id),
                    None => is_single_order,
                })
                .collect();

            build_order_timeline(order, &order_stops, &order_checkpoints, &context)
        })
        .collect()
}

fn build_order_timeline(
    order: &Order,
    order_stops: &[&RouteStop],
    order_checkpoints: &[&TripCheckpoint],
    context: &TimelineContext<'_>,
) -> PublicOrderTimeline {
    let pickup_stop = order_stops
        .iter()
        .copied()
        .filter(|stop| stop.kind == StopKind::Pickup)
        .min_by_key(|stop| (stop.sequence, stop.id));
    let mut delivery_stops: Vec<&RouteStop> = order_stops
        .iter()
        .copied()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .collect();
    delivery_stops.sort_by_key(|stop| (stop.sequence, stop.id));

    let pickup_location = pickup_stop
        .and_then(|stop| stop.location_id)
        .and_then(|id| context.locations.get(&id));
    let pickup_name = pickup_location
        .map(|location| location.name.clone())
        .or_else(|| pickup_stop.and_then(|stop| stop.address.clone()))
        .unwrap_or_else(|| "Điểm lấy hàng".to_owned());
    let pickup_address = pickup_stop
        .and_then(|stop| stop.address.clone())
        .or_else(|| pickup_location.and_then(|location| location.address.clone()))
        .filter(|address| *address != pickup_name);

    let checkpoint_time = |checkpoint_type: CheckpointType| {
        order_checkpoints
            .iter()
            .find(|checkpoint| checkpoint.checkpoint_type == checkpoint_type)
            .map(|checkpoint| effective_time(checkpoint))
    };
    let arrived_pickup_at = checkpoint_time(CheckpointType::ArrivedPickup);
    let left_pickup_at = checkpoint_time(CheckpointType::LeftPickup);
    let order_cancelled_at = checkpoint_time(CheckpointType::Cancelled)
        .or(if context.is_trip_cancelled {
            context.trip_cancelled_at
        } else {
            None
        })
        .or(order.cancelled_at);
    let is_cancelled = context.is_trip_cancelled || order.cancelled_at.is_some() || order_cancelled_at.is_some();

    let mut steps = Vec::new();
    let mut step_times = Vec::new();
    let pickup_duration = minutes_between(arrived_pickup_at, left_pickup_at);
    let is_waiting_at_pickup = arrived_pickup_at.is_some() && left_pickup_at.is_none() && !is_cancelled;

    let mut arrived_pickup_step = PublicTimelineStep::pending("arrived_pickup", "Đến điểm lấy hàng");
    arrived_pickup_step.location = Some(pickup_name.clone());
    arrived_pickup_step.address = pickup_address;
    arrived_pickup_step.occurred_at = arrived_pickup_at.map(iso_vn);
    arrived_pickup_step.occurred_at_display = arrived_pickup_at.map(|at| format_vn(at, "%H:%M %d/%m/%Y"));
    if arrived_pickup_at.is_none() {
        arrived_pickup_step.detail = order
            .planned_loading_at
            .map(|at| format!("Dự kiến {}", format_vn(at, "%H:%M %d/%m")));
    }
    if is_waiting_at_pickup {
        arrived_pickup_step.waiting_started_at = arrived_pickup_at.map(iso_vn);
        arrived_pickup_step.waiting_label = Some("Đang chờ đóng hàng".to_owned());
    }
    arrived_pickup_step.duration_minutes = pickup_duration;
    arrived_pickup_step.duration_text = pickup_duration.map(format_duration);
    arrived_pickup_step.duration_label = pickup_duration.map(|_| "Thời gian tại điểm lấy".to_owned());
    steps.push(arrived_pickup_step);
    step_times.push(arrived_pickup_at);

    let mut left_pickup_step = PublicTimelineStep::pending("left_pickup", "Đi giao hàng");
    left_pickup_step.occurred_at = left_pickup_at.map(iso_vn);
    left_pickup_step.occurred_at_display = left_pickup_at.map(|at| format_vn(at, "%H:%M %d/%m/%Y"));
    left_pickup_step.detail = left_pickup_at.map(|_| "Đã rời điểm lấy hàng, đang di chuyển đến điểm giao".to_owned());
    steps.push(left_pickup_step);
    step_times.push(left_pickup_at);

    let mut active_wait = None;
    if is_waiting_at_pickup && let Some(started_at) = arrived_pickup_at {
        active_wait = Some(active_wait_for(
            "Đang chờ đóng hàng",
            &pickup_name,
            started_at,
            context.now,
        ));
    }

    let is_multi_delivery = delivery_stops.len() > 1;
    if delivery_stops.is_empty() {
        let arrived_delivery_at = checkpoint_time(CheckpointType::ArrivedDelivery);
        let completed_at = checkpoint_time(CheckpointType::Completed);
        let unloading_duration = minutes_between(arrived_delivery_at, completed_at);
        let is_waiting_at_delivery = arrived_delivery_at.is_some() && completed_at.is_none() && !is_cancelled;
        if is_waiting_at_delivery && let Some(started_at) = arrived_delivery_at {
            active_wait = Some(active_wait_for(
                "Đang chờ hạ hàng",
                "Điểm giao hàng",
                started_at,
                context.now,
            ));
        }

        let mut arrived_step = PublicTimelineStep::pending("arrived_delivery", "Đến điểm giao hàng");
        arrived_step.location = Some("Chưa có địa chỉ giao".to_owned());
        arrived_step.occurred_at = arrived_delivery_at.map(iso_vn);
        arrived_step.occurred_at_display = arrived_delivery_at.map(|at| format_vn(at, "%H:%M %d/%m/%Y"));
        if is_waiting_at_delivery {
            arrived_step.waiting_started_at = arrived_delivery_at.map(iso_vn);
            arrived_step.waiting_label = Some("Đang chờ hạ hàng".to_owned());
        }
        arrived_step.duration_minutes = unloading_duration;
        arrived_step.duration_text = unloading_duration.map(format_duration);
        arrived_step.duration_label = unloading_duration.map(|_| "Thời gian tại điểm giao".to_owned());
        steps.push(arrived_step);
        step_times.push(arrived_delivery_at);

        let mut completed_step = PublicTimelineStep::pending("completed", "Giao hàng xong");
        completed_step.occurred_at = completed_at.map(iso_vn);
        completed_step.occurred_at_display = completed_at.map(|at| format_vn(at, "%H:%M %d/%m/%Y"));
        completed_step.detail = completed_at.map(|_| "Đã hoàn thành giao nhận".to_owned());
        steps.push(completed_step);
        step_times.push(completed_at);
    } else {
        for stop in delivery_stops {
            let suffix = if is_multi_delivery {
                format!(" (Chặng {})", stop.sequence)
            } else {
                String::new()
            };
            let location = stop.location_id.and_then(|id| context.locations.get(&id));
            let delivery_name = location
                .map(|location| location.name.clone())
                .or_else(|| stop.address.clone())
                .unwrap_or_else(|| "Điểm giao hàng".to_owned());
            let delivery_address = stop
                .address
                .clone()
                .or_else(|| location.and_then(|location| location.address.clone()))
                .filter(|address| *address != delivery_name);
            let allow_fallback = !is_multi_delivery;
            let arrived_delivery_at = delivery_checkpoint_time(
                order_checkpoints,
                CheckpointType::ArrivedDelivery,
                stop.id,
                allow_fallback,
            );
            let completed_at =
                delivery_checkpoint_time(order_checkpoints, CheckpointType::Completed, stop.id, allow_fallback);
            let unloading_duration = minutes_between(arrived_delivery_at, completed_at);
            let is_waiting_at_delivery = arrived_delivery_at.is_some() && completed_at.is_none() && !is_cancelled;
            if is_waiting_at_delivery && let Some(started_at) = arrived_delivery_at {
                active_wait = Some(active_wait_for(
                    "Đang chờ hạ hàng",
                    &delivery_name,
                    started_at,
                    context.now,
                ));
            }

            let arrived_key = if is_multi_delivery {
                format!("arrived_delivery_{}", stop.id)
            } else {
                "arrived_delivery".to_owned()
            };
            let mut arrived_step = PublicTimelineStep::pending(arrived_key, format!("Đến điểm giao hàng{suffix}"));
            arrived_step.location = Some(delivery_name.clone());
            arrived_step.address = delivery_address;
            arrived_step.occurred_at = arrived_delivery_at.map(iso_vn);
            arrived_step.occurred_at_display = arrived_delivery_at.map(|at| format_vn(at, "%H:%M %d/%m/%Y"));
            if is_waiting_at_delivery {
                arrived_step.waiting_started_at = arrived_delivery_at.map(iso_vn);
                arrived_step.waiting_label = Some("Đang chờ hạ hàng".to_owned());
            }
            arrived_step.duration_minutes = unloading_duration;
            arrived_step.duration_text = unloading_duration.map(format_duration);
            arrived_step.duration_label = unloading_duration.map(|_| "Thời gian tại điểm giao".to_owned());
            steps.push(arrived_step);
            step_times.push(arrived_delivery_at);

            let completed_key = if is_multi_delivery {
                format!("completed_{}", stop.id)
            } else {
                "completed".to_owned()
            };
            let mut completed_step = PublicTimelineStep::pending(completed_key, format!("Giao hàng xong{suffix}"));
            completed_step.location = Some(delivery_name);
            completed_step.occurred_at = completed_at.map(iso_vn);
            completed_step.occurred_at_display = completed_at.map(|at| format_vn(at, "%H:%M %d/%m/%Y"));
            completed_step.detail = completed_at.map(|_| "Đã hoàn thành giao nhận tại điểm giao".to_owned());
            steps.push(completed_step);
            step_times.push(completed_at);
        }
    }

    let mut current_step_index = None;
    let mut latest_timestamp = i64::MIN;
    let mut active_waiting_index = None;
    for (index, step) in steps.iter_mut().enumerate() {
        let Some(timestamp) = step_times[index] else {
            continue;
        };
        step.state = "done".to_owned();
        if step.waiting_started_at.is_some() {
            active_waiting_index = Some(index);
        }
        let seconds = timestamp.as_second();
        if seconds >= latest_timestamp {
            latest_timestamp = seconds;
            current_step_index = Some(index);
        }
    }
    if let Some(index) = active_waiting_index {
        current_step_index = Some(index);
    }

    let completion_steps: Vec<&PublicTimelineStep> =
        steps.iter().filter(|step| step.key.starts_with("completed")).collect();
    let all_delivered = !completion_steps.is_empty() && completion_steps.iter().all(|step| step.occurred_at.is_some());

    if is_cancelled {
        let mut cancelled_step = PublicTimelineStep::pending("cancelled", "Đơn hàng đã huỷ");
        cancelled_step.state = "cancelled".to_owned();
        cancelled_step.occurred_at = order_cancelled_at.map(iso_vn);
        cancelled_step.occurred_at_display = order_cancelled_at.map(|at| format_vn(at, "%H:%M %d/%m/%Y"));
        steps.push(cancelled_step);
    } else if !all_delivered && let Some(index) = current_step_index {
        steps[index].state = "current".to_owned();
    }

    let last_completed_key = current_step_index
        .and_then(|index| steps.get(index))
        .map(|step| step.key.as_str());
    let (stage_label, stage_tone) = resolve_order_stage(
        is_cancelled,
        all_delivered,
        last_completed_key,
        active_wait.as_ref(),
        context.is_trip_started,
    );

    PublicOrderTimeline {
        order_id: order.id,
        order_code: order.order_code.clone(),
        planned_loading_at: order.planned_loading_at.map(iso_vn),
        planned_loading_display: order.planned_loading_at.map(|at| format_vn(at, "%H:%M %d/%m")),
        stage_label: stage_label.to_owned(),
        stage_tone: stage_tone.to_owned(),
        active_wait,
        steps,
    }
}

fn resolve_order_stage(
    is_cancelled: bool,
    all_delivered: bool,
    last_completed_key: Option<&str>,
    active_wait: Option<&PublicActiveWait>,
    is_trip_started: bool,
) -> (&'static str, &'static str) {
    if is_cancelled {
        return ("Đã hủy", "rose");
    }
    if all_delivered {
        return ("Hoàn thành", "emerald");
    }
    if let Some(wait) = active_wait {
        return if wait.label == "Đang chờ hạ hàng" {
            ("Đang chờ hạ hàng", "amber")
        } else {
            ("Đang chờ đóng hàng", "amber")
        };
    }
    if last_completed_key.is_some_and(|key| key == "left_pickup" || key.starts_with("completed")) {
        return ("Đang giao hàng", "blue");
    }
    if is_trip_started {
        return ("Đang tới lấy hàng", "blue");
    }
    ("Chờ bắt đầu", "slate")
}

fn active_wait_for(label: &str, location: &str, started_at: Timestamp, now: Timestamp) -> PublicActiveWait {
    let elapsed_seconds = (now.as_second() - started_at.as_second()).max(0);
    let minutes = elapsed_seconds / 60;
    PublicActiveWait {
        label: label.to_owned(),
        location: location.to_owned(),
        location_name: location.to_owned(),
        started_at: iso_vn(started_at),
        started_at_display: format_vn(started_at, "%H:%M %d/%m"),
        elapsed_seconds,
        minutes,
        duration_text: format_duration(minutes),
    }
}

fn delivery_checkpoint_time(
    order_checkpoints: &[&TripCheckpoint],
    checkpoint_type: CheckpointType,
    stop_id: u64,
    allow_fallback: bool,
) -> Option<Timestamp> {
    let matched = order_checkpoints
        .iter()
        .find(|checkpoint| checkpoint.checkpoint_type == checkpoint_type && checkpoint.stop_id == Some(stop_id));
    if let Some(checkpoint) = matched {
        return Some(effective_time(checkpoint));
    }
    if allow_fallback {
        return order_checkpoints
            .iter()
            .find(|checkpoint| checkpoint.checkpoint_type == checkpoint_type && checkpoint.stop_id.is_none())
            .map(|checkpoint| effective_time(checkpoint));
    }
    None
}

fn is_public_checkpoint(checkpoint_type: CheckpointType) -> bool {
    matches!(
        checkpoint_type,
        CheckpointType::ArrivedPickup
            | CheckpointType::LeftPickup
            | CheckpointType::ArrivedDelivery
            | CheckpointType::Completed
            | CheckpointType::Cancelled
    )
}

fn effective_time(checkpoint: &TripCheckpoint) -> Timestamp {
    checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at)
}

fn minutes_between(from: Option<Timestamp>, to: Option<Timestamp>) -> Option<i64> {
    let (Some(from), Some(to)) = (from, to) else {
        return None;
    };
    let seconds = to.as_second() - from.as_second();
    if seconds < 0 {
        return None;
    }
    Some(seconds / 60)
}

fn format_duration(minutes: i64) -> String {
    if minutes < 1 {
        return "dưới 1 phút".to_owned();
    }
    let hours = minutes / 60;
    let remaining_minutes = minutes % 60;
    if hours == 0 {
        return format!("{remaining_minutes} phút");
    }
    if remaining_minutes > 0 {
        format!("{hours} giờ {remaining_minutes} phút")
    } else {
        format!("{hours} giờ")
    }
}

fn format_vn(at: Timestamp, format: &str) -> String {
    at.in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .format(format)
}

fn iso_vn(at: Timestamp) -> String {
    format_vn(at, "%Y-%m-%dT%H:%M:%S%:z")
}

async fn load_driver_names(driver_ids: &[u64]) -> laravel::Result<HashMap<u64, String>> {
    if driver_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let drivers = Driver::query().filter(Driver::id.is_in(driver_ids)).get().await?;
    let user_ids: Vec<u64> = drivers
        .iter()
        .map(|driver| driver.user_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let users: HashMap<u64, String> = if user_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&user_ids))
            .get()
            .await?
            .into_iter()
            .map(|user| (user.id, user.name))
            .collect()
    };

    let mut names = HashMap::with_capacity(drivers.len());
    for driver in drivers {
        if let Some(name) = users.get(&driver.user_id) {
            names.insert(driver.id, name.clone());
        }
    }

    Ok(names)
}

fn to_public_gps(pos: &VehiclePosition, now: Timestamp) -> PublicGpsPoint {
    let age_seconds = now.as_second() - pos.recorded_at.as_second();
    let is_stale = age_seconds > GPS_STALE_MINUTES * 60;

    PublicGpsPoint {
        lat: decimal_to_f64(&pos.lat).unwrap_or(DEFAULT_CENTER_HANOI.0),
        lng: decimal_to_f64(&pos.lng).unwrap_or(DEFAULT_CENTER_HANOI.1),
        speed: pos.speed.as_ref().and_then(decimal_to_f64),
        direction: pos.direction,
        address: pos.address.clone(),
        recorded_at: pos.recorded_at,
        is_stale,
    }
}

fn first_stop_coords(stops: &[PublicMapStop]) -> Option<(f64, f64)> {
    stops.iter().find_map(|stop| match (stop.lat, stop.lng) {
        (Some(lat), Some(lng)) => Some((lat, lng)),
        _ => None,
    })
}

fn decimal_to_f64(value: &Decimal) -> Option<f64> {
    value.to_string().parse::<f64>().ok()
}

fn normalize_plate(raw: &str) -> String {
    raw.chars()
        .filter(|ch| !matches!(ch, ' ' | '-' | '.' | '_'))
        .flat_map(char::to_lowercase)
        .collect()
}

fn escape_like(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        if matches!(ch, '!' | '%' | '_') {
            escaped.push('!');
        }
        escaped.push(ch);
    }

    escaped
}
