# Proposal

## Why

Trên bản FilamentPHP cũ (`tms-asgt`), hai màn hình vận hành cốt lõi nhất là **Đơn hàng (`Orders`)** và **Chuyến đi (`Trips`)** có đầy đủ 23 hành động nghiệp vụ dạng modal (tạo đơn HHHK, tạo đơn hàng ngoài, tạo nhiều đơn hàng loạt, tạo quay đầu, gán xe/lái, gửi lệnh đơn/hàng loạt, thu hồi, hủy đơn, xuất Excel; tạo chuyến rỗng, tạo chuyến BDSC, sửa chuyến & sửa mốc, đảo lái, gán lại lái/xe, hủy chuyến, xử lý báo sai km, xem ảnh & tải ZIP, copy link theo dõi, copy thông tin vận chuyển), cùng các tab/bộ lọc nhiều tiêu chí, 5 widget thống kê đầu trang, trang dòng thời gian chuyến (`ViewTripTimeline`) và `TripInfolist`.

Hiện tại bản Halogen Rust mới chỉ có bảng cơ bản và một vài nút lẻ nên nhân viên điều phối chưa thể làm việc đầy đủ như ứng dụng cũ.

## What Changes

- Bổ sung đầy đủ 1-to-1 các form, modal, 11 hành động, 4 widget thống kê đầu trang, bộ lọc/tab trạng thái và nút xuất Excel cho `OrderResource` dựa trên schema DB mới của dự án.
- Bổ sung đầy đủ 1-to-1 các form, modal, 12 hành động, widget thống kê đầu trang (`TripStatsOverviewWidget`), bộ lọc/tab trạng thái, `TripInfolist`, modal ảnh/ZIP và trang/modal dòng thời gian chuyến (`ViewTripTimeline`) cho `TripResource`.
- Giữ nguyên toàn bộ ràng buộc giao dịch/khóa đồng thời ở tầng `src/actions/*` và quyền `#[policy]` hiện có.

## Capabilities

### New Capabilities
- `order-parity-ui`: Biểu mẫu tạo/sửa đơn đầy đủ, 11 hành động/modal đơn hàng (HHHK, hàng ngoài, tạo hàng loạt, quay đầu, gán xe/lái, gửi lệnh đơn & hàng loạt, thu hồi, hủy, copy thông tin, xuất Excel), 4 widget thống kê đầu trang và bộ lọc/tab đầy đủ trên `OrderResource`.
- `trip-parity-ui`: Biểu mẫu & `TripInfolist`, 12 hành động/modal chuyến đi (chuyến rỗng, chuyến BDSC, sửa chuyến & mốc, đảo lái, gán lại lái/xe, hủy chuyến, xử lý báo sai km, xem ảnh & tải ZIP, copy link theo dõi, copy thông tin, xuất Excel), trang/modal dòng thời gian `ViewTripTimeline`, `TripStatsOverviewWidget` và bộ lọc/tab đầy đủ trên `TripResource`.

### Modified Capabilities

## Impact

- `src/admin/resources/orders.rs`, `src/admin/resources/trips.rs`, `src/admin/mod.rs`
- `src/admin/pages/` (trang/modal dòng thời gian chuyến `ViewTripTimeline` và gallery ảnh chuyến)
- `src/actions/orders.rs`, `src/actions/trips.rs` (bổ sung helper tạo hàng loạt / quay đầu / gán lại xe & lái dùng chung)
- `resources/js/pages/Admin/` & `resources/js/halogen-extensions.ts`
- `tests/order_parity_ui.rs`, `tests/trip_parity_ui.rs`, `tests/admin_orders_trips_parity.e2e.ts`
