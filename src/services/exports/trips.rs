use std::collections::{HashMap, HashSet};

use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::{Dates, Timestamp};
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook};
use serde::{Deserialize, Serialize};

use crate::models::{
    CargoType, CheckpointType, Customer, Driver, FeeType, Location, Order, OrderType, RouteStop, RouteTravelTime,
    StopKind, Trip, TripCharge, TripChargeFee, TripChargeNote, TripCheckpoint,
};
use crate::support::km::overlap_minutes;
use crate::support::pricing;

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";
const EXTERNAL_HEADERS: &[&str] = &[
    "Tên khách hàng",
    "Mã đơn hàng",
    "Ngày phát sinh",
    "BSX",
    "Điểm đóng hàng",
    "Điểm trả hàng",
    "Số Pallet",
    "Loại hàng",
    "Trọng tải tính cước",
    "Thời gian yêu cầu",
    "Thời gian đóng hàng",
    "Thời gian xe chạy",
    "Thời gian di chuyển trung bình",
    "Thời gian đến",
    "Thời gian hạ hàng",
    "Thời gian xe đóng hàng (phút)",
    "Thời gian xe di chuyển (phút)",
    "Thời gian vào kho (phút)",
    "Thời gian xe hạ hàng (phút)",
    "Ghi chú",
    "Hình ảnh chứng từ",
    "Hàng quay đầu",
];
const CHARGE_HEADERS: &[&str] = &[
    "Mã giá",
    "Loại hình tính cước",
    "Loại hình tính phụ phí",
    "Tổng thời gian chờ (phút)",
    "Đơn giá",
    "Tỷ lệ tăng/giảm giá dầu (%)",
    "Đơn giá sau khi điều chỉnh tăng/giảm giá dầu",
    "Chi phí giờ chờ",
];
const CHARGE_TAIL_HEADERS: &[&str] = &[
    "Tổng",
    "VAT (%)",
    "VAT",
    "Thanh toán",
    "Số phiếu giao hàng",
    "Trọng lượng hàng",
    "Trọng lượng tính tiền",
];

/// Phút chờ của một lái xe trong chi tiết chia theo chặng, bỏ khoảng trống đảo lái.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DriverWaitRow {
    pub driver_name: String,
    pub minutes: u32,
    #[serde(default)]
    pub detail: String,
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
    #[serde(default)]
    pub external_orders: Vec<ExternalOrderExport>,
}

/// Dữ liệu một đơn hàng ngoài trên sheet xuất Excel riêng.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExternalOrderExport {
    pub customer: String,
    pub order_code: String,
    pub issue_date: String,
    pub plate_number: String,
    pub pickup: String,
    pub cargo_type: String,
    pub time_required: String,
    pub notes: String,
    pub is_return_load: bool,
    pub points: Vec<ExternalOrderPoint>,
    pub charge: Option<ExternalChargeExport>,
}

/// Một điểm trả hàng của đơn hàng ngoài khi xuất Excel.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ExternalOrderPoint {
    pub is_first: bool,
    pub is_last: bool,
    pub destination: String,
    pub packages: String,
    pub weight: Option<Decimal>,
    pub loading_at: Option<String>,
    pub departed_at: Option<String>,
    pub standard_arrived_at: Option<String>,
    pub arrived_at: Option<String>,
    pub delivered_at: Option<String>,
    pub loading_minutes: Option<u32>,
    pub moving_minutes: Option<u32>,
    pub warehouse_entry_minutes: Option<u32>,
    pub unloading_minutes: Option<u32>,
}

