use std::collections::{HashMap, HashSet};

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::admin::pages::reports::require_permission;
use crate::config::tms::TmsConfig;
use crate::models::{
    Driver, Location, RouteStop, Trip, TripStatus, User, Vehicle, VehicleAvailability, VehicleOwnership,
    VehiclePosition, VehicleType,
};
use crate::services::public_tracking::{GPS_STALE_MINUTES, PublicGpsPoint, build_trip_map};

/// Thống kê nhanh hiển thị trên hàng thẻ `GoogleMapStatsOverview` và cho bộ lọc đội xe.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct GoogleMapStats {
    pub moving_vehicles: usize,
    pub stopped_vehicles: usize,
    pub stale_gps_vehicles: usize,
    pub active_trips: usize,
    pub total_vehicles: usize,
    pub running_count: usize,
    pub available_count: usize,
    pub maintenance_count: usize,
    pub off_count: usize,
}

pub type GoogleMapStatsOverview = GoogleMapStats;

/// Bộ lọc đội xe cho màn hình theo dõi: mặc định chỉ xe công ty.
#[laravel::query]
pub struct MapQuery {
    pub ownership: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OwnershipScope {
    Company,
    Rent,
    All,
}

impl OwnershipScope {
    fn parse(raw: Option<&str>) -> Self {
        match raw.map(str::trim) {
            Some("all") => Self::All,
            Some("rent") => Self::Rent,
            _ => Self::Company,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Company => "company",
            Self::Rent => "rent",
            Self::All => "all",
        }
    }

    fn includes(self, ownership: VehicleOwnership) -> bool {
        match self {
            Self::Company => ownership == VehicleOwnership::Company,
            Self::Rent => ownership == VehicleOwnership::Rent,
            Self::All => true,
        }
    }
}

/// Một xe trên bản đồ theo dõi kèm lái xe, chuyến đang chạy, lộ trình và GPS mới nhất.
#[derive(Clone, Debug, Serialize)]
pub struct MapVehicleCard {
    pub vehicle_id: u64,
    pub plate_number: String,
    pub vehicle_type: &'static str,
    pub ownership: &'static str,
    pub availability: VehicleAvailability,
    pub driver_name: Option<String>,
    pub driver_phone: Option<String>,
    pub current_trip_status: Option<TripStatus>,
    pub trip_code: Option<String>,
    pub route_summary: Option<String>,
    pub speed: Option<f64>,
    pub address: Option<String>,
    pub last_gps_update: Option<Timestamp>,
    pub position: Option<PublicGpsPoint>,
    pub is_stale: bool,
}

fn vehicle_type_label(vehicle_type: VehicleType) -> &'static str {
    match vehicle_type {
        VehicleType::Normal => "Xe thường",
        VehicleType::Cold => "Xe lạnh",
        VehicleType::AntiVibration => "Chống rung",
        VehicleType::Container => "Container",
        VehicleType::Flatbed => "Xe sàn",
        VehicleType::BatWing => "Cánh dơi",
        VehicleType::AviationSecurity => "An ninh hàng không",
        VehicleType::Other => "Khác",
    }
}

fn ownership_key(ownership: VehicleOwnership) -> &'static str {
    match ownership {
        VehicleOwnership::Company => "company",
        VehicleOwnership::Rent => "rent",
    }
}

fn decimal_to_f64(value: &Decimal) -> Option<f64> {
    value.to_string().parse::<f64>().ok()
}

fn to_gps_point(position: &VehiclePosition, now: Timestamp) -> PublicGpsPoint {
    let age_seconds = now.as_second() - position.recorded_at.as_second();
    let is_stale = age_seconds > GPS_STALE_MINUTES * 60;
    PublicGpsPoint {
        lat: decimal_to_f64(&position.lat).unwrap_or(crate::services::public_tracking::DEFAULT_CENTER_HANOI.0),
        lng: decimal_to_f64(&position.lng).unwrap_or(crate::services::public_tracking::DEFAULT_CENTER_HANOI.1),
        speed: position.speed.as_ref().and_then(decimal_to_f64),
        direction: position.direction,
        address: position.address.clone(),
        recorded_at: position.recorded_at,
        is_stale,
    }
}

