use std::collections::{HashMap, HashSet};

use laravel::numeric::Decimal;
use laravel::time::civil::Date;
use rust_xlsxwriter::utility::column_number_to_name;
use rust_xlsxwriter::{Color, ExcelDateTime, Format, FormatAlign, FormatBorder, Formula, Workbook};

use crate::actions::settlements::{InvoiceDetails, SettlementError};
use crate::models::{SettlementItemKind, TripSettlement};
use crate::support::money_words::vnd_to_vietnamese_words;

/// Tùy chọn tiêu đề, ngày ký và dòng hóa đơn trên đầu tờ bảng kê Excel.
#[derive(Clone, Debug, Default)]
pub struct ExportOptions {
    pub title: Option<String>,
    pub sign_date: Option<Date>,
    pub invoice: Option<InvoiceDetails>,
}

/// Kết quả sinh file Excel gồm dữ liệu nhị phân `.xlsx`, danh sách ID bản chốt đã xuất và tên phí
/// chưa có cột riêng.
#[derive(Clone, Debug)]
pub struct BuiltStatement {
    pub xlsx_bytes: Vec<u8>,
    pub settlement_ids: Vec<u64>,
    pub unmapped_fees: Vec<String>,
}

#[derive(Clone, Copy)]
enum ColumnKind {
    RowNumber,
    RunOn,
    PlateNumber,
    VehicleType,
    Tonnage,
    OriginZone,
    DestinationZone,
    PickupAddress,
    DeliveryAddress,
    Freight,
    WaitingFee,
    Fee { code: &'static str },
    FeeRest,
    Subtotal,
    VatAmount,
    Total,
}

impl ColumnKind {
    fn is_money(self) -> bool {
        matches!(
            self,
            Self::Freight
                | Self::WaitingFee
                | Self::Fee { .. }
                | Self::FeeRest
                | Self::Subtotal
                | Self::VatAmount
                | Self::Total
        )
    }
}

#[derive(Clone, Copy)]
struct ColumnDef {
    group: &'static str,
    header: &'static str,
    width: f64,
    kind: ColumnKind,
}

struct StatementTemplate {
    key: &'static str,
    default_title: &'static str,
    columns: &'static [ColumnDef],
}

const ADVANT_COLUMNS: &[ColumnDef] = &[
    ColumnDef {
        group: "STT",
        header: "STT",
        width: 6.0,
        kind: ColumnKind::RowNumber,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Ngày chạy",
        width: 12.0,
        kind: ColumnKind::RunOn,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Biển số",
        width: 14.0,
        kind: ColumnKind::PlateNumber,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Tải trọng",
        width: 10.0,
        kind: ColumnKind::Tonnage,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Điểm lấy hàng",
        width: 24.0,
        kind: ColumnKind::PickupAddress,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Điểm giao hàng",
        width: 24.0,
        kind: ColumnKind::DeliveryAddress,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Cước vận chuyển",
        width: 16.0,
        kind: ColumnKind::Freight,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí chờ",
        width: 14.0,
        kind: ColumnKind::WaitingFee,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí VCHNH",
        width: 14.0,
        kind: ColumnKind::Fee { code: "dgr_permit" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí nâng hạ",
        width: 14.0,
        kind: ColumnKind::Fee { code: "lift" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí khác",
        width: 14.0,
        kind: ColumnKind::FeeRest,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Cộng trước VAT",
        width: 16.0,
        kind: ColumnKind::Subtotal,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "VAT",
        width: 14.0,
        kind: ColumnKind::VatAmount,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Tổng cộng",
        width: 16.0,
        kind: ColumnKind::Total,
    },
];

const ALSB_COLUMNS: &[ColumnDef] = &[
    ColumnDef {
        group: "STT",
        header: "STT",
        width: 6.0,
        kind: ColumnKind::RowNumber,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Ngày chạy",
        width: 12.0,
        kind: ColumnKind::RunOn,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Biển số",
        width: 14.0,
        kind: ColumnKind::PlateNumber,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Loại xe",
        width: 12.0,
        kind: ColumnKind::VehicleType,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Vùng đi",
        width: 18.0,
        kind: ColumnKind::OriginZone,
    },
    ColumnDef {
        group: "Thông tin chuyến",
        header: "Vùng đến",
        width: 18.0,
        kind: ColumnKind::DestinationZone,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Cước vận chuyển",
        width: 16.0,
        kind: ColumnKind::Freight,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí chờ",
        width: 14.0,
        kind: ColumnKind::WaitingFee,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí VCHNH",
        width: 14.0,
        kind: ColumnKind::Fee { code: "dgr_permit" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí bốc xếp",
        width: 14.0,
        kind: ColumnKind::Fee { code: "loading" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí khác",
        width: 14.0,
        kind: ColumnKind::FeeRest,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Cộng trước VAT",
        width: 16.0,
        kind: ColumnKind::Subtotal,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "VAT",
        width: 14.0,
        kind: ColumnKind::VatAmount,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Tổng cộng",
        width: 16.0,
        kind: ColumnKind::Total,
    },
];

const ASGL_COLUMNS: &[ColumnDef] = &[
    ColumnDef {
        group: "STT",
        header: "STT",
        width: 6.0,
        kind: ColumnKind::RowNumber,
    },
    ColumnDef {
        group: "Thông tin vận chuyển",
        header: "Ngày chạy",
        width: 12.0,
        kind: ColumnKind::RunOn,
    },
    ColumnDef {
        group: "Thông tin vận chuyển",
        header: "Biển số",
        width: 14.0,
        kind: ColumnKind::PlateNumber,
    },
    ColumnDef {
        group: "Thông tin vận chuyển",
        header: "Tải trọng",
        width: 10.0,
        kind: ColumnKind::Tonnage,
    },
    ColumnDef {
        group: "Thông tin vận chuyển",
        header: "Vùng đi",
        width: 18.0,
        kind: ColumnKind::OriginZone,
    },
    ColumnDef {
        group: "Thông tin vận chuyển",
        header: "Vùng đến",
        width: 18.0,
        kind: ColumnKind::DestinationZone,
    },
    ColumnDef {
        group: "Thông tin vận chuyển",
        header: "Điểm lấy hàng",
        width: 24.0,
        kind: ColumnKind::PickupAddress,
    },
    ColumnDef {
        group: "Thông tin vận chuyển",
        header: "Điểm giao hàng",
        width: 24.0,
        kind: ColumnKind::DeliveryAddress,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Cước vận chuyển",
        width: 16.0,
        kind: ColumnKind::Freight,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí chờ",
        width: 14.0,
        kind: ColumnKind::WaitingFee,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí VCHNH",
        width: 14.0,
        kind: ColumnKind::Fee { code: "dgr_permit" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí nâng hạ",
        width: 14.0,
        kind: ColumnKind::Fee { code: "lift" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí bốc xếp",
        width: 14.0,
        kind: ColumnKind::Fee { code: "loading" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí khác",
        width: 14.0,
        kind: ColumnKind::FeeRest,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Cộng trước VAT",
        width: 16.0,
        kind: ColumnKind::Subtotal,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "VAT",
        width: 14.0,
        kind: ColumnKind::VatAmount,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Tổng cộng",
        width: 16.0,
        kind: ColumnKind::Total,
    },
];

const ASGL_HANG_LE_COLUMNS: &[ColumnDef] = &[
    ColumnDef {
        group: "STT",
        header: "STT",
        width: 6.0,
        kind: ColumnKind::RowNumber,
    },
    ColumnDef {
        group: "Thông tin hàng lẻ",
        header: "Ngày chạy",
        width: 12.0,
        kind: ColumnKind::RunOn,
    },
    ColumnDef {
        group: "Thông tin hàng lẻ",
        header: "Biển số",
        width: 14.0,
        kind: ColumnKind::PlateNumber,
    },
    ColumnDef {
        group: "Thông tin hàng lẻ",
        header: "Điểm lấy hàng",
        width: 24.0,
        kind: ColumnKind::PickupAddress,
    },
    ColumnDef {
        group: "Thông tin hàng lẻ",
        header: "Điểm giao hàng",
        width: 24.0,
        kind: ColumnKind::DeliveryAddress,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Cước vận chuyển",
        width: 16.0,
        kind: ColumnKind::Freight,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí chờ",
        width: 14.0,
        kind: ColumnKind::WaitingFee,
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí VCHNH",
        width: 14.0,
        kind: ColumnKind::Fee { code: "dgr_permit" },
    },
    ColumnDef {
        group: "Chi tiết cước phí (VNĐ)",
        header: "Phí khác",
        width: 14.0,
        kind: ColumnKind::FeeRest,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Cộng trước VAT",
        width: 16.0,
        kind: ColumnKind::Subtotal,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "VAT",
        width: 14.0,
        kind: ColumnKind::VatAmount,
    },
    ColumnDef {
        group: "Tổng hợp thanh toán (VNĐ)",
        header: "Tổng cộng",
        width: 16.0,
        kind: ColumnKind::Total,
    },
];

const TEMPLATES: &[StatementTemplate] = &[
    StatementTemplate {
        key: "ADVANT",
        default_title: "BẢNG KÊ CƯỚC VẬN CHUYỂN - ADVANT",
        columns: ADVANT_COLUMNS,
    },
    StatementTemplate {
        key: "ALSB",
        default_title: "BẢNG KÊ CƯỚC VẬN CHUYỂN - ALSB",
        columns: ALSB_COLUMNS,
    },
    StatementTemplate {
        key: "ASGL",
        default_title: "BẢNG KÊ CƯỚC VẬN CHUYỂN - ASGL",
        columns: ASGL_COLUMNS,
    },
    StatementTemplate {
        key: "ASGL_HANG_LE",
        default_title: "BẢNG KÊ CƯỚC HÀNG LẺ - ASGL",
        columns: ASGL_HANG_LE_COLUMNS,
    },
];

/// Sinh file `.xlsx` theo mẫu khách hoàn toàn từ các bản chốt hiệu lực.
pub async fn build_xlsx(
    customer_id: u64,
    template_key: &str,
    settlement_ids: &[u64],
    options: &ExportOptions,
) -> laravel::Result<BuiltStatement> {
    let template = find_template(template_key)?;
    if settlement_ids.is_empty() {
        return Err(SettlementError::UnsettledTrips { trip_ids: Vec::new() }.into());
    }

    let loaded = TripSettlement::query()
        .with(TripSettlement::items)
        .filter(TripSettlement::id.is_in(settlement_ids))
        .get()
        .await?;
    let by_id: HashMap<u64, TripSettlement> = loaded
        .into_iter()
        .map(|settlement| (settlement.id, settlement))
        .collect();

    let mut ordered = Vec::with_capacity(settlement_ids.len());
    let mut unsettled_trip_ids = Vec::new();
    for &id in settlement_ids {
        match by_id.get(&id) {
            Some(settlement) if settlement.customer_id == customer_id && settlement.voided_at.is_none() => {
                ordered.push(settlement.clone());
            }
            Some(settlement) => unsettled_trip_ids.push(settlement.trip_id),
            None => unsettled_trip_ids.push(id),
        }
    }

    if !unsettled_trip_ids.is_empty() {
        return Err(SettlementError::UnsettledTrips {
            trip_ids: unsettled_trip_ids,
        }
        .into());
    }

    render_workbook(template, &ordered, options)
}

/// Tìm bản chốt hiệu lực cho danh sách chuyến rồi sinh file `.xlsx`; từ chối nếu bất kỳ chuyến nào
/// chưa có bản chốt hiệu lực.
pub async fn build_xlsx_for_trips(
    customer_id: u64,
    template_key: &str,
    trip_ids: &[u64],
    options: &ExportOptions,
) -> laravel::Result<BuiltStatement> {
    let _template = find_template(template_key)?;
    if trip_ids.is_empty() {
        return Err(SettlementError::UnsettledTrips { trip_ids: Vec::new() }.into());
    }

    let active = TripSettlement::query()
        .filter(
            TripSettlement::trip_id.is_in(trip_ids)
                & TripSettlement::customer_id.eq(customer_id)
                & TripSettlement::voided_at.is_null(),
        )
        .get()
        .await?;
    let by_trip: HashMap<u64, u64> = active
        .into_iter()
        .map(|settlement| (settlement.trip_id, settlement.id))
        .collect();

    let mut settlement_ids = Vec::with_capacity(trip_ids.len());
    let mut missing_trip_ids = Vec::new();
    for &trip_id in trip_ids {
        match by_trip.get(&trip_id) {
            Some(&settlement_id) => settlement_ids.push(settlement_id),
            None => missing_trip_ids.push(trip_id),
        }
    }

    if !missing_trip_ids.is_empty() {
        return Err(SettlementError::UnsettledTrips {
            trip_ids: missing_trip_ids,
        }
        .into());
    }

    build_xlsx(customer_id, template_key, &settlement_ids, options).await
}

fn find_template(key: &str) -> laravel::Result<&'static StatementTemplate> {
    TEMPLATES
        .iter()
        .find(|template| template.key.eq_ignore_ascii_case(key))
        .ok_or_else(|| SettlementError::UnknownTemplate { key: key.to_owned() }.into())
}

fn render_workbook(
    template: &StatementTemplate,
    settlements: &[TripSettlement],
    options: &ExportOptions,
) -> laravel::Result<BuiltStatement> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("BangKe")?;

    let columns = template.columns;
    let last_col = u16::try_from(columns.len().saturating_sub(1)).unwrap_or(0);

    for (col_idx, column) in columns.iter().enumerate() {
        worksheet.set_column_width(u16::try_from(col_idx).unwrap_or(0), column.width)?;
    }

    let title_format = Format::new()
        .set_bold()
        .set_font_size(14)
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter);
    let meta_format = Format::new().set_bold().set_font_size(11);
    let header_format = Format::new()
        .set_bold()
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_text_wrap()
        .set_border(FormatBorder::Thin)
        .set_background_color(Color::RGB(0xE8EEF5));
    let text_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::VerticalCenter);
    let center_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter);
    let date_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_num_format("dd/mm/yyyy");
    let number_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Right)
        .set_align(FormatAlign::VerticalCenter)
        .set_num_format("#,##0");
    let tonnage_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Right)
        .set_align(FormatAlign::VerticalCenter)
        .set_num_format("0.##");
    let total_label_format = Format::new()
        .set_bold()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
        .set_background_color(Color::RGB(0xF5F7FA));
    let total_number_format = Format::new()
        .set_bold()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Right)
        .set_align(FormatAlign::VerticalCenter)
        .set_num_format("#,##0")
        .set_background_color(Color::RGB(0xF5F7FA));
    let words_format = Format::new().set_bold().set_italic();