/// Khối cước của đơn hàng ngoài khi xuất Excel.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExternalChargeExport {
    pub price_code: String,
    pub rate_type: String,
    pub surcharge_type: String,
    pub waiting_minutes: i32,
    pub base_price: Option<Decimal>,
    pub fuel_adjustment_percent: Decimal,
    pub adjusted_price: Option<Decimal>,
    pub waiting_fee: Decimal,
    pub fee_rows: Vec<(String, Decimal)>,
    pub subtotal: Decimal,
    pub vat_percent: Decimal,
    pub vat_amount: Decimal,
    pub total: Decimal,
    pub note_number: String,
    pub actual_weight: Option<Decimal>,
    pub chargeable_weight: Option<Decimal>,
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

    let external_orders: Vec<&ExternalOrderExport> = rows.iter().flat_map(|row| row.external_orders.iter()).collect();
    render_external_sheet(&mut workbook, &external_orders)?;

    Ok(workbook.save_to_buffer()?)
}

fn driver_wait_detail(driver_waits: &[DriverWaitRow]) -> String {
    driver_waits
        .iter()
        .map(|wait| {
            if wait.detail.is_empty() {
                format!("{}: {}'", wait.driver_name, wait.minutes)
            } else {
                format!("{}: {}' ({})", wait.driver_name, wait.minutes, wait.detail)
            }
        })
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

    let mut loading_windows = Vec::new();
    let mut travel_windows = Vec::new();
    let mut unloading_windows = Vec::new();
    let mut loading_minutes = 0u32;
    for stop in &pickup_stops {
        if let (Some(&arrived_at), Some(&departed_at)) = (arrived.get(&stop.id), departed.get(&stop.id)) {
            loading_minutes += minutes_between(arrived_at, departed_at);
            if departed_at > arrived_at {
                loading_windows.push((arrived_at, departed_at));
            }
        }
    }

    let mut unloading_minutes = 0u32;
    for stop in &delivery_stops {
        if let (Some(&arrived_at), Some(&departed_at)) = (arrived.get(&stop.id), departed.get(&stop.id)) {
            unloading_minutes += minutes_between(arrived_at, departed_at);
            if departed_at > arrived_at {
                unloading_windows.push((arrived_at, departed_at));
            }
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
        if reached_to > left_from {
            travel_windows.push((left_from, reached_to));
        }
    }

    let mut driver_waits: Vec<(i16, DriverWaitRow)> = Vec::new();
    for leg in &trip.legs {
        let (Some(started_at), Some(ended_at)) = (leg.started_at, leg.ended_at) else {
            continue;
        };
        let Some(driver) = leg.driver.as_ref() else {
            continue;
        };

        let mut segments = Vec::new();
        for (label, windows) in [
            ("Đóng", &loading_windows),
            ("Di chuyển", &travel_windows),
            ("Hạ", &unloading_windows),
        ] {
            for &(from, to) in windows.iter() {
                let minutes = overlap_minutes(started_at, ended_at, from, to);
                if minutes > 0 {
                    segments.push((from.max(started_at), to.min(ended_at), label, minutes));
                }
            }
        }
        segments.sort_by_key(|(start, _, _, _)| start.as_second());
        let minutes: u32 = segments.iter().map(|(_, _, _, minutes)| *minutes).sum();
        if minutes > 0 {
            let detail = segments
                .into_iter()
                .map(|(start, end, label, minutes)| format_segment(label, start, end, minutes))
                .collect::<Vec<_>>()
                .join(" + ");
            driver_waits.push((
                leg.sequence,
                DriverWaitRow {
                    driver_name: driver.user.name.clone(),
                    minutes,
                    detail,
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

    let external_orders = build_external_orders(&trip).await?;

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
        external_orders,
    })
}

fn format_segment(label: &str, start: Timestamp, end: Timestamp, minutes: u32) -> String {
    let start_local = start.in_tz(VIETNAM_TZ).ok();
    let end_local = end.in_tz(VIETNAM_TZ).ok();
    match (start_local, end_local) {
        (Some(start), Some(end)) if start.date() == end.date() => {
            format!("{label} {}–{} ({minutes}')", start.format("%H:%M"), end.format("%H:%M"))
        }
        (Some(start), Some(end)) => format!(
            "{label} {}–{} ({minutes}')",
            start.format("%d/%m %H:%M"),
            end.format("%d/%m %H:%M")
        ),
        _ => format!("{label} ({minutes}')"),
    }
}

async fn build_external_orders(trip: &Trip) -> laravel::Result<Vec<ExternalOrderExport>> {
    let Some(order) = trip.order.as_ref() else {
        return Ok(Vec::new());
    };
    if order.order_type != OrderType::External {
        return Ok(Vec::new());
    }

    let customer = Customer::find(order.customer_id).await?;
    let fee_types = FeeType::query()
        .order_by(FeeType::sort_order.asc())
        .order_by(FeeType::id.asc())
        .get()
        .await?;
    let charge = build_external_charge(trip.id, &fee_types).await?;

    let mut stops: Vec<&RouteStop> = order.stops.iter().collect();
    stops.sort_by_key(|stop| (stop.sequence, stop.id));
    let locations = load_locations(&order.stops).await?;
    let pickups: Vec<&RouteStop> = stops
        .iter()
        .copied()
        .filter(|stop| stop.kind == StopKind::Pickup)
        .collect();
    let deliveries: Vec<&RouteStop> = stops
        .iter()
        .copied()
        .filter(|stop| stop.kind == StopKind::Delivery)
        .collect();
    let pickup = pickups.first().copied();
    let pickup_text = pickup.map_or_else(String::new, |stop| stop_address_text(stop, &locations));

    let checkpoints = sorted_checkpoints(&trip.checkpoints);
    let global_arrived_pickup = first_checkpoint(&checkpoints, CheckpointType::ArrivedPickup, None);
    let global_left_pickup = first_checkpoint(&checkpoints, CheckpointType::LeftPickup, None);
    let loaded_at = order.planned_loading_at;
    let loading_base = global_arrived_pickup.map(effective_time).or(loaded_at);
    let departed_base = global_left_pickup
        .map(effective_time)
        .or(trip.started_at)
        .or(loading_base);
    let benchmarks = load_active_benchmarks().await?;

    let points = if deliveries.len() <= 1 {
        let stop = deliveries.first().copied();
        let arrived = first_checkpoint(&checkpoints, CheckpointType::ArrivedDelivery, None)
            .map(effective_time)
            .or_else(|| {
                stop.and_then(|stop| first_checkpoint(&checkpoints, CheckpointType::ArrivedDelivery, Some(stop.id)))
                    .map(effective_time)
            });
        let delivered = last_checkpoint(&checkpoints, CheckpointType::Completed, None)
            .map(effective_time)
            .or_else(|| {
                stop.and_then(|stop| last_checkpoint(&checkpoints, CheckpointType::Completed, Some(stop.id)))
                    .map(effective_time)
            })
            .or(trip.completed_at)
            .or(trip.delivered_at);
        let state = delivery_leg(
            pickup.and_then(|stop| stop.location_id),
            departed_base,
            arrived,
            stop.and_then(|stop| stop.location_id),
            &benchmarks,
        );
        vec![ExternalOrderPoint {
            is_first: true,
            is_last: true,
            destination: stop.map_or_else(String::new, |stop| stop_address_text(stop, &locations)),
            packages: format_packages(order.total_packages),
            weight: order.chargeable_weight.clone(),
            loading_at: loading_base.map(|time| format_local_datetime(Some(time))),
            departed_at: departed_base.map(|time| format_local_datetime(Some(time))),
            standard_arrived_at: state.standard_arrived_at.map(|time| format_local_datetime(Some(time))),
            arrived_at: arrived.map(|time| format_local_datetime(Some(time))),
            delivered_at: delivered.map(|time| format_local_datetime(Some(time))),
            loading_minutes: loading_base
                .zip(departed_base)
                .map(|(from, to)| minutes_between_abs(from, to)),
            moving_minutes: state.moving_minutes,
            warehouse_entry_minutes: state.moving_minutes.map(|_| state.warehouse_entry_minutes),
            unloading_minutes: arrived.zip(delivered).map(|(from, to)| minutes_between_abs(from, to)),
        }]
    } else {
        let global_arrived: Vec<&TripCheckpoint> = checkpoints
            .iter()
            .copied()
            .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::ArrivedDelivery)
            .collect();
        let global_completed: Vec<&TripCheckpoint> = checkpoints
            .iter()
            .copied()
            .filter(|checkpoint| checkpoint.checkpoint_type == CheckpointType::Completed)
            .collect();

        let mut timelines: Vec<(u64, i16, Option<Timestamp>, Option<Timestamp>)> = deliveries
            .iter()
            .enumerate()
            .map(|(index, stop)| {
                let arrived = first_checkpoint(&checkpoints, CheckpointType::ArrivedDelivery, Some(stop.id))
                    .or_else(|| global_arrived.get(index).copied())
                    .map(effective_time);
                let delivered = last_checkpoint(&checkpoints, CheckpointType::Completed, Some(stop.id))
                    .or_else(|| global_completed.get(index).copied())
                    .map(effective_time);
                (stop.id, stop.sequence, arrived, delivered)
            })
            .collect();
        timelines.sort_by_key(|(stop_id, sequence, arrived, delivered)| {
            (
                arrived.or(*delivered).map_or(i64::MAX, |time| time.as_second()),
                delivered.map_or(i64::MAX, |time| time.as_second()),
                *sequence,
                *stop_id,
            )
        });

        let total = timelines.len();
        let mut cursor = departed_base;
        let mut previous_location_id = pickup.and_then(|stop| stop.location_id);
        let mut points = Vec::with_capacity(total);
        for (index, (stop_id, _, arrived, delivered)) in timelines.into_iter().enumerate() {
            let stop = deliveries.iter().copied().find(|stop| stop.id == stop_id);
            let is_first = index == 0;
            let is_last = index + 1 == total;
            let state = delivery_leg(
                previous_location_id,
                cursor,
                arrived,
                stop.and_then(|s| s.location_id),
                &benchmarks,
            );
            points.push(ExternalOrderPoint {
                is_first,
                is_last,
                destination: stop.map_or_else(String::new, |stop| stop_address_text(stop, &locations)),
                packages: if is_first {
                    format_packages(order.total_packages)
                } else {
                    String::new()
                },
                weight: if is_first {
                    order.chargeable_weight.clone()
                } else {
                    None
                },
                loading_at: if is_first {
                    loading_base.map(|time| format_local_datetime(Some(time)))
                } else {
                    None
                },
                departed_at: if is_first {
                    departed_base.map(|time| format_local_datetime(Some(time)))
                } else {
                    None
                },
                standard_arrived_at: state.standard_arrived_at.map(|time| format_local_datetime(Some(time))),
                arrived_at: arrived.map(|time| format_local_datetime(Some(time))),
                delivered_at: delivered.map(|time| format_local_datetime(Some(time))),
                loading_minutes: if is_first {
                    loading_base
                        .zip(departed_base)
                        .map(|(from, to)| minutes_between_abs(from, to))
                } else {
                    None
                },
                moving_minutes: state.moving_minutes,
                warehouse_entry_minutes: state.moving_minutes.map(|_| state.warehouse_entry_minutes),
                unloading_minutes: arrived
                    .zip(delivered)
                    .map(|(from, to)| minutes_between_positive(from, to)),
            });

            for time in [arrived, delivered].into_iter().flatten() {
                if cursor.is_none_or(|current| time > current) {
                    cursor = Some(time);
                }
            }
            if let Some(location_id) = stop.and_then(|stop| stop.location_id) {
                previous_location_id = Some(location_id);
            }
        }
        points
    };

    let issue_date = loading_base.map(format_local_date).unwrap_or_default();

    let customer_label = customer.map_or_else(String::new, |customer| {
        if customer.code.trim().is_empty() {
            customer.name
        } else {
            customer.code
        }
    });

    Ok(vec![ExternalOrderExport {
        customer: customer_label,
        order_code: order.order_code.clone(),
        issue_date,
        plate_number: trip.vehicle.plate_number.clone(),
        pickup: pickup_text,
        cargo_type: cargo_type_label(order.cargo_type).to_owned(),
        time_required: format_local_datetime(loaded_at),
        notes: order.notes.clone().unwrap_or_default(),
        is_return_load: order.is_return_load,
        points,
        charge,
    }])
}

async fn load_locations(stops: &[RouteStop]) -> laravel::Result<HashMap<u64, Location>> {
    let location_ids: Vec<u64> = stops
        .iter()
        .filter_map(|stop| stop.location_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    if location_ids.is_empty() {
        return Ok(HashMap::new());
    }

    let locations = Location::query()
        .filter(Location::id.is_in(&location_ids))
        .get()
        .await?;
    Ok(locations.into_iter().map(|location| (location.id, location)).collect())
}

fn stop_address_text(stop: &RouteStop, locations: &HashMap<u64, Location>) -> String {
    let location = stop.location_id.and_then(|id| locations.get(&id));
    non_blank(location.map(|location| location.name.as_str()))
        .or_else(|| non_blank(stop.address.as_deref()))
        .or_else(|| non_blank(location.and_then(|location| location.address.as_deref())))
        .or_else(|| non_blank(location.and_then(|location| location.code.as_deref())))
        .unwrap_or("")
        .to_owned()
}

fn non_blank(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|text| !text.is_empty())
}

fn cargo_type_label(cargo_type: CargoType) -> &'static str {
    match cargo_type {
        CargoType::Gcr => "GCR",
        CargoType::Dgr => "DGR",
    }
}

fn format_packages(total_packages: Option<i32>) -> String {
    match total_packages {
        Some(count) if count > 0 => format!("{count} Kiện"),
        _ => String::new(),
    }
}

fn effective_time(checkpoint: &TripCheckpoint) -> Timestamp {
    checkpoint.adjusted_at.unwrap_or(checkpoint.occurred_at)
}

fn sorted_checkpoints(checkpoints: &[TripCheckpoint]) -> Vec<&TripCheckpoint> {
    let mut sorted: Vec<&TripCheckpoint> = checkpoints.iter().collect();
    sorted.sort_by_key(|checkpoint| (effective_time(checkpoint).as_second(), checkpoint.id));
    sorted
}

fn first_checkpoint<'a>(
    checkpoints: &[&'a TripCheckpoint],
    kind: CheckpointType,
    stop_id: Option<u64>,
) -> Option<&'a TripCheckpoint> {
    checkpoints.iter().copied().find(|checkpoint| {
        checkpoint.checkpoint_type == kind && stop_id.is_none_or(|id| checkpoint.stop_id == Some(id))
    })
}

fn last_checkpoint<'a>(
    checkpoints: &[&'a TripCheckpoint],
    kind: CheckpointType,
    stop_id: Option<u64>,
) -> Option<&'a TripCheckpoint> {
    checkpoints.iter().rev().copied().find(|checkpoint| {
        checkpoint.checkpoint_type == kind && stop_id.is_none_or(|id| checkpoint.stop_id == Some(id))
    })
}

