use calamine::Data;
use laravel::model::update;
use laravel::numeric::Decimal;

use crate::models::Order;

use super::{
    ImportReport, ImportRowError, cell_at, cell_text, col_index, find_header_row, is_blank_row, open_sheet_rows,
    parse_decimal,
};

const SHEET_NAME: &str = "1.1 Mẫu Upload dữ liệu cân kiện";
const HEADER_SEARCH_ROWS: usize = 10;

/// Cập nhật `total_packages` (PCS) và `total_weight` (GW) cho đơn hàng từ file `.xlsx` theo cột tiêu đề.
/// Dòng thiếu mã đơn, không tìm thấy đơn hoặc sai kiểu số được báo lỗi theo số dòng mà không ảnh hưởng dòng khác.
pub async fn import_order_packages(xlsx: &[u8]) -> laravel::Result<ImportReport> {
    let rows = open_sheet_rows(xlsx, Some(SHEET_NAME))?;
    let Some((header_row_idx, headers)) =
        find_header_row(&rows, HEADER_SEARCH_ROWS, &["mã đơn hàng", "mã đơn", "order_code"])
    else {
        return Err(laravel::Error::msg("missing header row for order packages import"));
    };

    let code_col = col_index(&headers, &["mã đơn hàng", "mã đơn", "order_code"])
        .ok_or_else(|| laravel::Error::msg("missing order code column"))?;
    let pcs_col = col_index(&headers, &["pcs", "số kiện", "tổng số kiện", "total_packages"]);
    let gw_col = col_index(&headers, &["gw", "trọng lượng", "tổng trọng lượng", "total_weight"]);

    let mut report = ImportReport::default();

    for (offset, row) in rows.iter().skip(header_row_idx + 1).enumerate() {
        if is_blank_row(row) {
            continue;
        }
        let row_number = header_row_idx + 1 + offset + 1;

        let order_code = cell_text(cell_at(row, Some(code_col)));
        if order_code.is_empty() {
            report.errors.push(ImportRowError {
                row_number,
                message: "Thiếu mã đơn hàng.".to_owned(),
            });
            continue;
        }

        let packages = match parse_packages(cell_at(row, pcs_col)) {
            Ok(value) => value,
            Err(message) => {
                report.errors.push(ImportRowError { row_number, message });
                continue;
            }
        };

        let weight = match parse_weight(cell_at(row, gw_col)) {
            Ok(value) => value,
            Err(message) => {
                report.errors.push(ImportRowError { row_number, message });
                continue;
            }
        };

        let Some(mut order) = Order::query().filter(Order::order_code.eq(&order_code)).first().await? else {
            report.errors.push(ImportRowError {
                row_number,
                message: format!("Không tìm thấy đơn {order_code}."),
            });
            continue;
        };

        let next_packages = packages.or(order.total_packages);
        let next_weight = weight.or_else(|| order.total_weight.clone());

        update!(order {
            total_packages: next_packages,
            total_weight: next_weight,
        })
        .await?;
        report.succeeded += 1;
    }

    Ok(report)
}

fn parse_packages(cell: &Data) -> Result<Option<i32>, String> {
    if cell_text(cell).is_empty() {
        return Ok(None);
    }

    let Some(decimal) = parse_decimal(cell) else {
        return Err("Số kiện (PCS) không phải là số hợp lệ.".to_owned());
    };
    let rounded = decimal.round(0);
    if rounded != decimal || rounded < Decimal::from(0) {
        return Err("Số kiện (PCS) phải là số nguyên không âm.".to_owned());
    }

    let Some(value) = rounded.to_i64().and_then(|num| i32::try_from(num).ok()) else {
        return Err("Số kiện (PCS) vượt quá giới hạn.".to_owned());
    };

    Ok(Some(value))
}

fn parse_weight(cell: &Data) -> Result<Option<Decimal>, String> {
    if cell_text(cell).is_empty() {
        return Ok(None);
    }

    let Some(decimal) = parse_decimal(cell) else {
        return Err("Trọng lượng (GW) không phải là số hợp lệ.".to_owned());
    };
    if decimal < Decimal::from(0) {
        return Err("Trọng lượng (GW) không được âm.".to_owned());
    }

    Ok(Some(decimal.round(2)))
}
