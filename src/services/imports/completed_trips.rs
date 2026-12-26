use std::collections::HashMap;

use calamine::Data;
use laravel::db;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::jobs::charges::CalculateTripCharge;
use crate::models::{
    Area, CargoType, CheckpointType, Customer, Driver, Location, Order, OrderType, RouteStop, StopKind, Trip,
    TripCheckpoint, TripKind, TripLeg, TripStatus, User, Vehicle, VehicleOwnership,
};
use crate::support::km::{self, Crew, Mark, ShiftDriver, TripRun};

use super::{
    ImportReport, ImportRowError, cell_at, cell_text, col_index, find_header_row, is_blank_row, normalize_key,
    normalize_plate, open_sheet_rows, parse_date, parse_datetime_vn, parse_decimal,
};

const HEADER_SEARCH_ROWS: usize = 10;
const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

struct Columns {
    service: usize,
    order_code: Option<usize>,
    date: Option<usize>,
    plate: usize,
    journey: usize,
    loading_at: usize,
    departed_at: usize,
    arrived_at: usize,
    unloaded_at: usize,
    customer: usize,
    cargo: Option<usize>,
    tonnage: Option<usize>,
    area: usize,
    driver: Option<usize>,
    start_km: Option<usize>,
    end_km: Option<usize>,
}

struct MasterData {
    vehicles: HashMap<String, Vehicle>,
    customers: HashMap<String, Customer>,
    areas: HashMap<String, Area>,
    locations: HashMap<String, Vec<Location>>,
    drivers: HashMap<String, u64>,
}

struct ParsedTripRow {
    order_type: OrderType,
    cargo_type: CargoType,
    area_id: u64,
    customer_id: u64,
    vehicle: Vehicle,
    driver_id: Option<u64>,
    pickup: Location,
    delivery: Location,
    chargeable_weight: Option<Decimal>,
    loading_at: Timestamp,
    departed_at: Timestamp,
    arrived_at: Timestamp,
    unloaded_at: Timestamp,
    start_km: Option<Decimal>,
    end_km: Option<Decimal>,
}

/// Kết quả xem trước một dòng trong tệp Excel chuyến hoàn thành trước khi nhập thật.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CompletedTripPreviewRow {
    pub row_number: usize,
    pub plate_number: String,
    pub customer_code: String,
    pub valid: bool,
    pub error: Option<String>,
}

/// Tổng kết bước xem trước tệp Excel chuyến hoàn thành mà không ghi dữ liệu vào DB.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct CompletedTripPreview {
    pub total_rows: usize,
    pub valid_count: usize,
    pub error_count: usize,
    pub rows: Vec<CompletedTripPreviewRow>,
}

/// Phân tích tệp `.xlsx` chuyến hoàn thành và trả về kết quả xem trước từng dòng mà không ghi DB.
pub async fn preview_completed_trips(bytes: &[u8]) -> laravel::Result<CompletedTripPreview> {
    let (rows, header_row_idx, columns) = read_completed_trip_sheet(bytes)?;
    let master = load_master_data().await?;
    let now = laravel::now().timestamp();
    let mut preview = CompletedTripPreview::default();

    for (offset, row) in rows.iter().skip(header_row_idx + 1).enumerate() {
        if is_blank_row(row) {
            continue;
        }
        let row_number = header_row_idx + 1 + offset + 1;
        let plate_number = cell_text(cell_at(row, Some(columns.plate)));
        let customer_code = cell_text(cell_at(row, Some(columns.customer)));
        let outcome = preview_row(row, &columns, &master, now).await;
        preview.total_rows += 1;

        match outcome {
            Ok(()) => {
                preview.valid_count += 1;
                preview.rows.push(CompletedTripPreviewRow {
                    row_number,
                    plate_number,
                    customer_code,
                    valid: true,
                    error: None,
                });
            }
            Err(message) => {
                preview.error_count += 1;
                preview.rows.push(CompletedTripPreviewRow {
                    row_number,
                    plate_number,
                    customer_code,
                    valid: false,
                    error: Some(message),
                });
            }
        }
    }

    Ok(preview)
}

