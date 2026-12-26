use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::admin::pages::reports::{ReportQuery, month_range, period, require_permission};
use crate::models::{CheckpointType, Driver, RouteStop, Trip, TripCheckpoint, TripLeg, TripStatus, User};
use crate::services::exports::export_driver_monthly_km_xlsx;
use crate::services::reports::{driver_monthly_km, driver_monthly_trips};

#[derive(Serialize)]
struct DriverKmRow {
    driver_id: u64,
    driver_name: String,
    loaded_km: f64,
    empty_km: f64,
    total_km: f64,
    trip_count: usize,
    anomalous_trip_count: usize,
}

#[derive(Serialize)]
struct DriverTripRow {
    trip_id: u64,
    trip_code: String,
    driver_id: Option<u64>,
    driver_name: String,
    plate_number: String,
    started_at: Option<Timestamp>,
    completed_at: Option<Timestamp>,
    status: TripStatus,
    loaded_km: f64,
    empty_km: f64,
    total_km: f64,
}

#[derive(Serialize)]
pub struct TimelineCheckpointRow {
    pub id: u64,
    pub checkpoint_type: CheckpointType,
    pub label: &'static str,
    pub occurred_at: Timestamp,
    pub adjusted_at: Option<Timestamp>,
    pub km_reading: Option<f64>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub stop_name: Option<String>,
    pub photos: Vec<String>,
}

#[derive(Serialize)]
pub struct TimelineLegRow {
    pub sequence: i16,
    pub driver_name: String,
    pub loaded_km: f64,
    pub empty_km: f64,
    pub started_at: Option<Timestamp>,
    pub ended_at: Option<Timestamp>,
}

#[derive(Serialize)]
pub struct TripTimeline {
    pub trip_id: u64,
    pub trip_code: String,
    pub status: TripStatus,
    pub plate_number: String,
    pub driver_name: String,
    pub started_at: Option<Timestamp>,
    pub completed_at: Option<Timestamp>,
    pub loaded_km: f64,
    pub empty_km: f64,
    pub total_km: f64,
    pub checkpoints: Vec<TimelineCheckpointRow>,
    pub legs: Vec<TimelineLegRow>,
}

fn checkpoint_label(checkpoint_type: CheckpointType) -> &'static str {
    match checkpoint_type {
        CheckpointType::Started => "Bắt đầu",
        CheckpointType::ArrivedPickup => "Đến điểm lấy",
        CheckpointType::LeftPickup => "Rời điểm lấy",
        CheckpointType::ArrivedDelivery => "Đến điểm giao",
        CheckpointType::Completed => "Hoàn thành",
        CheckpointType::DriverSwap => "Đổi lái",
        CheckpointType::End => "Kết thúc",
        CheckpointType::Cancelled => "Hủy",
    }
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    let (year, month) = period(query.year, query.month);
    let (from, to) = month_range(year, month);

    let rows: Vec<DriverKmRow> = driver_monthly_km(from, to)
        .await?
        .into_iter()
        .map(|row| {
            let loaded = row.loaded_km.to_f64().unwrap_or(0.0);
            let empty = row.empty_km.to_f64().unwrap_or(0.0);
            DriverKmRow {
                driver_id: row.driver_id,
                driver_name: row.driver_name,
                loaded_km: loaded,
                empty_km: empty,
                total_km: loaded + empty,
                trip_count: row.trip_count,
                anomalous_trip_count: row.anomalous_trip_count,
            }
        })
        .collect();

    let trips: Vec<DriverTripRow> = driver_monthly_trips(from, to)
        .await?
        .into_iter()
        .map(|trip| {
            let loaded_km = trip.loaded_km.to_f64().unwrap_or(0.0);
            let empty_km = trip.empty_km.to_f64().unwrap_or(0.0);
            DriverTripRow {
                trip_id: trip.trip_id,
                trip_code: trip.trip_code,
                driver_id: trip.driver_id,
                driver_name: trip.driver_name,
                plate_number: trip.plate_number,
                started_at: trip.started_at,
                completed_at: trip.completed_at,
                status: trip.status,
                loaded_km,
                empty_km,
                total_km: loaded_km + empty_km,
            }
        })
        .collect();

    Ok(inertia::render(
        "Admin/DriverMonthlyKmReport",
        props! {
            year => year,
            month => month,
            from => from.to_string(),
            to => to.to_string(),
            rows => rows,
            trips => trips,
            exportUrl => format!("/admin/driver-monthly-km-reports/export?year={year}&month={month}"),
        },
    ))
}

