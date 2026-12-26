# reports-and-activity-ui Specification

## Purpose

Quy định 5 trang báo cáo chuyên sâu (trực ca, km tháng lái xe, bảng công tháng, km xe kèm rà lỗi, kỳ km ngày 23) và màn hình tra cứu nhật ký hoạt động (`ActivityLogResource`).

## Requirements

### Requirement: Năm trang báo cáo vận tải, km, bảng công và kỳ km ngày 23
Hệ thống SHALL cung cấp 5 trang báo cáo trong Panel `/admin`: `DriverDutyReport` (KPI ca từ `ShiftKpi`), `DriverMonthlyKmReport` (km tháng lái xe + nút xuất Excel), `DriverTimesheetReport` (bảng công tháng `X`/`X/2`/`Y/2`/`!` + nút xuất Excel), `VehicleKmReport` (km xe tính cả chuyến hủy + tab rà lỗi km `audit_trip_km`) và `VehicleKmCycleReport` (kỳ km ngày 23 + nút Import km đầu kỳ kế toán chốt). Người dùng không có quyền xem báo cáo tương ứng MUST nhận 403.

#### Scenario: Kế toán xem bảng công tháng 10 và tải file Excel khớp dữ liệu
- **GIVEN** anh A có 1 ngày đủ 2 nửa ca (`X`) và 1 ngày thiếu giờ (`!`) trong tháng 10/2026
- **WHEN** kế toán mở `DriverTimesheetReport` chọn tháng 10/2026 rồi bấm Xuất Excel
- **THEN** bảng hiển thị đúng `X`, `!`, tổng `1` công và file `.xlsx` tải về khớp các ô đó

#### Scenario: Nhập km đầu kỳ từ `VehicleKmCycleReport` cập nhật ngay tiền vượt kỳ trước
- **GIVEN** xe 29C-12345 (chủ `tracks_km_over = true`, định mức 3.000 km, đơn giá 10.000 đ/km) có kỳ tháng 11 từ `100.000`
- **WHEN** kế toán tải lên file Excel km đầu kỳ tháng 12 = `103.400` trên `VehicleKmCycleReport`
- **THEN** màn hình hiển thị kỳ tháng 11 có `over_km = 400` và `over_fee = 4.000.000 đ`

### Requirement: Màn hình tra cứu nhật ký hoạt động (`ActivityLogResource`)
`ActivityLogResource` (nhóm `Hoạt động`) SHALL hiển thị nhật ký thao tác với nhãn cột tiếng Việt, lọc theo người thao tác/loại sự kiện và tìm kiếm theo mã đơn hàng hoặc biển số xe chuẩn hóa. Nhân viên không có quyền xem nhóm `Hoạt động` (như `Nhân viên thanh toán`) MUST bị từ chối (403).

#### Scenario: Nhân viên thanh toán mở trang nhật ký hoạt động bị chặn 403
- **GIVEN** tài khoản mang vai trò `Nhân viên thanh toán` (nhóm Hoạt động không có quyền)
- **WHEN** mở URL của `ActivityLogResource`
- **THEN** hệ thống từ chối với mã 403