async fn preview_row(row: &[Data], columns: &Columns, master: &MasterData, now: Timestamp) -> Result<(), String> {
    if let Some(col) = columns.order_code {
        let code = cell_text(cell_at(row, Some(col)));
        if !code.is_empty() {
            let exists = Order::query()
                .filter(Order::order_code.eq(&code))
                .exists()
                .await
                .map_err(|error| error.to_string())?;
            if exists {
                return Err(format!("Đơn {code} đã tồn tại."));
            }
            return Err(format!(
                "Không tìm thấy đơn {code}, để trống cột Mã đơn hàng để tự sinh mã."
            ));
        }
    }

    let parsed = parse_row(row, columns, master, now)?;
    compute_trip_legs(&parsed)?;

    Ok(())
}

/// Nhập các chuyến đã hoàn thành bổ sung từ file `.xlsx`: mỗi dòng hợp lệ tạo đơn hàng, chuyến
/// `completed`, các mốc A/B/C/D và chặng `trip_legs` trong một giao dịch riêng.
pub async fn import_completed_trips(xlsx: &[u8], actor: &User) -> laravel::Result<ImportReport> {
    let (rows, header_row_idx, columns) = read_completed_trip_sheet(xlsx)?;
    let master = load_master_data().await?;
    let now = laravel::now().timestamp();
    let mut report = ImportReport::default();

    for (offset, row) in rows.iter().skip(header_row_idx + 1).enumerate() {
        if is_blank_row(row) {
            continue;
        }
        let row_number = header_row_idx + 1 + offset + 1;

        if let Some(col) = columns.order_code {
            let code = cell_text(cell_at(row, Some(col)));
            if !code.is_empty() {
                if Order::query().filter(Order::order_code.eq(&code)).exists().await? {
                    continue;
                }
                report.errors.push(ImportRowError {
                    row_number,
                    message: format!("Không tìm thấy đơn {code}, để trống cột Mã đơn hàng để tự sinh mã."),
                });
                continue;
            }
        }

        let parsed = match parse_row(row, &columns, &master, now) {
            Ok(parsed) => parsed,
            Err(message) => {
                report.errors.push(ImportRowError { row_number, message });
                continue;
            }
        };

        let actor_id = actor.id;
        let outcome = db::transaction(async |_| create_completed_trip(&parsed, actor_id).await).await;
        match outcome {
            Ok(Ok(_trip_id)) => {
                report.succeeded += 1;
            }
            Ok(Err(message)) => {
                report.errors.push(ImportRowError { row_number, message });
            }
            Err(error) => return Err(error),
        }
    }

    Ok(report)
}

fn read_completed_trip_sheet(xlsx: &[u8]) -> laravel::Result<(Vec<Vec<Data>>, usize, Columns)> {
    let rows = open_sheet_rows(xlsx, None)?;
    let Some((header_row_idx, headers)) = find_header_row(&rows, HEADER_SEARCH_ROWS, &["bsx", "biển số xe", "biển số"])
    else {
        return Err(laravel::Error::msg("missing header row for completed trips import"));
    };

    let columns = Columns {
        service: col_index(&headers, &["loại hình phục vụ"])
            .ok_or_else(|| laravel::Error::msg("missing service type column"))?,
        order_code: col_index(&headers, &["mã đơn hàng", "mã đơn"]),
        date: col_index(&headers, &["ngày"]),
        plate: col_index(&headers, &["bsx", "biển số xe", "biển số"])
            .ok_or_else(|| laravel::Error::msg("missing vehicle plate column"))?,
        journey: col_index(&headers, &["hành trình"]).ok_or_else(|| laravel::Error::msg("missing journey column"))?,
        loading_at: col_index(&headers, &["thời gian đóng hàng"])
            .ok_or_else(|| laravel::Error::msg("missing loading time column"))?,
        departed_at: col_index(&headers, &["thời gian xe chạy"])
            .ok_or_else(|| laravel::Error::msg("missing departure time column"))?,
        arrived_at: col_index(&headers, &["thời gian vào kho"])
            .ok_or_else(|| laravel::Error::msg("missing arrival time column"))?,
        unloaded_at: col_index(&headers, &["thời gian hạ hàng"])
            .ok_or_else(|| laravel::Error::msg("missing unloading time column"))?,
        customer: col_index(&headers, &["khách hàng", "mã khách hàng"])
            .ok_or_else(|| laravel::Error::msg("missing customer column"))?,
        cargo: col_index(&headers, &["loại hàng"]),
        tonnage: col_index(&headers, &["trọng tải tính cước"]),
        area: col_index(&headers, &["khu vực"]).ok_or_else(|| laravel::Error::msg("missing area column"))?,
        driver: col_index(&headers, &["lái xe", "mã lái xe", "mã nhân viên"]),
        start_km: col_index(&headers, &["km đầu", "km bắt đầu"]),
        end_km: col_index(&headers, &["km cuối", "km kết thúc"]),
    };

    Ok((rows, header_row_idx, columns))
}