    let title = options.title.as_deref().unwrap_or(template.default_title);
    worksheet.merge_range(0, 0, 0, last_col, title, &title_format)?;

    let customer_name = settlements
        .first()
        .map(|settlement| settlement.customer_name.as_str())
        .unwrap_or("");
    worksheet.merge_range(1, 0, 1, last_col, &format!("Khách hàng: {customer_name}"), &meta_format)?;

    let mut header_row: u32 = 3;
    if let Some(invoice) = &options.invoice {
        let symbol = invoice.symbol.as_deref().unwrap_or("");
        let invoice_line = if symbol.is_empty() {
            format!("Hóa đơn số: {} - Ngày {}", invoice.number, invoice.date)
        } else {
            format!("Hóa đơn: {symbol} / {} - Ngày {}", invoice.number, invoice.date)
        };
        worksheet.merge_range(2, 0, 2, last_col, &invoice_line, &meta_format)?;
        header_row = 4;
    }

    write_two_tier_headers(worksheet, header_row, columns, &header_format)?;
    let first_data_row = header_row + 2;

    let specific_fee_codes: HashSet<&'static str> = columns
        .iter()
        .filter_map(|col| match col.kind {
            ColumnKind::Fee { code } => Some(code),
            _ => None,
        })
        .collect();

