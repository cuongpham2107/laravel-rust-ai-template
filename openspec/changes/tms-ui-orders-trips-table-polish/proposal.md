# Proposal

## Why

Đối chiếu trực quan trên dữ liệu thật cho thấy trang `/admin/orders` đang xếp 4 thẻ KPI theo chiều dọc chiếm hết màn hình đẩy bảng xuống đáy, in thô `Xe #id / lái #id` và thiếu cột `Hành trình`, `Trọng tải tính cước`, `Ghi chú`, `Người tạo`, badge màu `Trạng thái`; trang `/admin/trips` thiếu các cột vận hành cốt lõi (`Giờ gửi lệnh`, `Điểm đi`, `Điểm đến`, `Đảo lái`, `KM`, `Báo sai Km`, `Tốc độ`, `Vị trí GPS`) và cả hai trang còn nút `+ Thêm order/trip` thừa cùng nút `Tổng quan` bị lặp trên đầu sidebar.

## What Changes

- Gộp 4 header widget của `OrderResource` thành 1 widget 4 thẻ ngang (`OrderStatsOverviewWidget`) tương tự `TripStatsOverviewWidget` để bảng đơn hàng hiển thị ngay trong khung nhìn đầu tiên.
- Nâng cấp `OrderResource::query` và `OrderResource::table`: hiển thị biển số xe + tên lái xe thực tế, cột `Hành trình` (điểm nhận → điểm giao), tên hàng dưới tên khách hàng, `Trọng tải tính cước` (cảnh báo đỏ khi đơn hàng ngoài chưa nhập), `Ghi chú`, `Người tạo`, badge màu `Trạng thái`, đồng thời giữ đủ 5 nút header màu rõ ràng.
- Nâng cấp `TripResource::query` và `TripResource::table`: bổ sung cột `Giờ gửi lệnh`, `BSX` (kèm tải trọng/loại), badge màu `Trạng thái`, `Điểm đi`, `Điểm đến`, `Đơn hàng` (kèm badge `BDSC`), `Lái xe`, `Đảo lái`, `KM`, `Báo sai Km`, `Tốc độ`, `Vị trí GPS`.
- Bỏ mục `Tổng quan` trùng lặp ở đầu sidebar trong `src/admin/mod.rs` (giữ đúng 1 mục `Bảng điều hành Vận tải` trong nhóm `Tổng quan`).

## Capabilities

### New Capabilities

### Modified Capabilities
- `order-parity-ui`: Bổ sung yêu cầu 1 hàng KPI ngang 4 thẻ, hiển thị đầy đủ biển số/tên lái xe, cột hành trình, trọng tải tính cước và badge màu trạng thái trên `/admin/orders`.
- `trip-parity-ui`: Bổ sung yêu cầu hiển thị đầy đủ các cột vận hành (`Giờ gửi lệnh`, `Điểm đi`, `Điểm đến`, `Đảo lái`, `KM`, `Báo sai Km`, `Tốc độ`, `Vị trí GPS`) và badge màu trạng thái trên `/admin/trips`.

## Impact

- `src/admin/mod.rs`, `src/admin/resources/orders.rs`, `src/admin/resources/trips.rs`, `tests/order_parity_ui.rs`, `tests/trip_parity_ui.rs`, `tests/admin_navigation_parity.rs`.
