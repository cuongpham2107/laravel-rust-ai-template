use std::collections::{BTreeSet, HashMap};

use calamine::Data;
use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::jobs::charges::{RecalculateCustomerCharges, RecalculateScope};
use crate::models::{CargoType, Customer, FreightRate, FreightRateTier, PricingMethod, VehicleType, Zone};

use super::{
    ImportReport, ImportRowError, cell_at, cell_text, col_index, collapse_whitespace, find_header_row, is_blank_row,
    is_db_constraint, normalize_key, open_sheet_rows, parse_date, parse_decimal,
};

const PREFERRED_SHEET: &str = "3.1 Đơn giá 1 điểm trả";
const HEADER_SEARCH_ROWS: usize = 10;

struct TonnageColumn {
    col: usize,
    tonnage: Decimal,
    vehicle_type: Option<VehicleType>,
}

struct Columns {
    customer: usize,
    origin: usize,
    destination: usize,
    cargo: Option<usize>,
    rate_type: Option<usize>,
    effective_from: Option<usize>,
    effective_to: Option<usize>,
    notes: Option<usize>,
    vehicle_type: Option<usize>,
    tonnage: Option<usize>,
    from_ton: Option<usize>,
    to_ton: Option<usize>,
    price: Option<usize>,
    tonnage_columns: Vec<TonnageColumn>,
}

struct PlannedTier {
    vehicle_type: Option<VehicleType>,
    tonnage: Option<Decimal>,
    from_ton: Option<Decimal>,
    to_ton: Option<Decimal>,
    price: Decimal,
}

struct ParsedRateRow {
    customer_id: u64,
    origin_zone_id: u64,
    destination_zone_id: u64,
    cargo_type: CargoType,
    rate_type: String,
    pricing_method: PricingMethod,
    effective_from: Option<Date>,
    effective_to: Option<Date>,
    notes: Option<String>,
    tiers: Vec<PlannedTier>,
}

/// Nhập bảng giá cước từ file `.xlsx`, chuẩn hóa `rate_type = "Chuẩn"` thành chuỗi rỗng `""`,
/// kiểm tra ràng buộc ngày/khoảng tấn trong giao dịch có retry và đẩy `RecalculateCustomerCharges`
/// sau khi commit cho từng khách bị ảnh hưởng.
pub async fn import_freight_rates(xlsx: &[u8]) -> laravel::Result<ImportReport> {
    let rows = open_sheet_rows(xlsx, Some(PREFERRED_SHEET))?;
    let Some((header_row_idx, headers)) =
        find_header_row(&rows, HEADER_SEARCH_ROWS, &["khách hàng", "mã khách hàng", "customer"])
    else {
        return Err(laravel::Error::msg("missing header row for freight rates import"));
    };

    let columns = detect_columns(&headers)?;
    let customers = load_customers().await?;
    let zones = load_zones().await?;

    let mut parsed_rows: Vec<(usize, ParsedRateRow)> = Vec::new();
    let mut report = ImportReport::default();

    for (offset, row) in rows.iter().skip(header_row_idx + 1).enumerate() {
        if is_blank_row(row) {
            continue;
        }
        let row_number = header_row_idx + 1 + offset + 1;

        match parse_row(row, &columns, &customers, &zones) {
            Ok(parsed) => parsed_rows.push((row_number, parsed)),
            Err(message) => report.errors.push(ImportRowError { row_number, message }),
        }
    }

    if parsed_rows.is_empty() {
        return Ok(report);
    }

    let (succeeded, db_errors) = db::transaction_with_attempts(3, async |_| {
        let mut succeeded = 0usize;
        let mut db_errors = Vec::new();
        let mut affected_customers: BTreeSet<u64> = BTreeSet::new();

        for (row_number, parsed) in &parsed_rows {
            let outcome = db::transaction(async |_| save_rate_row(parsed).await).await;
            match outcome {
                Ok(Ok(())) => {
                    succeeded += 1;
                    affected_customers.insert(parsed.customer_id);
                }
                Ok(Err(message)) => {
                    db_errors.push(ImportRowError {
                        row_number: *row_number,
                        message,
                    });
                }
                Err(error) if is_rate_constraint_error(&error) => {
                    db_errors.push(ImportRowError {
                        row_number: *row_number,
                        message: "Trùng khoảng ngày hiệu lực hoặc khoảng tấn trong bảng giá.".to_owned(),
                    });
                }
                Err(error) => return Err(error),
            }
        }

        if !affected_customers.is_empty() {
            db::after_commit(move || async move {
                for customer_id in affected_customers {
                    RecalculateCustomerCharges {
                        customer_id,
                        scope: RecalculateScope::Freight,
                    }
                    .dispatch()
                    .await?;
                }
                Ok(())
            })
            .await?;
        }

        Ok((succeeded, db_errors))
    })
    .await?;

    report.succeeded = succeeded;
    report.errors.extend(db_errors);
    report.errors.sort_by_key(|error| error.row_number);

    Ok(report)
}