fn fleet_stats(vehicles: &[MapVehicleCard]) -> GoogleMapStats {
    let total = vehicles.len();
    let running_count = vehicles
        .iter()
        .filter(|vehicle| vehicle.current_trip_status.is_some())
        .count();
    let available_count = vehicles
        .iter()
        .filter(|vehicle| {
            vehicle.current_trip_status.is_none() && vehicle.availability == VehicleAvailability::Available
        })
        .count();
    let maintenance_count = vehicles
        .iter()
        .filter(|vehicle| {
            vehicle.current_trip_status.is_none() && vehicle.availability == VehicleAvailability::Maintenance
        })
        .count();
    let off_count = vehicles
        .iter()
        .filter(|vehicle| vehicle.current_trip_status.is_none() && vehicle.availability == VehicleAvailability::Off)
        .count();
    let stale_gps_vehicles = vehicles.iter().filter(|vehicle| vehicle.is_stale).count();
    let moving_vehicles = vehicles
        .iter()
        .filter(|vehicle| {
            vehicle.current_trip_status.is_some()
                || vehicle.position.as_ref().is_some_and(|position| !position.is_stale)
        })
        .count();

    GoogleMapStats {
        moving_vehicles,
        stopped_vehicles: total.saturating_sub(moving_vehicles),
        stale_gps_vehicles,
        active_trips: running_count,
        total_vehicles: total,
        running_count,
        available_count,
        maintenance_count,
        off_count,
    }
}

async fn load_route_summaries(trips: &[Trip]) -> laravel::Result<HashMap<u64, String>> {
    let order_ids: Vec<u64> = trips.iter().filter_map(|trip| trip.order_id).collect();
    let trip_ids: Vec<u64> = trips
        .iter()
        .filter(|trip| trip.order_id.is_none())
        .map(|trip| trip.id)
        .collect();
    if order_ids.is_empty() && trip_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let mut stops = Vec::new();
    if !order_ids.is_empty() {
        stops.extend(
            RouteStop::query()
                .filter(RouteStop::order_id.is_in(&order_ids))
                .order_by(RouteStop::sequence.asc())
                .order_by(RouteStop::id.asc())
                .get()
                .await?,
        );
    }
    if !trip_ids.is_empty() {
        stops.extend(
            RouteStop::query()
                .filter(RouteStop::trip_id.is_in(&trip_ids))
                .order_by(RouteStop::sequence.asc())
                .order_by(RouteStop::id.asc())
                .get()
                .await?,
        );
    }

    let location_ids: Vec<u64> = stops
        .iter()
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    let locations: HashMap<u64, String> = if location_ids.is_empty() {
        HashMap::new()
    } else {
        Location::query()
            .filter(Location::id.is_in(&location_ids))
            .get()
            .await?
            .into_iter()
            .map(|location| {
                (
                    location.id,
                    crate::admin::resources::helpers::location_code_label(&location),
                )
            })
            .collect()
    };

    let mut by_order: HashMap<u64, Vec<String>> = HashMap::new();
    let mut by_trip: HashMap<u64, Vec<String>> = HashMap::new();
    for stop in stops {
        let label = stop
            .location_id
            .and_then(|id| locations.get(&id).cloned())
            .or_else(|| stop.address.clone())
            .unwrap_or_default();
        if label.trim().is_empty() {
            continue;
        }
        if let Some(order_id) = stop.order_id {
            by_order.entry(order_id).or_default().push(label);
        } else if let Some(trip_id) = stop.trip_id {
            by_trip.entry(trip_id).or_default().push(label);
        }
    }

    let mut summaries = HashMap::new();
    for trip in trips {
        let labels = trip
            .order_id
            .and_then(|order_id| by_order.get(&order_id))
            .or_else(|| by_trip.get(&trip.id));
        if let Some(labels) = labels {
            let mut unique: Vec<&str> = Vec::new();
            for label in labels {
                if unique.last().copied() != Some(label.as_str()) {
                    unique.push(label.as_str());
                }
            }
            if !unique.is_empty() {
                summaries.insert(trip.id, unique.join(" → "));
            }
        }
    }
    Ok(summaries)
}