    let mut column_totals = vec![Decimal::from(0); columns.len()];
    let mut unmapped_fees = Vec::new();
    let mut seen_unmapped = HashSet::new();

    for (row_offset, settlement) in settlements.iter().enumerate() {
        let row = first_data_row + u32::try_from(row_offset).unwrap_or(0);
        let fee_breakdown = summarize_fees(settlement, &specific_fee_codes);

        for fee_name in &fee_breakdown.unmapped_names {
            if seen_unmapped.insert(fee_name.clone()) {
                unmapped_fees.push(fee_name.clone());
            }
        }

        for (col_idx, column) in columns.iter().enumerate() {
            let col = u16::try_from(col_idx).unwrap_or(0);
            match column.kind {
                ColumnKind::RowNumber => {
                    worksheet.write_number_with_format(row, col, (row_offset + 1) as f64, &center_format)?;
                }
                ColumnKind::RunOn => {
                    if let Some(run_on) = settlement.run_on {
                        let excel_date = ExcelDateTime::from_ymd(
                            u16::try_from(run_on.year()).unwrap_or(2000),
                            u8::try_from(run_on.month()).unwrap_or(1),
                            u8::try_from(run_on.day()).unwrap_or(1),
                        )?;
                        worksheet.write_datetime_with_format(row, col, &excel_date, &date_format)?;
                    } else {
                        worksheet.write_string_with_format(row, col, "", &center_format)?;
                    }
                }
                ColumnKind::PlateNumber => {
                    worksheet.write_string_with_format(
                        row,
                        col,
                        settlement.plate_number.as_deref().unwrap_or(""),
                        &center_format,
                    )?;
                }
                ColumnKind::VehicleType => {
                    worksheet.write_string_with_format(
                        row,
                        col,
                        settlement.vehicle_type.as_deref().unwrap_or(""),
                        &center_format,
                    )?;
                }
                ColumnKind::Tonnage => {
                    if let Some(tonnage) = &settlement.tonnage {
                        worksheet.write_number_with_format(
                            row,
                            col,
                            tonnage.to_f64().unwrap_or(0.0),
                            &tonnage_format,
                        )?;
                    } else {
                        worksheet.write_string_with_format(row, col, "", &center_format)?;
                    }
                }
                ColumnKind::OriginZone => {
                    worksheet.write_string_with_format(
                        row,
                        col,
                        settlement.origin_zone_name.as_deref().unwrap_or(""),
                        &text_format,
                    )?;
                }
                ColumnKind::DestinationZone => {
                    worksheet.write_string_with_format(
                        row,
                        col,
                        settlement.destination_zone_name.as_deref().unwrap_or(""),
                        &text_format,
                    )?;
                }
                ColumnKind::PickupAddress => {
                    worksheet.write_string_with_format(
                        row,
                        col,
                        settlement.pickup_address.as_deref().unwrap_or(""),
                        &text_format,
                    )?;
                }
                ColumnKind::DeliveryAddress => {
                    worksheet.write_string_with_format(
                        row,
                        col,
                        settlement.delivery_address.as_deref().unwrap_or(""),
                        &text_format,
                    )?;
                }
                ColumnKind::Freight
                | ColumnKind::WaitingFee
                | ColumnKind::Fee { .. }
                | ColumnKind::FeeRest
                | ColumnKind::Subtotal
                | ColumnKind::VatAmount
                | ColumnKind::Total => {
                    let amount = money_value_for_column(column.kind, settlement, &fee_breakdown);
                    column_totals[col_idx] += &amount;
                    worksheet.write_number_with_format(row, col, amount.to_f64().unwrap_or(0.0), &number_format)?;
                }
            }
        }
    }