fn detect_columns(headers: &[String]) -> laravel::Result<Columns> {
    let customer = col_index(headers, &["khách hàng", "mã khách hàng", "customer"])
        .ok_or_else(|| laravel::Error::msg("missing customer column"))?;
    let origin = col_index(
        headers,
        &["vùng đi", "điểm đi viết tắt", "điểm đi", "origin_zone", "origin"],
    )
    .ok_or_else(|| laravel::Error::msg("missing origin zone column"))?;
    let destination = col_index(
        headers,
        &[
            "vùng đến",
            "điểm đến viết tắt",
            "điểm đến",
            "destination_zone",
            "destination",
        ],
    )
    .ok_or_else(|| laravel::Error::msg("missing destination zone column"))?;

    let cargo = col_index(headers, &["loại hàng", "cargo_type"]);
    let rate_type = col_index(headers, &["loại hình", "loại bảng giá", "loại giá", "rate_type"]);
    let effective_from = col_index(headers, &["từ ngày", "hiệu lực từ", "ngày bắt đầu", "effective_from"]);
    let effective_to = col_index(headers, &["đến ngày", "hiệu lực đến", "ngày kết thúc", "effective_to"]);
    let notes = col_index(headers, &["ghi chú", "notes"]);
    let vehicle_type = col_index(headers, &["loại xe", "vehicle_type"]);
    let tonnage = col_index(headers, &["trọng tải", "tấn", "tonnage"]);
    let from_ton = col_index(headers, &["từ tấn", "from_ton"]);
    let to_ton = col_index(headers, &["đến tấn", "to_ton"]);
    let price = col_index(headers, &["đơn giá", "giá", "price"]);

    let known_cols: BTreeSet<usize> = [
        Some(customer),
        Some(origin),
        Some(destination),
        cargo,
        rate_type,
        effective_from,
        effective_to,
        notes,
        vehicle_type,
        tonnage,
        from_ton,
        to_ton,
        price,
    ]
    .into_iter()
    .flatten()
    .collect();

    let mut tonnage_columns = Vec::new();
    if price.is_none() {
        for (col, header) in headers.iter().enumerate() {
            if known_cols.contains(&col) {
                continue;
            }
            if let Some(parsed) = parse_tonnage_header(col, header) {
                tonnage_columns.push(parsed);
            }
        }
    }

    if price.is_none() && tonnage_columns.is_empty() {
        return Err(laravel::Error::msg("missing freight rate price or tonnage columns"));
    }

    Ok(Columns {
        customer,
        origin,
        destination,
        cargo,
        rate_type,
        effective_from,
        effective_to,
        notes,
        vehicle_type,
        tonnage,
        from_ton,
        to_ton,
        price,
        tonnage_columns,
    })
}