/// API trả dữ liệu dòng thời gian của một chuyến để modal `openTripTimeline` hiển thị.
pub async fn timeline(Authenticated(user): Authenticated<User>, trip: Trip) -> laravel::Result<Json<TripTimeline>> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    let trip = Trip::query()
        .with((Trip::vehicle, Trip::driver.with(Driver::user)))
        .find_or_fail(trip.id)
        .await?;

    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.eq(trip.id))
        .with((TripCheckpoint::photos, TripCheckpoint::stop.with(RouteStop::location)))
        .oldest(TripCheckpoint::occurred_at)
        .order_by(TripCheckpoint::id.asc())
        .get()
        .await?;
    let legs = TripLeg::query()
        .filter(TripLeg::trip_id.eq(trip.id))
        .with(TripLeg::driver.with(Driver::user))
        .oldest(TripLeg::sequence)
        .get()
        .await?;

    let mut loaded = Decimal::from(0);
    let mut empty = Decimal::from(0);
    let leg_rows: Vec<TimelineLegRow> = legs
        .iter()
        .map(|leg| {
            loaded += &leg.loaded_km;
            empty += &leg.empty_km;
            TimelineLegRow {
                sequence: leg.sequence,
                driver_name: leg
                    .driver
                    .as_ref()
                    .map(|driver| driver.user.name.clone())
                    .unwrap_or_default(),
                loaded_km: leg.loaded_km.to_f64().unwrap_or(0.0),
                empty_km: leg.empty_km.to_f64().unwrap_or(0.0),
                started_at: leg.started_at,
                ended_at: leg.ended_at,
            }
        })
        .collect();

    let checkpoint_rows: Vec<TimelineCheckpointRow> = checkpoints
        .into_iter()
        .map(|checkpoint| {
            let stop_name = checkpoint.stop.as_ref().and_then(|stop| {
                stop.location
                    .as_ref()
                    .map(|location| location.name.clone())
                    .or_else(|| stop.address.clone())
            });
            TimelineCheckpointRow {
                id: checkpoint.id,
                checkpoint_type: checkpoint.checkpoint_type,
                label: checkpoint_label(checkpoint.checkpoint_type),
                occurred_at: checkpoint.occurred_at,
                adjusted_at: checkpoint.adjusted_at,
                km_reading: checkpoint.km_reading.and_then(|km| km.to_f64()),
                lat: checkpoint.gps_lat.and_then(|value| value.to_f64()),
                lng: checkpoint.gps_lng.and_then(|value| value.to_f64()),
                stop_name,
                photos: checkpoint
                    .photos
                    .into_iter()
                    .map(|photo| photo.photo_path.clone())
                    .collect(),
            }
        })
        .collect();

    let loaded_km = loaded.to_f64().unwrap_or(0.0);
    let empty_km = empty.to_f64().unwrap_or(0.0);
    let plate_number = trip
        .vehicle
        .try_loaded()
        .map(|vehicle| vehicle.plate_number.clone())
        .unwrap_or_default();
    let driver_name = trip
        .driver
        .as_ref()
        .map(|driver| driver.user.name.clone())
        .or_else(|| trip.external_driver_name.clone())
        .unwrap_or_default();

    Ok(Json(TripTimeline {
        trip_id: trip.id,
        trip_code: trip.trip_code,
        status: trip.status,
        plate_number,
        driver_name,
        started_at: trip.started_at,
        completed_at: trip.completed_at,
        loaded_km,
        empty_km,
        total_km: loaded_km + empty_km,
        checkpoints: checkpoint_rows,
        legs: leg_rows,
    }))
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Download> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    let (year, month) = period(query.year, query.month);
    let (from, to) = month_range(year, month);
    let bytes = export_driver_monthly_km_xlsx(from, to).await?;

    Ok(Download::new(format!("km-lai-xe-{year}-{month}.xlsx"), bytes))
}