async fn load_master_data() -> laravel::Result<MasterData> {
    let vehicles = Vehicle::query()
        .filter(Vehicle::is_not_deleted())
        .get()
        .await?
        .into_iter()
        .map(|vehicle| (normalize_plate(&vehicle.plate_number), vehicle))
        .collect();

    let customers = Customer::query()
        .filter(Customer::is_not_deleted())
        .get()
        .await?
        .into_iter()
        .map(|customer| (normalize_key(&customer.code), customer))
        .collect();

    let areas = Area::query()
        .get()
        .await?
        .into_iter()
        .map(|area| {
            let key = if area.code.eq_ignore_ascii_case("PROVINCE") {
                normalize_key("Điểm khác")
            } else {
                normalize_key(&area.code)
            };
            (key, area)
        })
        .collect();

    let mut locations: HashMap<String, Vec<Location>> = HashMap::new();
    for location in Location::query().with(Location::zone).get().await? {
        if let Some(code) = &location.code {
            locations.entry(normalize_key(code)).or_default().push(location);
        }
    }

    let mut drivers: HashMap<String, u64> = HashMap::new();
    for driver in Driver::query().with(Driver::user).get().await? {
        if let Some(code) = &driver.user.employee_code {
            drivers.insert(normalize_key(code), driver.id);
        }
        drivers.insert(normalize_key(&driver.user.name), driver.id);
    }

    Ok(MasterData {
        vehicles,
        customers,
        areas,
        locations,
        drivers,
    })
}