fn parse_tonnage_header(col: usize, header: &str) -> Option<TonnageColumn> {
    if header.is_empty() || matches!(header, "stt" | "code" | "mã" | "tuyến") {
        return None;
    }

    let mut num = String::new();
    let mut started = false;
    for ch in header.chars() {
        if ch.is_ascii_digit() {
            num.push(ch);
            started = true;
        } else if started && (ch == '.' || ch == ',') {
            num.push('.');
        } else if started {
            break;
        }
    }
    if num.is_empty() {
        return None;
    }

    let tonnage = num.parse::<Decimal>().ok()?;
    if tonnage <= Decimal::from(0) {
        return None;
    }

    let vehicle_type = if header.contains("cánh dơi") {
        Some(VehicleType::BatWing)
    } else {
        None
    };

    Some(TonnageColumn {
        col,
        tonnage,
        vehicle_type,
    })
}

async fn load_customers() -> laravel::Result<HashMap<String, u64>> {
    let customers = Customer::query().filter(Customer::is_not_deleted()).get().await?;
    let mut map = HashMap::with_capacity(customers.len() * 2);
    for customer in customers {
        map.insert(normalize_key(&customer.code), customer.id);
        map.entry(normalize_key(&customer.name)).or_insert(customer.id);
    }

    Ok(map)
}

async fn load_zones() -> laravel::Result<HashMap<String, u64>> {
    let zones = Zone::query().get().await?;
    let mut map = HashMap::with_capacity(zones.len() * 2);
    for zone in zones {
        map.insert(normalize_key(&zone.code), zone.id);
        map.insert(normalize_key(&zone.name), zone.id);
    }

    Ok(map)
}

fn parse_row(
    row: &[Data],
    columns: &Columns,
    customers: &HashMap<String, u64>,
    zones: &HashMap<String, u64>,
) -> Result<ParsedRateRow, String> {
    let customer_raw = cell_text(cell_at(row, Some(columns.customer)));
    let customer_id = *customers
        .get(&normalize_key(&customer_raw))
        .ok_or_else(|| format!("Không tìm thấy khách hàng \"{customer_raw}\"."))?;

    let origin_raw = cell_text(cell_at(row, Some(columns.origin)));
    let origin_zone_id = *zones
        .get(&normalize_key(&origin_raw))
        .ok_or_else(|| format!("Không tìm thấy vùng đi \"{origin_raw}\"."))?;

    let dest_raw = cell_text(cell_at(row, Some(columns.destination)));
    let destination_zone_id = *zones
        .get(&normalize_key(&dest_raw))
        .ok_or_else(|| format!("Không tìm thấy vùng đến \"{dest_raw}\"."))?;

    let cargo_type = match columns.cargo {
        Some(col) => match normalize_key(&cell_text(cell_at(row, Some(col)))).as_str() {
            "" | "gcr" | "hàng thường" => CargoType::Gcr,
            "dgr" | "hàng nguy hiểm" => CargoType::Dgr,
            other => return Err(format!("Loại hàng \"{other}\" không hợp lệ.")),
        },
        None => CargoType::Gcr,
    };

    let rate_type = normalize_rate_type(&cell_text(cell_at(row, columns.rate_type)));

    let effective_from = parse_optional_date(cell_at(row, columns.effective_from), "từ ngày")?;
    let effective_to = parse_optional_date(cell_at(row, columns.effective_to), "đến ngày")?;
    if let (Some(from), Some(to)) = (effective_from, effective_to)
        && to < from
    {
        return Err("Ngày kết thúc hiệu lực trước ngày bắt đầu.".to_owned());
    }

    let notes = {
        let text = cell_text(cell_at(row, columns.notes));
        (!text.is_empty()).then_some(text)
    };

    let (pricing_method, tiers) = if let Some(price_col) = columns.price {
        parse_explicit_tier(row, columns, price_col)?
    } else {
        parse_tonnage_columns(row, &columns.tonnage_columns)?
    };

    Ok(ParsedRateRow {
        customer_id,
        origin_zone_id,
        destination_zone_id,
        cargo_type,
        rate_type,
        pricing_method,
        effective_from,
        effective_to,
        notes,
        tiers,
    })
}

