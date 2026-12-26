use laravel::db;
use laravel::errors::Status;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::{self, Date};

use crate::config::tms::TmsConfig;
use crate::models::{Vehicle, VehicleKmCycle};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

#[derive(Debug, PartialEq, Eq, thiserror::Error, Status)]
pub enum KmCycleError {
    #[error("Không tìm thấy kỳ km đang mở để chốt.")]
    #[status(409)]
    NoOpenCycle,
}

/// Trả về cặp `(cycle_start, cycle_end)` theo mốc 12:00 ngày 23 giờ Việt Nam.
#[must_use]
pub fn cycle_bounds_for(at: Timestamp) -> (Timestamp, Timestamp) {
    let today = at
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .date();
    let this_month = civil::date(today.year(), today.month(), 23);
    let this_boundary = boundary_timestamp(this_month);

    if at >= this_boundary {
        (this_boundary, boundary_timestamp(this_month.plus(1.month())))
    } else {
        (boundary_timestamp(this_month.minus(1.month())), this_boundary)
    }
}

/// Chốt kỳ km cũ, tính tiền vượt định mức và mở kỳ mới mà không ghi đè `start_km` đã xác nhận.
pub async fn record_cycle_end(
    vehicle_id: u64,
    end_km: Decimal,
    cycle_start: Timestamp,
    cycle_end: Timestamp,
) -> laravel::Result<VehicleKmCycle> {
    db::transaction_with_attempts(3, async |_| {
        let vehicle = Vehicle::query()
            .lock_for_update()
            .with(Vehicle::owner)
            .find_or_fail(vehicle_id)
            .await?;

        let Some(mut cycle) = VehicleKmCycle::query()
            .lock_for_update()
            .filter(VehicleKmCycle::vehicle_id.eq(vehicle_id))
            .filter(VehicleKmCycle::cycle_start.eq(cycle_start))
            .first()
            .await?
        else {
            return Err(KmCycleError::NoOpenCycle.into());
        };

        if cycle.end_km.is_none() {
            let km_run = &end_km - &cycle.start_km;
            let (over_km, over_fee) = if cycle.tracks_km_over {
                let over_km = km_over_limit(&km_run, cycle.km_limit);
                let over_fee = &over_km * &cycle.over_fee_per_km;
                (over_km, over_fee)
            } else {
                (Decimal::from(0), Decimal::from(0))
            };

            update!(cycle {
                end_km: end_km.clone(),
                km_run: km_run,
                over_km: over_km,
                over_fee: over_fee,
                cycle_end: cycle_end,
            })
            .await?;
        }

        open_next_cycle(&vehicle, &end_km, cycle_end).await?;

        Ok(cycle)
    })
    .await
}

/// Chốt mọi kỳ km đang mở đến hết hạn tính đến bây giờ, dùng số đồng hồ gần nhất của xe.
pub async fn close_due_cycles() -> laravel::Result<()> {
    let cycle_end = cycle_bounds_for(laravel::now().timestamp()).0;

    let open_cycles = VehicleKmCycle::query()
        .filter(VehicleKmCycle::end_km.is_null())
        .filter(VehicleKmCycle::cycle_start.lt(cycle_end))
        .with(VehicleKmCycle::vehicle)
        .get()
        .await?;

    for cycle in open_cycles {
        let end_km = cycle
            .vehicle
            .odometer_km
            .clone()
            .unwrap_or_else(|| cycle.start_km.clone());

        record_cycle_end(cycle.vehicle_id, end_km, cycle.cycle_start, cycle_end).await?;
    }

    Ok(())
}

fn km_over_limit(km_run: &Decimal, km_limit: i32) -> Decimal {
    let limit = Decimal::from(km_limit);

    if km_run > &limit {
        km_run - &limit
    } else {
        Decimal::from(0)
    }
}

async fn open_next_cycle(vehicle: &Vehicle, end_km: &Decimal, next_start: Timestamp) -> laravel::Result<()> {
    let existing = VehicleKmCycle::query()
        .lock_for_update()
        .filter(VehicleKmCycle::vehicle_id.eq(vehicle.id))
        .filter(VehicleKmCycle::cycle_start.eq(next_start))
        .first()
        .await?;

    match existing {
        Some(next) if next.start_km_confirmed_at.is_some() => Ok(()),
        Some(mut next) => update!(next {
            start_km: end_km.clone()
        })
        .await
        .map(drop),
        None => {
            let config = laravel::config();
            let tms = config.section::<TmsConfig>();

            create!(VehicleKmCycle {
                vehicle_id: vehicle.id,
                cycle_start: next_start,
                start_km: end_km.clone(),
                tracks_km_over: vehicle.owner.tracks_km_over,
                km_limit: vehicle.km_limit,
                over_fee_per_km: tms.over_fee_per_km.clone(),
                vehicle_owner: Some(vehicle.owner.name.clone()),
            })
            .await
            .map(drop)
        }
    }
}

fn boundary_timestamp(date: Date) -> Timestamp {
    date.at(12, 0, 0, 0)
        .in_tz(VIETNAM_TZ)
        .expect("Asia/Ho_Chi_Minh is a valid timezone")
        .timestamp()
}