async fn load_map_vehicles(scope: OwnershipScope) -> laravel::Result<Vec<MapVehicleCard>> {
    let vehicles: Vec<Vehicle> = Vehicle::query()
        .filter(Vehicle::is_not_deleted() & Vehicle::is_active.eq(true))
        .order_by(Vehicle::plate_number.asc())
        .order_by(Vehicle::id.asc())
        .get()
        .await?
        .into_iter()
        .filter(|vehicle| scope.includes(vehicle.ownership))
        .collect();
    if vehicles.is_empty() {
        return Ok(Vec::new());
    }
    let vehicle_ids: Vec<u64> = vehicles.iter().map(|vehicle| vehicle.id).collect();

    let positions: HashMap<u64, VehiclePosition> = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.is_in(&vehicle_ids))
        .get()
        .await?
        .into_iter()
        .map(|position| (position.vehicle_id, position))
        .collect();

    let running_trips = Trip::query()
        .filter(
            Trip::vehicle_id.is_in(&vehicle_ids)
                & Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]),
        )
        .get()
        .await?;
    let trip_by_vehicle: HashMap<u64, Trip> = running_trips
        .iter()
        .map(|trip| (trip.vehicle_id, trip.clone()))
        .collect();
    let route_summaries = load_route_summaries(&running_trips).await?;

    let drivers = Driver::query().with(Driver::user).get().await?;
    let mut driver_by_id: HashMap<u64, (String, Option<String>)> = HashMap::new();
    let mut driver_by_vehicle: HashMap<u64, (String, Option<String>)> = HashMap::new();
    for driver in drivers {
        let entry = (driver.user.name.clone(), driver.user.phone.clone());
        driver_by_id.insert(driver.id, entry.clone());
        if let Some(vehicle_id) = driver.vehicle_id {
            driver_by_vehicle.entry(vehicle_id).or_insert(entry);
        }
    }

    let now = laravel::now().timestamp();
    let mut cards = Vec::with_capacity(vehicles.len());
    for vehicle in &vehicles {
        let trip = trip_by_vehicle.get(&vehicle.id);
        let driver = trip
            .and_then(|active| active.driver_id)
            .and_then(|driver_id| driver_by_id.get(&driver_id))
            .or_else(|| driver_by_vehicle.get(&vehicle.id));
        let driver_name = driver
            .map(|(name, _)| name.clone())
            .or_else(|| trip.and_then(|active| active.external_driver_name.clone()));
        let driver_phone = driver.and_then(|(_, phone)| phone.clone());
        let position = positions.get(&vehicle.id).map(|pos| to_gps_point(pos, now));
        let is_stale = position.as_ref().is_some_and(|point| point.is_stale);

        cards.push(MapVehicleCard {
            vehicle_id: vehicle.id,
            plate_number: vehicle.plate_number.clone(),
            vehicle_type: vehicle_type_label(vehicle.vehicle_type),
            ownership: ownership_key(vehicle.ownership),
            availability: vehicle.availability,
            driver_name,
            driver_phone,
            current_trip_status: trip.map(|active| active.status),
            trip_code: trip.map(|active| active.trip_code.clone()),
            route_summary: trip.and_then(|active| route_summaries.get(&active.id).cloned()),
            speed: position.as_ref().and_then(|point| point.speed),
            address: position.as_ref().and_then(|point| point.address.clone()),
            last_gps_update: position.as_ref().map(|point| point.recorded_at),
            position,
            is_stale,
        });
    }
    Ok(cards)
}

