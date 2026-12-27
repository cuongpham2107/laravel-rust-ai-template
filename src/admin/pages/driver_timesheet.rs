use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use laravel::time::civil::date;
use serde::Serialize;

use crate::actions::timesheet::monthly_timesheet;
use crate::admin::pages::reports::{ReportQuery, credit_symbol, period, require_permission};
use crate::models::User;
use crate::services::exports::export_timesheet_xlsx;

#[derive(Serialize)]
struct DayCell {
    day: i8,
    symbol: String,
    is_short: bool,
    is_mismatch: bool,
}

#[derive(Serialize)]
struct TimesheetRow {
    driver_id: u64,
    employee_code: Option<String>,
    driver_name: String,
    days: Vec<DayCell>,
    total_credit: f64,
}

fn days_in_month(year: i32, month: u8) -> i8 {
    let year = i16::try_from(year).unwrap_or(2000);
    let month = i8::try_from(month).unwrap_or(1);
    date(year, month, 1)
        .plus(1.month())
        .yesterday()
        .expect("civil dates always have a yesterday")
        .day()
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    require_permission(&user, "View:DriverTimesheetReport").await?;
    let (year, month) = period(query.year, query.month);
    let station = query.station.filter(|value| !value.trim().is_empty());
    let sheet = monthly_timesheet(year, month, station.as_deref()).await?;
    let total_days = days_in_month(year, month);

    let rows: Vec<TimesheetRow> = sheet
        .rows
        .iter()
        .map(|row| {
            let days = (1..=total_days)
                .map(|day| {
                    let entry = row.days.get(&day);
                    let symbol = entry
                        .map(|entry| credit_symbol(entry.credit, entry.is_short).to_owned())
                        .unwrap_or_default();
                    DayCell {
                        day,
                        symbol,
                        is_short: entry.is_some_and(|entry| entry.is_short),
                        is_mismatch: entry.is_some_and(|entry| entry.is_mismatch),
                    }
                })
                .collect();
            TimesheetRow {
                driver_id: row.driver_id,
                employee_code: row.employee_code.clone(),
                driver_name: row.driver_name.clone(),
                days,
                total_credit: row.total_credit.to_f64().unwrap_or(0.0),
            }
        })
        .collect();

    let station_query = station
        .as_deref()
        .map(|station| format!("&station={}", station.replace(' ', "%20")))
        .unwrap_or_default();

    Ok(inertia::render(
        "Admin/DriverTimesheetReport",
        props! {
            year => year,
            month => month,
            station => station,
            daysInMonth => total_days,
            rows => rows,
            daily_totals => sheet.daily_totals,
            raw_shifts => sheet.raw_shifts,
            exportUrl => format!("/admin/driver-timesheet-reports/export?year={year}&month={month}{station_query}"),
        },
    ))
}

pub async fn export(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<ReportQuery>,
) -> laravel::Result<Download> {
    require_permission(&user, "View:DriverTimesheetReport").await?;
    let (year, month) = period(query.year, query.month);
    let station = query.station.filter(|value| !value.trim().is_empty());
    let sheet = monthly_timesheet(year, month, station.as_deref()).await?;
    let bytes = export_timesheet_xlsx(&sheet)?;

    Ok(Download::new(format!("bang-cong-{year}-{month}.xlsx"), bytes))
}
