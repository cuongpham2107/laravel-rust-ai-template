## 1. Chuẩn bị và tải backup

- [x] 1.1 Tải bản backup `tms_asgt-before-waiting-modes-20261225-205218.sql.gz` từ `inet` vào thư mục scratch ngoài git và nạp thành công vào DB tạm `tms_legacy_staging`
- [x] 1.2 Đối chiếu toàn bộ 48 bảng cũ vs 53 bảng mới, kiểm tra các ràng buộc `CHECK`/`UNIQUE`/`EXCLUDE` và các ngoại lệ dữ liệu thực tế

## 2. Viết script chuyển đổi dữ liệu chuẩn xác

- [x] 2.1 Tạo script SQL `database/scripts/import_legacy_tms.sql` ánh xạ đầy đủ danh mục (`areas`, `zones`, `locations`, `customers`, `customer_location`, `route_travel_times`), nhân sự (`users`, `drivers`, `documents`), phương tiện (`vehicle_owners`, `vehicles`, `vehicle_positions`) và bảng giá (`freight_rates`/`freight_rate_tiers`, `waiting_fee_rates`/`waiting_fee_tiers`, `fee_types`/`fee_rates`/`fee_rate_places`)
- [x] 2.2 Hoàn thiện phần ánh xạ vận hành & cước trong `database/scripts/import_legacy_tms.sql`: `orders`, `route_stops`, `trips`, `driver_shifts`, `shift_vehicles`, `trip_legs`, `trip_checkpoints`, `trip_photos`, `trip_km_reports`, `vehicle_km_cycles`, `overtime_registrations`, `vehicle_maintenance_jobs`, `trip_charges`, `trip_charge_fees`, `trip_charge_notes`, `notifications`, `vehicle_gps_logs` (30 ngày), `activity_logs` (30 ngày), phân quyền `halogen-permissions` và reset toàn bộ sequences

## 3. Thực thi, kiểm chứng và lưu trữ OpenSpec

- [x] 3.1 Chạy `laravel migrate:fresh --seed --force`, chạy script `database/scripts/import_legacy_tms.sql` vào DB `laravel` và kiểm đếm đối chiếu toàn bộ số dòng cũ vs mới
- [x] 3.2 Kiểm tra thực tế đăng nhập `/admin` và tải các trang chính với dữ liệu thật, dọn schema/DB tạm `tms_legacy_staging`, đồng bộ & archive OpenSpec `tms-import-legacy-backup`
