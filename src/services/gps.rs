use laravel::errors::Status;
use laravel::http::client;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Deserialize;

use crate::config::tms::TmsConfig;
use crate::models::{
    CheckpointType, GeoCheckStatus, GeofenceType, Location, PositionSource, RouteStop, Trip, Vehicle, VehicleGpsLog,
    VehiclePosition,
};
use crate::support::geo;

const MOVEMENT_THRESHOLD_M: f64 = 30.0;
// ponytail: fixed GPS-tolerance ceiling, no business config exposes it; revisit if devices disagree more than this.
const VEHICLE_PROXIMITY_M: i32 = 150;

/// Thống kê một lượt đồng bộ GPS từ EUP.
#[derive(Debug)]
pub struct EupSyncSummary {
    pub vehicles_updated: usize,
    pub logs_inserted: usize,
}

/// Kết quả đối chiếu tọa độ điện thoại với vị trí xe EUP và địa điểm mốc.
#[derive(Debug)]
pub struct GeofenceOutcome {
    pub vehicle_distance_m: Option<i32>,
    pub vehicle_status: GeoCheckStatus,
    pub location_distance_m: Option<i32>,
    pub location_status: GeoCheckStatus,
}

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum GeofenceError {
    #[error("Vị trí ngoài phạm vi cho phép.")]
    #[status(422)]
    OutOfRange,
}

#[derive(Deserialize)]
struct EupDevice {
    plate_number: String,
    lat: Decimal,
    lng: Decimal,
    #[serde(default)]
    speed: Option<Decimal>,
    #[serde(default)]
    direction: Option<i16>,
    #[serde(default)]
    address: Option<String>,
    #[serde(default)]
    car_status: Option<i16>,
    #[serde(default)]
    idle_engine_since: Option<Timestamp>,
    recorded_at: Timestamp,
}

/// Lấy vị trí mới nhất từ EUP, cập nhật `vehicle_positions` và ghi `vehicle_gps_logs` khi xe di
/// chuyển >= 30 m.
pub async fn sync_eup_positions() -> laravel::Result<EupSyncSummary> {
    let config = laravel::config();
    let tms = config.section::<TmsConfig>();

    let devices: Vec<EupDevice> = client::base_url(&tms.eup_base_url)
        .token(&tms.eup_api_key)
        .timeout(10.seconds())
        .get("/positions")
        .accept_json()
        .ensure_successful()
        .await?
        .json()?;

    let mut vehicles_updated = 0;
    let mut logs_inserted = 0;

    for device in devices {
        let Some(vehicle) = Vehicle::query()
            .filter(Vehicle::plate_number.eq(&device.plate_number))
            .first()
            .await?
        else {
            continue;
        };

        let previous = VehiclePosition::query()
            .filter(VehiclePosition::vehicle_id.eq(vehicle.id))
            .first()
            .await?;
        let moved_m = previous
            .as_ref()
            .and_then(|position| geo::point(&position.lat, &position.lng))
            .zip(geo::point(&device.lat, &device.lng))
            .map(|(from, to)| geo::haversine_m(from, to));

        match previous {
            Some(mut position) => {
                update!(position {
                    lat: device.lat.clone(),
                    lng: device.lng.clone(),
                    speed: device.speed.clone(),
                    direction: device.direction,
                    address: device.address.clone(),
                    car_status: device.car_status,
                    idle_engine_since: device.idle_engine_since,
                    recorded_at: device.recorded_at,
                })
                .await?;
            }
            None => {
                create!(VehiclePosition {
                    vehicle_id: vehicle.id,
                    lat: device.lat.clone(),
                    lng: device.lng.clone(),
                    speed: device.speed.clone(),
                    direction: device.direction,
                    address: device.address.clone(),
                    car_status: device.car_status,
                    idle_engine_since: device.idle_engine_since,
                    recorded_at: device.recorded_at,
                    source: PositionSource::Eup,
                })
                .await?;
            }
        }
        vehicles_updated += 1;

        if moved_m.is_none_or(|distance| distance >= MOVEMENT_THRESHOLD_M) {
            create!(VehicleGpsLog {
                vehicle_id: vehicle.id,
                lat: device.lat,
                lng: device.lng,
                speed: device.speed,
                direction: device.direction,
                car_status: device.car_status,
                address: device.address,
                recorded_at: device.recorded_at,
            })
            .await?;
            logs_inserted += 1;
        }
    }

    Ok(EupSyncSummary {
        vehicles_updated,
        logs_inserted,
    })
}

