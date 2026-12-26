use laravel::time::civil::Date;
use rust_xlsxwriter::{Format, FormatAlign, FormatBorder, Workbook};

use crate::services::reports::driver_monthly_km;

/// Xuất báo cáo km tháng theo lái xe trong khoảng ngày `[from, to]`.
pub async fn export_driver_monthly_km_xlsx(from: Date, to: Date) -> laravel::Result<Vec<u8>> {
    let rows = driver_monthly_km(from, to).await?;

    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    worksheet.set_name("KmLaiXe")?;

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

    for (col, header) in [
        "Lái xe",
        "Km có hàng",
        "Km không hàng",
        "Số chuyến",
        "Chuyến bất thường",
    ]
    .iter()
    .enumerate()
    {
        worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(0), *header, &header_format)?;
    }

    for (row_offset, row) in rows.iter().enumerate() {
        let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        worksheet.write_string_with_format(row_num, 0, &row.driver_name, &text_format)?;
        worksheet.write_number_with_format(row_num, 1, row.loaded_km.to_f64().unwrap_or(0.0), &number_format)?;
        worksheet.write_number_with_format(row_num, 2, row.empty_km.to_f64().unwrap_or(0.0), &number_format)?;
        worksheet.write_number_with_format(row_num, 3, row.trip_count as f64, &center_format)?;
        worksheet.write_number_with_format(row_num, 4, row.anomalous_trip_count as f64, &center_format)?;
    }

    Ok(workbook.save_to_buffer()?)
}