fn parse_explicit_tier(
    row: &[Data],
    columns: &Columns,
    price_col: usize,
) -> Result<(PricingMethod, Vec<PlannedTier>), String> {
    let price_cell = cell_at(row, Some(price_col));
    let Some(price) = parse_decimal(price_cell) else {
        return Err("Đơn giá không phải là số hợp lệ.".to_owned());
    };
    if price < Decimal::from(0) {
        return Err("Đơn giá không được âm.".to_owned());
    }
    let price = price.round(2);

    let vehicle_type = parse_optional_vehicle_type(cell_at(row, columns.vehicle_type))?;

    let has_from = !cell_text(cell_at(row, columns.from_ton)).is_empty();
    let has_to = !cell_text(cell_at(row, columns.to_ton)).is_empty();
    if has_from || has_to {
        let Some(from_ton) = parse_decimal(cell_at(row, columns.from_ton)) else {
            return Err("Cận dưới khoảng tấn không hợp lệ.".to_owned());
        };
        if from_ton < Decimal::from(0) {
            return Err("Cận dưới khoảng tấn không được âm.".to_owned());
        }
        let to_ton = if has_to {
            let Some(to) = parse_decimal(cell_at(row, columns.to_ton)) else {
                return Err("Cận trên khoảng tấn không hợp lệ.".to_owned());
            };
            if to <= from_ton {
                return Err("Cận trên phải lớn hơn cận dưới khoảng tấn.".to_owned());
            }
            Some(to.round(2))
        } else {
            None
        };

        return Ok((
            PricingMethod::ByWeightRange,
            vec![PlannedTier {
                vehicle_type,
                tonnage: None,
                from_ton: Some(from_ton.round(2)),
                to_ton,
                price,
            }],
        ));
    }

    let Some(tonnage) = parse_decimal(cell_at(row, columns.tonnage)) else {
        return Err("Thiếu hoặc sai định dạng trọng tải.".to_owned());
    };
    if tonnage <= Decimal::from(0) {
        return Err("Trọng tải phải lớn hơn 0.".to_owned());
    }

    Ok((
        PricingMethod::ByVehicle,
        vec![PlannedTier {
            vehicle_type,
            tonnage: Some(tonnage.round(2)),
            from_ton: None,
            to_ton: None,
            price,
        }],
    ))
}

fn parse_tonnage_columns(
    row: &[Data],
    tonnage_columns: &[TonnageColumn],
) -> Result<(PricingMethod, Vec<PlannedTier>), String> {
    let mut tiers = Vec::new();
    for column in tonnage_columns {
        let cell = cell_at(row, Some(column.col));
        if cell_text(cell).is_empty() {
            continue;
        }
        let Some(price) = parse_decimal(cell) else {
            return Err(format!("Đơn giá bậc {}T không phải là số hợp lệ.", column.tonnage));
        };
        if price < Decimal::from(0) {
            return Err(format!("Đơn giá bậc {}T không được âm.", column.tonnage));
        }

        tiers.push(PlannedTier {
            vehicle_type: column.vehicle_type,
            tonnage: Some(column.tonnage.clone()),
            from_ton: None,
            to_ton: None,
            price: price.round(2),
        });
    }

    if tiers.is_empty() {
        return Err("Dòng bảng giá chưa có đơn giá nào.".to_owned());
    }

    Ok((PricingMethod::ByVehicle, tiers))
}

fn parse_optional_date(cell: &Data, label: &str) -> Result<Option<Date>, String> {
    if cell_text(cell).is_empty() {
        return Ok(None);
    }

    parse_date(cell)
        .map(Some)
        .ok_or_else(|| format!("Sai định dạng ngày {label}."))
}

