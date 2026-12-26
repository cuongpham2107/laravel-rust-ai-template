use rust_xlsxwriter::{Format, Workbook};

/// Xuất một bảng đơn giản gồm tiêu đề và dòng dữ liệu dạng chuỗi, dùng chung cho các màn hình chưa
/// cần định dạng riêng.
pub fn export_simple_table_xlsx(headers: &[&str], rows: &[Vec<String>]) -> laravel::Result<Vec<u8>> {
    let mut workbook = Workbook::new();
    let worksheet = workbook.add_worksheet();
    let header_format = Format::new().set_bold();

    for (col, header) in headers.iter().enumerate() {
        worksheet.write_string_with_format(0, u16::try_from(col).unwrap_or(u16::MAX), *header, &header_format)?;
    }

    for (row_offset, row) in rows.iter().enumerate() {
        let row_num = u32::try_from(row_offset + 1).unwrap_or(u32::MAX);
        for (col, value) in row.iter().enumerate() {
            worksheet.write_string(row_num, u16::try_from(col).unwrap_or(u16::MAX), value)?;
        }
    }

    Ok(workbook.save_to_buffer()?)
}
