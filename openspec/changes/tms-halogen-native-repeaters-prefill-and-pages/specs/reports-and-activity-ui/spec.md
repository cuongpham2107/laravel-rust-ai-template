# Spec Delta

## ADDED Requirements

### Requirement: Tận dụng PageTable, Form và PageAction có sẵn của Halogen 0.7 cho các trang báo cáo dạng bảng
Các trang báo cáo quản trị dạng bảng (`VehicleKmReport`, `VehicleKmCycleReport`, `DriverMonthlyKmReport`, `DriverDutyReport`, `TripTimeline`) SHALL sử dụng bảng và modal gốc của Halogen 0.7 (`Page::table()` với `PageTable::source`/`PageTable::resource`, `Page::header_actions()`, `Page::header_widgets()`) thay vì tự viết lại bảng, thanh lọc và modal bằng HTML/JSX rời rạc.

#### Scenario: Mở trang Báo cáo KM xe và Chốt KM Over hiển thị bảng gốc Halogen có tìm kiếm, sắp xếp, phân trang và action modal
- **WHEN** kế toán mở `/admin/vehicle-km-report` hoặc `/admin/vehicle-km-cycle-report`
- **THEN** trang trả về cấu trúc `PageTable` gốc của Halogen với đầy đủ bộ lọc kỳ tháng/năm, tìm kiếm, sắp xếp, phân trang và các nút thao tác (`Import KM đầu kỳ`, `Chốt chu kỳ`, `Xuất Excel`) mở modal chuẩn Halogen

#### Scenario: Tài khoản không có quyền bị chặn truy cập trang báo cáo gốc Halogen
- **WHEN** tài khoản lái xe mở `/admin/vehicle-km-report`, `/admin/vehicle-km-cycle-report` hoặc `/admin/driver-monthly-km-report`
- **THEN** hệ thống từ chối truy cập với mã `403`
