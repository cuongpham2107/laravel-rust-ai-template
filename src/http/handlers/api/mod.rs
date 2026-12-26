pub mod auth;
pub mod checkpoints;
pub mod downloads;
pub mod km_reports;
pub mod locations;
pub mod orders;
pub mod osrm;
pub mod overtime;
pub mod public_tracking;
pub mod public_vehicles;
pub mod shifts;
pub mod trips;
pub mod vehicles;

use laravel::http::UploadedFile;
use laravel::storage;

use crate::models::{Driver, Trip, TripCheckpoint, TripLeg, User};

pub(crate) async fn driver_profile(user: &User) -> laravel::Result<Driver> {
    Driver::query()
        .filter(Driver::user_id.eq(user.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort_with(403, "Tài khoản chưa có hồ sơ lái xe.").into())
}

pub(crate) async fn driver_profile_optional(user: &User) -> laravel::Result<Option<Driver>> {
    Driver::query()
        .filter(Driver::user_id.eq(user.id))
        .first()
        .await
}

/// Chuyến thuộc lái xe theo người đang chạy chuyến, chặng hoặc mốc đã ghi (gồm cả chuyến đã bàn giao).
pub(crate) async fn driver_owns_trip(trip: &Trip, driver_id: u64) -> laravel::Result<bool> {
    if trip.driver_id == Some(driver_id) {
        return Ok(true);
    }
    if TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .filter(TripLeg::driver_id.eq(driver_id))
        .exists()
        .await?
    {
        return Ok(true);
    }
    if TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .filter(TripCheckpoint::driver_id.eq(driver_id))
        .exists()
        .await?
    {
        return Ok(true);
    }

    Ok(false)
}

pub(crate) async fn store_photos(
    files: &[UploadedFile],
    directory: &str,
) -> laravel::Result<Vec<String>> {
    let mut paths = Vec::with_capacity(files.len());
    for file in files {
        match file.store(directory).await {
            Ok(path) => paths.push(path),
            Err(error) => {
                delete_paths(&paths).await;
                return Err(error);
            }
        }
    }
    Ok(paths)
}

pub(crate) async fn delete_paths(paths: &[String]) {
    for path in paths {
        let _ = storage::delete(path).await;
    }
}

pub(crate) async fn trips_for_driver(driver_id: u64) -> laravel::Result<Vec<Trip>> {
    let mut trips = Trip::query()
        .filter(Trip::driver_id.eq(driver_id))
        .get()
        .await?;
    let leg_trip_ids: Vec<u64> = TripLeg::query()
        .filter(TripLeg::driver_id.eq(driver_id))
        .get()
        .await?
        .into_iter()
        .map(|leg| leg.trip_id)
        .collect();
    if !leg_trip_ids.is_empty() {
        let seen: std::collections::HashSet<u64> = trips.iter().map(|trip| trip.id).collect();
        for trip in Trip::query().filter(Trip::id.is_in(&leg_trip_ids)).get().await? {
            if !seen.contains(&trip.id) {
                trips.push(trip);
            }
        }
    }
    Ok(trips)
}