async fn load_active_benchmarks() -> laravel::Result<HashMap<(u64, u64), u32>> {
    let benchmarks = RouteTravelTime::query()
        .filter(RouteTravelTime::is_active.eq(true))
        .get()
        .await?;
    Ok(benchmarks
        .into_iter()
        .filter_map(|benchmark| {
            u32::try_from(benchmark.standard_minutes)
                .ok()
                .map(|minutes| ((benchmark.from_location_id, benchmark.to_location_id), minutes))
        })
        .collect())
}

struct DeliveryLegState {
    moving_minutes: Option<u32>,
    warehouse_entry_minutes: u32,
    standard_arrived_at: Option<Timestamp>,
}

fn delivery_leg(
    from_location_id: Option<u64>,
    cursor: Option<Timestamp>,
    arrived: Option<Timestamp>,
    to_location_id: Option<u64>,
    benchmarks: &HashMap<(u64, u64), u32>,
) -> DeliveryLegState {
    let actual_travel = cursor
        .zip(arrived)
        .map(|(from, to)| if to > from { minutes_between(from, to) } else { 0 });
    let split = actual_travel.map(|actual| {
        let standard = from_location_id
            .zip(to_location_id)
            .and_then(|(from, to)| benchmarks.get(&(from, to)).copied());
        let moving = standard.map_or(actual, |standard| actual.min(standard));
        (moving, actual.saturating_sub(moving))
    });
    let warehouse_entry_minutes = split.map_or(0, |(_, warehouse)| warehouse);
    DeliveryLegState {
        moving_minutes: split.map(|(moving, _)| moving),
        warehouse_entry_minutes,
        standard_arrived_at: arrived.map(|time| shift_minutes(time, -i64::from(warehouse_entry_minutes))),
    }
}

