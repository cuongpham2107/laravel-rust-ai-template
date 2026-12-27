# Spec Delta

## ADDED Requirements

### Requirement: Sử dụng Repeater dạng bảng chuẩn Halogen tại mọi form có danh sách con như tms-asgt
Các form trong `FreightRateResource`, `WaitingFeeRateResource`, `TripResource` (`EditTripAction` và `ResolveKmReportAction`), `OrderResource` và `DriverShiftResource` SHALL dùng `Repeater::new` hoặc `Repeater::has_many` kết hợp `.table([...]).compact()` để hiển thị/chỉnh sửa danh sách bậc giá, bậc phí chờ, mốc hành trình và điểm giao hàng trực tiếp dạng bảng gọn trong modal.

#### Scenario: Mở modal sửa Đơn giá vận chuyển và Sửa chuyến thấy Repeater dạng bảng với dữ liệu hiện có
- **WHEN** quản trị viên mở modal sửa một `FreightRate` có `3` bậc tải trọng hoặc bấm `Sửa chuyến` trên một `Trip` có `5` mốc hành trình
- **THEN** modal hiển thị bảng Repeater đầy đủ các cột và đủ `3` bậc tải trọng / `5` mốc hành trình hiện tại để chỉnh sửa hoặc thêm/xoá trực tiếp

### Requirement: Điền sẵn dữ liệu cũ bằng fill_with trên mọi modal sửa và gán lại
`EditTripAction` và mọi record action modal chỉnh sửa/gán lại (`ReassignTransportAction`, `ReassignDriverAction`, `ResolveKmReportAction`, `AssignTransportAction`, `UpdateMaintenancePlanAction`) SHALL khai báo `.fill_with(...)` để tự điền toàn bộ giá trị hiện có của bản ghi khi mở modal; đồng thời tab `Phân xe` của form sửa `OrderResource` MUST hiển thị đầy đủ thông tin phân xe thay vì chỉ `Số vận đơn`.

#### Scenario: Bấm Sửa chuyến tự điền đầy đủ phương tiện, lái xe, km, thời gian và mốc hiện tại
- **WHEN** điều phối viên bấm `Sửa chuyến` trên một chuyến đã gán xe `99H01464`, lái xe `Linh Văn Phương`, `start_km = 179759` và `5` mốc hành trình
- **THEN** schema modal trả về dữ liệu điền sẵn khớp đúng `vehicle_id`, `driver_id`, `start_km`, `end_km`, `started_at`, `ended_at`, `note` và `5` dòng mốc hành trình
