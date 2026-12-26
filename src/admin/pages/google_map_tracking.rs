use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::admin::pages::reports::require_permission;
use crate::config::tms::TmsConfig;
use crate::models::{Trip, TripStatus, User, Vehicle};
use crate::services::public_tracking::{build_trip_map, fleet_vehicles};

/// Thống kê nhanh hiển thị trên hàng thẻ `GoogleMapStatsOverview`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct GoogleMapStats {
    pub moving_vehicles: usize,
    pub stopped_vehicles: usize,
    pub stale_gps_vehicles: usize,
    pub active_trips: usize,
}

pub type GoogleMapStatsOverview = GoogleMapStats;

fn fleet_stats(vehicles: &[crate::services::public_tracking::PublicVehicleCard]) -> GoogleMapStats {
    let active_trips = vehicles
        .iter()
        .filter(|vehicle| vehicle.current_trip_status.is_some())
        .count();
    let moving_vehicles = vehicles
        .iter()
        .filter(|vehicle| vehicle.current_trip_status.is_some() || (vehicle.position.is_some() && !vehicle.is_stale))
        .count();
    let stale_gps_vehicles = vehicles.iter().filter(|vehicle| vehicle.is_stale).count();
    let stopped_vehicles = vehicles.len().saturating_sub(moving_vehicles);

    GoogleMapStats {
        moving_vehicles,
        stopped_vehicles,
        stale_gps_vehicles,
        active_trips,
    }
}

pub fn routes(route: &mut Router) {
    route.get("/google-map-tracking", show);
    route.get("/google-map-tracking/positions", positions);
    route.get("/google-map-tracking/route/{vehicle}", route_geometry);
}

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    require_permission(&user, "View:GoogleMapTracking").await?;
    let vehicles = fleet_vehicles().await?;
    let stats = fleet_stats(&vehicles);

    Ok(inertia::render(
        "Admin/GoogleMapTracking",
        props! {
            vehicles => vehicles,
            stats => stats,
            positionsUrl => "/admin/google-map-tracking/positions",
            routeUrlBase => "/admin/google-map-tracking/route",
        },
    ))
}

pub async fn positions(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<serde_json::Value>> {
    require_permission(&user, "View:GoogleMapTracking").await?;
    let vehicles = fleet_vehicles().await?;
    let stats = fleet_stats(&vehicles);

    Ok(Json(json!({ "vehicles": vehicles, "stats": stats })))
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
