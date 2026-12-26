use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::ModelNotFound;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::{
    Driver, Location, RouteStop, StopKind, Trip, TripStatus, User, Vehicle, VehicleAvailability, VehiclePosition,
};

pub const GPS_STALE_MINUTES: i64 = 15;
pub const DEFAULT_CENTER_HANOI: (f64, f64) = (21.0285, 105.8542);

const MAX_LOOKUP_LIMIT: usize = 10;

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
    let raw_stops = match trip.order_id {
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

    let location_ids: Vec<u64> = raw_stops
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
    })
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
