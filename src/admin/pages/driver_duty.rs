use std::collections::BTreeMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::Serialize;

use crate::admin::pages::reports::{
    ReportQuery, credit_symbol, month_range, next_month_first, period, require_permission,
};
use crate::models::{DriverShift, ShiftType, TripLeg, User};
use crate::support::km::{ShiftWindow, ShiftWork};

#[derive(Serialize)]
struct DutyRow {
    shift_id: u64,
    driver_id: u64,
    driver_name: String,
    employee_code: Option<String>,
    work_date: String,
    shift_type: String,
    started_at: Timestamp,
    ended_at: Option<Timestamp>,
    day_minutes: u32,
    night_minutes: u32,
    credit: Option<String>,
    credit_value: f64,
    km_loaded: f64,
    km_empty: f64,
    km_total: f64,
    trip_count: usize,
}

fn shift_type_label(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "Cả ngày",
        ShiftType::MorningHalf => "Nửa ngày",
        ShiftType::NightHalf => "Nửa đêm",
    }
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    require_permission(&user, "View:DriverDutyReport").await?;
    let (year, month) = period(query.year, query.month);
    let (from, to) = month_range(year, month);
    let from: Date = from;
    let to: Date = to;
    let next = next_month_first(year, month);

    let shifts = DriverShift::query()
        .filter(DriverShift::work_date.ge(from) & DriverShift::work_date.lt(next))
        .with(DriverShift::driver.with(crate::models::Driver::user))
        .oldest(DriverShift::started_at)
        .get()
        .await?;

    let shift_ids: Vec<u64> = shifts.iter().map(|shift| shift.id).collect();
    let mut legs_by_shift: BTreeMap<u64, (f64, f64, usize, BTreeMap<u64, ()>)> = BTreeMap::new();
    if !shift_ids.is_empty() {
        let legs = TripLeg::query()
            .filter(TripLeg::shift_id.is_in(&shift_ids))
            .get()
            .await?;
        for leg in legs {
            let Some(shift_id) = leg.shift_id else { continue };
            let entry = legs_by_shift
                .entry(shift_id)
                .or_insert_with(|| (0.0, 0.0, 0, BTreeMap::new()));
            entry.0 += leg.loaded_km.to_f64().unwrap_or(0.0);
            entry.1 += leg.empty_km.to_f64().unwrap_or(0.0);
            entry.3.insert(leg.trip_id, ());
            entry.2 = entry.3.len();
        }
    }

    let now = laravel::now().timestamp();
    let rows: Vec<DutyRow> = shifts
        .into_iter()
        .map(|shift| {
            let work = ShiftWork::classify(&ShiftWindow {
                shift_id: shift.id,
                started_at: shift.started_at,
                ended_at: shift.ended_at,
                as_of: now,
            });
            let (loaded, empty, trips) = legs_by_shift
                .get(&shift.id)
                .map(|entry| (entry.0, entry.1, entry.2))
                .unwrap_or((0.0, 0.0, 0));
            let driver_user = shift.driver.user.try_loaded();
            DutyRow {
                shift_id: shift.id,
                driver_id: shift.driver_id,
                driver_name: driver_user
                    .map(|user| user.name.clone())
                    .unwrap_or_else(|| format!("Lái xe #{}", shift.driver_id)),
                employee_code: driver_user.and_then(|user| user.employee_code.clone()),
                work_date: shift.work_date.to_string(),
                shift_type: shift_type_label(shift.shift_type).to_owned(),
                started_at: shift.started_at,
                ended_at: shift.ended_at,
                day_minutes: work.day_minutes,
                night_minutes: work.night_minutes,
                credit: work.credit.map(|credit| credit_symbol(Some(credit), false).to_owned()),
                credit_value: work.credit_value().to_f64().unwrap_or(0.0),
                km_loaded: loaded,
                km_empty: empty,
                km_total: loaded + empty,
                trip_count: trips,
            }
        })
        .collect();

    Ok(inertia::render(
        "Admin/DriverDutyReport",
        props! {
            year => year,
            month => month,
            from => from.to_string(),
            to => to.to_string(),
            rows => rows,
        },
    ))
}