fn parse_row(row: &[Data], columns: &Columns, master: &MasterData, now: Timestamp) -> Result<ParsedTripRow, String> {
    let service_raw = cell_text(cell_at(row, Some(columns.service)));
    let order_type = match normalize_key(&service_raw).as_str() {
        "hhhk" => OrderType::Hhhk,
        "hàng ngoài" | "external" => OrderType::External,
        _ => return Err("Loại hình phục vụ phải là \"HHHK\" hoặc \"Hàng ngoài\".".to_owned()),
    };

    let cargo_type = match columns.cargo {
        Some(col) => {
            let raw = cell_text(cell_at(row, Some(col)));
            match normalize_key(&raw).as_str() {
                "gcr" | "hàng thường" | "" => CargoType::Gcr,
                "dgr" | "hàng nguy hiểm" => CargoType::Dgr,
                _ => return Err("Loại hàng phải là \"GCR\" hoặc \"DGR\".".to_owned()),
            }
        }
        None => CargoType::Gcr,
    };

    let area_raw = cell_text(cell_at(row, Some(columns.area)));
    let area = master
        .areas
        .get(&normalize_key(&area_raw))
        .ok_or_else(|| format!("Không tìm thấy khu vực \"{area_raw}\"."))?;

    let plate_raw = cell_text(cell_at(row, Some(columns.plate)));
    let vehicle = master
        .vehicles
        .get(&normalize_plate(&plate_raw))
        .cloned()
        .ok_or_else(|| format!("Không tìm thấy xe \"{plate_raw}\"."))?;

    let customer_raw = cell_text(cell_at(row, Some(columns.customer)));
    let customer = master
        .customers
        .get(&normalize_key(&customer_raw))
        .ok_or_else(|| format!("Không tìm thấy khách hàng \"{customer_raw}\"."))?;

    let journey_raw = cell_text(cell_at(row, Some(columns.journey)));
    let (pickup, delivery) = parse_journey(&journey_raw, area.id, &master.locations)?;

    let chargeable_weight = parse_tonnage(cell_at(row, columns.tonnage), order_type)?;

    let loading_at = parse_datetime_vn(cell_at(row, Some(columns.loading_at)))
        .ok_or_else(|| "Thời gian đóng hàng trống hoặc sai định dạng.".to_owned())?;
    let departed_at = parse_datetime_vn(cell_at(row, Some(columns.departed_at)))
        .ok_or_else(|| "Thời gian xe chạy trống hoặc sai định dạng.".to_owned())?;
    let arrived_at = parse_datetime_vn(cell_at(row, Some(columns.arrived_at)))
        .ok_or_else(|| "Thời gian vào kho trống hoặc sai định dạng.".to_owned())?;
    let unloaded_at = parse_datetime_vn(cell_at(row, Some(columns.unloaded_at)))
        .ok_or_else(|| "Thời gian hạ hàng trống hoặc sai định dạng.".to_owned())?;

    if departed_at < loading_at || arrived_at < departed_at || unloaded_at < arrived_at {
        return Err("Các mốc thời gian A/B/C/D không đúng thứ tự.".to_owned());
    }
    if unloaded_at > now {
        return Err("Thời gian hạ hàng ở tương lai, chỉ nhập chuyến đã chạy xong.".to_owned());
    }

    if let Some(date_col) = columns.date
        && !cell_text(cell_at(row, Some(date_col))).is_empty()
    {
        let row_date = parse_date(cell_at(row, Some(date_col))).ok_or_else(|| "Cột Ngày sai định dạng.".to_owned())?;
        let loading_date = loading_at
            .in_tz(VIETNAM_TZ)
            .expect("Asia/Ho_Chi_Minh is a valid timezone")
            .date();
        if row_date != loading_date {
            return Err("Cột Ngày phải trùng ngày của Thời gian đóng hàng.".to_owned());
        }
    }

    let driver_id = match columns.driver {
        Some(col) => {
            let driver_raw = cell_text(cell_at(row, Some(col)));
            if driver_raw.is_empty() {
                None
            } else {
                let id = master
                    .drivers
                    .get(&normalize_key(&driver_raw))
                    .copied()
                    .ok_or_else(|| format!("Không tìm thấy lái xe \"{driver_raw}\"."))?;
                Some(id)
            }
        }
        None => None,
    };

    let start_km = parse_optional_km(cell_at(row, columns.start_km), "Km đầu")?;
    let end_km = parse_optional_km(cell_at(row, columns.end_km), "Km cuối")?;
    if let (Some(start), Some(end)) = (&start_km, &end_km)
        && end < start
    {
        return Err("Km cuối nhỏ hơn Km đầu.".to_owned());
    }

    Ok(ParsedTripRow {
        order_type,
        cargo_type,
        area_id: area.id,
        customer_id: customer.id,
        vehicle,
        driver_id,
        pickup,
        delivery,
        chargeable_weight,
        loading_at,
        departed_at,
        arrived_at,
        unloaded_at,
        start_km,
        end_km,
    })
}

