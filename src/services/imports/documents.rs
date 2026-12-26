use std::collections::HashMap;

use calamine::Data;
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::time::civil::Date;

use crate::models::{Document, DocumentType, User, Vehicle};

use super::{
    ImportReport, ImportRowError, cell_at, cell_text, col_index, find_header_row, is_blank_row, normalize_key,
    normalize_plate, open_sheet_rows, parse_date, parse_decimal,
};

const SHEET_NAME: &str = "Giấy tờ xe";
const HEADER_SEARCH_ROWS: usize = 10;

struct Columns {
    plate: usize,
    doc_type: usize,
    number: Option<usize>,
    issued_by: Option<usize>,
    issued_on: Option<usize>,
    expires_on: Option<usize>,
    renewal_cost: Option<usize>,
    last_renewed_on: Option<usize>,
    notes: Option<usize>,
}

struct ParsedDocumentRow {
    vehicle_id: u64,
    doc_type: DocumentType,
    number: Option<String>,
    issued_by: Option<String>,
    issued_on: Option<Date>,
    expires_on: Option<Date>,
    renewal_cost: Option<Decimal>,
    last_renewed_on: Option<Date>,
    notes: Option<String>,
}

/// Nhập giấy tờ xe từ file `.xlsx` theo tên cột tiêu đề; mỗi dòng hợp lệ thêm bản ghi lịch sử mới
/// mà không ghi đè giấy tờ cũ.
pub async fn import_vehicle_documents(xlsx: &[u8], actor: &User) -> laravel::Result<ImportReport> {
    let rows = open_sheet_rows(xlsx, Some(SHEET_NAME))?;
    let Some((header_row_idx, headers)) = find_header_row(&rows, HEADER_SEARCH_ROWS, &["biển số xe", "biển số", "bsx"])
    else {
        return Err(laravel::Error::msg("missing header row for vehicle documents import"));
    };

    let columns = Columns {
        plate: col_index(&headers, &["biển số xe", "biển số", "bsx"])
            .ok_or_else(|| laravel::Error::msg("missing plate column"))?,
        doc_type: col_index(&headers, &["loại giấy tờ", "loại giấy"])
            .ok_or_else(|| laravel::Error::msg("missing document type column"))?,
        number: col_index(&headers, &["số chứng nhận", "số giấy tờ", "số"]),
        issued_by: col_index(&headers, &["nơi cấp"]),
        issued_on: col_index(&headers, &["ngày cấp"]),
        expires_on: col_index(&headers, &["ngày hết hạn"]),
        renewal_cost: col_index(&headers, &["phí gia hạn", "chi phí gia hạn"]),
        last_renewed_on: col_index(&headers, &["gia hạn lần cuối", "ngày gia hạn lần cuối"]),
        notes: col_index(&headers, &["ghi chú"]),
    };

    let vehicles = Vehicle::query().filter(Vehicle::is_not_deleted()).get().await?;
    let vehicle_ids_by_plate: HashMap<String, u64> = vehicles
        .into_iter()
        .map(|vehicle| (normalize_plate(&vehicle.plate_number), vehicle.id))
        .collect();

    let mut report = ImportReport::default();

    for (offset, row) in rows.iter().skip(header_row_idx + 1).enumerate() {
        if is_blank_row(row) {
            continue;
        }
        let row_number = header_row_idx + 1 + offset + 1;

        match parse_row(row, &columns, &vehicle_ids_by_plate) {
            Ok(parsed) => {
                create!(Document {
                    vehicle_id: parsed.vehicle_id,
                    doc_type: parsed.doc_type,
                    number: parsed.number,
                    issued_by: parsed.issued_by,
                    issued_on: parsed.issued_on,
                    expires_on: parsed.expires_on,
                    renewal_cost: parsed.renewal_cost,
                    last_renewed_on: parsed.last_renewed_on,
                    notes: parsed.notes,
                    created_by: actor.id,
                })
                .await?;
                report.succeeded += 1;
            }
            Err(message) => {
                report.errors.push(ImportRowError { row_number, message });
            }
        }
    }

    Ok(report)
}

fn parse_row(
    row: &[Data],
    columns: &Columns,
    vehicle_ids_by_plate: &HashMap<String, u64>,
) -> Result<ParsedDocumentRow, String> {
    let plate = cell_text(cell_at(row, Some(columns.plate)));
    if plate.is_empty() {
        return Err("Thiếu biển số xe.".to_owned());
    }

    let Some(&vehicle_id) = vehicle_ids_by_plate.get(&normalize_plate(&plate)) else {
        return Err(format!("Không tìm thấy xe {plate}."));
    };

    let doc_type_raw = cell_text(cell_at(row, Some(columns.doc_type)));
    let doc_type = parse_vehicle_doc_type(&doc_type_raw)
        .ok_or_else(|| format!("Loại giấy tờ \"{doc_type_raw}\" không hợp lệ."))?;

    let number = optional_text(cell_at(row, columns.number));
    let issued_by = optional_text(cell_at(row, columns.issued_by));
    let issued_on = parse_optional_date(cell_at(row, columns.issued_on), "ngày cấp")?;
    let expires_on = parse_optional_date(cell_at(row, columns.expires_on), "ngày hết hạn")?;

    if let (Some(issued), Some(expires)) = (issued_on, expires_on)
        && expires < issued
    {
        return Err("Ngày hết hạn trước ngày cấp.".to_owned());
    }

    let last_renewed_on = parse_optional_date(cell_at(row, columns.last_renewed_on), "ngày gia hạn lần cuối")?;
    let renewal_cost = parse_optional_cost(cell_at(row, columns.renewal_cost))?;
    let notes = optional_text(cell_at(row, columns.notes));

    Ok(ParsedDocumentRow {
        vehicle_id,
        doc_type,
        number,
        issued_by,
        issued_on,
        expires_on,
        renewal_cost,
        last_renewed_on,
        notes,
    })
}

fn parse_vehicle_doc_type(raw: &str) -> Option<DocumentType> {
    match normalize_key(raw).as_str() {
        "registration" | "đăng ký" | "đăng ký xe" | "dang ky" | "dang ky xe" => Some(DocumentType::Registration),
        "inspection" | "đăng kiểm" | "dang kiem" => Some(DocumentType::Inspection),
        "dangerous_goods_permit"
        | "giấy phép hàng nguy hiểm"
        | "giấy phép vận chuyển hàng nguy hiểm"
        | "hàng nguy hiểm" => Some(DocumentType::DangerousGoodsPermit),
        _ => None,
    }
}

fn optional_text(cell: &Data) -> Option<String> {
    let text = cell_text(cell);
    (!text.is_empty()).then_some(text)
}

fn parse_optional_date(cell: &Data, label: &str) -> Result<Option<Date>, String> {
    if cell_text(cell).is_empty() {
        return Ok(None);
    }

    parse_date(cell)
        .map(Some)
        .ok_or_else(|| format!("Sai định dạng {label} (ngày/tháng/năm)."))
}

fn parse_optional_cost(cell: &Data) -> Result<Option<Decimal>, String> {
    if cell_text(cell).is_empty() {
        return Ok(None);
    }

    let Some(cost) = parse_decimal(cell) else {
        return Err("Phí gia hạn không phải là số hợp lệ.".to_owned());
    };
    if cost < Decimal::from(0) {
        return Err("Phí gia hạn không được âm.".to_owned());
    }

    Ok(Some(cost.round(2)))
}
