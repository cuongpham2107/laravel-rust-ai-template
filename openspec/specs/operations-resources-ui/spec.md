# operations-resources-ui Specification

## Purpose

Quy định 5 Halogen Resources vận hành (`Order`, `Trip`, `DriverShift`, `OvertimeRegistration`, `VehicleMaintenanceJob`), đảm bảo bộ lọc trạng thái đơn khớp với `Order::status()` và mọi thao tác modal gọi đúng action backend.

## Requirements

### Requirement: Lọc đơn hàng theo trạng thái khớp chính xác `Order::status()`
`OrderResource` SHALL lọc danh sách đơn theo 7 trạng thái hiển thị (Nháp, Đã gán, Đã gửi, Đang vận chuyển, Chờ đổi lái, Hoàn thành, Đã hủy) bằng điều kiện SQL khớp tuyệt đối với `Order::status()` (ưu tiên `trips.delivered_at IS NOT NULL` là Hoàn thành kể cả khi chuyến bị hủy sau giao xong). Kèm hành động Import cân kiện PCS/GW gọi `import_order_packages`.

#### Scenario: Đơn có chuyến hủy sau khi đã giao xong vẫn nằm ở bộ lọc Hoàn thành
- **GIVEN** đơn `ASG-100` có chuyến đã có `delivered_at` rồi sau đó chuyển sang `cancelled`
- **WHEN** lọc `OrderResource` theo trạng thái Hoàn thành và trạng thái Đã hủy
- **THEN** đơn `ASG-100` xuất hiện ở Hoàn thành và không xuất hiện ở Đã hủy

### Requirement: Thao tác điều hành trên Chuyến đi, Ca trực, Tăng ca và Bảo dưỡng
`TripResource` SHALL hiển thị chặng, mốc, ảnh (tải ZIP) và nối action bàn giao, sửa/xóa mốc, hủy đang chạy có km, xử lý báo sai km và tạo link theo dõi có chữ ký. `DriverShiftResource` SHALL hỗ trợ tạo ca hàng loạt và kết thúc ca hộ. `OvertimeRegistrationResource` và `VehicleMaintenanceJobResource` SHALL nối trực tiếp các action duyệt tăng ca và bảo dưỡng. Mọi action MUST kiểm tra Policy.

#### Scenario: Điều hành kết thúc ca hộ từ DriverShiftResource
- **GIVEN** anh A đang có ca mở và chuyến đang ở bước `delivering` (mốc gần nhất 1.020 km)
- **WHEN** điều hành mở `DriverShiftResource` và bấm Kết thúc ca hộ với km `1.040`
- **THEN** ca kết thúc, chuyến sang chờ đổi lái ở 1.040 km và màn hình cập nhật trạng thái mới

#### Scenario: Nhân viên không có quyền bị chặn duyệt tăng ca và xử lý báo sai km
- **GIVEN** tài khoản chỉ có quyền xem vận hành (mức `X`)
- **WHEN** gửi yêu cầu duyệt đơn tăng ca hoặc xử lý báo sai km
- **THEN** hệ thống từ chối với mã 403
