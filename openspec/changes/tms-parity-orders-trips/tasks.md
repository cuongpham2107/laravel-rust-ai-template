# Tasks — `tms-parity-orders-trips`

Mỗi nhóm viết test trước (xác nhận test hỏng), rồi mới cài đặt mã nguồn; kiểm tra đối chiếu 1-to-1 với `tms-asgt/app/Filament/Resources/{Orders,Trips}/`.

## 1. Hoàn thiện `OrderResource` (Forms, 11 Actions, 4 Header Widgets, Filters & Tabs)

- [ ] 1.1 Viết `tests/order_parity_ui.rs` kiểm thử toàn bộ hành vi mới của `OrderResource`: tạo đơn HHHK kèm gán xe, tạo đơn hàng ngoài, tạo hàng loạt `3` đơn nguyên tử, tạo quay đầu, `AssignTransportAction` kèm `Gán và Gửi`, `BulkSendOrderAction`, `CancelOrderAction` thiếu lý do trả `422`, `CopyTransportInfoAction`, `ExportOrdersExcelAction`, bộ lọc ngày theo giờ VN lúc `01:00`, `Chỉ đơn của tôi`, 4 widget thống kê đầu trang, kiểm tra quyền `403`, và test đồng thời hai người gửi cùng một đơn. Kiểm tra: `cargo test --test order_parity_ui` hỏng.
- [ ] 1.2 Bổ sung `create_bulk`, `create_return_from`, `bulk_send`, `format_transport_info` vào `src/actions/orders.rs`, nâng cấp `src/admin/resources/orders.rs` (đủ `OrderForm`, 11 actions/modals, 4 header widgets, filters, tabs, cột & navigation badge) và route xuất Excel đơn hàng. Kiểm tra: `cargo test --test order_parity_ui` đạt.

## 2. Hoàn thiện `TripResource` (12 Actions, `TripInfolist`, `ViewTripTimeline`, Gallery Ảnh, Widget & Filters)

- [ ] 2.1 Viết `tests/trip_parity_ui.rs` kiểm thử toàn bộ hành vi mới của `TripResource`: tạo chuyến rỗng, tạo chuyến BDSC ở cả 2 chế độ (`Gán và gửi lệnh` & `Lưu kế hoạch`), sửa chuyến + sửa mốc lịch sử, đảo lái, gán lại tài xế kèm tạo chuyến rỗng quay đầu, gán lại xe & lái, hủy chuyến kèm km & lý do, xử lý/từ chối báo sai km, xem gallery ảnh & tải ZIP, copy link theo dõi & copy thông tin xe+lái, xuất Excel chuyến theo bộ lọc, trang `ViewTripTimeline`, `TripStatsOverviewWidget`, bộ lọc ngày lúc `02:00` giờ VN, kiểm tra quyền `403`, và test đồng thời hai người đảo lái cùng một chuyến. Kiểm tra: `cargo test --test trip_parity_ui` hỏng.
- [ ] 2.2 Bổ sung `reassign_driver`, `reassign_transport` vào `src/actions/trips.rs`, nâng cấp `src/admin/resources/trips.rs` (đủ 12 actions/modals, `TripInfolist`, `TripStatsOverviewWidget`, filters, tabs, cột & navigation badge), thêm `src/admin/pages/trip_timeline.rs` và `resources/js/pages/Admin/TripTimeline.tsx` (đăng ký trong `halogen-extensions.ts` và `AssetModule`). Kiểm tra: `cargo test --test trip_parity_ui` đạt.

## 3. Kiểm thử trình duyệt E2E & kiểm tra toàn cục

- [ ] 3.1 Viết `tests/admin_orders_trips_parity.e2e.ts` (exact locators) kiểm thử luồng trình duyệt: mở `/admin/orders` tạo đơn HHHK kèm gán xe bằng modal, gửi lệnh, chuyển sang `/admin/trips` mở dòng thời gian `ViewTripTimeline`, tạo chuyến rỗng và kiểm tra lọc trạng thái. Kiểm tra: `npm run test:e2e` đạt.
- [ ] 3.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --test order_parity_ui --test trip_parity_ui --test order_ui_actions --test admin_operations_resources`, `npm run types:check`, `npm run check`, `npm run build`. Kiểm tra: tất cả đạt.
