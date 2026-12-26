use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Driver, Trip, TripLeg, TripStatus};

const MIN_NORMAL_COMPLETION_MINUTES: i64 = 5;
const MAX_NORMAL_COMPLETION_MINUTES: i64 = 720;

/// Một dòng tổng hợp km trong kỳ của một lái xe, cộng trực tiếp từ `trip_legs`.
pub struct DriverKmRow {
    pub driver_id: u64,
    pub driver_name: String,
    pub loaded_km: Decimal,
    pub empty_km: Decimal,
    pub trip_count: usize,
    pub anomalous_trip_count: usize,
}

/// Một chuyến trong kỳ báo cáo km tháng của lái xe, dùng để mở modal dòng thời gian.
pub struct DriverTripSummary {
    pub trip_id: u64,
    pub trip_code: String,
    pub driver_id: Option<u64>,
    pub driver_name: String,
    pub plate_number: String,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub status: TripStatus,
    pub loaded_km: Decimal,
    pub empty_km: Decimal,
}

struct Accumulator {
    driver_name: String,
    loaded_km: Decimal,
    empty_km: Decimal,
    trip_ids: BTreeMap<u64, bool>,
}

/// Tổng hợp km theo lái xe trong khoảng ngày `[from, to]` giờ Việt Nam, cộng từ `trip_legs` của mọi
/// chuyến đã kết thúc (hoàn thành hoặc hủy đã chạy) để khớp báo cáo xe; bỏ qua chặng của xe thuê ngoài.
pub async fn driver_monthly_km(from: Date, to: Date) -> laravel::Result<Vec<DriverKmRow>> {
    let (from_ts, to_ts) = super::vn_date_bounds(from, to);

    let trips = Trip::query()
        .filter(
            (Trip::completed_at.ge(from_ts) & Trip::completed_at.lt(to_ts))
                | (Trip::cancelled_at.ge(from_ts) & Trip::cancelled_at.lt(to_ts)),
        )
        .get()
        .await?;
    if trips.is_empty() {
        return Ok(Vec::new());
    }

    let anomalous_trip_ids: BTreeMap<u64, bool> = trips
        .iter()
        .map(|trip| (trip.id, is_abnormal_completion(trip)))
        .collect();
    let trip_ids: Vec<u64> = trips.iter().map(|trip| trip.id).collect();

    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.is_in(&trip_ids) & TripLeg::driver_id.is_not_null())
        .with(TripLeg::driver.with(crate::models::Driver::user))
        .get()
        .await?;

    let mut accumulators: BTreeMap<u64, Accumulator> = BTreeMap::new();
    for leg in &legs {
        let Some(driver_id) = leg.driver_id else {
            continue;
        };
        let driver_name = leg
            .driver
            .as_ref()
            .map(|driver| driver.user.name.clone())
            .unwrap_or_default();

        let accumulator = accumulators.entry(driver_id).or_insert_with(|| Accumulator {
            driver_name,
            loaded_km: Decimal::from(0),
            empty_km: Decimal::from(0),
            trip_ids: BTreeMap::new(),
        });
        accumulator.loaded_km += &leg.loaded_km;
        accumulator.empty_km += &leg.empty_km;
        let is_anomalous = anomalous_trip_ids.get(&leg.trip_id).copied().unwrap_or(false);
        accumulator.trip_ids.insert(leg.trip_id, is_anomalous);
    }

    Ok(accumulators
        .into_iter()
        .map(|(driver_id, accumulator)| DriverKmRow {
            driver_id,
            driver_name: accumulator.driver_name,
            loaded_km: accumulator.loaded_km,
            empty_km: accumulator.empty_km,
            trip_count: accumulator.trip_ids.len(),
            anomalous_trip_count: accumulator.trip_ids.values().filter(|&&anomalous| anomalous).count(),
        })
        .collect())
}

/// Danh sách chuyến trong kỳ của báo cáo km tháng lái xe để mở modal dòng thời gian.
pub async fn driver_monthly_trips(from: Date, to: Date) -> laravel::Result<Vec<DriverTripSummary>> {
    let (from_ts, to_ts) = super::vn_date_bounds(from, to);
    let trips = Trip::query()
        .filter(
            (Trip::completed_at.ge(from_ts) & Trip::completed_at.lt(to_ts))
                | (Trip::cancelled_at.ge(from_ts) & Trip::cancelled_at.lt(to_ts)),
        )
        .with((Trip::vehicle, Trip::driver.with(Driver::user)))
        .oldest(Trip::started_at)
        .get()
        .await?;
    if trips.is_empty() {
        return Ok(Vec::new());
    }

    let trip_ids: Vec<u64> = trips.iter().map(|trip| trip.id).collect();
    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.is_in(&trip_ids))
        .with(TripLeg::driver.with(Driver::user))
        .get()
        .await?;
    let mut totals: BTreeMap<u64, (Decimal, Decimal)> = BTreeMap::new();
    let mut leg_driver: BTreeMap<u64, (Option<u64>, String)> = BTreeMap::new();
    for leg in &legs {
        let entry = totals
            .entry(leg.trip_id)
            .or_insert_with(|| (Decimal::from(0), Decimal::from(0)));
        entry.0 += &leg.loaded_km;
        entry.1 += &leg.empty_km;
        if leg.driver_id.is_some() {
            leg_driver.entry(leg.trip_id).or_insert_with(|| {
                (
                    leg.driver_id,
                    leg.driver
                        .as_ref()
                        .map(|driver| driver.user.name.clone())
                        .unwrap_or_default(),
                )
            });
        }
    }

    let mut rows = Vec::with_capacity(trips.len());
    for trip in trips {
        let (loaded_km, empty_km) = totals
            .remove(&trip.id)
            .unwrap_or_else(|| (Decimal::from(0), Decimal::from(0)));
        let trip_driver = trip
            .driver
            .as_ref()
            .map(|driver| (Some(driver.id), driver.user.name.clone()));
        let (driver_id, driver_name) = match trip_driver {
            Some(driver) => driver,
            None => leg_driver.remove(&trip.id).unwrap_or((None, String::new())),
        };
        let plate_number = trip
            .vehicle
            .try_loaded()
            .map(|vehicle| vehicle.plate_number.clone())
            .unwrap_or_default();
        rows.push(DriverTripSummary {
            trip_id: trip.id,
            trip_code: trip.trip_code,
            driver_id,
            driver_name,
            plate_number,
            started_at: trip.started_at,
            completed_at: trip.completed_at,
            status: trip.status,
            loaded_km,
            empty_km,
        });
    }

    Ok(rows)
}

fn is_abnormal_completion(trip: &Trip) -> bool {
    let (Some(started_at), Some(completed_at)) = (trip.started_at, trip.completed_at) else {
        return false;
    };
    let minutes = (completed_at.as_second() - started_at.as_second()) / 60;

    !(MIN_NORMAL_COMPLETION_MINUTES..=MAX_NORMAL_COMPLETION_MINUTES).contains(&minutes)
}
