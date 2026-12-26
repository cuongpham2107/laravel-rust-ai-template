use std::collections::HashMap;

use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::time::{Timestamp, ToSpan};

use crate::config::tms::TmsConfig;
use crate::models::{Vehicle, VehicleKmCycle};

use super::{
    ImportReport, ImportRowError, cell_at, cell_text, col_index, find_header_row, is_blank_row, normalize_plate,
    open_sheet_rows, parse_decimal,
};

const HEADER_SEARCH_ROWS: usize = 10;
const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

#[derive(Clone, Copy)]
struct CycleBounds {
    previous_start: Timestamp,
    current_start: Timestamp,
    next_start: Timestamp,
}

/// Nhập km đầu kỳ kế toán chốt cho tháng `(year, month)`: khóa dòng `vehicles` để không đụng độ với
/// lịch chốt kỳ tự động, lưu `start_km` + `start_km_confirmed_at` cho kỳ được chọn, đồng thời cập nhật
/// `end_km`, `km_run`, `over_km`, `over_fee` của kỳ liền trước.
pub async fn import_cycle_start_km(xlsx: &[u8], year: i32, month: u8) -> laravel::Result<ImportReport> {
    let bounds = month_cycle_bounds(year, month)?;
    let rows = open_sheet_rows(xlsx, None)?;
    let Some((header_row_idx, headers)) = find_header_row(&rows, HEADER_SEARCH_ROWS, &["biển số xe", "biển số", "bsx"])
    else {
        return Err(laravel::Error::msg("missing header row for cycle start km import"));
    };

    let plate_col = col_index(&headers, &["biển số xe", "biển số", "bsx"])
        .ok_or_else(|| laravel::Error::msg("missing vehicle plate column"))?;
    let km_col = col_index(&headers, &["km đầu kỳ", "số km đầu kỳ"])
        .ok_or_else(|| laravel::Error::msg("missing start km column"))?;

    let vehicles = Vehicle::query().filter(Vehicle::is_not_deleted()).get().await?;
    let vehicle_ids_by_plate: HashMap<String, u64> = vehicles
        .into_iter()
        .map(|vehicle| (normalize_plate(&vehicle.plate_number), vehicle.id))
        .collect();

    let mut seen_plates: HashMap<String, usize> = HashMap::new();
    let mut report = ImportReport::default();

    for (offset, row) in rows.iter().skip(header_row_idx + 1).enumerate() {
        if is_blank_row(row) {
            continue;
        }
        let row_number = header_row_idx + 1 + offset + 1;

        let plate_raw = cell_text(cell_at(row, Some(plate_col)));
        if plate_raw.is_empty() {
            report.errors.push(ImportRowError {
                row_number,
                message: "Thiếu biển số xe.".to_owned(),
            });
            continue;
        }

        let normalized_plate = normalize_plate(&plate_raw);
        if let Some(&first_row) = seen_plates.get(&normalized_plate) {
            report.errors.push(ImportRowError {
                row_number,
                message: format!("Trùng biển số với dòng {first_row}."),
            });
            continue;
        }
        seen_plates.insert(normalized_plate.clone(), row_number);

        let Some(&vehicle_id) = vehicle_ids_by_plate.get(&normalized_plate) else {
            report.errors.push(ImportRowError {
                row_number,
                message: format!("Không tìm thấy xe {plate_raw}."),
            });
            continue;
        };

        let km_cell = cell_at(row, Some(km_col));
        if cell_text(km_cell).is_empty() {
            continue;
        }

        let Some(start_km) = parse_decimal(km_cell).map(|value| value.round(1)) else {
            report.errors.push(ImportRowError {
                row_number,
                message: "Km đầu kỳ không phải là số hợp lệ.".to_owned(),
            });
            continue;
        };
        if start_km <= Decimal::from(0) {
            report.errors.push(ImportRowError {
                row_number,
                message: "Km đầu kỳ phải lớn hơn 0.".to_owned(),
            });
            continue;
        }

        match apply_vehicle_start_km(vehicle_id, start_km, bounds).await? {
            Ok(()) => report.succeeded += 1,
            Err(message) => report.errors.push(ImportRowError { row_number, message }),
        }
    }

    Ok(report)
}