pub fn routes(route: &mut Router) {
    route.get("/google-map-tracking", show);
    route.get("/google-map-tracking/positions", positions);
    route.get("/google-map-tracking/route/{vehicle}", route_geometry);
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<MapQuery>) -> laravel::Result<Page> {
    require_permission(&user, "View:GoogleMapTracking").await?;
    let scope = OwnershipScope::parse(query.ownership.as_deref());
    let vehicles = load_map_vehicles(scope).await?;
    let stats = fleet_stats(&vehicles);

    Ok(inertia::render(
        "Admin/GoogleMapTracking",
        props! {
            vehicles => vehicles,
            stats => stats,
            fleet_scope => scope.key(),
            positionsUrl => format!("/admin/google-map-tracking/positions?ownership={}", scope.key()),
            routeUrlBase => "/admin/google-map-tracking/route",
        },
    ))
}

pub async fn positions(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<MapQuery>,
) -> laravel::Result<Json<serde_json::Value>> {
    require_permission(&user, "View:GoogleMapTracking").await?;
    let scope = OwnershipScope::parse(query.ownership.as_deref());
    let vehicles = load_map_vehicles(scope).await?;
    let stats = fleet_stats(&vehicles);

    Ok(Json(json!({
        "vehicles": vehicles,
        "stats": stats,
        "fleet_scope": scope.key(),
    })))
}

#[derive(Deserialize)]
struct OsrmRouteResponse {
    routes: Vec<OsrmRoute>,
}

#[derive(Deserialize)]
struct OsrmRoute {
    geometry: OsrmGeometry,
}

#[derive(Deserialize)]
struct OsrmGeometry {
    #[serde(default)]
    coordinates: Vec<(f64, f64)>,
}

#[derive(Serialize)]
pub struct RouteGeometry {
    coordinates: Vec<(f64, f64)>,
}

pub async fn route_geometry(
    Authenticated(user): Authenticated<User>,
    vehicle: Vehicle,
) -> laravel::Result<Json<RouteGeometry>> {
    require_permission(&user, "View:GoogleMapTracking").await?;
    let Some(trip) = Trip::query()
        .filter(
            Trip::vehicle_id.eq(vehicle.id)
                & Trip::status.is_in([TripStatus::Started, TripStatus::Delivering, TripStatus::Delivered]),
        )
        .order_by(Trip::id.desc())
        .first()
        .await?
    else {
        return Ok(Json(RouteGeometry {
            coordinates: Vec::new(),
        }));
    };
    let map = build_trip_map(trip.id).await?;
    let coordinates: Vec<(f64, f64)> = map.stops.iter().filter_map(|stop| stop.lat.zip(stop.lng)).collect();

    let empty = RouteGeometry {
        coordinates: Vec::new(),
    };
    let (Some(first), Some(last)) = (coordinates.first(), coordinates.last()) else {
        return Ok(Json(empty));
    };
    if coordinates.len() < 2 {
        return Ok(Json(empty));
    }

    let config = laravel::config();
    let tms = config.section::<TmsConfig>();
    let path = format!("/route/v1/driving/{},{};{},{}", first.1, first.0, last.1, last.0);
    let response: Option<OsrmRouteResponse> = laravel::http::client::base_url(&tms.osrm_base_url)
        .timeout(5.seconds())
        .get(path)
        .query([("overview", "full"), ("geometries", "geojson")])
        .ensure_successful()
        .await
        .ok()
        .map(|response| response.json())
        .transpose()
        .ok()
        .flatten();

    let points = response
        .and_then(|response| response.routes.into_iter().next())
        .map(|route| {
            route
                .geometry
                .coordinates
                .into_iter()
                .map(|(lng, lat)| (lat, lng))
                .collect()
        })
        .unwrap_or_default();

    Ok(Json(RouteGeometry { coordinates: points }))
}