fn parse_optional_vehicle_type(cell: &Data) -> Result<Option<VehicleType>, String> {
    let text = cell_text(cell);
    if text.is_empty() {
        return Ok(None);
    }

    match normalize_key(&text).as_str() {
        "normal" | "thường" | "xe thường" => Ok(Some(VehicleType::Normal)),
        "cold" | "lạnh" | "xe lạnh" => Ok(Some(VehicleType::Cold)),
        "anti_vibration" | "chống rung" => Ok(Some(VehicleType::AntiVibration)),
        "container" => Ok(Some(VehicleType::Container)),
        "flatbed" | "xe sàn" => Ok(Some(VehicleType::Flatbed)),
        "bat_wing" | "cánh dơi" | "xe cánh dơi" => Ok(Some(VehicleType::BatWing)),
        "aviation_security" | "an ninh hàng không" => Ok(Some(VehicleType::AviationSecurity)),
        "other" | "khác" => Ok(Some(VehicleType::Other)),
        _ => Err(format!("Loại xe \"{text}\" không hợp lệ.")),
    }
}

fn normalize_rate_type(raw: &str) -> String {
    let trimmed = collapse_whitespace(raw);
    match normalize_key(&trimmed).as_str() {
        "" | "chuẩn" | "chuan" => String::new(),
        _ => trimmed,
    }
}

async fn save_rate_row(parsed: &ParsedRateRow) -> laravel::Result<Result<(), String>> {
    let mut query = FreightRate::query().filter(
        FreightRate::customer_id.eq(parsed.customer_id)
            & FreightRate::origin_zone_id.eq(parsed.origin_zone_id)
            & FreightRate::destination_zone_id.eq(parsed.destination_zone_id)
            & FreightRate::cargo_type.eq(parsed.cargo_type)
            & FreightRate::rate_type.eq(&parsed.rate_type),
    );
    query = match parsed.effective_from {
        Some(from) => query.filter(FreightRate::effective_from.eq(from)),
        None => query.filter(FreightRate::effective_from.is_null()),
    };
    query = match parsed.effective_to {
        Some(to) => query.filter(FreightRate::effective_to.eq(to)),
        None => query.filter(FreightRate::effective_to.is_null()),
    };

    let (rate_id, existing_tiers) = match query.first().await? {
        Some(mut existing) => {
            update!(existing {
                pricing_method: parsed.pricing_method,
                notes: parsed.notes.clone(),
            })
            .await?;
            let tiers = FreightRateTier::query()
                .filter(FreightRateTier::freight_rate_id.eq(existing.id))
                .get()
                .await?;
            (existing.id, tiers)
        }
        None => {
            let created = create!(FreightRate {
                customer_id: parsed.customer_id,
                origin_zone_id: parsed.origin_zone_id,
                destination_zone_id: parsed.destination_zone_id,
                cargo_type: parsed.cargo_type,
                rate_type: parsed.rate_type.clone(),
                pricing_method: parsed.pricing_method,
                effective_from: parsed.effective_from,
                effective_to: parsed.effective_to,
                notes: parsed.notes.clone(),
            })
            .await?;
            (created.id, Vec::new())
        }
    };

    for tier in &parsed.tiers {
        let existing_tier = existing_tiers.iter().find(|existing| {
            existing.vehicle_type == tier.vehicle_type
                && existing.tonnage == tier.tonnage
                && existing.from_ton == tier.from_ton
                && existing.to_ton == tier.to_ton
        });

        match existing_tier {
            Some(existing) => {
                let mut record = FreightRateTier::find_or_fail(existing.id).await?;
                update!(record {
                    price: tier.price.clone(),
                })
                .await?;
            }
            None => {
                create!(FreightRateTier {
                    freight_rate_id: rate_id,
                    vehicle_type: tier.vehicle_type,
                    tonnage: tier.tonnage.clone(),
                    from_ton: tier.from_ton.clone(),
                    to_ton: tier.to_ton.clone(),
                    price: tier.price.clone(),
                })
                .await?;
            }
        }
    }

    Ok(Ok(()))
}

fn is_rate_constraint_error(error: &laravel::Error) -> bool {
    is_db_constraint(
        error,
        &[
            "freight_rates_dates_exclude",
            "freight_rates_effective_to_check",
            "freight_rate_tiers_tonnage_unique",
            "freight_rate_tiers_range_exclude",
            "freight_rate_tiers_range_check",
        ],
    )
}
