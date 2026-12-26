# Design

## Context

Xem `proposal.md` để biết động cơ thay đổi. Bản backup từ `inet` là PostgreSQL 16 dump gồm 48 bảng (`timestamp without time zone` theo `Asia/Ho_Chi_Minh`). Cơ sở dữ liệu đích `laravel` có 53 bảng với nhiều ràng buộc toàn vẹn chặt (`CHECK`, `UNIQUE`, `EXCLUDE USING gist`, `FOREIGN KEY`).

## Goals / Non-Goals

**Goals:**
- Chuyển đổi toàn bộ dữ liệu nghiệp vụ trong 1 giao dịch PostgreSQL nguyên tử (lỗi bất kỳ dòng nào sẽ rollback sạch).
- Giữ nguyên ID gốc cho các thực thể cốt lõi (`areas`, `zones`, `locations`, `customers`, `users`, `drivers.id = users.id`, `vehicles`, `orders`, `trips`, `driver_shifts`, `trip_checkpoints`, `trip_photos`, `trip_km_reports`, `vehicle_km_cycles`, `overtime_registrations`, `vehicle_maintenance_jobs`, `trip_charges`, `trip_charge_fees`, `route_travel_times`) để không vỡ quan hệ tham chiếu hay lịch sử mã đơn/mã chuyến.
- Xuất bảng kiểm đếm đối chiếu nguồn vs đích ngay cuối quá trình import và reset toàn bộ sequence ID.

**Non-Goals:**
- Không viết console command trong Rust.
- Không commit file backup `.sql.gz` chứa dữ liệu thật vào git.

## Decisions

1. **Dùng `postgres_fdw` kết nối `laravel` → `tms_legacy_staging` (schema `legacy`)**: Cho phép viết toàn bộ ETL bằng SQL thuần với `jsonb_each` / `jsonb_array_elements`, chạy trong một `BEGIN ... COMMIT` duy nhất và tận dụng tối đa tốc độ PostgreSQL mà không cần cài thêm thư viện ngoài.
2. **Giữ `drivers.id = users.id` cho mọi tài khoản lái xe**: Toàn bộ bảng cũ lưu `driver_id = users.id`. Giữ nguyên ID giúp mọi FK (`driver_shifts`, `trips`, `trip_legs`, `trip_checkpoints`, `trip_km_reports`, `overtime_registrations`) ánh xạ 1-1 không cần bảng map trung gian.
3. **Chuyển đổi múi giờ thống nhất `ts AT TIME ZONE 'Asia/Ho_Chi_Minh'`**: Vì `tms-asgt/config/app.php` đặt `'timezone' => 'Asia/Ho_Chi_Minh'`, mọi cột `timestamp without time zone` trong backup đều là giờ Việt Nam; ép `AT TIME ZONE 'Asia/Ho_Chi_Minh'` chuyển chính xác sang UTC `timestamptz`.
4. **Quy tắc xử lý ngoại lệ thực tế đã phát hiện trong dump `25/12/2026`**:
   - **27 địa điểm không phải `bdsc` bị thiếu `billing_zone_id`**: tạo vùng dự phòng `KHAC` ("Chưa phân vùng") cho khu vực mặc định để thỏa `locations_zone_id_check`.
   - **2 cặp user trùng SĐT (`433/463`, `436/454`)**: giữ SĐT cho ID nhỏ hơn, đặt `NULL` cho bản ghi trùng sau.
   - **1 cặp lái xe trùng `(vehicle_id=35, work_shift='odd')` (`358/370`)**: giữ cho ID mới hơn (`370`), đặt `work_shift = NULL` cho `358`.
   - **Trùng chuyến đang chạy (`vehicle_id=1391`: `8210`/`8301`; `driver_id=418`: `8258`/`8241`)**: giữ chuyến mới nhất đang chạy, chuyển chuyến cũ hơn về `completed` (kèm `delivered_at` và `completed_at`).
   - **Bảng giá `freight_rates` trùng tuyến & ngày nhưng khác `vehicle_type`**: gộp thành 1 dòng `freight_rates` (lấy `MIN(id)`) và đẩy toàn bộ tier kèm `vehicle_type` vào `freight_rate_tiers`; khử trùng lặp/chồng dải `numrange` nếu có bằng ưu tiên bản ghi mới hơn.
   - **Phí chờ `waiting_mode` = `'loading'` / `'unloading'`**: chuyển sang `stop_kind = 'pickup'` / `'delivery'` và `waiting_mode = 'normal'`.
   - **Phân quyền `halogen-permissions`**: chạy `laravel db:seed --class=roles` (hoặc giữ bảng `roles`/`permissions` do seeder tạo cho 7 vai trò chuẩn + tạo thêm vai trò thực tế như `Phó TP Vận Tải`, `Trưởng nhóm thanh toán`, `Nhân viên thanh toán`, `Nhân viên điều phối`, `Kĩ thuật ASGL` gắn đúng tập quyền tương ứng) rồi ánh xạ `legacy.model_has_roles` sang `model_type = 'User'`, `guard_name = 'admin'`.

## Risks / Trade-offs

- [Dữ liệu cũ có bản ghi `trip_checkpoints` không có `trip_id` hoặc mốc trùng `(trip_id, checkpoint_type, stop_id)`] → Truy ngược `trip_id` qua `orders.trip_id`, bỏ qua mốc mồ côi không thuộc chuyến nào, và giữ bản ghi đầu tiên theo `id` cho các mốc không phải `driver_swap` bị trùng.
- [Bảng `trip_legs` có nhiều ràng buộc `CHECK` về `start_km <= end_km` và `loaded_km <= end_km - start_km`] → Chuẩn hóa `end_km = GREATEST(end_km, start_km)` và `loaded_km = LEAST(GREATEST(loaded_km, 0), GREATEST(COALESCE(end_km - start_km, 0), 0))` trước khi chèn.
