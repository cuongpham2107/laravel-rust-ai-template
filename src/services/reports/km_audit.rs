use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{Trip, TripCheckpoint, TripLeg};

const DANGEROUS_TRIP_KM: i64 = 600;
const WARNING_TRIP_KM: i64 = 200;
const MAX_GAP_KM: i64 = 100;
const MAX_SPEED_KMH: i64 = 110;
const SUDDEN_JUMP_KM: i64 = 30;
const SUDDEN_JUMP_MAX_SECONDS: i64 = 5 * 60;

/// Nguồn nhập km: lái xe tự bấm mốc, hoặc điều hành/kế toán sửa lại.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KmEntrySource {
    Driver,
    Staff,
}

/// Một bất thường về km mà công cụ rà lỗi phát hiện được.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum KmAuditKind {
    TripDistanceDangerous { km: Decimal },
    TripDistanceWarning { km: Decimal },
    GapBetweenTrips { km: Decimal, minutes: u32 },
    ExcessiveSpeed { km_per_hour: Decimal },
    SuddenJump { km: Decimal, minutes: u32 },
}

pub struct KmAuditFinding {
    pub vehicle_id: u64,
    pub plate_number: String,
    pub trip_id: u64,
    pub source: KmEntrySource,
    pub kind: KmAuditKind,
}

struct KmPoint {
    trip_id: u64,
    at: Timestamp,
    km: Decimal,
    source: KmEntrySource,
}

/// Quét các chuyến trong khoảng ngày `[from, to]` giờ Việt Nam và gắn cờ km bất thường: tổng chuyến
/// quá dài, khe hở giữa hai chuyến liên tiếp của cùng xe, tốc độ suy ra quá cao, hoặc km tăng đột ngột
/// trong thời gian ngắn. `search` lọc theo biển số (chứa chuỗi, không phân biệt hoa thường).
pub async fn audit_trip_km(from: Date, to: Date, search: Option<&str>) -> laravel::Result<Vec<KmAuditFinding>> {
    let (from_ts, to_ts) = super::vn_date_bounds(from, to);

    let trips = Trip::query()
        .filter(
            (Trip::completed_at.ge(from_ts) & Trip::completed_at.lt(to_ts))
                | (Trip::cancelled_at.ge(from_ts) & Trip::cancelled_at.lt(to_ts)),
        )
        .with(Trip::vehicle)
        .get()
        .await?;
    let trips: Vec<_> = match search {
        Some(search) => trips
            .into_iter()
            .filter(|trip| {
                trip.vehicle
                    .plate_number
                    .to_lowercase()
                    .contains(&search.to_lowercase())
            })
            .collect(),
        None => trips,
    };
    if trips.is_empty() {
        return Ok(Vec::new());
    }

    let plate_by_vehicle: BTreeMap<u64, String> = trips
        .iter()
        .map(|trip| (trip.vehicle_id, trip.vehicle.plate_number.clone()))
        .collect();
    let trip_ids: Vec<u64> = trips.iter().map(|trip| trip.id).collect();
    let checkpoints = TripCheckpoint::query()
        .filter(TripCheckpoint::trip_id.is_in(&trip_ids) & TripCheckpoint::km_reading.is_not_null())
        .get()
        .await?;

    let mut findings = distance_findings(&trips, &trip_ids, &checkpoints).await?;
    findings.extend(continuity_findings(&trips, &checkpoints, &plate_by_vehicle));

    Ok(findings)
}

