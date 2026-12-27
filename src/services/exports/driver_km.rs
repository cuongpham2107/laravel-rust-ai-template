use std::collections::BTreeMap;

use laravel::time::civil::Date;
use laravel::time::{Dates, Timestamp};
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook};

use crate::models::TripStatus;
use crate::services::reports::{
    DriverKmRow, DriverTripSummary, driver_monthly_km_filtered, driver_monthly_trips_filtered,
};

const VIETNAM_TZ: &str = "Asia/Ho_Chi_Minh";

/// Xuất báo cáo km tháng theo lái xe trong khoảng ngày `[from, to]`.
pub async fn export_driver_monthly_km_xlsx(from: Date, to: Date) -> laravel::Result<Vec<u8>> {
    export_driver_monthly_km_xlsx_filtered(from, to, None).await
}

/// Xuất workbook 3 sheet (`1. Tổng hợp km`, `2. Bảng kê chuyến`, `3. Đánh giá lái xe`) đã lọc theo biển số.
pub async fn export_driver_monthly_km_xlsx_filtered(
    from: Date,
    to: Date,
    plate: Option<&str>,
) -> laravel::Result<Vec<u8>> {
    let rows = driver_monthly_km_filtered(from, to, plate).await?;
    let trips = driver_monthly_trips_filtered(from, to, plate).await?;

    let mut workbook = Workbook::new();
    let header_format = Format::new()
        .set_bold()
        .set_align(FormatAlign::Center)
        .set_border(FormatBorder::Thin);
    let text_format = Format::new().set_border(FormatBorder::Thin);
    let number_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Right)
        .set_num_format("#,##0.0");
    let center_format = Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);
    let total_format = Format::new()
        .set_bold()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center);

    write_summary_sheet(
        &mut workbook,
        &rows,
        &header_format,
        &text_format,
        &number_format,
        &center_format,
        &total_format,
    )?;
    write_statement_sheet(
        &mut workbook,
        &trips,
        &header_format,
        &text_format,
        &number_format,
        &center_format,
        &total_format,
    )?;
    write_evaluation_sheet(
        &mut workbook,
        &rows,
        &trips,
        &header_format,
        &text_format,
        &number_format,
        &center_format,
    )?;

    Ok(workbook.save_to_buffer()?)
}

fn write_summary_sheet(
    workbook: &mut Workbook,
    rows: &[DriverKmRow],
    header_format: &Format,
    text_format: &Format,
    number_format: &Format,
    center_format: &Format,
    total_format: &Format,
) -> laravel::Result<()> {
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("1. Tổng hợp km")?;

    for (col, header) in [
        "Lái xe",
        "Km có hàng",
        "Km không hàng",
        "Số chuyến",
        "Chuyến bất thường",
        "Mã NV",
        "Tổng km",
    ]
    .iter()
    .enumerate()
    {
        worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(0), *header, header_format)?;
    }

    let mut total_loaded = 0.0;
    let mut total_empty = 0.0;
    let mut total_trips = 0usize;
    let mut total_anomalous = 0usize;
    for (row_offset, row) in rows.iter().enumerate() {
        let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        let loaded = row.loaded_km.to_f64().unwrap_or(0.0);
        let empty = row.empty_km.to_f64().unwrap_or(0.0);
        total_loaded += loaded;
        total_empty += empty;
        total_trips += row.trip_count;
        total_anomalous += row.anomalous_trip_count;
        worksheet.write_string_with_format(row_num, 0, &row.driver_name, text_format)?;
        worksheet.write_number_with_format(row_num, 1, loaded, number_format)?;
        worksheet.write_number_with_format(row_num, 2, empty, number_format)?;
        worksheet.write_number_with_format(row_num, 3, row.trip_count as f64, center_format)?;
        worksheet.write_number_with_format(row_num, 4, row.anomalous_trip_count as f64, center_format)?;
        worksheet.write_string_with_format(row_num, 5, row.employee_code.as_deref().unwrap_or(""), text_format)?;
        worksheet.write_number_with_format(row_num, 6, loaded + empty, number_format)?;
    }

    let total_row = u32::try_from(rows.len() + 1).unwrap_or(u32::MAX);
    worksheet.write_string_with_format(total_row, 0, "TỔNG", total_format)?;
    worksheet.write_number_with_format(total_row, 1, total_loaded, number_format)?;
    worksheet.write_number_with_format(total_row, 2, total_empty, number_format)?;
    worksheet.write_number_with_format(total_row, 3, total_trips as f64, center_format)?;
    worksheet.write_number_with_format(total_row, 4, total_anomalous as f64, center_format)?;
    worksheet.write_number_with_format(total_row, 6, total_loaded + total_empty, number_format)?;

    Ok(())
}

