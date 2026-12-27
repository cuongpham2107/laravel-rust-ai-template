use laravel::auth::Authenticated;
use laravel::http::{Download, Json, Response};
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::admin::pages::reports::{ReportQuery, month_range, period, require_permission};
use crate::config::tms::TmsConfig;
use crate::jobs::exports::{
    ExportDriverMonthlyKmExcelJob, ExportDriverMonthlyKmRequest, driver_km_export_request_path,
};
use crate::models::{CheckpointType, Driver, RouteStop, Trip, TripCheckpoint, TripLeg, TripStatus, User};
use crate::services::exports::export_driver_monthly_km_xlsx_filtered;
use crate::services::reports::{driver_monthly_km_filtered, driver_monthly_trips_page};
use crate::support::tracking_url::sign_export_url;

const EXPORT_DIRECTORY: &str = "exports/trip-excel";

#[derive(Serialize)]
struct QueuedExportResponse {
    export_id: String,
    status: &'static str,
    status_url: String,
    message: &'static str,
}

#[derive(Serialize)]
pub struct ExportStatusResponse {
    export_id: String,
    status: &'static str,
    download_url: Option<String>,
    filename: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct ExportMetadata {
    user_id: u64,
    filename: String,
}

#[derive(Serialize)]
struct DriverKmRow {
    driver_id: u64,
    driver_name: String,
    employee_code: Option<String>,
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
    let plate = query.plate.as_deref().map(str::trim).filter(|value| !value.is_empty());

    let rows: Vec<DriverKmRow> = driver_monthly_km_filtered(from, to, plate)
        .await?
        .into_iter()
        .map(|row| {
            let loaded = row.loaded_km.to_f64().unwrap_or(0.0);
            let empty = row.empty_km.to_f64().unwrap_or(0.0);
            DriverKmRow {
                driver_id: row.driver_id,
                driver_name: row.driver_name,
                employee_code: row.employee_code,
                loaded_km: loaded,
                empty_km: empty,
                total_km: loaded + empty,
                trip_count: row.trip_count,
                anomalous_trip_count: row.anomalous_trip_count,
            }
        })
        .collect();

    let trip_page =
        driver_monthly_trips_page(from, to, plate, query.page.unwrap_or(1), query.per_page.unwrap_or(25)).await?;
    let trips: Vec<DriverTripRow> = trip_page
        .rows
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

    let plate_query = plate
        .map(|plate| format!("&plate={}", encode_query_value(plate)))
        .unwrap_or_default();
    let export_url = format!("/admin/driver-monthly-km-reports/export?year={year}&month={month}{plate_query}");

