# Spec Delta

## ADDED Requirements

### Requirement: Đồng bộ lái xe theo ca trực đang mở và giữ đơn Pending trên tab Kế hoạch
Trang `/admin/vehicle-dispatch-board` SHALL giữ các đơn có chuyến `Pending` (kể cả đã có `sent_at`) trên tab `Kế hoạch` cho đến khi bắt đầu chuyến, đồng thời xác định lái xe trên xe từ `DriverShift`/`ShiftVehicle` đang mở (gỡ lái xe và trả trạng thái xe về `Chờ chạy` khi ca kết thúc không còn chuyến, 1 lái xe trên 1 xe).

#### Scenario: Ca trực kết thúc khi xe không còn chuyến đang chạy
- **WHEN** ca trực của lái xe đã kết thúc (`ended_at IS NOT NULL`) và xe không có chuyến nào đang chạy
- **THEN** dòng xe trên tab kiểm soát không còn tên lái xe và trạng thái chuyển về `Chờ chạy`

#### Scenario: Đơn đã gửi lệnh nhưng lái xe chưa bắt đầu vẫn ở tab Kế hoạch
- **WHEN** đơn hàng đã gán xe và gửi lệnh (`TripStatus::Pending`, có `sent_at`)
- **THEN** đơn vẫn hiển thị trên tab `Kế hoạch` cho đến khi chuyến chuyển sang `Started`

### Requirement: Hoàn thiện sheet Xe thuê, ghim cột BSX và cột thời gian chờ trên bảng Điều phối
Trang `/admin/vehicle-dispatch-board` SHALL hiển thị tab `Xe thuê` mỗi chuyến một dòng (bỏ chuyến con, có ghi chú bàn giao, gom theo điểm đến/đi, hoàn thành cuối bảng, xếp theo `planned_loading_at`), ghim cột BSX, đặt badge ga cố định trước tên lái xe, thêm cột tổng thời gian từ `arrived_pickup`, cột chờ lái xe và ô tìm kiếm tab Ca trực.

#### Scenario: Sheet Xe thuê loại bỏ chuyến con và đẩy chuyến hoàn thành xuống cuối
- **WHEN** mở tab `Xe thuê` khi có chuyến hoàn thành và chuyến đang chạy kèm chuyến con
- **THEN** chuyến con không xuất hiện và các chuyến hoàn thành nằm ở cuối nhóm
