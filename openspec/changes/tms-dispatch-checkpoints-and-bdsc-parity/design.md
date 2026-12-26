# Design

## Reference Commits (`tms-asgt`)
- `b975db2d`, `9dc08ab1`, `c6ba457a`, `e9fbf754`, `8d0ff165`, `2afcec64`, `8060a7d1`, `eac1d6a7`, `9ccc1ca1`, `b421cf4b`, `daa227c5`, `ccf2239e`, `8e0fe653`, `a5592424`, `b2d89098`, `275ff52c`, `1846a516`, `867c26a7`.

## Implementation Notes
1. **Checkpoint Validation & Add Action (`src/actions/checkpoint_edits.rs`, `src/admin/resources/trips.rs`)**:
   - Tập trung các kiểm tra trình tự vào helper thuần `validate_checkpoint_sequence(trip_kind, checkpoints, now)`: chặn mốc tương lai, chặn `Started` đứng sau mốc khác, chặn `End` đứng trước mốc chưa hủy, kiểm tra chuỗi tiên quyết `ArrivedPickup -> LeftPickup -> ArrivedDelivery(stop) -> Completed(stop)` và chặn trùng `(kind, order_id, route_stop_id)`.
   - Thêm modal `AddTripCheckpoint` trên `TripResource` với tập `options` phụ thuộc `trip.kind`: với `Empty`/`Maintenance` chỉ gồm `Started`, `End`, `DriverSwap`, `Cancelled`, mặc định `End` nếu đã có `Started`.
2. **Dispatch Board Logic (`src/admin/pages/dispatch_board.rs`, `resources/js/pages/Admin/DispatchBoard.tsx`)**:
   - Đổi điều kiện tab Kế hoạch sang kiểm tra `trip.is_none() || trip.status == TripStatus::Pending` (thay vì `sent_at.is_null()`).
   - Truy vấn các `DriverShift` đang mở (`ended_at IS NULL`) + `ShiftVehicle` gần nhất để gán 1-1 `(driver -> vehicle)`: nếu không có ca mở và không có chuyến chạy thì `driver = None`, `status = Chờ chạy`.
   - Tính `elapsed_minutes` từ mốc `arrived_pickup` đầu tiên và `driver_wait_minutes` cho mỗi dòng xe/ca trực; sắp xếp chuyến trong ca tăng dần theo giờ bắt đầu; tách sheet `Xe thuê` mỗi chuyến 1 dòng (bỏ chuyến con `parent_trip_id.is_some()`), gom nhóm theo điểm đến/điểm đi, đẩy dòng `Completed` xuống cuối, sort theo `planned_loading_at`.
   - UI `DispatchBoard.tsx`: cố định (sticky left) cột BSX, đặt badge ga cố định độ rộng (`w-9`) ngay trước tên lái xe, thêm ô tìm kiếm cho tab Ca trực.
3. **BDSC Unification (`src/admin/resources/trips.rs`, `src/admin/resources/vehicle_maintenance_jobs.rs`)**:
   - Thay lời gọi `create_special_trip(Maintenance)` trong `trips.rs` bằng `maintenance::create_job_with_trip`.
   - Trên `VehicleMaintenanceJobResource`, đặt `without_create_page`, gỡ header action `CreateMaintenanceJobWithTrip`, thêm cột mã chuyến BDSC (`maintenance_job_id`).
