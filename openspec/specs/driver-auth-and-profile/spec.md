# driver-auth-and-profile Specification

## Purpose

Quy định các endpoint xác thực và hồ sơ trên ứng dụng điện thoại lái xe, đảm bảo kiểm tra đúng vai trò lái xe, giới hạn thử mật khẩu và bảo vệ dữ liệu tài khoản.

## Requirements

### Requirement: Thông tin phiên bản app và đăng nhập lái xe
`GET /api/driver/version` SHALL trả về công khai `latest_version`, `min_version`, `release_notes` và `store_urls`. `POST /api/driver/login` SHALL nhận `login` / `email` / `phone` / `employee_code` (chuẩn hóa `84→0`, không phân biệt hoa thường) kèm `password` và `fcm_token` (tối đa 1.000 ký tự), giới hạn `5 lần/phút`, trả `{ user, token, shift }` cho tài khoản lái xe đang hoạt động. Tài khoản bị khóa hoặc không mang vai trò `driver` MUST bị từ chối.

#### Scenario: Lái xe đăng nhập bằng số điện thoại đầu 84
- **GIVEN** anh A có `phone = "0965455995"`, `is_active = true`, vai trò `driver` và đang có ca mở
- **WHEN** app gửi `POST /api/driver/login` với `login = "8496545595"` (hoặc `"84965455995"`) và đúng mật khẩu
- **THEN** hệ thống trả 200 kèm `token` Bearer, thông tin `user` và ca `shift` đang mở

#### Scenario: Nhân viên văn phòng không được dùng API lái xe
- **GIVEN** tài khoản kế toán đang hoạt động nhưng không có vai trò `driver`
- **WHEN** gửi `POST /api/driver/login` hoặc gọi `/api/driver/shifts/current` bằng token của tài khoản đó
- **THEN** hệ thống từ chối với mã 403

### Requirement: Đăng xuất, đổi mật khẩu, FCM token và yêu cầu xóa tài khoản
Mọi route dưới `/api/driver/*` (trừ `version` và `login`) MUST yêu cầu Bearer token hợp lệ (thiếu hoặc sai trả 401). Lái xe SHALL cập nhật `fcm_token`, đổi mật khẩu (bắt buộc đúng mật khẩu cũ), gửi yêu cầu xóa tài khoản và đăng xuất (thu hồi token hiện tại).

#### Scenario: Gọi API khi chưa đăng nhập
- **WHEN** gọi `POST /api/driver/fcm-token` không kèm header `Authorization`
- **THEN** hệ thống trả 401 Unauthorized

#### Scenario: Đổi mật khẩu sai mật khẩu cũ
- **GIVEN** lái xe đã đăng nhập
- **WHEN** gửi `POST /api/driver/change-password` với mật khẩu hiện tại không đúng
- **THEN** hệ thống trả 422 và mật khẩu không đổi
