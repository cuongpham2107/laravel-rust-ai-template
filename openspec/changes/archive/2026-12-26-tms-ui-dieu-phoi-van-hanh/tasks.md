# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Luồng điều phối chính phải có test trình duyệt trong `tests/admin_dispatch_operations.e2e.ts` dùng exact locators (không dùng agent steps).

## 1. Bốn action bổ sung cho đơn và bộ lọc trạng thái đơn

- [x] 1.1 Viết `tests/order_ui_actions.rs` cho `orders::update`, `orders::delete_draft`, `orders::replicate`, `orders::reassign` (giữ nguyên `trip_code`), kiểm tra đồng thời `reassign` vs `cancel` qua `on_own_database` + `overlap`, và test so khớp `Order::apply_status_filter` với `Order::status()` trên đủ 7 trạng thái (gồm chuyến hủy sau khi đã giao xong). Kiểm tra: `cargo test --test order_ui_actions` hỏng
- [x] 1.2 Cài đặt `Order::apply_status_filter`, 4 hàm trong `src/actions/orders.rs` và `shifts::bulk_open` trong `src/actions/shifts.rs`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Năm Halogen Resources vận hành (`operations-resources-ui`)

- [x] 2.1 Viết `tests/admin_operations_resources.rs` cho 5 Resource (`Order`, `Trip`, `DriverShift`, `OvertimeRegistration`, `VehicleMaintenanceJob`): lọc trạng thái đơn, Import PCS/GW, bàn giao/sửa mốc/hủy đang chạy/xử lý báo sai km/tạo link theo dõi từ `TripResource`, tạo ca hàng loạt và kết thúc ca hộ từ `DriverShiftResource`, duyệt tăng ca, tạo/hoàn thành phiếu bảo dưỡng, và kiểm tra 403 cho người chỉ có quyền xem. Kiểm tra: `cargo test --test admin_operations_resources` hỏng
- [x] 2.2 Cài đặt 5 Halogen Resources vận hành trong `src/admin/resources/`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Trang điều phối trung tâm `VehicleDispatchBoard` (`dispatch-board-ui`)

- [x] 3.1 Viết `tests/admin_dispatch_board.rs` kiểm tra props trang `VehicleDispatchBoard`: lọc "Hôm nay" lúc `01:00` sáng giờ VN, phân nhóm thẻ xe suy ra từ chuyến đang chạy, hiển thị chuyến chờ đổi lái / báo sai km đang chờ, và 403 khi không có quyền điều phối. Kiểm tra: `cargo test --test admin_dispatch_board` hỏng
- [x] 3.2 Cài đặt `src/admin/pages/dispatch_board.rs` và `resources/js/pages/Admin/DispatchBoard.tsx`. Kiểm tra: toàn bộ test ở 3.1 đạt
- [x] 3.3 Viết test trình duyệt `tests/admin_dispatch_operations.e2e.ts` (exact locators: mở `VehicleDispatchBoard`, tạo đơn + gán xe + gửi lệnh, đổi xe giữ mã chuyến, và kết thúc ca hộ từ `DriverShiftResource`). Kiểm tra: `npm run test:e2e` đạt

## 4. Kiểm tra chung

- [x] 4.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