    let total_row = first_data_row + u32::try_from(settlements.len()).unwrap_or(0);
    let first_money_col = columns.iter().position(|col| col.kind.is_money()).unwrap_or(1);
    if first_money_col > 1 {
        let merge_end = u16::try_from(first_money_col - 1).unwrap_or(0);
        worksheet.merge_range(total_row, 0, total_row, merge_end, "TỔNG CỘNG", &total_label_format)?;
    } else {
        worksheet.write_string_with_format(total_row, 0, "TỔNG CỘNG", &total_label_format)?;
    }

    let first_excel_row = first_data_row + 1;
    let last_excel_row = total_row;
    for (col_idx, column) in columns.iter().enumerate() {
        let col = u16::try_from(col_idx).unwrap_or(0);
        if column.kind.is_money() {
            let col_letter = column_number_to_name(col);
            let sum_formula = format!("=SUM({col_letter}{first_excel_row}:{col_letter}{last_excel_row})");
            let cached = column_totals[col_idx].round(0).with_scale(0).to_string();
            worksheet.write_formula_with_format(
                total_row,
                col,
                Formula::new(sum_formula).set_result(cached),
                &total_number_format,
            )?;
        }
    }

    let grand_total: Decimal = settlements.iter().map(|settlement| settlement.total.clone()).sum();
    let words_row = total_row + 1;
    let money_words = vnd_to_vietnamese_words(grand_total);
    worksheet.merge_range(
        words_row,
        0,
        words_row,
        last_col,
        &format!("Số tiền bằng chữ: {money_words}"),
        &words_format,
    )?;

