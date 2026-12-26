use std::collections::BTreeMap;

use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{Trip, TripLeg};

/// Một dòng tổng hợp km trong kỳ của một xe, cộng trực tiếp từ `trip_legs`.
pub struct VehicleKmRow {
    pub vehicle_id: u64,
    pub loaded_km: Decimal,
    pub empty_km: Decimal,
    pub trip_count: usize,
}

struct Accumulator {
    loaded_km: Decimal,
    empty_km: Decimal,
    trip_ids: BTreeMap<u64, ()>,
}

/// Tổng hợp km theo xe trong khoảng ngày `[from, to]` giờ Việt Nam, cộng từ `trip_legs` của mọi chuyến
/// đã kết thúc (hoàn thành hoặc hủy đã chạy) để khớp báo cáo km theo lái xe. Danh sách xe rỗng báo cáo
/// mọi xe có chuyến trong kỳ.
pub async fn vehicle_km_summary(vehicle_ids: &[u64], from: Date, to: Date) -> laravel::Result<Vec<VehicleKmRow>> {
    let (from_ts, to_ts) = super::vn_date_bounds(from, to);

    let mut query = Trip::query().filter(
        (Trip::completed_at.ge(from_ts) & Trip::completed_at.lt(to_ts))
            | (Trip::cancelled_at.ge(from_ts) & Trip::cancelled_at.lt(to_ts)),
    );
    if !vehicle_ids.is_empty() {
        query = query.filter(Trip::vehicle_id.is_in(vehicle_ids));
    }
    let trips = query.get().await?;
    if trips.is_empty() {
        return Ok(Vec::new());
    }

    let vehicle_by_trip: BTreeMap<u64, u64> = trips.iter().map(|trip| (trip.id, trip.vehicle_id)).collect();
    let trip_ids: Vec<u64> = trips.iter().map(|trip| trip.id).collect();

    let legs = TripLeg::query().filter(TripLeg::trip_id.is_in(&trip_ids)).get().await?;

    let mut accumulators: BTreeMap<u64, Accumulator> = BTreeMap::new();
    for leg in &legs {
        let Some(&vehicle_id) = vehicle_by_trip.get(&leg.trip_id) else {
            continue;
        };

        let accumulator = accumulators.entry(vehicle_id).or_insert_with(|| Accumulator {
            loaded_km: Decimal::from(0),
            empty_km: Decimal::from(0),
            trip_ids: BTreeMap::new(),
        });
        accumulator.loaded_km += &leg.loaded_km;
        accumulator.empty_km += &leg.empty_km;
        accumulator.trip_ids.insert(leg.trip_id, ());
    }

    Ok(accumulators
        .into_iter()
        .map(|(vehicle_id, accumulator)| VehicleKmRow {
            vehicle_id,
            loaded_km: accumulator.loaded_km,
            empty_km: accumulator.empty_km,
            trip_count: accumulator.trip_ids.len(),
        })
        .collect())
}
