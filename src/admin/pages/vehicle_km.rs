use std::collections::HashMap;

use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::admin::pages::reports::{ReportQuery, month_range, period, require_permission};
use crate::models::{User, Vehicle};
use crate::services::reports::km_audit::KmAuditKind;
use crate::services::reports::{KmEntrySource, audit_trip_km, vehicle_km_summary};

#[derive(Serialize)]
struct VehicleKmRow {
    vehicle_id: u64,
    plate_number: String,
    loaded_km: f64,
    empty_km: f64,
    total_km: f64,
    trip_count: usize,
}

#[derive(Serialize)]
struct AuditFinding {
    vehicle_id: u64,
    plate_number: String,
    trip_id: u64,
    source: String,
    kind: String,
    km: Option<f64>,
    minutes: Option<u32>,
    km_per_hour: Option<f64>,
}

pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ReportQuery>) -> laravel::Result<Page> {
    require_permission(&user, "View:VehicleKmReport").await?;
    let (year, month) = period(query.year, query.month);
    let (from, to) = month_range(year, month);
    let tab = match query.tab.as_deref() {
        Some("audit") => "audit",
        _ => "km",
    };
    let search = query.search.filter(|value| !value.trim().is_empty());

    let mut rows: Vec<VehicleKmRow> = Vec::new();
    let summary = vehicle_km_summary(&[], from, to).await?;
    if !summary.is_empty() {
        let vehicle_ids: Vec<u64> = summary.iter().map(|row| row.vehicle_id).collect();
        let plates: HashMap<u64, String> = Vehicle::query()
            .filter(Vehicle::id.is_in(&vehicle_ids))
            .get()
            .await?
            .into_iter()
            .map(|vehicle| (vehicle.id, vehicle.plate_number))
            .collect();
        rows = summary
            .into_iter()
            .map(|row| {
                let loaded = row.loaded_km.to_f64().unwrap_or(0.0);
                let empty = row.empty_km.to_f64().unwrap_or(0.0);
                VehicleKmRow {
                    vehicle_id: row.vehicle_id,
                    plate_number: plates.get(&row.vehicle_id).cloned().unwrap_or_default(),
                    loaded_km: loaded,
                    empty_km: empty,
                    total_km: loaded + empty,
                    trip_count: row.trip_count,
                }
            })
            .collect();
    }

    let findings: Vec<AuditFinding> = audit_trip_km(from, to, search.as_deref())
        .await?
        .into_iter()
        .map(|finding| {
            let source = match finding.source {
                KmEntrySource::Driver => "Lái xe",
                KmEntrySource::Staff => "Điều hành",
            };
            let (kind, km, minutes, km_per_hour) = match finding.kind {
                KmAuditKind::TripDistanceDangerous { km } => (
                    "Quãng đường chuyến nguy hiểm",
                    Some(km.to_f64().unwrap_or(0.0)),
                    None,
                    None,
                ),
                KmAuditKind::TripDistanceWarning { km } => (
                    "Quãng đường chuyến cảnh báo",
                    Some(km.to_f64().unwrap_or(0.0)),
                    None,
                    None,
                ),
                KmAuditKind::GapBetweenTrips { km, minutes } => (
                    "Khoảng cách giữa hai chuyến",
                    Some(km.to_f64().unwrap_or(0.0)),
                    Some(minutes),
                    None,
                ),
                KmAuditKind::ExcessiveSpeed { km_per_hour } => (
                    "Tốc độ bất thường",
                    None,
                    None,
                    Some(km_per_hour.to_f64().unwrap_or(0.0)),
                ),
                KmAuditKind::SuddenJump { km, minutes } => (
                    "Km tăng đột ngột",
                    Some(km.to_f64().unwrap_or(0.0)),
                    Some(minutes),
                    None,
                ),
            };
            AuditFinding {
                vehicle_id: finding.vehicle_id,
                plate_number: finding.plate_number,
                trip_id: finding.trip_id,
                source: source.to_owned(),
                kind: kind.to_owned(),
                km,
                minutes,
                km_per_hour,
            }
        })
        .collect();

    Ok(inertia::render(
        "Admin/VehicleKmReport",
        props! {
            year => year,
            month => month,
            from => from.to_string(),
            to => to.to_string(),
            tab => tab,
            search => search,
            rows => rows,
            findings => findings,
        },
    ))
}