fn shift_minutes(time: Timestamp, delta_minutes: i64) -> Timestamp {
    Timestamp::from_second(time.as_second() + delta_minutes * 60).unwrap_or(time)
}

async fn build_external_charge(trip_id: u64, fee_types: &[FeeType]) -> laravel::Result<Option<ExternalChargeExport>> {
    let Some(charge) = TripCharge::query()
        .filter(TripCharge::trip_id.eq(trip_id))
        .first()
        .await?
    else {
        return Ok(None);
    };
    let fees = TripChargeFee::query()
        .filter(TripChargeFee::trip_charge_id.eq(charge.id))
        .get()
        .await?;
    let note = TripChargeNote::query()
        .filter(TripChargeNote::trip_charge_id.eq(charge.id))
        .order_by(TripChargeNote::sequence.asc())
        .order_by(TripChargeNote::id.asc())
        .first()
        .await?;
    let fee_rows = fee_types
        .iter()
        .map(|fee_type| {
            let amount: Decimal = fees
                .iter()
                .filter(|fee| fee.fee_type_id == fee_type.id)
                .map(|fee| fee.amount.clone())
                .sum();
            (fee_type.name.clone(), amount)
        })
        .collect();

    Ok(Some(ExternalChargeExport {
        price_code: charge.price_code.unwrap_or_default(),
        rate_type: charge.rate_type,
        surcharge_type: charge.surcharge_type.unwrap_or_default(),
        waiting_minutes: charge.waiting_minutes,
        base_price: charge.base_price,
        fuel_adjustment_percent: charge.fuel_adjustment_percent,
        adjusted_price: charge.adjusted_price,
        waiting_fee: charge.waiting_fee,
        fee_rows,
        subtotal: charge.subtotal,
        vat_percent: charge.vat_percent,
        vat_amount: charge.vat_amount,
        total: charge.total,
        note_number: note.as_ref().and_then(|note| note.number.clone()).unwrap_or_default(),
        actual_weight: note.as_ref().and_then(|note| note.actual_kg.clone()),
        chargeable_weight: note.as_ref().and_then(|note| note.chargeable_kg.clone()),
    }))
}

