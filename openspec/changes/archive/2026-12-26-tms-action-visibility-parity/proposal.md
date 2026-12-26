# Proposal

## Why

Nhiều action trên các bảng quản trị (`TripResource`, `OrderResource`, `DriverShiftResource`, `VehicleMaintenanceJobResource`) hiện thiếu hoặc đặt chưa đúng điều kiện ẩn/hiện (`visible_with`) so với `tms-asgt`, dẫn tới các nút thao tác không hợp lệ (như `Gán lại`, `Gán lại tài xế`, `Huỷ chuyến`, `Đảo lái`, `Tạo quay đầu`, `Kết thúc ca`, `Sửa kế hoạch`) vẫn hiển thị trên các bản ghi đã hoàn thành, đã hủy hoặc không đúng trạng thái.

## What Changes

- Chuẩn hóa điều kiện ẩn/hiện (`visible_with`) cho toàn bộ record actions trên `TripResource` (`src/admin/resources/trips.rs`):
  - `ReassignTransportAction` (`Gán lại`): chỉ hiện khi `status == Pending`.
  - `ReassignDriverAction` (`Gán lại tài xế`): chỉ hiện khi `status == Handover`.
  - `DriverSwapAction` (`Đảo lái`): chỉ hiện khi `status` thuộc `{Started, Delivering}`.
  - `CancelTripAction` (`Huỷ chuyến`): chỉ hiện khi `status` không thuộc `{Completed, Cancelled}`.
  - `ResolveKmReportAction` (`Xử lý báo sai Km`): chỉ hiện khi chuyến có báo sai km `Pending`.
  - `DownloadTripPhotos` (`Tải ảnh ZIP`): chỉ hiện khi chuyến có ít nhất `1` ảnh.
  - `CopyTransportInfoAction`: chỉ hiện khi chuyến có xe hoặc lái xe.
- Chuẩn hóa điều kiện ẩn/hiện trên `OrderResource` (`src/admin/resources/orders.rs`):
  - `CreateReturnTripAction` (`Tạo quay đầu`): chỉ hiện khi `order.status() == OrderStatus::Completed && !order.is_return_load`.
  - Giữ đúng điều kiện `AssignTransportAction` (`Draft`), `SendOrderAction` (`Assigned`), `UnsendOrderAction` (`Sent` & `trip.status == Pending`), `DeleteDraftOrder` (`Draft`), `CopyOrderTransportInfoAction` (`trip.is_some()`), `CancelOrderAction` (chỉ hiện khi chưa `Completed`/`Cancelled`).
- Chuẩn hóa điều kiện ẩn/hiện trên `DriverShiftResource` (`EndShiftAction` chỉ hiện khi `ended_at.is_none()`) và `VehicleMaintenanceJobResource` (`UpdateMaintenancePlanAction` và `CompleteMaintenanceJobAction` chỉ hiện khi `status` thuộc `{Pending, InProgress}`).
- Bổ sung test xác nhận mỗi action ẩn/hiện đúng trạng thái trên phản hồi bảng của Halogen.

## Capabilities

### New Capabilities
- `action-visibility-parity`: Quy định ma trận điều kiện ẩn/hiện theo trạng thái bản ghi cho tất cả record actions của Đơn hàng, Chuyến đi, Ca trực lái xe và Bảo dưỡng xe khớp `tms-asgt`.

### Modified Capabilities

## Impact

- `src/admin/resources/trips.rs`, `src/admin/resources/orders.rs`, `src/admin/resources/driver_shifts.rs`, `src/admin/resources/vehicle_maintenance_jobs.rs`.
- `tests/trip_parity_ui.rs`, `tests/order_parity_ui.rs`, `tests/admin_operations_resources.rs`.
