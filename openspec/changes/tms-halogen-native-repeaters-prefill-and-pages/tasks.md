# Tasks

## 1. Điền sẵn dữ liệu (`fill_with`) và Repeater bảng cho Chuyến đi & Đơn hàng

- [x] 1.1 Cập nhật `EditTripAction` và `ResolveKmReportAction` trong `src/admin/resources/trips.rs`: bổ sung `Repeater::new(...).table([...]).compact()` cho danh sách mốc hành trình và `.fill_with(|trip, _| ...)` đổ đủ dữ liệu chuyến + mốc hiện tại; kiểm tra và gắn `.fill_with(...)` cho `ReassignTransportAction`, `ReassignDriverAction`.
- [x] 1.2 Cập nhật `OrderResource` trong `src/admin/resources/orders.rs`: hoàn thiện tab `Phân xe` của form sửa đơn hàng, dùng `Repeater::table` cho danh sách điểm giao hàng và gắn `.fill_with(...)` cho `AssignTransportAction`.

## 2. Repeater bảng cho Biểu giá & Ca trực

- [x] 2.1 Nâng cấp `FreightRateResource` (`src/admin/resources/freight_rates.rs`) và `WaitingFeeRateResource` (`src/admin/resources/waiting_fee_rates.rs`) dùng `Repeater::table` (`Thêm bậc tải` / `Thêm bậc phí chờ`) đồng bộ trực tiếp vào bảng `freight_rate_tiers` và `waiting_fee_tiers` trong modal tạo/sửa.
- [x] 2.2 Bổ sung bảng chuyến trong `DriverShiftResource` (`src/admin/resources/driver_shifts.rs`) và kiểm tra `.fill_with(...)` trên `VehicleMaintenanceJobResource::UpdateMaintenancePlanAction`.

## 3. Chuyển các trang báo cáo sang bảng & modal gốc Halogen (`PageTable::source` + `PageAction`)

- [ ] 3.1 Chuyển `VehicleKmReport` (`src/admin/pages/vehicle_km.rs`), `VehicleKmCycleReport` (`src/admin/pages/vehicle_km_cycle.rs`), `DriverMonthlyKmReport` (`src/admin/pages/driver_monthly_km.rs`), `DriverDutyReport` (`src/admin/pages/driver_duty.rs`) và `TripTimeline` (`src/admin/pages/trip_timeline.rs`) sang dùng `Page::table()` (`PageTable::source`/`PageTable::resource`), `Page::header_actions()` và `Page::header_widgets()` chuẩn Halogen 0.7; dọn bỏ mã JSX tự vẽ bảng/form/modal thừa.
- [ ] 3.2 Rà soát các trang đặc thù còn lại (`TripStatistics.tsx`, `DispatchBoard.tsx`) đảm bảo toàn bộ modal dùng đúng chiều rộng chuẩn, không tràn/cắt nội dung và không viền kép.

## 4. Kiểm chứng toàn diện

- [ ] 4.1 Viết/cập nhật tests xác minh `fill_with` trên `EditTripAction` (trả đủ vehicle/driver/km/checkpoints), `Repeater::table` trên `FreightRate`/`WaitingFeeRate`/`Trip`/`Order`, `PageTable::source` trên các trang báo cáo, và `assert_panel_boots`.
- [ ] 4.2 Chạy `npm run build && npm run check && npm run types:check && cargo fmt && cargo clippy --all-targets -- -D warnings && cargo test`.