fn parse_journey(
    journey: &str,
    area_id: u64,
    locations: &HashMap<String, Vec<Location>>,
) -> Result<(Location, Location), String> {
    let parts: Vec<&str> = if journey.contains("->") {
        journey.split("->").map(str::trim).collect()
    } else if journey.contains('→') {
        journey.split('→').map(str::trim).collect()
    } else {
        Vec::new()
    };

    if parts.len() != 2 || parts[0].is_empty() || parts[1].is_empty() {
        return Err(format!(
            "Hành trình \"{journey}\" phải có dạng \"ĐIỂM LẤY -> ĐIỂM TRẢ\"."
        ));
    }

    let pickup = resolve_location(parts[0], area_id, locations)?;
    let delivery = resolve_location(parts[1], area_id, locations)?;

    Ok((pickup, delivery))
}

fn resolve_location(code: &str, area_id: u64, locations: &HashMap<String, Vec<Location>>) -> Result<Location, String> {
    let Some(matches) = locations.get(&normalize_key(code)) else {
        return Err(format!("Không tìm thấy địa điểm \"{code}\"."));
    };

    if matches.len() == 1 {
        return Ok(matches[0].clone());
    }

    let in_area: Vec<&Location> = matches
        .iter()
        .filter(|location| location.zone.as_ref().is_some_and(|zone| zone.area_id == area_id))
        .collect();
    if in_area.len() == 1 {
        return Ok(in_area[0].clone());
    }

    Err(format!("Mã địa điểm \"{code}\" bị trùng, không xác định được."))
}

fn parse_tonnage(cell: &Data, order_type: OrderType) -> Result<Option<Decimal>, String> {
    const OPTIONS: [&str; 9] = ["1.25", "1.5", "2.5", "3.5", "5", "7", "8", "10", "14"];

    if cell_text(cell).is_empty() {
        return if order_type == OrderType::External {
            Err("Hàng ngoài phải có Trọng tải tính cước.".to_owned())
        } else {
            Ok(None)
        };
    }

    let Some(weight) = parse_decimal(cell) else {
        return Err("Trọng tải tính cước không phải là số hợp lệ.".to_owned());
    };
    let is_valid = OPTIONS
        .iter()
        .any(|option| weight == option.parse::<Decimal>().expect("valid decimal option"));
    if !is_valid {
        return Err("Trọng tải tính cước phải là một trong: 1.25, 1.5, 2.5, 3.5, 5, 7, 8, 10, 14.".to_owned());
    }

    Ok(Some(weight))
}

fn parse_optional_km(cell: &Data, label: &str) -> Result<Option<Decimal>, String> {
    if cell_text(cell).is_empty() {
        return Ok(None);
    }

    let Some(value) = parse_decimal(cell) else {
        return Err(format!("{label} không phải là số hợp lệ."));
    };
    if value <= Decimal::from(0) {
        return Err(format!("{label} phải lớn hơn 0."));
    }

    Ok(Some(value.round(1)))
}

