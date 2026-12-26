# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Dùng `client::fake()` cho mọi test EUP và OSRM, dùng `app.travel(...)` cho mốc 01:00/12:00 ngày 23 và 01:30 ngày 02/10 giờ Việt Nam. Thay đổi này chưa có giao diện nên chưa có test trình duyệt mới trong `tests/*.e2e.ts`.

## 1. Cấu hình, GPS EUP, geofence và OSRM (`gps-geofence`)

- [x] 1.1 Viết `tests/gps_geofence.rs` cho mọi scenario của `gps-geofence` (di chuyển 120 m, đứng yên 12 m, EUP lỗi 503, geofence trong/ngoài bán kính, `driver_swap` trả `skipped`, OSRM cache 30 phút và dự phòng Haversine khi lỗi 500). Kiểm tra: `cargo test --test gps_geofence` hỏng vì chưa có `services::gps` và `services::osrm`
- [x] 1.2 Cài đặt `src/config/tms.rs`, `src/services/gps.rs`, `src/services/osrm.rs` và đăng ký lịch `sync-eup-gps` trong `src/console/mod.rs`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Kỳ km xe ngày 23 (`vehicle-km-cycles`)

- [x] 2.1 Viết `tests/vehicle_km_cycles.rs` cho mọi scenario của `vehicle-km-cycles` (mốc `01:00` và `12:00` ngày 23 VN, vượt 3.000 km tính 2.500.000 đ, chủ xe `tracks_km_over = false`, bảo vệ `start_km_confirmed_at`, và test đồng thời hai lệnh chốt kỳ qua `on_own_database` + `race`). Kiểm tra: `cargo test --test vehicle_km_cycles` hỏng vì chưa có `actions::km_cycles`
- [x] 2.2 Cài đặt `src/actions/km_cycles.rs` và đăng ký lịch chốt kỳ 05:00 UTC ngày 23 hàng tháng trong `src/console/mod.rs`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Ca chẵn/lẻ, tăng ca và bảng công tháng (`shift-schedule-timesheet`)

- [x] 3.1 Viết `tests/shift_schedule_timesheet.rs` cho mọi scenario của `shift-schedule-timesheet` (mốc 01/10/2026 ca lẻ lúc `09:00` và `01:30` hôm sau, đăng ký/duyệt tăng ca, cấm tự duyệt, đồng thời duyệt vs từ chối, gộp X/2 + Y/2 thành X, sắp xếp mã nhân viên theo số). Kiểm tra: `cargo test --test shift_schedule_timesheet` hỏng vì chưa có `actions::overtime` và `actions::timesheet`
- [x] 3.2 Cài đặt `src/actions/overtime.rs` và `src/actions/timesheet.rs`. Kiểm tra: toàn bộ test ở 3.1 đạt

## 4. Chuyến rỗng/bảo dưỡng và sửa/xóa mốc lịch sử (`checkpoint-admin-and-special-trips`)

- [ ] 4.1 Viết `tests/checkpoint_admin.rs` cho mọi scenario của `checkpoint-admin-and-special-trips` (tạo chuyến rỗng/bảo dưỡng, xóa mốc `left_pickup` lùi về `started`, sửa làm km ngược bị từ chối, hai điều hành sửa mốc cùng lúc). Kiểm tra: `cargo test --test checkpoint_admin` hỏng vì chưa có `actions::special_trips` và `actions::checkpoint_edits`
- [ ] 4.2 Cài đặt `src/actions/special_trips.rs` và `src/actions/checkpoint_edits.rs`. Kiểm tra: toàn bộ test ở 4.1 đạt

## 5. Kiểm tra chung

- [ ] 5.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