    if let Some(sign_date) = options.sign_date {
        let sign_row = words_row + 2;
        let sign_col = last_col.saturating_sub(2);
        let sign_text = format!(
            "Ngày {:02} tháng {:02} năm {}",
            sign_date.day(),
            sign_date.month(),
            sign_date.year()
        );
        worksheet.merge_range(sign_row, sign_col, sign_row, last_col, &sign_text, &meta_format)?;
    }

    let xlsx_bytes = workbook.save_to_buffer()?;
    let settlement_ids = settlements.iter().map(|settlement| settlement.id).collect();

    Ok(BuiltStatement {
        xlsx_bytes,
        settlement_ids,
        unmapped_fees,
    })
}

fn write_two_tier_headers(
    worksheet: &mut rust_xlsxwriter::Worksheet,
    tier1_row: u32,
    columns: &[ColumnDef],
    format: &Format,
) -> laravel::Result<()> {
    let tier2_row = tier1_row + 1;
    let mut index = 0;

    while index < columns.len() {
        let group = columns[index].group;
        let mut end = index;
        while end + 1 < columns.len() && columns[end + 1].group == group {
            end += 1;
        }

        let start_col = u16::try_from(index).unwrap_or(0);
        let end_col = u16::try_from(end).unwrap_or(0);

        if start_col == end_col && group == columns[index].header {
            worksheet.merge_range(tier1_row, start_col, tier2_row, start_col, group, format)?;
        } else {
            if start_col == end_col {
                worksheet.write_string_with_format(tier1_row, start_col, group, format)?;
            } else {
                worksheet.merge_range(tier1_row, start_col, tier1_row, end_col, group, format)?;
            }

            for (offset, column) in columns[index..=end].iter().enumerate() {
                let col = start_col + u16::try_from(offset).unwrap_or(0);
                worksheet.write_string_with_format(tier2_row, col, column.header, format)?;
            }
        }

        index = end + 1;
    }

    Ok(())
}

