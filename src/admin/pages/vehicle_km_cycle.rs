use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::admin::pages::reports::{ReportQuery, period, require_permission};
use crate::models::{User, VehicleKmCycle};
use crate::services::imports::cycle_start_km::import_cycle_start_km;

#[derive(Serialize)]
struct CycleRow {
    id: u64,
    vehicle_id: u64,
    plate_number: String,
    cycle_start: Timestamp,
    cycle_end: Option<Timestamp>,
    start_km: f64,
    end_km: Option<f64>,
    km_run: Option<f64>,
    tracks_km_over: bool,
    km_limit: i32,
    over_km: f64,
    over_fee: f64,
    over_fee_per_km: f64,
}

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
pub struct ImportCycleStartKmInput {
    #[serde(default)]
    pub year: Option<i32>,
    #[serde(default)]
    pub month: Option<u8>,
    #[validate(required)]
    pub file: UploadedFile,
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    require_permission(&user, "View:VehicleKmCycle").await?;
    let (year, month) = period(query.year, query.month);
    let cycles = VehicleKmCycle::query()
        .with(VehicleKmCycle::vehicle)
        .order_by(VehicleKmCycle::cycle_start.desc())
        .order_by(VehicleKmCycle::id.desc())
        .limit(200)
        .get()
        .await?;

    let rows: Vec<CycleRow> = cycles
        .into_iter()
        .map(|cycle| CycleRow {
            id: cycle.id,
            vehicle_id: cycle.vehicle_id,
            plate_number: cycle
                .vehicle
                .try_loaded()
                .map(|vehicle| vehicle.plate_number.clone())
                .unwrap_or_default(),
            cycle_start: cycle.cycle_start,
            cycle_end: cycle.cycle_end,
            start_km: cycle.start_km.to_f64().unwrap_or(0.0),
            end_km: cycle.end_km.as_ref().and_then(|value| value.to_f64()),
            km_run: cycle.km_run.as_ref().and_then(|value| value.to_f64()),
            tracks_km_over: cycle.tracks_km_over,
            km_limit: cycle.km_limit,
            over_km: cycle.over_km.to_f64().unwrap_or(0.0),
            over_fee: cycle.over_fee.to_f64().unwrap_or(0.0),
            over_fee_per_km: cycle.over_fee_per_km.to_f64().unwrap_or(0.0),
        })
        .collect();

    Ok(inertia::render(
        "Admin/VehicleKmCycleReport",
        props! {
            year => year,
            month => month,
            rows => rows,
        },
    ))
}

pub async fn import(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportCycleStartKmInput>,
) -> laravel::Result<Redirect> {
    require_permission(&user, "View:VehicleKmCycle").await?;
    let (year, month) = period(input.year, input.month);
    let bytes = input
        .file
        .bytes()
        .await
        .map_err(|error| laravel::Error::msg(error.to_string()))?;
    let report = import_cycle_start_km(&bytes, year, month).await?;

    let message = if report.errors.is_empty() {
        format!(
            "Đã nhập km đầu kỳ tháng {month}/{year}: {} dòng thành công",
            report.succeeded
        )
    } else {
        format!(
            "Nhập km đầu kỳ tháng {month}/{year}: {} dòng thành công, {} dòng lỗi. {}",
            report.succeeded,
            report.errors.len(),
            report
                .errors
                .first()
                .map(|error| format!("Dòng {}: {}", error.row_number, error.message))
                .unwrap_or_default()
        )
    };
    inertia::flash("message", message)?;

    Ok(Redirect::to(format!(
        "/admin/vehicle-km-cycle-reports?year={year}&month={month}"
    )))
}
