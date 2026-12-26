# Proposal

## Why

Cơ sở dữ liệu local của project `laravel-rust-demo` hiện chỉ có dữ liệu seed mẫu, trong khi toàn bộ dữ liệu vận hành thực tế đang nằm trong bản backup PostgreSQL 16 trên máy chủ `inet` (`tms_asgt-before-waiting-modes-20261225-205218.sql.gz`). Vì cấu trúc cơ sở dữ liệu mới đã chuẩn hóa lại từ 48 bảng cũ sang 53 bảng mới (tách `drivers`, `vehicle_owners`, `vehicle_positions`, `documents`, `route_stops`, `trip_legs`, `shift_vehicles`, các bảng `*_tiers`, `fee_rates`/`fee_rate_places`, `trip_charges`, `halogen-permissions`), cần một script SQL chuyển đổi chuẩn xác, có đối chiếu toàn bộ ràng buộc và số lượng bản ghi.

## What Changes

- Tạo script SQL chuyển đổi một lần tại `database/scripts/import_legacy_tms.sql` (đọc từ schema ngoại `legacy` nối tới DB tạm `tms_legacy_staging` qua `postgres_fdw` và ghi vào DB `laravel` trong một giao dịch nguyên tử).
- Ánh xạ chuẩn xác toàn bộ dữ liệu nghiệp vụ từ 48 bảng cũ sang 53 bảng mới, chuyển đổi múi giờ `Asia/Ho_Chi_Minh` sang `timestamptz`, giải quyết có kiểm soát các ngoại lệ dữ liệu cũ (trùng SĐT, trùng ca xe, trùng chuyến đang chạy, địa điểm chưa có vùng cước, gộp bảng giá cùng tuyến khác loại xe, chuyển `waiting_mode` `loading`/`unloading` sang `stop_kind`).
- Lọc 30 ngày gần nhất (tính theo giờ Việt Nam) cho 3 bảng log lớn (`vehicle_gps_logs`, `activity_log`, `order_edit_logs`).
- Đồng bộ vai trò/người dùng sang bảng `halogen-permissions` (`guard_name = 'admin'`), giữ nguyên hash mật khẩu cũ và giữ thêm tài khoản `admin@tms.local` (`super_admin`) để kiểm thử ngay.
- Giữ file dump thực tế trong thư mục scratch ngoài git (tuyệt đối không commit dữ liệu thật lên git).

## Capabilities

### New Capabilities
- `legacy-data-import`: Quy định quy tắc ánh xạ, chuẩn hóa múi giờ, xử lý ngoại lệ ràng buộc, lọc log 30 ngày và kiểm đếm đối chiếu khi nhập dữ liệu từ bản backup `tms_asgt` sang cấu trúc cơ sở dữ liệu mới.

### Modified Capabilities

## Impact

- Thêm script SQL cục bộ tại `database/scripts/import_legacy_tms.sql`.
- Không thay đổi code Rust, không thay đổi migration hay cấu trúc schema của ứng dụng.
- Dữ liệu DB `laravel` local được nạp lại hoàn toàn từ bản backup `25/12/2026` sau khi chạy `laravel migrate:fresh --force`.