struct FeeBreakdown {
    by_code: HashMap<String, Decimal>,
    rest: Decimal,
    unmapped_names: Vec<String>,
}

fn summarize_fees(settlement: &TripSettlement, specific_codes: &HashSet<&'static str>) -> FeeBreakdown {
    let mut by_code: HashMap<String, Decimal> = HashMap::new();
    let mut rest = Decimal::from(0);
    let mut unmapped_names = Vec::new();
    let mut has_fee_items = false;

    for item in &settlement.items {
        if item.kind != SettlementItemKind::Fee {
            continue;
        }
        has_fee_items = true;
        let (parsed_code, display_name) = parse_fee_description(&item.description);

        if let Some(code) = parsed_code
            && specific_codes.contains(code)
        {
            let entry = by_code.entry(code.to_owned()).or_insert_with(|| Decimal::from(0));
            *entry += &item.amount;
        } else {
            rest += &item.amount;
            unmapped_names.push(display_name.to_owned());
        }
    }

    if !has_fee_items && settlement.other_fees_total > Decimal::from(0) {
        rest = settlement.other_fees_total.clone();
    }

    FeeBreakdown {
        by_code,
        rest,
        unmapped_names,
    }
}

fn parse_fee_description(description: &str) -> (Option<&str>, &str) {
    if let Some(after_open) = description.strip_prefix('[')
        && let Some((code, label)) = after_open.split_once("] ")
        && !code.is_empty()
    {
        return (Some(code), label);
    }

    (None, description)
}

fn money_value_for_column(kind: ColumnKind, settlement: &TripSettlement, fees: &FeeBreakdown) -> Decimal {
    match kind {
        ColumnKind::Freight => settlement.adjusted_price.clone().unwrap_or_else(|| Decimal::from(0)),
        ColumnKind::WaitingFee => settlement.waiting_fee.clone(),
        ColumnKind::Fee { code } => fees.by_code.get(code).cloned().unwrap_or_else(|| Decimal::from(0)),
        ColumnKind::FeeRest => fees.rest.clone(),
        ColumnKind::Subtotal => settlement.subtotal.clone(),
        ColumnKind::VatAmount => settlement.vat_amount.clone(),
        ColumnKind::Total => settlement.total.clone(),
        ColumnKind::RowNumber
        | ColumnKind::RunOn
        | ColumnKind::PlateNumber
        | ColumnKind::VehicleType
        | ColumnKind::Tonnage
        | ColumnKind::OriginZone
        | ColumnKind::DestinationZone
        | ColumnKind::PickupAddress
        | ColumnKind::DeliveryAddress => Decimal::from(0),
    }
}
