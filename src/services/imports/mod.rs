mod order_packages;

pub use order_packages::import_order_packages;

use std::io::Cursor;

use calamine::{Data, Reader, Xlsx, open_workbook_from_rs};
use laravel::numeric::Decimal;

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

fn normalize_key(text: &str) -> String {
    collapse_whitespace(text).to_lowercase()
}

fn normalize_header(text: &str) -> String {
    let mut normalized = normalize_key(text);
    for suffix in ["(*)", "(vnđ)", "(vnd)"] {
        if let Some(stripped) = normalized.strip_suffix(suffix) {
            normalized = stripped.trim().to_owned();
        }
    }

    normalized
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

pub(crate) fn parse_decimal(cell: &Data) -> Option<Decimal> {
    match cell {
        Data::Int(value) => Some(Decimal::from(*value)),
        Data::Float(value) if value.is_finite() => format!("{value}").parse::<Decimal>().ok(),
        Data::String(text) => parse_number_str(text),
        _ => None,
    }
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
