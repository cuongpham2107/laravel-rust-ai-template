# legacy-data-import Specification

## Purpose

Quy định quy tắc chuyển đổi dữ liệu chuẩn xác từ bản backup PostgreSQL của hệ thống `tms_asgt` (48 bảng, múi giờ `Asia/Ho_Chi_Minh`) sang cấu trúc cơ sở dữ liệu chuẩn hóa của `laravel-rust-demo` (53 bảng, `timestamptz` UTC, `halogen-permissions`) thông qua script SQL chạy trên local.

## Requirements

### Requirement: Ánh xạ toàn bộ dữ liệu danh mục, nhân sự, phương tiện và bảng giá chuẩn theo schema mới
Script chuyển đổi SHALL đọc dữ liệu từ DB tạm `tms_legacy_staging` và nhập đầy đủ các bảng nghiệp vụ vào DB `laravel` mà không vi phạm bất kỳ khóa ngoại, ràng buộc `CHECK`, chỉ mục duy nhất hay `EXCLUDE` nào; đồng thời chuyển đổi toàn bộ cột `timestamp without time zone` cũ theo múi giờ `Asia/Ho_Chi_Minh` sang `timestamptz`.

#### Scenario: Tách users sang users + drivers + documents và xử lý trùng SĐT, trùng ca xe
- **WHEN** chạy script nhập `139` người dùng từ `tms_legacy_staging` có `2` cặp trùng số điện thoại và `1` cặp trùng `(vehicle_id, work_shift)`
- **THEN** hệ thống giữ đủ `139` bản ghi `users` (giữ nguyên ID và hash bcrypt), tạo bản ghi `drivers` với `drivers.id = users.id` cho mọi lái xe, chỉ xóa SĐT/ca trùng trên bản ghi phụ và tạo giấy tờ tương ứng trong `documents`

#### Scenario: Tách bảng giá cước, phí chờ và phụ phí sang cấu trúc chuẩn hóa
- **WHEN** chạy script nhập `590` dòng `freight_rates`, `25` dòng `waiting_fee_rates` (gồm `loading`/`unloading`) và `30` dòng `fee_types`
- **THEN** hệ thống gộp các `freight_rates` trùng khóa thời gian chỉ khác `vehicle_type` thành 1 dòng cha kèm đầy đủ bậc trong `freight_rate_tiers`, ánh xạ `loading` → `stop_kind='pickup'` và `unloading` → `stop_kind='delivery'` với `waiting_mode='normal'` cùng đầy đủ `waiting_fee_tiers`, và tách `fee_types` sang `fee_types` + `fee_rates` + `fee_rate_places`

### Requirement: Ánh xạ đơn hàng, chuyến xe, mốc kiểm tra, chặng đổi lái và cước vận chuyển
Script chuyển đổi SHALL nhập đầy đủ `orders` + `route_stops` (điểm lấy và điểm trả), `trips` + `trip_legs` (từ chuyến và `driver_swaps`), `driver_shifts` + `shift_vehicles`, `trip_checkpoints` + `trip_photos`, `trip_km_reports`, `vehicle_km_cycles`, `overtime_registrations`, `vehicle_maintenance_jobs`, `trip_charges` + `trip_charge_fees` + `trip_charge_notes`, đồng thời chuẩn hóa trạng thái chuyến và đảm bảo mỗi xe/lái xe chỉ có tối đa `1` chuyến đang chạy.

#### Scenario: Chuyển đổi 7.906 đơn hàng, 7.978 chuyến xe và 581 bản ghi cước
- **WHEN** chạy script trên bản backup ngày `25/12/2026`
- **THEN** số lượng `orders`, `trips`, `driver_shifts`, `trip_charges`, `trip_charge_fees` khớp dữ liệu nguồn, các trạng thái cũ (`arrived_pickup`, `arrived_delivery`, `driver_swap`) ánh xạ đúng sang trạng thái mới (`started`, `delivering`, `handover`), chuyến trùng đang chạy được khép về `completed`, và mọi sequence ID được reset cao hơn `MAX(id)`

### Requirement: Lọc log 30 ngày gần nhất theo giờ Việt Nam và đồng bộ phân quyền Halogen
Script chuyển đổi SHALL chỉ nhập các bản ghi trong `30` ngày gần nhất (tính theo `Asia/Ho_Chi_Minh` so với mốc mới nhất trong backup) đối với `vehicle_gps_logs`, `activity_log` và `order_edit_logs`, đồng thời ánh xạ toàn bộ vai trò cũ sang bảng `halogen-permissions` (`guard_name = 'admin'`) và giữ tài khoản `admin@tms.local` (`super_admin`).

#### Scenario: Lọc log 30 ngày quanh mốc 01:00 giờ Việt Nam và đăng nhập admin sau khi import
- **WHEN** mốc mới nhất trong backup là `25/12/2026 20:52` giờ Việt Nam (tương ứng ranh giới `30` ngày là `25/11/2026 00:00+07`) và bản ghi ở `25/11/2026 01:00` giờ Việt Nam được kiểm tra
- **THEN** bản ghi từ `25/11/2026 00:00+07` trở đi (bao gồm lúc `01:00` giờ Việt Nam) được nhập vào `vehicle_gps_logs` và `activity_logs`, bản ghi trước mốc đó bị bỏ qua, tài khoản `super_admin` đăng nhập `/admin` thành công còn tài khoản `driver` bị từ chối `403` khi vào `/admin`
