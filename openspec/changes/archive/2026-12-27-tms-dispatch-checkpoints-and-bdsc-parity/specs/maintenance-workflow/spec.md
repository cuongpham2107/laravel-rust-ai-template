# Spec Delta

## ADDED Requirements

### Requirement: Thống nhất tạo BDSC gắn lệnh bảo dưỡng và hiển thị cột chuyến BDSC trên danh sách bảo dưỡng
Hệ thống SHALL bảo đảm mọi chuyến BDSC tạo từ màn hình quản trị đều sinh kèm bản ghi `VehicleMaintenanceJob` liên kết qua `trips.maintenance_job_id` (không còn chuyến BDSC mồ côi), đồng thời danh sách `VehicleMaintenanceJobResource` hiển thị cột `Chuyến BDSC` và ẩn nút tạo lệnh bảo dưỡng trực tiếp để người dùng thao tác thống nhất qua tab Kế hoạch BDSC.

#### Scenario: Tạo chuyến BDSC từ TripResource luôn tạo kèm VehicleMaintenanceJob
- **WHEN** điều phối tạo chuyến BDSC từ nút hành động trên danh sách Chuyến đi hoặc Bảng điều phối
- **THEN** hệ thống tạo đồng thời cả `VehicleMaintenanceJob` và `Trip` liên kết qua `maintenance_job_id`
