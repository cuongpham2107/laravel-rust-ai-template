## 1. Test kiểm chứng điều kiện ẩn/hiện action

- [ ] 1.1 Bổ sung test trong `tests/trip_parity_ui.rs`, `tests/order_parity_ui.rs` và `tests/admin_operations_resources.rs` kiểm tra ma trận ẩn/hiện của toàn bộ record actions theo từng trạng thái (`Pending`, `Started`, `Delivering`, `Handover`, `Completed`, `Cancelled`, `Draft`, ca đã đóng, BDSC đã hoàn thành) và quyền `403`

## 2. Triển khai điều kiện ẩn/hiện trên 4 resource

- [ ] 2.1 Bổ sung/chuẩn hóa `.visible_with(...)` trên `TripResource` (`ReassignTransportAction`, `ReassignDriverAction`, `DriverSwapAction`, `CancelTripAction`, `ResolveKmReportAction`, `CopyTransportInfoAction`, `DownloadTripPhotos`) trong `src/admin/resources/trips.rs`
- [ ] 2.2 Chuẩn hóa `.visible_with(...)` trên `OrderResource` (`CreateReturnTripAction`, `AssignTransportAction`, `SendOrderAction`, `UnsendOrderAction`, `CancelOrderAction`, `DeleteDraftOrder`, `CopyOrderTransportInfoAction`) trong `src/admin/resources/orders.rs`
- [ ] 2.3 Bổ sung `.visible_with(...)` trên `DriverShiftResource` (`EndShiftAction`) trong `src/admin/resources/driver_shifts.rs` và `VehicleMaintenanceJobResource` (`UpdateMaintenancePlanAction`, `CompleteMaintenanceJobAction`) trong `src/admin/resources/vehicle_maintenance_jobs.rs`

## 3. Xác minh và hoàn tất

- [ ] 3.1 Chạy `cargo fmt`, `cargo clippy --all-targets -- -D warnings` và `cargo test --test order_parity_ui --test trip_parity_ui --test admin_operations_resources`
