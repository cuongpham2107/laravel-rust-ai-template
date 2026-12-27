use laravel::time::{Dates, ToSpan, civil};
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook};

use crate::actions::timesheet::{DayEntry, MonthlyTimesheet};
use crate::models::ShiftType;

type TotalSelector = fn(&crate::actions::timesheet::DailyTotal) -> usize;

const TOTAL_LABELS: [(&str, TotalSelector); 5] = [
    ("Tổng X", |total| total.full),
    ("Tổng X/2", |total| total.morning_half),
    ("Tổng Y/2", |total| total.night_half),
    ("Tổng làm ca ngày (X + X/2)", |total| total.day_total),
    ("Tổng làm ca đêm (X + Y/2)", |total| total.night_total),
];

const LOG_HEADERS: [&str; 11] = [
    "Mã NV",
    "Họ và tên",
    "Ngày công",
    "Giờ vào",
    "Giờ ra",
    "Giờ ca ngày",
    "Giờ ca đêm",
    "Ca chọn trên app",
    "Công tính ra",
    "Ghi chú",
    "Xe",
];

/// Xuất bảng công tháng: sheet 1 mỗi dòng một lái xe, mỗi cột một ngày trong tháng với ký hiệu
/// `X`, `X/2`, `Y/2` hoặc `!` cho ngày thiếu giờ, 5 dòng tổng cuối bảng; sheet 2 là dữ liệu chấm
/// vào/ra gốc từng ca.
pub fn export_timesheet_xlsx(sheet: &MonthlyTimesheet) -> laravel::Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let header_format = Format::new()
        .set_bold()
        .set_align(FormatAlign::Center)
        .set_border(FormatBorder::Thin);
    let cell_format = Format::new()
        .set_align(FormatAlign::Center)
        .set_border(FormatBorder::Thin);
    let total_format = Format::new()
        .set_bold()
        .set_align(FormatAlign::Center)
        .set_border(FormatBorder::Thin);
    let log_text_format = Format::new().set_border(FormatBorder::Thin);
    let log_number_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Right)
        .set_num_format("0.##");

    {
        let worksheet = workbook.add_worksheet();
        worksheet.set_name("BangCong")?;

        let days_in_month = days_in_month(sheet.year, sheet.month);

        worksheet.write_string_with_format(0, 0, "Mã NV", &header_format)?;
        worksheet.write_string_with_format(0, 1, "Lái xe", &header_format)?;
        for day in 1..=days_in_month {
            let col = u16::try_from(day + 1).unwrap_or(u16::MAX);
            worksheet.write_number_with_format(0, col, f64::from(day), &header_format)?;
        }
        let total_col = u16::try_from(days_in_month + 2).unwrap_or(u16::MAX);
        worksheet.write_string_with_format(0, total_col, "Tổng công", &header_format)?;

        for (row_offset, row) in sheet.rows.iter().enumerate() {
            let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
            worksheet.write_string_with_format(row_num, 0, row.employee_code.as_deref().unwrap_or(""), &cell_format)?;
            worksheet.write_string_with_format(row_num, 1, &row.driver_name, &cell_format)?;

            for day in 1..=days_in_month {
                let col = u16::try_from(day + 1).unwrap_or(u16::MAX);
                let symbol = row.days.get(&day).map(day_symbol).unwrap_or("");
                worksheet.write_string_with_format(row_num, col, symbol, &cell_format)?;
            }

            worksheet.write_number_with_format(
                row_num,
                total_col,
                row.total_credit.to_f64().unwrap_or(0.0),
                &total_format,
            )?;
        }

        let first_total_row = u32::try_from(sheet.rows.len() + 1).unwrap_or(u32::MAX);
        for (offset, (label, value)) in TOTAL_LABELS.iter().enumerate() {
            let row_num = first_total_row + u32::try_from(offset).unwrap_or(0);
            worksheet.write_string_with_format(row_num, 0, *label, &total_format)?;
            let mut row_sum = 0usize;
            for total in &sheet.daily_totals {
                let value = value(total);
                row_sum += value;
                let col = u16::try_from(total.day + 1).unwrap_or(u16::MAX);
                worksheet.write_number_with_format(row_num, col, value as f64, &cell_format)?;
            }
            worksheet.write_number_with_format(row_num, total_col, row_sum as f64, &total_format)?;
        }
    }

    {
        let worksheet = workbook.add_worksheet();
        worksheet.set_name("Dữ liệu chấm vào-ra")?;

        for (col, header) in LOG_HEADERS.iter().enumerate() {
            worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(0), *header, &header_format)?;
        }

        for (row_offset, log) in sheet.raw_shifts.iter().enumerate() {
            let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
            let values = [
                (0, log.employee_code.clone().unwrap_or_default()),
                (1, log.driver_name.clone()),
                (2, format_date_vn(&log.date)),
                (3, log.check_in.clone()),
                (4, log.check_out.clone().unwrap_or_else(|| "Đang trong ca".to_owned())),
                (7, shift_label(log.picked).to_owned()),
                (
                    8,
                    match log.computed {
                        Some(computed) => shift_label(computed).to_owned(),
                        None => "Thiếu giờ".to_owned(),
                    },
                ),
                (9, log.mismatch_note.clone().unwrap_or_default()),
                (10, log.plate.clone().unwrap_or_default()),
            ];

            for (col, value) in &values {
                worksheet.write_string_with_format(row_num, *col, value, &log_text_format)?;
            }
            worksheet.write_number_with_format(row_num, 5, log.day_hours, &log_number_format)?;
            worksheet.write_number_with_format(row_num, 6, log.night_hours, &log_number_format)?;
        }
    }

    Ok(workbook.save_to_buffer()?)
}

fn format_date_vn(date: &str) -> String {
    let mut parts = date.split('-');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(year), Some(month), Some(day)) => format!("{day}/{month}/{year}"),
        _ => date.to_owned(),
    }
}

fn shift_label(shift_type: ShiftType) -> &'static str {
    match shift_type {
        ShiftType::Full => "X",
        ShiftType::MorningHalf => "X/2",
        ShiftType::NightHalf => "Y/2",
    }
}

fn day_symbol(entry: &DayEntry) -> &'static str {
    if entry.is_short {
        return "!";
    }

    match entry.credit {
        Some(ShiftType::Full) => "X",
        Some(ShiftType::MorningHalf) => "X/2",
        Some(ShiftType::NightHalf) => "Y/2",
        None => "!",
    }
}

fn days_in_month(year: i32, month: u8) -> i8 {
    let year = i16::try_from(year).unwrap_or(2000);
    let month = i8::try_from(month).unwrap_or(1);

    civil::date(year, month, 1)
        .plus(1.month())
        .yesterday()
        .expect("civil dates always have a yesterday")
        .day()
}