async fn create_completed_trip(data: &ParsedTripRow, actor_id: u64) -> laravel::Result<Result<u64, String>> {
    let legs = match compute_trip_legs(data) {
        Ok(legs) => legs,
        Err(message) => return Ok(Err(message)),
    };

    let order = create!(Order {
        order_type: data.order_type,
        area_id: data.area_id,
        customer_id: data.customer_id,
        cargo_type: data.cargo_type,
        chargeable_weight: data.chargeable_weight.clone(),
        planned_loading_at: data.loading_at,
        created_by: actor_id,
    })
    .await?;

    let pickup_stop = create!(RouteStop {
        order_id: order.id,
        kind: StopKind::Pickup,
        sequence: 1_i16,
        location_id: data.pickup.id,
        address: data.pickup.address.clone(),
    })
    .await?;
    let delivery_stop = create!(RouteStop {
        order_id: order.id,
        kind: StopKind::Delivery,
        sequence: 1_i16,
        location_id: data.delivery.id,
        address: data.delivery.address.clone(),
    })
    .await?;

    let trip = create!(Trip {
        kind: TripKind::Cargo,
        status: TripStatus::Completed,
        order_id: order.id,
        vehicle_id: data.vehicle.id,
        driver_id: data.driver_id,
        planned_at: data.loading_at,
        sent_at: data.loading_at,
        started_at: data.loading_at,
        delivered_at: data.unloaded_at,
        completed_at: data.unloaded_at,
        created_by: actor_id,
    })
    .await?;

    let checkpoints = [
        (CheckpointType::Started, None, data.loading_at, data.start_km.clone()),
        (
            CheckpointType::ArrivedPickup,
            Some(pickup_stop.id),
            data.loading_at,
            data.start_km.clone(),
        ),
        (CheckpointType::LeftPickup, Some(pickup_stop.id), data.departed_at, None),
        (
            CheckpointType::ArrivedDelivery,
            Some(delivery_stop.id),
            data.arrived_at,
            None,
        ),
        (
            CheckpointType::Completed,
            Some(delivery_stop.id),
            data.unloaded_at,
            data.end_km.clone(),
        ),
        (CheckpointType::End, None, data.unloaded_at, data.end_km.clone()),
    ];

    for (checkpoint_type, stop_id, occurred_at, km_reading) in checkpoints {
        create!(TripCheckpoint {
            trip_id: trip.id,
            stop_id: stop_id,
            checkpoint_type: checkpoint_type,
            occurred_at: occurred_at,
            km_reading: km_reading,
            driver_id: data.driver_id,
            vehicle_id: data.vehicle.id,
        })
        .await?;
    }

    for (index, leg) in legs.into_iter().enumerate() {
        let sequence = i16::try_from(index + 1).map_err(|_| laravel::Error::msg("too many trip legs"))?;
        create!(TripLeg {
            trip_id: trip.id,
            sequence: sequence,
            driver_id: leg.driver.map(|driver| driver.driver_id),
            start_km: leg.start_km,
            end_km: leg.end_km,
            loaded_km: leg.loaded_km,
            started_at: data.loading_at,
            ended_at: data.unloaded_at,
        })
        .await?;
    }

    if data.order_type == OrderType::External {
        let trip_id = trip.id;
        db::after_commit(move || async move {
            CalculateTripCharge { trip_id }.dispatch().await?;
            Ok(())
        })
        .await?;
    }

    Ok(Ok(trip.id))
}

fn compute_trip_legs(data: &ParsedTripRow) -> Result<Vec<km::Leg>, String> {
    match (data.vehicle.ownership, data.driver_id) {
        (VehicleOwnership::Rent, _) => km::trip_legs(&TripRun {
            kind: TripKind::Cargo,
            delivery_stops: 1,
            marks: Vec::new(),
            crew: Crew::HiredVehicle,
        })
        .map_err(|error| error.to_string()),
        (VehicleOwnership::Company, Some(driver_id)) => {
            let run = TripRun {
                kind: TripKind::Cargo,
                delivery_stops: 1,
                marks: vec![
                    Mark {
                        kind: CheckpointType::Started,
                        at: data.loading_at,
                        km: data.start_km.clone(),
                    },
                    Mark {
                        kind: CheckpointType::ArrivedPickup,
                        at: data.loading_at,
                        km: data.start_km.clone(),
                    },
                    Mark {
                        kind: CheckpointType::Completed,
                        at: data.unloaded_at,
                        km: data.end_km.clone(),
                    },
                    Mark {
                        kind: CheckpointType::End,
                        at: data.unloaded_at,
                        km: data.end_km.clone(),
                    },
                ],
                crew: Crew::CompanyVehicle {
                    first: ShiftDriver {
                        driver_id,
                        shift_id: None,
                    },
                    handovers: Vec::new(),
                },
            };
            km::trip_legs(&run).map_err(|error| error.to_string())
        }
        (VehicleOwnership::Company, None) => {
            let loaded_km = match (&data.start_km, &data.end_km) {
                (Some(start), Some(end)) => end - start,
                _ => Decimal::from(0),
            };
            Ok(vec![km::Leg {
                driver: None,
                start_km: data.start_km.clone(),
                end_km: data.end_km.clone(),
                loaded_km,
            }])
        }
    }
}
