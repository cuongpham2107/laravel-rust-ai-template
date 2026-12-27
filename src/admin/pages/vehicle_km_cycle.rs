use laravel::auth::Authenticated;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::actions::km_cycles::update_cycle_limit;
use crate::admin::pages::reports::{ReportQuery, period, require_permission};
use crate::models::{User, VehicleKmCycle};
use crate::services::imports::cycle_start_km::import_cycle_start_km;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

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

#[derive(serde::Deserialize, laravel::validation::Validate)]
#[validate(anyone)]
pub struct EditKmLimitInput {
    #[validate(required)]
    pub km_limit: i32,
    #[serde(default)]
    pub over_fee_per_km: Option<Decimal>,
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    require_permission(&user, "View:VehicleKmCycle").await?;
    let (year, month) = period(query.year, query.month);
    let (from, to) = crate::admin::widgets::month_bounds(year, month);
    let cycles = VehicleKmCycle::query()
        .with(VehicleKmCycle::vehicle)
        .filter(VehicleKmCycle::cycle_start.ge(from) & VehicleKmCycle::cycle_start.lt(to))
        .order_by(VehicleKmCycle::cycle_start.desc())
        .order_by(VehicleKmCycle::id.desc())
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

pub async fn update_limit(
    Authenticated(user): Authenticated<User>,
    Params(cycle): Params<u64>,
    Valid(input): Valid<EditKmLimitInput>,
) -> laravel::Result<Redirect> {
    require_permission(&user, "Update:VehicleKmCycle").await?;
    let cycle = VehicleKmCycle::query().find_or_fail(cycle).await?;
    if !(1_000..=100_000).contains(&input.km_limit) {
        return Err(InvalidInput::new()
            .with("km_limit", "Km định mức phải từ 1.000 đến 100.000.")
            .into());
    }

    let fee_per_km = input.over_fee_per_km.unwrap_or_else(|| cycle.over_fee_per_km.clone());
    update_cycle_limit(cycle.id, Decimal::from(input.km_limit), fee_per_km, &user).await?;

    let local = cycle
        .cycle_start
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone");
    let day = local.date();
    inertia::flash("message", "Đã lưu km định mức.")?;

    Ok(Redirect::to(format!(
        "/admin/vehicle-km-cycle-reports?year={}&month={}",
        day.year(),
        day.month()
    )))
}

pub async fn import(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<ImportCycleStartKmInput>,
) -> laravel::Result<Redirect> {
    require_permission(&user, "Update:VehicleKmCycle").await?;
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