fn write_statement_sheet(
    workbook: &mut Workbook,
    trips: &[DriverTripSummary],
    header_format: &Format,
    text_format: &Format,
    number_format: &Format,
    center_format: &Format,
    total_format: &Format,
) -> laravel::Result<()> {
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("2. Bảng kê chuyến")?;

    for (col, header) in [
        "STT",
        "Mã chuyến",
        "Lái xe",
        "Biển số",
        "Bắt đầu",
        "Kết thúc",
        "Trạng thái",
        "Km có hàng",
        "Km không hàng",
        "Tổng km",
    ]
    .iter()
    .enumerate()
    {
        worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(0), *header, header_format)?;
    }

    let mut total_loaded = 0.0;
    let mut total_empty = 0.0;
    for (row_offset, trip) in trips.iter().enumerate() {
        let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        let loaded = trip.loaded_km.to_f64().unwrap_or(0.0);
        let empty = trip.empty_km.to_f64().unwrap_or(0.0);
        total_loaded += loaded;
        total_empty += empty;
        worksheet.write_number_with_format(row_num, 0, (row_offset + 1) as f64, center_format)?;
        worksheet.write_string_with_format(row_num, 1, &trip.trip_code, text_format)?;
        worksheet.write_string_with_format(row_num, 2, &trip.driver_name, text_format)?;
        worksheet.write_string_with_format(row_num, 3, &trip.plate_number, text_format)?;
        worksheet.write_string_with_format(row_num, 4, format_local_datetime(trip.started_at), center_format)?;
        worksheet.write_string_with_format(row_num, 5, format_local_datetime(trip.completed_at), center_format)?;
        worksheet.write_string_with_format(row_num, 6, trip_status_label(trip.status), center_format)?;
        worksheet.write_number_with_format(row_num, 7, loaded, number_format)?;
        worksheet.write_number_with_format(row_num, 8, empty, number_format)?;
        worksheet.write_number_with_format(row_num, 9, loaded + empty, number_format)?;
    }

    let total_row = u32::try_from(trips.len() + 1).unwrap_or(u32::MAX);
    worksheet.write_string_with_format(
        total_row,
        0,
        format!("TỔNG · {} dòng chuyến", trips.len()),
        total_format,
    )?;
    worksheet.write_number_with_format(total_row, 7, total_loaded, number_format)?;
    worksheet.write_number_with_format(total_row, 8, total_empty, number_format)?;
    worksheet.write_number_with_format(total_row, 9, total_loaded + total_empty, number_format)?;

    Ok(())
}

fn write_evaluation_sheet(
    workbook: &mut Workbook,
    rows: &[DriverKmRow],
    trips: &[DriverTripSummary],
    header_format: &Format,
    text_format: &Format,
    number_format: &Format,
    center_format: &Format,
) -> laravel::Result<()> {
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("3. Đánh giá lái xe")?;

    for (col, header) in [
        "Lái xe",
        "Mã NV",
        "Số chuyến",
        "Chuyến bất thường",
        "Tổng km",
        "Km có hàng",
        "Km không hàng",
        "Tỷ lệ có hàng (%)",
        "Thời gian hoàn thành TB (phút)",
    ]
    .iter()
    .enumerate()
    {
        worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(0), *header, header_format)?;
    }

    let mut completion_minutes: BTreeMap<u64, (i64, i64)> = BTreeMap::new();
    for trip in trips {
        let Some(driver_id) = trip.driver_id else {
            continue;
        };
        let (Some(started_at), Some(completed_at)) = (trip.started_at, trip.completed_at) else {
            continue;
        };
        let minutes = (completed_at.as_second() - started_at.as_second()).max(0) / 60;
        let entry = completion_minutes.entry(driver_id).or_insert((0, 0));
        entry.0 += minutes;
        entry.1 += 1;
    }

    for (row_offset, row) in rows.iter().enumerate() {
        let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        let loaded = row.loaded_km.to_f64().unwrap_or(0.0);
        let empty = row.empty_km.to_f64().unwrap_or(0.0);
        let total = loaded + empty;
        let loaded_ratio = if total > 0.0 { loaded / total * 100.0 } else { 0.0 };
        let average_completion = completion_minutes
            .get(&row.driver_id)
            .filter(|(_, count)| *count > 0)
            .map(|(sum, count)| *sum as f64 / *count as f64);

        worksheet.write_string_with_format(row_num, 0, &row.driver_name, text_format)?;
        worksheet.write_string_with_format(row_num, 1, row.employee_code.as_deref().unwrap_or(""), text_format)?;
        worksheet.write_number_with_format(row_num, 2, row.trip_count as f64, center_format)?;
        worksheet.write_number_with_format(row_num, 3, row.anomalous_trip_count as f64, center_format)?;
        worksheet.write_number_with_format(row_num, 4, total, number_format)?;
        worksheet.write_number_with_format(row_num, 5, loaded, number_format)?;
        worksheet.write_number_with_format(row_num, 6, empty, number_format)?;
        worksheet.write_number_with_format(row_num, 7, loaded_ratio, number_format)?;
        if let Some(minutes) = average_completion {
            worksheet.write_number_with_format(row_num, 8, minutes, number_format)?;
        }
    }

    Ok(())
}

fn format_local_datetime(time: Option<Timestamp>) -> String {
    time.and_then(|time| time.in_tz(VIETNAM_TZ).ok())
        .map(|time| time.format("%d/%m/%Y %H:%M"))
        .unwrap_or_default()
}

fn trip_status_label(status: TripStatus) -> &'static str {
    match status {
        TripStatus::Pending => "Chờ chạy",
        TripStatus::Started => "Đã bắt đầu",
        TripStatus::Delivering => "Đang giao",
        TripStatus::Delivered => "Đã giao",
        TripStatus::Handover => "Chờ đổi lái",
        TripStatus::Completed => "Hoàn thành",
        TripStatus::Cancelled => "Đã hủy",
    }
}
