pub mod completed_trips;
pub mod cycle_start_km;
pub mod documents;
pub mod freight_rates;
pub mod order_packages;
pub mod route_travel_times;

pub use completed_trips::{
    CompletedTripPreview, CompletedTripPreviewRow, import_completed_trips, preview_completed_trips,
};
pub use cycle_start_km::import_cycle_start_km;
pub use documents::import_vehicle_documents;
pub use freight_rates::import_freight_rates;
pub use order_packages::import_order_packages;
pub use route_travel_times::import_route_travel_times;

use std::io::Cursor;

use calamine::{Data, ExcelDateTime, ExcelDateTimeType, Reader, Xlsx, open_workbook_from_rs};
use laravel::db::DatabaseError;
use laravel::numeric::Decimal;
use laravel::time::civil::{self, Date};
use laravel::time::{Timestamp, ToSpan};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";
const MIN_YEAR: i16 = 1900;

/// Lỗi tại một dòng cụ thể khi nhập dữ liệu từ file Excel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportRowError {
    pub row_number: usize,
    pub message: String,
}

/// Kết quả chuẩn của các luồng nhập Excel: số dòng thành công và danh sách lỗi kèm số dòng.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    pub succeeded: usize,
    pub errors: Vec<ImportRowError>,
}

pub(crate) fn open_sheet_rows(xlsx: &[u8], preferred_sheet: Option<&str>) -> laravel::Result<Vec<Vec<Data>>> {
    let mut workbook: Xlsx<_> = open_workbook_from_rs(Cursor::new(xlsx))
        .map_err(|error| laravel::Error::msg(format!("cannot read xlsx workbook: {error}")))?;

    let sheet_names = workbook.sheet_names();
    let target_name = preferred_sheet
        .filter(|name| sheet_names.iter().any(|existing| existing == *name))
        .map(str::to_owned)
        .or_else(|| sheet_names.into_iter().next())
        .ok_or_else(|| laravel::Error::msg("xlsx workbook contains no worksheets"))?;

    let range = workbook
        .worksheet_range(&target_name)
        .map_err(|error| laravel::Error::msg(format!("cannot read worksheet {target_name}: {error}")))?;

    Ok(range.rows().map(<[Data]>::to_vec).collect())
}

pub(crate) fn cell_at(row: &[Data], index: Option<usize>) -> &Data {
    index.and_then(|col| row.get(col)).unwrap_or(&Data::Empty)
}

pub(crate) fn cell_text(cell: &Data) -> String {
    match cell {
        Data::Empty => String::new(),
        Data::String(text) => collapse_whitespace(text),
        Data::Int(value) => value.to_string(),
        Data::Float(value) => value.to_string(),
        Data::Bool(value) => value.to_string(),
        Data::DateTime(dt) => dt.to_string(),
        Data::DateTimeIso(text) | Data::DurationIso(text) => collapse_whitespace(text),
        Data::Error(error) => error.to_string(),
    }
}

pub(crate) fn is_blank_row(row: &[Data]) -> bool {
    row.iter().all(|cell| cell_text(cell).is_empty())
}

pub(crate) fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub(crate) fn normalize_key(text: &str) -> String {
    collapse_whitespace(text).to_lowercase()
}

pub(crate) fn normalize_header(text: &str) -> String {
    let mut normalized = normalize_key(text);
    for suffix in ["(*)", "(vnđ)", "(vnd)"] {
        if let Some(stripped) = normalized.strip_suffix(suffix) {
            normalized = stripped.trim().to_owned();
        }
    }

    normalized
}

pub(crate) fn normalize_plate(plate: &str) -> String {
    plate
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|ch| ch.to_ascii_uppercase())
        .collect()
}

pub(crate) fn find_header_row(
    rows: &[Vec<Data>],
    max_search_rows: usize,
    required_any: &[&str],
) -> Option<(usize, Vec<String>)> {
    for (row_index, row) in rows.iter().take(max_search_rows).enumerate() {
        let headers: Vec<String> = row.iter().map(|cell| normalize_header(&cell_text(cell))).collect();
        if required_any
            .iter()
            .any(|expected| headers.iter().any(|header| header == expected))
        {
            return Some((row_index, headers));
        }
    }

    None
}