async fn distance_findings(
    trips: &[Trip],
    trip_ids: &[u64],
    checkpoints: &[TripCheckpoint],
) -> laravel::Result<Vec<KmAuditFinding>> {
    let legs = TripLeg::query().filter(TripLeg::trip_id.is_in(trip_ids)).get().await?;

    let mut distance_by_trip: BTreeMap<u64, Decimal> = BTreeMap::new();
    for leg in &legs {
        let (Some(start_km), Some(end_km)) = (&leg.start_km, &leg.end_km) else {
            continue;
        };
        *distance_by_trip.entry(leg.trip_id).or_insert_with(|| Decimal::from(0)) += end_km - start_km;
    }

    let mut source_by_trip: BTreeMap<u64, KmEntrySource> = BTreeMap::new();
    for checkpoint in checkpoints {
        let entry_source = checkpoint_source(checkpoint);
        source_by_trip
            .entry(checkpoint.trip_id)
            .and_modify(|existing| {
                if entry_source == KmEntrySource::Staff {
                    *existing = KmEntrySource::Staff;
                }
            })
            .or_insert(entry_source);
    }

    let mut findings = Vec::new();
    for trip in trips {
        let Some(distance) = distance_by_trip.get(&trip.id) else {
            continue;
        };
        let kind = if distance > &Decimal::from(DANGEROUS_TRIP_KM) {
            Some(KmAuditKind::TripDistanceDangerous { km: distance.clone() })
        } else if distance > &Decimal::from(WARNING_TRIP_KM) {
            Some(KmAuditKind::TripDistanceWarning { km: distance.clone() })
        } else {
            None
        };
        if let Some(kind) = kind {
            let source = source_by_trip.get(&trip.id).copied().unwrap_or_else(|| {
                if trip.driver_id.is_some() {
                    KmEntrySource::Driver
                } else {
                    KmEntrySource::Staff
                }
            });
            findings.push(KmAuditFinding {
                vehicle_id: trip.vehicle_id,
                plate_number: trip.vehicle.plate_number.clone(),
                trip_id: trip.id,
                source,
                kind,
            });
        }
    }

    Ok(findings)
}

fn continuity_findings(
    trips: &[Trip],
    checkpoints: &[TripCheckpoint],
    plate_by_vehicle: &BTreeMap<u64, String>,
) -> Vec<KmAuditFinding> {
    let vehicle_by_trip: BTreeMap<u64, u64> = trips.iter().map(|trip| (trip.id, trip.vehicle_id)).collect();

    let mut points_by_vehicle: BTreeMap<u64, Vec<KmPoint>> = BTreeMap::new();
    for checkpoint in checkpoints {
        let Some(&vehicle_id) = vehicle_by_trip.get(&checkpoint.trip_id) else {
            continue;
        };
        let Some(km) = checkpoint.km_reading.clone() else {
            continue;
        };

        points_by_vehicle.entry(vehicle_id).or_default().push(KmPoint {
            trip_id: checkpoint.trip_id,
            at: checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at),
            km,
            source: checkpoint_source(checkpoint),
        });
    }

    let mut findings = Vec::new();
    for (vehicle_id, mut points) in points_by_vehicle {
        points.sort_by_key(|point| point.at);
        let plate_number = plate_by_vehicle.get(&vehicle_id).cloned().unwrap_or_default();

        for pair in points.windows(2) {
            let (previous, current) = (&pair[0], &pair[1]);
            if current.km <= previous.km {
                continue;
            }

            let delta_km = &current.km - &previous.km;
            let delta_seconds = (current.at.as_second() - previous.at.as_second()).max(0);
            let delta_minutes = u32::try_from(delta_seconds / 60).unwrap_or(u32::MAX);

            if previous.trip_id != current.trip_id && delta_km > Decimal::from(MAX_GAP_KM) {
                findings.push(KmAuditFinding {
                    vehicle_id,
                    plate_number: plate_number.clone(),
                    trip_id: current.trip_id,
                    source: current.source,
                    kind: KmAuditKind::GapBetweenTrips {
                        km: delta_km.clone(),
                        minutes: delta_minutes,
                    },
                });
            }

            if delta_seconds > 0 {
                let km_per_hour = &delta_km * &Decimal::from(3_600) / Decimal::from(delta_seconds);
                if km_per_hour > Decimal::from(MAX_SPEED_KMH) {
                    findings.push(KmAuditFinding {
                        vehicle_id,
                        plate_number: plate_number.clone(),
                        trip_id: current.trip_id,
                        source: current.source,
                        kind: KmAuditKind::ExcessiveSpeed { km_per_hour },
                    });
                }
            }

            if delta_km >= Decimal::from(SUDDEN_JUMP_KM) && delta_seconds <= SUDDEN_JUMP_MAX_SECONDS {
                findings.push(KmAuditFinding {
                    vehicle_id,
                    plate_number: plate_number.clone(),
                    trip_id: current.trip_id,
                    source: current.source,
                    kind: KmAuditKind::SuddenJump {
                        km: delta_km,
                        minutes: delta_minutes,
                    },
                });
            }
        }
    }

    findings
}

fn checkpoint_source(checkpoint: &TripCheckpoint) -> KmEntrySource {
    if checkpoint.driver_id.is_some() && checkpoint.adjusted_at.is_none() {
        KmEntrySource::Driver
    } else {
        KmEntrySource::Staff
    }
}
