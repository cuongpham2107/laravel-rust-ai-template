use std::collections::HashMap;

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::Timestamp;
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook};
use serde::{Deserialize, Serialize};

use crate::models::{CheckpointType, Driver, Order, OrderType, RouteTravelTime, StopKind, Trip, TripCheckpoint};
use crate::support::km::overlap_minutes;
use crate::support::pricing;

/// Phút chờ của một lái xe trong chi tiết chia theo chặng, bỏ khoảng trống đảo lái.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DriverWaitRow {
    pub driver_name: String,
    pub minutes: u32,
}

/// Một dòng xuất Excel bảng tổng hợp chuyến.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TripExportRow {
    pub trip_id: u64,
    pub plate_number: String,
    pub loading_minutes: u32,
    pub standard_travel_minutes: u32,
    pub warehouse_wait_minutes: u32,
    pub unloading_minutes: u32,
    pub loaded_km: Decimal,
    pub empty_km: Decimal,
    pub driver_waits: Vec<DriverWaitRow>,
}

impl TripExportRow {
    /// Tổng chờ theo công thức: đóng hàng + chờ vào kho + hạ hàng.
    #[must_use]
    pub fn total_wait_minutes(&self) -> u32 {
        self.loading_minutes + self.warehouse_wait_minutes + self.unloading_minutes
    }
}

/// Xuất file `.xlsx` tổng hợp chuyến cho danh sách chuyến đã cho, trực tiếp (không qua job nền).
pub async fn export_trips_xlsx(trip_ids: &[u64]) -> laravel::Result<Vec<u8>> {
    let rows = build_trip_export_rows(trip_ids).await?;

    render_trips_xlsx(&rows)
}

/// Tính các dòng tổng hợp chuyến từ `trip_legs` và `trip_checkpoints`, giữ nguyên thứ tự `trip_ids`.
pub async fn build_trip_export_rows(trip_ids: &[u64]) -> laravel::Result<Vec<TripExportRow>> {
    if trip_ids.is_empty() {
        return Ok(Vec::new());
    }

    let trips = Trip::query()
        .filter(Trip::id.is_in(trip_ids))
        .with((
            Trip::vehicle,
            Trip::stops,
            Trip::order.with((Order::stops, Order::area)),
            Trip::checkpoints,
            Trip::legs.with(crate::models::TripLeg::driver.with(Driver::user)),
        ))
        .get()
        .await?;
    let mut by_id: HashMap<u64, Trip> = trips.into_iter().map(|trip| (trip.id, trip)).collect();

    let mut rows = Vec::with_capacity(trip_ids.len());
    for &trip_id in trip_ids {
        let Some(trip) = by_id.remove(&trip_id) else {
            continue;
        };
        rows.push(build_row(trip).await?);
    }

    Ok(rows)
}

/// Sinh bytes `.xlsx` từ các dòng đã tính sẵn, dùng cho cả xuất trực tiếp và bước ghép lô nền.
pub fn render_trips_xlsx(rows: &[TripExportRow]) -> laravel::Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("TongHopChuyen")?;

    let header_format = Format::new()
        .set_bold()
        .set_align(FormatAlign::Center)
        .set_border(FormatBorder::Thin);
    let text_format = Format::new().set_border(FormatBorder::Thin);
    let number_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Right);

    let headers = [
        "Chuyến",
        "Biển số",
        "Đóng hàng (phút)",
        "Di chuyển định mức (phút)",
        "Chờ vào kho (phút)",
        "Hạ hàng (phút)",
        "Tổng chờ (phút)",
        "Km có hàng",
        "Km không hàng",
        "Chi tiết chờ theo lái xe",
    ];
    for (col, header) in headers.iter().enumerate() {
        worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(0), *header, &header_format)?;
    }

    for (row_offset, row) in rows.iter().enumerate() {
        let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        worksheet.write_number_with_format(row_num, 0, row.trip_id as f64, &number_format)?;
        worksheet.write_string_with_format(row_num, 1, &row.plate_number, &text_format)?;
        worksheet.write_number_with_format(row_num, 2, f64::from(row.loading_minutes), &number_format)?;
        worksheet.write_number_with_format(row_num, 3, f64::from(row.standard_travel_minutes), &number_format)?;
        worksheet.write_number_with_format(row_num, 4, f64::from(row.warehouse_wait_minutes), &number_format)?;
        worksheet.write_number_with_format(row_num, 5, f64::from(row.unloading_minutes), &number_format)?;
        worksheet.write_number_with_format(row_num, 6, f64::from(row.total_wait_minutes()), &number_format)?;
        worksheet.write_number_with_format(row_num, 7, row.loaded_km.to_f64().unwrap_or(0.0), &number_format)?;
        worksheet.write_number_with_format(row_num, 8, row.empty_km.to_f64().unwrap_or(0.0), &number_format)?;
        worksheet.write_string_with_format(row_num, 9, driver_wait_detail(&row.driver_waits), &text_format)?;
    }

    Ok(workbook.save_to_buffer()?)
}

fn driver_wait_detail(driver_waits: &[DriverWaitRow]) -> String {
    driver_waits
        .iter()
        .map(|wait| format!("{}: {}'", wait.driver_name, wait.minutes))
        .collect::<Vec<_>>()
        .join(", ")
}