pub(crate) fn col_index(headers: &[String], aliases: &[&str]) -> Option<usize> {
    headers
        .iter()
        .position(|header| aliases.iter().any(|alias| header == alias))
}

pub(crate) fn parse_date(cell: &Data) -> Option<Date> {
    match cell {
        Data::DateTime(dt) => excel_datetime_to_date(*dt),
        Data::Int(value) if *value > 0 => {
            excel_datetime_to_date(ExcelDateTime::new(*value as f64, ExcelDateTimeType::DateTime, false))
        }
        Data::Float(value) if *value > 0.0 && value.is_finite() => {
            excel_datetime_to_date(ExcelDateTime::new(*value, ExcelDateTimeType::DateTime, false))
        }
        Data::DateTimeIso(text) | Data::String(text) => parse_date_str(text),
        _ => None,
    }
}

pub(crate) fn parse_datetime_vn(cell: &Data) -> Option<Timestamp> {
    match cell {
        Data::DateTime(dt) => excel_datetime_to_vn_timestamp(*dt),
        Data::Float(value) if *value > 0.0 && value.is_finite() => {
            excel_datetime_to_vn_timestamp(ExcelDateTime::new(*value, ExcelDateTimeType::DateTime, false))
        }
        Data::Int(value) if *value > 0 => {
            excel_datetime_to_vn_timestamp(ExcelDateTime::new(*value as f64, ExcelDateTimeType::DateTime, false))
        }
        Data::DateTimeIso(text) | Data::String(text) => parse_datetime_vn_str(text),
        _ => None,
    }
}

pub(crate) fn parse_decimal(cell: &Data) -> Option<Decimal> {
    match cell {
        Data::Int(value) => Some(Decimal::from(*value)),
        Data::Float(value) if value.is_finite() => format!("{value}").parse::<Decimal>().ok(),
        Data::String(text) => parse_number_str(text),
        _ => None,
    }
}

pub(crate) fn is_db_constraint(error: &laravel::Error, constraints: &[&str]) -> bool {
    let Some(constraint) = error
        .downcast_ref::<DatabaseError>()
        .and_then(|db_error| db_error.as_server_error())
        .and_then(|server_error| server_error.constraint.as_deref())
    else {
        return false;
    };

    constraints.contains(&constraint)
}

fn excel_datetime_to_date(dt: ExcelDateTime) -> Option<Date> {
    let (year, month, day, _, _, _, _) = dt.to_ymd_hms_milli();
    let year = i16::try_from(year).ok()?;
    if year < MIN_YEAR {
        return None;
    }

    Date::new(year, i8::try_from(month).ok()?, i8::try_from(day).ok()?).ok()
}

fn excel_datetime_to_vn_timestamp(dt: ExcelDateTime) -> Option<Timestamp> {
    let (year, month, day, hour, minute, second, milli) = dt.to_ymd_hms_milli();
    let year = i16::try_from(year).ok()?;
    if year < MIN_YEAR {
        return None;
    }

    let date = Date::new(year, i8::try_from(month).ok()?, i8::try_from(day).ok()?).ok()?;
    let mut timestamp = date
        .at(
            i8::try_from(hour).ok()?,
            i8::try_from(minute).ok()?,
            i8::try_from(second).ok()?,
            0,
        )
        .in_tz(VIETNAM_TZ)
        .ok()?
        .timestamp();
    if milli >= 500 {
        timestamp = timestamp.checked_add(1.second()).ok()?;
    }

    Some(timestamp)
}

