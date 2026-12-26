# Proposal

## Why

Chuỗi commit điều hành thực tế trên `tms-asgt` (`b975db2d`, `9dc08ab1`, `c6ba457a`, `e9fbf754`, `8d0ff165`, `2afcec64`, `8060a7d1`, `eac1d6a7`, `9ccc1ca1`, `b421cf4b`, `daa227c5`, `ccf2239e`, `8e0fe653`, `a5592424`, `b2d89098`, `275ff52c`, `1846a516`, `867c26a7`) tinh chỉnh hàng loạt quy tắc sống còn cho điều phối: kiểm tra trình tự & điều kiện tiên quyết khi sửa/thêm mốc chuyến, giới hạn loại mốc cho chuyến BDSC/xe rỗng, đồng bộ lái xe/trạng thái xe theo ca trực thực tế, gom nhóm xe thuê và quy trình BDSC luôn gắn lệnh bảo dưỡng.

## What Changes

- **Kiểm tra mốc hành trình & thêm mốc chuyến (`src/actions/checkpoint_edits.rs`, `src/admin/resources/trips.rs`)**:
  - Bổ sung đầy đủ quy tắc kiểm tra trình tự mốc (`TripCheckpointSequenceValidator`): không cho nhập giờ tương lai (`at > now`), `Started <= mọi mốc`, `End >= mọi mốc chưa hủy`, kiểm tra điều kiện tiên quyết (`LeftPickup` cần `ArrivedPickup`, `ArrivedDelivery` cần `LeftPickup`, `Completed` cần `ArrivedDelivery` cùng điểm), chặn trùng mốc cùng đơn/điểm.
  - Bổ sung thao tác thêm mốc trên admin cho `TripResource`, tự giới hạn lựa chọn mốc của chuyến rỗng/BDSC trong `[Started, End, DriverSwap, Cancelled]` và chọn mặc định bước tiếp theo là `End`.
- **Bảng điều phối & ca trực (`src/admin/pages/dispatch_board.rs`, `resources/js/pages/Admin/DispatchBoard.tsx`)**:
  - Giữ các đơn đã gán/đã gửi lệnh (`Pending`) trên tab Kế hoạch cho đến khi lái xe bấm bắt đầu chuyến (không ẩn ngay khi `sent_at` khác null).
  - Xác định lái xe hiện tại từ `DriverShift`/`ShiftVehicle` đang mở: khi ca trực kết thúc và xe không còn chuyến đang chạy thì gỡ lái xe và đưa trạng thái xe về `Chờ chạy`; mỗi lái xe chỉ hiển thị trên một xe; xe được chọn trong ca trực đánh dấu `Sẵn sàng`.
  - Gom nhóm chuyến đã giao theo vị trí GPS gần nhất và ẩn vị trí GPS cho chuyến đã hoàn thành; sắp xếp chuyến trong ca theo thời gian tăng dần.
  - Hoàn thiện sheet `Xe thuê`: mỗi chuyến 1 dòng (loại bỏ dòng chuyến con), hiển thị ghi chú giao xe, gom nhóm theo điểm đến/điểm đi, đẩy chuyến hoàn thành xuống cuối, sắp xếp theo `planned_loading_at`.
  - Bổ sung cột `Tổng thời gian` từ mốc `arrived_pickup`, cột `Chờ lái xe`, ghim (sticky) cột biển số, gộp badge ga cố định chiều rộng trước tên lái xe, và ô tìm kiếm trên tab Ca trực lái xe.
- **Quy trình BDSC (`src/admin/resources/trips.rs`, `src/admin/resources/vehicle_maintenance_jobs.rs`)**:
  - Thống nhất chỉ tạo chuyến BDSC thông qua `maintenance::create_job_with_trip` (không còn tạo chuyến BDSC mồ côi thiếu `VehicleMaintenanceJob`).
  - Thêm cột `Chuyến BDSC` liên kết trên danh sách `VehicleMaintenanceJobResource` và ẩn nút tạo trực tiếp trên danh sách lệnh bảo dưỡng (chỉ tạo từ tab Kế hoạch BDSC / điều phối).

## Capabilities

### New Capabilities

### Modified Capabilities
- `trip-checkpoints`: Bổ sung đầy đủ kiểm tra trình tự/điều kiện tiên quyết/chặn giờ tương lai khi chỉnh sửa mốc và giới hạn lựa chọn mốc cho chuyến BDSC/xe rỗng.
- `dispatch-board-parity-ui`: Hoàn thiện quy tắc giữ đơn `Pending` trên tab Kế hoạch, gắn lái xe theo ca trực đang mở, reset xe về `Chờ chạy` khi hết ca, sheet `Xe thuê`, cột thời gian chờ/ghim BSX và tìm kiếm tab ca trực.
- `maintenance-workflow`: Thống nhất tạo BDSC luôn kèm lệnh bảo dưỡng, hiển thị cột chuyến BDSC và ẩn nút tạo trực tiếp trên danh sách lệnh bảo dưỡng.

## Impact

- Backend: `src/actions/checkpoint_edits.rs`, `src/admin/resources/trips.rs`, `src/admin/pages/dispatch_board.rs`, `src/admin/resources/vehicle_maintenance_jobs.rs`.
- Frontend: `resources/js/pages/Admin/DispatchBoard.tsx`.
- Tests: `tests/trip_checkpoints.rs`, `tests/dispatch_board_parity.rs`, `tests/maintenance_workflow.rs`.
- Không thay đổi schema DB.