    Ok(inertia::render(
        "Admin/DriverMonthlyKmReport",
        props! {
            year => year,
            month => month,
            from => from.to_string(),
            to => to.to_string(),
            plate => plate,
            rows => rows,
            trips => trips,
            page => trip_page.page,
            perPage => trip_page.per_page,
            per_page => trip_page.per_page,
            total => trip_page.total,
            totalTrips => trip_page.total,
            lastPage => trip_page.last_page,
            last_page => trip_page.last_page,
            exportUrl => export_url,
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
) -> laravel::Result<Response> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    let (year, month) = period(query.year, query.month);
    let (from, to) = month_range(year, month);
    let plate = query.plate.as_deref().map(str::trim).filter(|value| !value.is_empty());
    let force_queue = matches!(query.background.as_deref(), Some("1" | "true" | "async" | "queue"));
    let force_sync = matches!(query.background.as_deref(), Some("0" | "false" | "sync"));
    let threshold = laravel::config().section::<TmsConfig>().excel_export_sync_threshold;
    let total_trips = if force_sync {
        0
    } else if force_queue {
        threshold.saturating_add(1)
    } else {
        driver_monthly_trips_page(from, to, plate, 1, 25).await?.total
    };

    if total_trips > threshold {
        let export_id = format!(
            "driver-km-{}-{}",
            laravel::now().timestamp().as_second(),
            laravel::str::random(16)
        );
        let output_path = format!("{EXPORT_DIRECTORY}/{export_id}.xlsx");
        let filename = format!("km-lai-xe-{year}-{month}.xlsx");
        let request = ExportDriverMonthlyKmRequest {
            plate: plate.map(str::to_owned),
        };
        storage::put(
            &driver_km_export_request_path(&output_path),
            serde_json::to_vec(&request)?,
        )
        .await?;
        storage::put(
            &metadata_path(&export_id),
            serde_json::to_vec(&ExportMetadata {
                user_id: user.id,
                filename: filename.clone(),
            })?,
        )
        .await?;
        ExportDriverMonthlyKmExcelJob { from, to, output_path }
            .dispatch()
            .await?;

        return Ok(Response::new(Json(QueuedExportResponse {
            status_url: format!("/admin/driver-monthly-km-reports/export/{export_id}/status"),
            export_id,
            status: "processing",
            message: "Tệp Excel lớn đang được tạo trong nền, vui lòng chờ.",
        })));
    }

    let bytes = export_driver_monthly_km_xlsx_filtered(from, to, plate).await?;
    Ok(Response::new(Download::new(
        format!("km-lai-xe-{year}-{month}.xlsx"),
        bytes,
    )))
}

pub async fn export_status(
    Authenticated(user): Authenticated<User>,
    Params(export_id): Params<String>,
) -> laravel::Result<Json<ExportStatusResponse>> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    if !valid_export_id(&export_id) {
        return Err(laravel::abort(404));
    }

    let output_path = export_output_path(&export_id);
    let completed = storage::exists(&output_path).await?;
    let metadata = read_metadata(&export_id).await?;
    if let Some(metadata) = &metadata
        && metadata.user_id != user.id
    {
        return Err(laravel::abort_with(403, "Bạn không có quyền xem tiến độ xuất này."));
    }

    if !completed {
        return Ok(Json(ExportStatusResponse {
            export_id,
            status: "processing",
            download_url: None,
            filename: None,
        }));
    }

    let filename = metadata
        .map(|metadata| metadata.filename)
        .unwrap_or_else(|| "km-lai-xe.xlsx".to_owned());
    let expires_at = laravel::now().timestamp().as_second() + 86_400;
    Ok(Json(ExportStatusResponse {
        download_url: Some(sign_export_url(&export_id, user.id, expires_at)),
        export_id,
        status: "completed",
        filename: Some(filename),
    }))
}

pub async fn export_download(
    Authenticated(user): Authenticated<User>,
    Params(export_id): Params<String>,
) -> laravel::Result<FileResponse> {
    require_permission(&user, "View:DriverMonthlyKmReport").await?;
    if !valid_export_id(&export_id) {
        return Err(laravel::abort(404));
    }
    let metadata = read_metadata(&export_id).await?;
    if let Some(metadata) = &metadata
        && metadata.user_id != user.id
    {
        return Err(laravel::abort_with(403, "Bạn không có quyền tải file xuất này."));
    }
    let filename = metadata
        .map(|metadata| metadata.filename)
        .unwrap_or_else(|| format!("{export_id}.xlsx"));
    let file = storage::download(&export_output_path(&export_id))?.name(filename);
    Ok(file)
}

fn encode_query_value(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => encoded.push(char::from(byte)),
            other => encoded.push_str(&format!("%{other:02X}")),
        }
    }
    encoded
}

fn valid_export_id(export_id: &str) -> bool {
    !export_id.is_empty()
        && export_id.len() <= 128
        && export_id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-' || character == '_')
}

fn export_output_path(export_id: &str) -> String {
    format!("{EXPORT_DIRECTORY}/{export_id}.xlsx")
}

fn metadata_path(export_id: &str) -> String {
    format!("{EXPORT_DIRECTORY}/{export_id}.meta.json")
}

async fn read_metadata(export_id: &str) -> laravel::Result<Option<ExportMetadata>> {
    let path = metadata_path(export_id);
    if !storage::exists(&path).await? {
        return Ok(None);
    }
    let bytes = storage::get(&path).await?;
    Ok(Some(serde_json::from_slice(&bytes)?))
}