fn parse_date_str(raw: &str) -> Option<Date> {
    let text = raw.trim();
    let date_only = text.split(['T', ' ']).next().unwrap_or(text);

    for sep in ['/', '-', '.'] {
        let parts: Vec<&str> = date_only.split(sep).collect();
        if parts.len() != 3 {
            continue;
        }
        let (year_str, month_str, day_str) = if parts[0].len() == 4 && sep != '.' {
            (parts[0], parts[1], parts[2])
        } else if parts[2].len() == 4 {
            (parts[2], parts[1], parts[0])
        } else {
            continue;
        };

        let year: i16 = year_str.parse().ok()?;
        let month: i8 = month_str.parse().ok()?;
        let day: i8 = day_str.parse().ok()?;
        if year < MIN_YEAR {
            return None;
        }
        if let Ok(date) = civil::Date::new(year, month, day) {
            return Some(date);
        }
    }

    None
}

fn parse_datetime_vn_str(raw: &str) -> Option<Timestamp> {
    let trimmed = raw.trim();
    if let Ok(timestamp) = trimmed.parse::<Timestamp>() {
        return Some(timestamp);
    }

    let normalized = collapse_whitespace(trimmed);
    let (date_part, time_part) = normalized.split_once(' ').or_else(|| normalized.split_once('T'))?;
    let date = parse_date_str(date_part)?;

    let time_clean = time_part.trim_end_matches('Z');
    let time_parts: Vec<&str> = time_clean.split(':').collect();
    if !(2..=3).contains(&time_parts.len()) {
        return None;
    }

    let hour: i8 = time_parts[0].parse().ok()?;
    let minute: i8 = time_parts[1].parse().ok()?;
    let second: i8 = if time_parts.len() == 3 {
        time_parts[2].split('.').next()?.parse().ok()?
    } else {
        0
    };

    date.at(hour, minute, second, 0)
        .in_tz(VIETNAM_TZ)
        .ok()
        .map(|zoned| zoned.timestamp())
}

fn parse_number_str(raw: &str) -> Option<Decimal> {
    let compact: String = raw.chars().filter(|ch| !ch.is_whitespace()).collect();
    if compact.is_empty() {
        return None;
    }

    let (sign, digits) = if let Some(rest) = compact.strip_prefix('-') {
        ("-", rest)
    } else if let Some(rest) = compact.strip_prefix('+') {
        ("", rest)
    } else {
        ("", compact.as_str())
    };
    if digits.is_empty() || !digits.chars().all(|ch| ch.is_ascii_digit() || ch == '.' || ch == ',') {
        return None;
    }

    let last_comma = digits.rfind(',');
    let last_dot = digits.rfind('.');

    let normalized = match (last_comma, last_dot) {
        (Some(comma), Some(dot)) if comma > dot => {
            if !is_grouped_thousands(&digits[..comma], '.') {
                return None;
            }
            digits.replace('.', "").replace(',', ".")
        }
        (Some(_), Some(dot)) => {
            if !is_grouped_thousands(&digits[..dot], ',') {
                return None;
            }
            digits.replace(',', "")
        }
        (Some(_), None) => {
            if is_grouped_thousands(digits, ',') {
                digits.replace(',', "")
            } else if digits.matches(',').count() == 1 {
                digits.replace(',', ".")
            } else {
                return None;
            }
        }
        (None, Some(_)) => {
            if is_grouped_thousands(digits, '.') {
                digits.replace('.', "")
            } else if digits.matches('.').count() == 1 {
                digits.to_owned()
            } else {
                return None;
            }
        }
        (None, None) => digits.to_owned(),
    };

    format!("{sign}{normalized}").parse::<Decimal>().ok()
}

fn is_grouped_thousands(text: &str, sep: char) -> bool {
    let mut parts = text.split(sep);
    let Some(first) = parts.next() else {
        return false;
    };
    if first.is_empty() || first.len() > 3 || !first.chars().all(|ch| ch.is_ascii_digit()) {
        return false;
    }

    let mut count = 0usize;
    for part in parts {
        if part.len() != 3 || !part.chars().all(|ch| ch.is_ascii_digit()) {
            return false;
        }
        count += 1;
    }

    count > 0
}
