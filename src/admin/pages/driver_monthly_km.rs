use laravel::auth::Authenticated;
use laravel::http::Download;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::admin::pages::reports::{ReportQuery, month_range, period, require_permission};
use crate::models::User;
use crate::services::exports::export_driver_monthly_km_xlsx;
use crate::services::reports::driver_monthly_km;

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

    Ok(inertia::render(
        "Admin/DriverMonthlyKmReport",
        props! {
            year => year,
            month => month,
            from => from.to_string(),
            to => to.to_string(),
            rows => rows,
            exportUrl => format!("/admin/driver-monthly-km-reports/export?year={year}&month={month}"),
        },
    ))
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
