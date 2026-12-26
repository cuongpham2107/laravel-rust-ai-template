# Tasks

Mỗi nhóm viết HTTP feature test (`app.get`, `app.post`, …) trước, thấy test hỏng, rồi mới viết code. Thay đổi này chỉ cung cấp JSON API và file download (chưa có trang UI mới), nên chưa có test trình duyệt `tests/*.e2e.ts`.

## 1. Middleware xác thực API, chữ ký link và DTO tương thích

- [x] 1.1 Viết `tests/driver_api_auth.rs` cho mọi scenario của `driver-auth-and-profile`: `GET /api/driver/version`, đăng nhập bằng SĐT đầu `84`, chặn tài khoản khóa và nhân viên văn phòng (403), rate limit 5 lần/phút (429), 401 khi thiếu token, cập nhật `fcm_token`, đổi mật khẩu sai/đúng, đăng xuất thu hồi token và yêu cầu xóa tài khoản. Kiểm tra: `cargo test --test driver_api_auth` hỏng
- [x] 1.2 Cài đặt middleware `authenticate_api_token`, `ensure_driver_role`, handler `src/http/handlers/api/auth.rs` và đăng ký route trong `src/routes/api.rs`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Toàn bộ endpoint vận hành `/api/driver/*` (`driver-operations-api`)

- [x] 2.1 Viết `tests/driver_api_operations.rs` cho toàn bộ endpoint ca, xe, địa điểm, đơn, chuyến, ghi mốc kèm upload ảnh (dùng `storage::fake()`), hoàn thành chuyến, báo sai km, tăng ca và OSRM (`client::fake()`), gồm kiểm tra ánh xạ trạng thái cũ (`driver_swap`, `arrived_pickup`, `arrived_delivery`, `return_trip`), cách ly quyền giữa hai lái xe (403) và thống kê lúc `01:00` ngày đầu tháng giờ VN. Kiểm tra: `cargo test --test driver_api_operations` hỏng
- [x] 2.2 Cài đặt `src/http/resources/driver_api.rs` và toàn bộ handler trong `src/http/handlers/api/`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. API công khai, chữ ký link theo dõi và tải file (`public-and-signed-endpoints`)

- [x] 3.1 Thêm crate `zip` vào `Cargo.toml` và viết `tests/public_and_signed_api.rs` cho mọi scenario của `public-and-signed-endpoints`: `X-Api-Key` sai/đúng, rate limit 60/phút (429), chữ ký link có thêm `zarsrc`/`utm_medium`/`fbclid` vẫn trả 200, link hết hạn trả 403, tải ZIP ảnh chuyến (chặn người không có quyền), tải Excel 24h (chặn người dùng khác 403) và `/privacy-policy`. Kiểm tra: `cargo test --test public_and_signed_api` hỏng
- [x] 3.2 Cài đặt `src/support/tracking_url.rs`, `validate_public_api_key`, `validate_tracking_signature`, `public_vehicles.rs`, `downloads.rs` và đăng ký route. Kiểm tra: toàn bộ test ở 3.1 đạt

## 4. Kiểm tra chung

- [x] 4.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
