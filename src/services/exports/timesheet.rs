use laravel::prelude::*;
use laravel::time::{ToSpan, civil};
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook};

use crate::actions::timesheet::{DayEntry, MonthlyTimesheet};
use crate::models::ShiftType;

/// Xuất bảng công tháng: mỗi dòng một lái xe, mỗi cột một ngày trong tháng với ký hiệu `X`, `X/2`,
/// `Y/2` hoặc `!` cho ngày thiếu giờ, và cột tổng công cuối bảng.
pub fn export_timesheet_xlsx(sheet: &MonthlyTimesheet) -> laravel::Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("BangCong")?;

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

    Ok(workbook.save_to_buffer()?)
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
