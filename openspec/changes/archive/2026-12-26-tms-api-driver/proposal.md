# Proposal

## Why

Toàn bộ phần nghiệp vụ backend (ca, mốc, đảo lái, báo sai km, tăng ca, GPS, tra cứu công khai) đã được thiết kế dưới dạng các action và service Rust, nhưng chưa có lớp HTTP API để ứng dụng điện thoại lái xe hiện tại, Kakao bot và các đường dẫn tải file/theo dõi có chữ ký hoạt động.

## What Changes

- **API đăng nhập và tài khoản lái xe:** `GET /api/driver/version`, `POST /api/driver/login` (email / SĐT / mã NV + mật khẩu + `fcm_token`), `logout`, `change-password`, `account/delete-request`, `fcm-token`, kèm middleware xác thực Bearer token và kiểm tra vai trò lái xe.
- **Toàn bộ API vận hành cho app lái xe (~26 endpoint):** ca làm việc, tìm/chọn xe, danh sách địa điểm, đơn hàng, chuyến đi, ghi mốc (kèm tải ảnh và tọa độ geofence), hoàn thành chuyến, báo sai km, đăng ký tăng ca và OSRM `/api/route`.
- **Lớp ánh xạ tương thích ngược 100% cho app mobile cũ:** giữ nguyên đường dẫn `/api/driver/*`, cấu trúc JSON và tên trạng thái cũ (`driver_swap`, `arrived_pickup`, `arrived_delivery`, `return_trip`) để app điện thoại hiện tại chạy ngay không cần phát hành bản mới (đã chốt 25/12/2026).
- **API công khai và đường dẫn có chữ ký:** `GET /api/public/vehicles/search` (`X-Api-Key`, giới hạn `60 lần/phút`), API vị trí theo dõi công khai bỏ qua tham số Zalo/Facebook (`zarsrc`, `utm_*`, `fbclid`), tải ZIP ảnh chuyến, tải file Excel nền có chữ ký 24 giờ và trang `/privacy-policy`.

**Chưa làm trong thay đổi này:**

- Giao diện web trang `/theo-doi/{trip}` và `/vi-tri-xe/{vehicle}` (`tms-ui-bao-cao-ban-do`).
- Giao diện quản trị Halogen (`tms-ui-*`).

## Capabilities

### New Capabilities

- `driver-auth-and-profile`: đăng nhập bằng Bearer token, kiểm tra phiên bản app, đổi mật khẩu, cập nhật FCM token và yêu cầu xóa tài khoản.
- `driver-operations-api`: toàn bộ endpoint `/api/driver/*` cho ca, xe, đơn, chuyến, mốc, hoàn thành, báo sai km, tăng ca, OSRM và lớp tương thích ngược tên trạng thái cũ.
- `public-and-signed-endpoints`: API Kakao bot bảo vệ bằng `X-Api-Key`, chữ ký link theo dõi chịu tham số Zalo/Facebook, tải ảnh ZIP và tải Excel có chữ ký 24 giờ.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** `src/routes/api.rs`, các handler mỏng trong `src/http/handlers/api/`, middleware (`auth_token.rs`, `public_api_key.rs`, `tracking_signature.rs`), DTO tương thích app cũ trong `src/http/resources/driver_api.rs`, và ba file test tích hợp HTTP trong `tests/`.
- **Database:** không đổi (dùng sẵn `personal_access_tokens` từ `tms-auth-rbac`).
- **Thư viện:** thêm crate `zip` để nén ảnh chuyến khi tải ZIP.
- **Phải làm trước:** `tms-auth-rbac`, `tms-dieu-phoi`, `tms-ca-moc-dao-lai`, `tms-gps-ky-km` và `tms-phu-tro`.
