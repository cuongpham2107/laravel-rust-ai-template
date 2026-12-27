# Tasks

- [x] 1. Đối chiếu các commit `b975db2d`, `9dc08ab1`, `c6ba457a`, `e9fbf754`, `8d0ff165`, `275ff52c`, `867c26a7` trong `tms-asgt` (chỉ đọc).
- [x] 2. Bổ sung `validate_checkpoint_sequence` vào `src/actions/checkpoint_edits.rs` và thêm hành động `AddTripCheckpoint` (giới hạn mốc rỗng/BDSC + mặc định `End`) vào `src/admin/resources/trips.rs`.
- [x] 3. Cập nhật `src/admin/pages/dispatch_board.rs` (giữ đơn `Pending` trên Kế hoạch, gắn lái xe theo ca đang mở, reset xe về `Chờ chạy` khi hết ca, deduplicate lái xe, sheet Xe thuê không chuyến con + gom nhóm + sắp xếp, `elapsed_minutes` + `driver_wait_minutes`).
- [x] 4. Cập nhật `resources/js/pages/Admin/DispatchBoard.tsx` (sticky BSX, badge ga cố định trước tên lái xe, cột tổng thời gian & chờ lái xe, sheet Xe thuê, ô tìm kiếm tab Ca trực).
- [x] 5. Thống nhất tạo BDSC kèm `VehicleMaintenanceJob` trong `src/admin/resources/trips.rs`, thêm cột chuyến BDSC và ẩn nút tạo trực tiếp trong `src/admin/resources/vehicle_maintenance_jobs.rs`.
- [x] 6. Viết/cập nhật tests trong `tests/trip_checkpoints.rs`, `tests/dispatch_board_parity.rs`, `tests/maintenance_workflow.rs` và chạy `npm run build && npm run check && npm run types:check && cargo clippy --all-targets -- -D warnings && cargo test`.
