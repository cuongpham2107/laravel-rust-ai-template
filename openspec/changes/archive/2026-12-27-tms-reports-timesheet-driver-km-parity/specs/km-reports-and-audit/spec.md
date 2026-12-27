# Spec Delta

## ADDED Requirements

### Requirement: Lọc biển số, phân trang bảng kê và xuất Excel 3 sheet qua queue trên Báo cáo KM lái xe
Trang `/admin/driver-monthly-km-report` SHALL:
1. Hỗ trợ lọc theo biển số xe (`plate`) và phân trang phía server cho danh sách bảng kê chuyến.
2. Nâng cấp file Excel xuất ra gồm 3 sheet: `1. Tổng hợp km`, `2. Bảng kê chuyến`, `3. Đánh giá lái xe`.
3. Cho phép đẩy tác vụ xuất Excel lớn vào `ExportDriverMonthlyKmExcelJob` và cung cấp trạng thái/đường dẫn tải xuống an toàn sau khi hoàn tất.

#### Scenario: Lọc theo biển số và xuất workbook 3 sheet
- **WHEN** quản lý lọc báo cáo KM lái xe theo biển số `29H-12345` và xuất Excel
- **THEN** kết quả chỉ gồm các chuyến của xe `29H-12345` và tệp `.xlsx` chứa đủ `3` sheet (`1. Tổng hợp km`, `2. Bảng kê chuyến`, `3. Đánh giá lái xe`)