fn render_external_sheet(workbook: &mut Workbook, orders: &[&ExternalOrderExport]) -> laravel::Result<()> {
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("DonHangNgoai")?;

    let mut fee_names: Vec<String> = Vec::new();
    let mut seen_fees = HashSet::new();
    for order in orders {
        if let Some(charge) = &order.charge {
            for (name, _) in &charge.fee_rows {
                if seen_fees.insert(name.clone()) {
                    fee_names.push(name.clone());
                }
            }
        }
    }

    let mut headers: Vec<String> = Vec::new();
    headers.extend(EXTERNAL_HEADERS.iter().map(|header| (*header).to_owned()));
    headers.extend(CHARGE_HEADERS.iter().map(|header| (*header).to_owned()));
    headers.extend(fee_names.iter().cloned());
    headers.extend(CHARGE_TAIL_HEADERS.iter().map(|header| (*header).to_owned()));
    let last_col = u16::try_from(headers.len().saturating_sub(1)).unwrap_or(0);

    let banner_format = Format::new().set_bold().set_font_size(11);
    let header_format = Format::new()
        .set_bold()
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_text_wrap()
        .set_border(FormatBorder::Thin);
    let center_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);
    let text_format = Format::new().set_border(FormatBorder::Thin);

    let single: Vec<&ExternalOrderExport> = orders.iter().copied().filter(|order| order.points.len() <= 1).collect();
    let multi: Vec<&ExternalOrderExport> = orders.iter().copied().filter(|order| order.points.len() > 1).collect();

    let mut row = 0u32;
    worksheet.merge_range(
        row,
        0,
        row,
        last_col,
        "DỮ LIỆU ĐIỂM ĐÓNG VÀ TRẢ: 1 ĐIỂM",
        &banner_format,
    )?;
    row += 1;
    write_external_headers(worksheet, row, &headers, &header_format)?;
    row += 1;
    if single.is_empty() {
        worksheet.merge_range(row, 0, row, last_col, "Không có dữ liệu", &center_format)?;
        row += 1;
    } else {
        for order in &single {
            let point = order.points.first().cloned().unwrap_or_else(|| ExternalOrderPoint {
                is_first: true,
                is_last: true,
                ..ExternalOrderPoint::default()
            });
            write_external_order_row(worksheet, row, order, &point, &fee_names, &text_format, &center_format)?;
            row += 1;
        }
    }

    row += 1;
    worksheet.merge_range(
        row,
        0,
        row,
        last_col,
        "DỮ LIỆU ĐIỂM ĐÓNG VÀ TRẢ:  NHIỀU ĐIỂM",
        &banner_format,
    )?;
    row += 1;
    write_external_headers(worksheet, row, &headers, &header_format)?;
    row += 1;
    if multi.is_empty() {
        worksheet.merge_range(row, 0, row, last_col, "Không có dữ liệu", &center_format)?;
    } else {
        for order in &multi {
            for point in &order.points {
                write_external_order_row(worksheet, row, order, point, &fee_names, &text_format, &center_format)?;
                row += 1;
            }
        }
    }

    Ok(())
}