async fn build_row(trip: Trip) -> laravel::Result<TripExportRow> {
    let (arrived, departed) = stop_checkpoint_times(&trip.checkpoints);

    let mut stops: Vec<_> = trip.stops.iter().collect();
    if let Some(order) = trip.order.as_ref() {
        stops.extend(order.stops.iter());
    }
    let mut pickup_stops: Vec<_> = stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Pickup)
        .copied()
        .collect();
    pickup_stops.sort_by_key(|stop| (stop.sequence, stop.id));
    let mut delivery_stops: Vec<_> = stops
        .iter()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .copied()
        .collect();
    delivery_stops.sort_by_key(|stop| (stop.sequence, stop.id));

    let mut wait_windows = Vec::new();
    let mut loading_minutes = 0u32;
    for stop in &pickup_stops {
        if let (Some(&arrived_at), Some(&departed_at)) = (arrived.get(&stop.id), departed.get(&stop.id)) {
            loading_minutes += minutes_between(arrived_at, departed_at);
            wait_windows.push((arrived_at, departed_at));
        }
    }

    let mut unloading_minutes = 0u32;
    for stop in &delivery_stops {
        if let (Some(&arrived_at), Some(&departed_at)) = (arrived.get(&stop.id), departed.get(&stop.id)) {
            unloading_minutes += minutes_between(arrived_at, departed_at);
            wait_windows.push((arrived_at, departed_at));
        }
    }

    let excess_as_loading = trip.order.as_ref().is_some_and(|order| {
        order.order_type == OrderType::Hhhk && order.area.excess_travel_as_loading && delivery_stops.len() == 1
    });

    let mut ordered_stops = Vec::with_capacity(pickup_stops.len() + delivery_stops.len());
    ordered_stops.extend(pickup_stops.iter().copied());
    ordered_stops.extend(delivery_stops.iter().copied());

    let mut standard_travel_minutes = 0u32;
    let mut warehouse_wait_minutes = 0u32;
    for pair in ordered_stops.windows(2) {
        let (from_stop, to_stop) = (pair[0], pair[1]);
        let (Some(&left_from), Some(&reached_to)) = (departed.get(&from_stop.id), arrived.get(&to_stop.id)) else {
            continue;
        };
        let actual = minutes_between(left_from, reached_to);
        let standard = travel_benchmark(from_stop.location_id, to_stop.location_id).await?;
        let split = pricing::split_travel_time(actual, standard, excess_as_loading);

        standard_travel_minutes += split.moving_minutes;
        warehouse_wait_minutes += split.warehouse_entry_minutes;
        loading_minutes += split.extra_loading_minutes;
    }

    let mut driver_waits: Vec<(i16, DriverWaitRow)> = Vec::new();
    for leg in &trip.legs {
        let (Some(started_at), Some(ended_at)) = (leg.started_at, leg.ended_at) else {
            continue;
        };
        let Some(driver) = leg.driver.as_ref() else {
            continue;
        };

        let minutes: u32 = wait_windows
            .iter()
            .map(|&(from, to)| overlap_minutes(started_at, ended_at, from, to))
            .sum();
        if minutes > 0 {
            driver_waits.push((
                leg.sequence,
                DriverWaitRow {
                    driver_name: driver.user.name.clone(),
                    minutes,
                },
            ));
        }
    }
    driver_waits.sort_by_key(|(sequence, _)| *sequence);

    let (loaded_km, empty_km) = trip
        .legs
        .iter()
        .fold((Decimal::from(0), Decimal::from(0)), |(loaded, empty), leg| {
            (loaded + &leg.loaded_km, empty + &leg.empty_km)
        });

    Ok(TripExportRow {
        trip_id: trip.id,
        plate_number: trip.vehicle.plate_number.clone(),
        loading_minutes,
        standard_travel_minutes,
        warehouse_wait_minutes,
        unloading_minutes,
        loaded_km,
        empty_km,
        driver_waits: driver_waits.into_iter().map(|(_, wait)| wait).collect(),
    })
}

fn stop_checkpoint_times(checkpoints: &[TripCheckpoint]) -> (HashMap<u64, Timestamp>, HashMap<u64, Timestamp>) {
    let mut arrived = HashMap::new();
    let mut departed = HashMap::new();

    for checkpoint in checkpoints {
        let Some(stop_id) = checkpoint.stop_id else {
            continue;
        };
        let at = checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at);

        match checkpoint.checkpoint_type {
            CheckpointType::ArrivedPickup | CheckpointType::ArrivedDelivery => {
                arrived.insert(stop_id, at);
            }
            CheckpointType::LeftPickup | CheckpointType::Completed => {
                departed.insert(stop_id, at);
            }
            _ => {}
        }
    }

    (arrived, departed)
}

async fn travel_benchmark(from_location_id: Option<u64>, to_location_id: Option<u64>) -> laravel::Result<Option<u32>> {
    let (Some(from_location_id), Some(to_location_id)) = (from_location_id, to_location_id) else {
        return Ok(None);
    };

    let benchmark = RouteTravelTime::query()
        .filter(
            RouteTravelTime::is_active.eq(true)
                & RouteTravelTime::from_location_id.eq(from_location_id)
                & RouteTravelTime::to_location_id.eq(to_location_id),
        )
        .first()
        .await?;

    Ok(benchmark.and_then(|benchmark| u32::try_from(benchmark.standard_minutes).ok()))
}

fn minutes_between(start: Timestamp, end: Timestamp) -> u32 {
    let seconds = end.as_second() - start.as_second();
    if seconds <= 0 {
        return 0;
    }

    u32::try_from(seconds / 60).unwrap_or(u32::MAX)
}