async fn apply_vehicle_start_km(
    vehicle_id: u64,
    start_km: Decimal,
    bounds: CycleBounds,
) -> laravel::Result<Result<(), String>> {
    db::transaction_with_attempts(3, async |_| {
        let vehicle = Vehicle::query()
            .lock_for_update()
            .with(Vehicle::owner)
            .find_or_fail(vehicle_id)
            .await?;

        let previous = lock_cycle(vehicle_id, bounds.previous_start).await?;
        let own = lock_cycle(vehicle_id, bounds.current_start).await?;
        let next = lock_cycle(vehicle_id, bounds.next_start).await?;

        if let Some(prev) = &previous
            && start_km < prev.start_km
        {
            return Ok(Err(format!(
                "Km đầu kỳ ({start_km}) nhỏ hơn km đầu kỳ trước ({}).",
                prev.start_km
            )));
        }

        let effective_end_km = next
            .as_ref()
            .map(|cycle| cycle.start_km.clone())
            .or_else(|| own.as_ref().and_then(|cycle| cycle.end_km.clone()));
        if let Some(end_km) = &effective_end_km
            && start_km > *end_km
        {
            return Ok(Err(format!("Km đầu kỳ ({start_km}) lớn hơn km cuối kỳ ({end_km}).")));
        }

        let prev_fee_per_km = previous.as_ref().map(|cycle| cycle.over_fee_per_km.clone());
        if let Some(mut prev) = previous {
            let km_run = &start_km - &prev.start_km;
            let (over_km, over_fee) = compute_over(&km_run, prev.tracks_km_over, prev.km_limit, &prev.over_fee_per_km);
            let cycle_end = prev
                .cycle_end
                .map_or(bounds.current_start, |existing| existing.max(bounds.current_start));

            update!(prev {
                end_km: start_km.clone(),
                km_run: km_run,
                over_km: over_km,
                over_fee: over_fee,
                cycle_end: cycle_end,
            })
            .await?;
        }

        let confirmed_at = laravel::now().timestamp();
        match own {
            Some(mut cycle) => {
                if let Some(end_km) = effective_end_km {
                    let km_run = &end_km - &start_km;
                    let (over_km, over_fee) =
                        compute_over(&km_run, cycle.tracks_km_over, cycle.km_limit, &cycle.over_fee_per_km);
                    let cycle_end = cycle
                        .cycle_end
                        .map_or(bounds.next_start, |existing| existing.max(bounds.next_start));

                    update!(cycle {
                        start_km: start_km.clone(),
                        end_km: end_km,
                        km_run: km_run,
                        over_km: over_km,
                        over_fee: over_fee,
                        cycle_end: cycle_end,
                        start_km_confirmed_at: confirmed_at,
                    })
                    .await?;
                } else {
                    update!(cycle {
                        start_km: start_km.clone(),
                        start_km_confirmed_at: confirmed_at,
                    })
                    .await?;
                }
            }
            None => {
                let over_fee_per_km =
                    prev_fee_per_km.unwrap_or_else(|| laravel::config().section::<TmsConfig>().over_fee_per_km.clone());
                if let Some(end_km) = effective_end_km {
                    let km_run = &end_km - &start_km;
                    let (over_km, over_fee) = compute_over(
                        &km_run,
                        vehicle.owner.tracks_km_over,
                        vehicle.km_limit,
                        &over_fee_per_km,
                    );
                    create!(VehicleKmCycle {
                        vehicle_id: vehicle.id,
                        cycle_start: bounds.current_start,
                        cycle_end: bounds.next_start,
                        start_km: start_km.clone(),
                        end_km: end_km,
                        km_run: km_run,
                        tracks_km_over: vehicle.owner.tracks_km_over,
                        km_limit: vehicle.km_limit,
                        over_km: over_km,
                        over_fee_per_km: over_fee_per_km,
                        over_fee: over_fee,
                        vehicle_owner: Some(vehicle.owner.name.clone()),
                        start_km_confirmed_at: confirmed_at,
                    })
                    .await?;
                } else {
                    create!(VehicleKmCycle {
                        vehicle_id: vehicle.id,
                        cycle_start: bounds.current_start,
                        start_km: start_km.clone(),
                        tracks_km_over: vehicle.owner.tracks_km_over,
                        km_limit: vehicle.km_limit,
                        over_fee_per_km: over_fee_per_km,
                        vehicle_owner: Some(vehicle.owner.name.clone()),
                        start_km_confirmed_at: confirmed_at,
                    })
                    .await?;
                }
            }
        }

        Ok(Ok(()))
    })
    .await
}

async fn lock_cycle(vehicle_id: u64, cycle_start: Timestamp) -> laravel::Result<Option<VehicleKmCycle>> {
    VehicleKmCycle::query()
        .lock_for_update()
        .filter(VehicleKmCycle::vehicle_id.eq(vehicle_id) & VehicleKmCycle::cycle_start.eq(cycle_start))
        .first()
        .await
}

fn compute_over(
    km_run: &Decimal,
    tracks_km_over: bool,
    km_limit: i32,
    over_fee_per_km: &Decimal,
) -> (Decimal, Decimal) {
    if !tracks_km_over {
        return (Decimal::from(0), Decimal::from(0));
    }

    let limit = Decimal::from(km_limit);
    let over_km = if km_run > &limit {
        km_run - &limit
    } else {
        Decimal::from(0)
    };
    let over_fee = &over_km * over_fee_per_km;

    (over_km, over_fee)
}

fn month_cycle_bounds(year: i32, month: u8) -> laravel::Result<CycleBounds> {
    let year = i16::try_from(year).map_err(|_| laravel::Error::msg("invalid year"))?;
    let month = i8::try_from(month).map_err(|_| laravel::Error::msg("invalid month"))?;
    let next_date = Date::new(year, month, 23).map_err(|_| laravel::Error::msg("invalid month for cycle"))?;
    let current_date = next_date.minus(1.month());
    let previous_date = current_date.minus(1.month());

    Ok(CycleBounds {
        previous_start: boundary_timestamp(previous_date),
        current_start: boundary_timestamp(current_date),
        next_start: boundary_timestamp(next_date),
    })
}

fn boundary_timestamp(date: Date) -> Timestamp {
    date.at(12, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}