/// Kiểm tra khoảng cách geofence cho một mốc hành trình (trả `Skipped` với `DriverSwap`).
pub async fn check_geofence(
    trip_id: u64,
    checkpoint_type: CheckpointType,
    stop_id: Option<u64>,
    lat: Option<Decimal>,
    lng: Option<Decimal>,
) -> laravel::Result<GeofenceOutcome> {
    if checkpoint_type == CheckpointType::DriverSwap {
        return Ok(GeofenceOutcome {
            vehicle_distance_m: None,
            vehicle_status: GeoCheckStatus::Skipped,
            location_distance_m: None,
            location_status: GeoCheckStatus::Skipped,
        });
    }

    let phone = lat
        .as_ref()
        .zip(lng.as_ref())
        .and_then(|(lat, lng)| geo::point(lat, lng));

    let trip = Trip::find_or_fail(trip_id).await?;
    let (vehicle_distance_m, vehicle_status) = check_vehicle_distance(trip.vehicle_id, phone).await?;
    let (location_distance_m, location_status) = check_location_distance(stop_id, phone).await?;

    let config = laravel::config();
    let tms = config.section::<TmsConfig>();
    if tms.enforce_geofence
        && (vehicle_status == GeoCheckStatus::OutOfRange || location_status == GeoCheckStatus::OutOfRange)
    {
        return Err(GeofenceError::OutOfRange.into());
    }

    Ok(GeofenceOutcome {
        vehicle_distance_m,
        vehicle_status,
        location_distance_m,
        location_status,
    })
}

async fn check_vehicle_distance(
    vehicle_id: u64,
    phone: Option<(f64, f64)>,
) -> laravel::Result<(Option<i32>, GeoCheckStatus)> {
    let Some(phone) = phone else {
        return Ok((None, GeoCheckStatus::Unverified));
    };

    let Some(position) = VehiclePosition::query()
        .filter(VehiclePosition::vehicle_id.eq(vehicle_id))
        .first()
        .await?
    else {
        return Ok((None, GeoCheckStatus::Unverified));
    };
    let Some(vehicle_point) = geo::point(&position.lat, &position.lng) else {
        return Ok((None, GeoCheckStatus::Unverified));
    };

    let distance_m = geo::haversine_m(phone, vehicle_point).round() as i32;
    let status = if distance_m <= VEHICLE_PROXIMITY_M {
        GeoCheckStatus::Valid
    } else {
        GeoCheckStatus::OutOfRange
    };

    Ok((Some(distance_m), status))
}

async fn check_location_distance(
    stop_id: Option<u64>,
    phone: Option<(f64, f64)>,
) -> laravel::Result<(Option<i32>, GeoCheckStatus)> {
    let Some(stop_id) = stop_id else {
        return Ok((None, GeoCheckStatus::Skipped));
    };
    let Some(phone) = phone else {
        return Ok((None, GeoCheckStatus::Unverified));
    };

    let stop = RouteStop::find_or_fail(stop_id).await?;
    let Some(location_id) = stop.location_id else {
        return Ok((None, GeoCheckStatus::Unverified));
    };
    let location = Location::find_or_fail(location_id).await?;

    let Some((distance_m, status)) = geofence_distance(&location, phone) else {
        return Ok((None, GeoCheckStatus::Unverified));
    };

    Ok((Some(distance_m), status))
}

fn geofence_distance(location: &Location, phone: (f64, f64)) -> Option<(i32, GeoCheckStatus)> {
    match location.geofence_type {
        GeofenceType::Circle => {
            let center = geo::point(location.lat.as_ref()?, location.lng.as_ref()?)?;
            let radius_m = location.geofence_radius_m?;
            let distance_m = geo::haversine_m(phone, center).round() as i32;
            let status = if distance_m <= radius_m {
                GeoCheckStatus::Valid
            } else {
                GeoCheckStatus::OutOfRange
            };

            Some((distance_m, status))
        }
        GeofenceType::Square => {
            let center = geo::point(location.lat.as_ref()?, location.lng.as_ref()?)?;
            let radius_m = location
                .geofence_square_side_m
                .map(|side| side / 2)
                .or(location.geofence_radius_m)?;
            let distance_m = geo::haversine_m(phone, center).round() as i32;
            let status = if distance_m <= radius_m {
                GeoCheckStatus::Valid
            } else {
                GeoCheckStatus::OutOfRange
            };

            Some((distance_m, status))
        }
        GeofenceType::Rectangle => {
            let south = location.geofence_south.as_ref()?.to_f64()?;
            let west = location.geofence_west.as_ref()?.to_f64()?;
            let north = location.geofence_north.as_ref()?.to_f64()?;
            let east = location.geofence_east.as_ref()?.to_f64()?;

            let clamped = (phone.0.clamp(south, north), phone.1.clamp(west, east));
            let distance_m = geo::haversine_m(phone, clamped).round() as i32;
            let status = if distance_m == 0 {
                GeoCheckStatus::Valid
            } else {
                GeoCheckStatus::OutOfRange
            };

            Some((distance_m, status))
        }
    }
}