fn write_external_headers(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    headers: &[String],
    format: &Format,
) -> laravel::Result<()> {
    for (col, header) in headers.iter().enumerate() {
        worksheet.write_string_with_format(row, u16::try_from(col).unwrap_or(0), header, format)?;
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn write_external_order_row(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    row: u32,
    order: &ExternalOrderExport,
    point: &ExternalOrderPoint,
    fee_names: &[String],
    text_format: &Format,
    center_format: &Format,
) -> laravel::Result<()> {
    let write_text = |worksheet: &mut rust_xlsxwriter::Worksheet, col: u16, value: &str| -> laravel::Result<()> {
        worksheet.write_string_with_format(row, col, value, text_format)?;
        Ok(())
    };
    let write_optional_number =
        |worksheet: &mut rust_xlsxwriter::Worksheet, col: u16, value: Option<Decimal>| -> laravel::Result<()> {
            if let Some(value) = value {
                worksheet.write_number_with_format(row, col, value.to_f64().unwrap_or(0.0), text_format)?;
            }
            Ok(())
        };
    let write_optional_duration =
        |worksheet: &mut rust_xlsxwriter::Worksheet, col: u16, value: Option<u32>| -> laravel::Result<()> {
            if let Some(value) = value {
                worksheet.write_number_with_format(row, col, f64::from(value), text_format)?;
            }
            Ok(())
        };

    write_text(worksheet, 0, &order.customer)?;
    write_text(worksheet, 1, &order.order_code)?;
    write_text(worksheet, 2, &order.issue_date)?;
    write_text(worksheet, 3, if point.is_first { &order.plate_number } else { "" })?;
    write_text(worksheet, 4, if point.is_first { &order.pickup } else { "" })?;
    write_text(worksheet, 5, &point.destination)?;
    write_text(worksheet, 6, &point.packages)?;
    write_text(worksheet, 7, &order.cargo_type)?;
    write_optional_number(worksheet, 8, point.weight.clone())?;
    write_text(worksheet, 9, &order.time_required)?;
    write_text(worksheet, 10, point.loading_at.as_deref().unwrap_or(""))?;
    write_text(worksheet, 11, point.departed_at.as_deref().unwrap_or(""))?;
    write_text(worksheet, 12, point.standard_arrived_at.as_deref().unwrap_or(""))?;
    write_text(worksheet, 13, point.arrived_at.as_deref().unwrap_or(""))?;
    write_text(worksheet, 14, point.delivered_at.as_deref().unwrap_or(""))?;
    write_optional_duration(worksheet, 15, point.loading_minutes)?;
    write_optional_duration(worksheet, 16, point.moving_minutes)?;
    write_optional_duration(worksheet, 17, point.warehouse_entry_minutes)?;
    write_optional_duration(worksheet, 18, point.unloading_minutes)?;
    write_text(worksheet, 19, if point.is_first { &order.notes } else { "" })?;
    write_text(worksheet, 20, "")?;
    write_text(
        worksheet,
        21,
        if point.is_last && order.is_return_load {
            "Hàng quay đầu"
        } else {
            ""
        },
    )?;

    if point.is_first
        && let Some(charge) = &order.charge
    {
        let fee_amounts: HashMap<&str, &Decimal> = charge
            .fee_rows
            .iter()
            .map(|(name, amount)| (name.as_str(), amount))
            .collect();
        let mut col: u16 = u16::try_from(EXTERNAL_HEADERS.len()).unwrap_or(22);
        for value in [
            charge.price_code.as_str(),
            charge.rate_type.as_str(),
            charge.surcharge_type.as_str(),
        ] {
            worksheet.write_string_with_format(row, col, value, center_format)?;
            col += 1;
        }
        worksheet.write_number_with_format(row, col, f64::from(charge.waiting_minutes), center_format)?;
        col += 1;
        for value in [
            charge.base_price.clone(),
            Some(charge.fuel_adjustment_percent.clone()),
            charge.adjusted_price.clone(),
            Some(charge.waiting_fee.clone()),
        ] {
            if let Some(value) = value {
                worksheet.write_number_with_format(row, col, value.to_f64().unwrap_or(0.0), center_format)?;
            }
            col += 1;
        }
        for name in fee_names {
            let amount = fee_amounts
                .get(name.as_str())
                .map_or(0.0, |amount| amount.to_f64().unwrap_or(0.0));
            worksheet.write_number_with_format(row, col, amount, center_format)?;
            col += 1;
        }
        for value in [
            Some(charge.subtotal.clone()),
            Some(charge.vat_percent.clone()),
            Some(charge.vat_amount.clone()),
            Some(charge.total.clone()),
        ] {
            if let Some(value) = value {
                worksheet.write_number_with_format(row, col, value.to_f64().unwrap_or(0.0), center_format)?;
            }
            col += 1;
        }
        worksheet.write_string_with_format(row, col, &charge.note_number, center_format)?;
        col += 1;
        for value in [charge.actual_weight.clone(), charge.chargeable_weight.clone()] {
            if let Some(value) = value {
                worksheet.write_number_with_format(row, col, value.to_f64().unwrap_or(0.0), center_format)?;
            }
            col += 1;
        }
    }

    Ok(())
}

fn format_local_datetime(time: Option<Timestamp>) -> String {
    time.and_then(|time| time.in_tz(VIETNAM_TZ).ok())
        .map(|time| time.format("%d/%m/%Y %H:%M"))
        .unwrap_or_default()
}

fn format_local_date(time: Timestamp) -> String {
    time.in_tz(VIETNAM_TZ)
        .map(|time| time.format("%d/%m/%Y"))
        .unwrap_or_default()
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

fn minutes_between_abs(first: Timestamp, second: Timestamp) -> u32 {
    let seconds = (second.as_second() - first.as_second()).abs();
    u32::try_from(seconds / 60).unwrap_or(u32::MAX)
}

fn minutes_between_positive(start: Timestamp, end: Timestamp) -> u32 {
    if end > start { minutes_between(start, end) } else { 0 }
}
