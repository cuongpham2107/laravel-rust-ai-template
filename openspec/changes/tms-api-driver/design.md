# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở ba đặc tả `driver-auth-and-profile`, `driver-operations-api` và `public-and-signed-endpoints`. App mobile hiện tại chạy trên React Native / Expo và đang gọi trực tiếp các đường dẫn `/api/driver/*` trong `tms-asgt`.

## Goals / Non-Goals

**Goals:**

- Giữ handler cực mỏng theo quy ước `writing-laravel-rust-apps`: trích xuất input đã validate (`Valid<T>` / `Query<T>`), kiểm tra quyền, gọi hàm trong `src/actions/` hoặc `src/services/`, ánh xạ kết quả qua DTO tương thích app cũ.
- Tương thích ngược 100% đường dẫn, trường JSON và tên trạng thái cũ để không buộc người dùng cập nhật app mobile đồng thời lúc chuyển backend.
- Áp dụng đầy đủ rate limit (`5/phút` đăng nhập, `60/phút` API công khai, `120/phút` link theo dõi), so sánh API key hằng thời gian và chữ ký link chịu tham số Zalo/Facebook.

**Non-Goals:**

- Giao diện React cho trang `/theo-doi/{trip}` và `/vi-tri-xe/{vehicle}` (làm trong `tms-ui-bao-cao-ban-do`; ở đây cung cấp middleware chữ ký và JSON endpoint `/vi-tri`).
- Thay đổi luồng nghiệp vụ bên dưới (mọi quy tắc đồng thời và khóa dòng đã được đảm bảo trong `src/actions/*`).

## Decisions

### D1. Tổ chức handler theo tài nguyên trong `src/http/handlers/api/`

- `auth.rs` (`version`, `login`, `logout`, `change_password`, `request_delete_account`, `fcm_token`)
- `shifts.rs` (`active`, `current`, `start`, `end`, `switch_vehicle`, `end_vehicle`)
- `vehicles.rs` (`search`, `shift_options`, `available`, `show`)
- `orders.rs` (`index`, `stats`, `history`, `show`, `delivery_points`)
- `trips.rs` (`current`, `active`, `history`, `stats`, `show`, `complete`)
- `checkpoints.rs` (`store`), `km_reports.rs` (`store`), `locations.rs` (`index`), `overtime.rs` (`index`, `store`, `destroy`), `osrm.rs` (`route`), `public_vehicles.rs` (`search`)
- `downloads.rs` (`trip_photos_zip`, `trip_excel_export`, `privacy_policy`)

### D2. Lớp ánh xạ tương thích app cũ (`src/http/resources/driver_api.rs`)

- Hàm thuần `legacy_trip_status(trip: &Trip, marks: &[TripCheckpoint]) -> &'static str`:
  - `TripKind::Empty` + `TripStatus::Started` → `"return_trip"`
  - `TripStatus::Handover` → `"driver_swap"`
  - `TripStatus::Started` có mốc `ArrivedPickup` → `"arrived_pickup"`
  - `TripStatus::Delivering` có điểm trả đang ở `ArrivedDelivery` chưa `Completed` → `"arrived_delivery"`
  - Các trạng thái khác giữ đúng tên (`pending`, `started`, `delivering`, `delivered`, `completed`, `cancelled`).
- Khi app mobile nâng cấp sang API v2 trong tương lai, chỉ cần bỏ module DTO tương thích này mà không đụng bất kỳ action hay model nào.

### D3. Middleware bảo mật & đồng thời

- `AuthenticateApiToken`: đọc `Authorization: Bearer <token>`, băm SHA-256, tra `personal_access_tokens` (kiểm tra chưa hết hạn), gắn `User` vào request context và cập nhật `last_used_at`.
- `ValidatePublicApiKey`: đọc `X-Api-Key` (hoặc Bearer), so sánh bằng phép so sánh hằng thời gian (`subtle`/XOR toàn byte không short-circuit) với cấu hình `TmsConfig.public_api_key`.
- `ValidateTrackingSignature`: ký HMAC-SHA256 chỉ trên `(path, expires)` bằng `APP_KEY` để mọi tham số `zarsrc`, `utm_*`, `fbclid` bị bỏ qua tự nhiên.
- **Đồng thời & dịch vụ ngoài:** mọi thao tác ghi chuyển thẳng xuống `src/actions/*` (đã có khóa dòng); upload ảnh lưu vào `laravel::storage` trước khi gọi `checkpoints::record`, nếu DB lỗi thì xóa file tạm để không rác storage.

## Rust interface

```rust
// src/http/resources/driver_api.rs
/// Ánh xạ trạng thái chuyến mới sang tên trạng thái cũ mà app mobile hiện tại đang đọc.
#[must_use]
pub fn legacy_trip_status(trip: &Trip, marks: &[TripCheckpoint]) -> &'static str;
```
Chuyển đổi `TripStatus` mới kèm mốc hiện có sang chuỗi trạng thái tương thích app điện thoại.

```rust
// src/http/middleware/
pub async fn authenticate_api_token(request: Request, next: Next) -> laravel::Result<Response>;
pub async fn ensure_driver_role(request: Request, next: Next) -> laravel::Result<Response>;
pub async fn validate_public_api_key(request: Request, next: Next) -> laravel::Result<Response>;
pub async fn validate_tracking_signature(request: Request, next: Next) -> laravel::Result<Response>;
```
Bốn middleware dùng chung cho toàn bộ nhóm route API lái xe, API công khai và link theo dõi có chữ ký.

```rust
// src/support/tracking_url.rs
#[must_use]
pub fn sign_tracking_url(path: &str, expires_at: Timestamp) -> String;
#[must_use]
pub fn verify_tracking_signature(path: &str, expires: i64, signature: &str, now: Timestamp) -> bool;
```
Tạo và xác thực chữ ký HMAC cho link theo dõi chỉ dựa trên đường dẫn và `expires`.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `AuthControllerTest` | Đăng nhập email/SĐT/mã NV, `84→0`, `fcm_token`, logout, change-password, delete-request, 401/403 |
| `LocationApiTest`, `VehicleDetailApiTest`, `DriverTripFifoOrderTest` | Tìm địa điểm, tìm xe 4 số cuối, chi tiết xe, thứ tự danh sách chuyến |
| `PublicVehicleLookupTest` (phần HTTP) | Xác thực `X-Api-Key`, rate limit 60/phút |
| `PublicTripTrackingTest` (phần chữ ký) | Link kèm `zarsrc`/`utm_*`/`fbclid` vẫn hợp lệ, link hết hạn trả 403 |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `AuthControllerTest`: dùng Laravel Sanctum | Bảng Sanctum PHP | Bảng `personal_access_tokens` SHA-256 của `tms-auth-rbac` với cùng header `Bearer` | Thay đổi stack sang Rust |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Test sinh tài liệu Scramble PHP | Không dùng PHP Scramble |

## Risks / Trade-offs

- [Chênh lệch nhỏ về tên khóa JSON giữa Laravel Resource cũ và struct Rust] → Chụp mẫu payload JSON thực tế từ các test cũ vào test tích hợp HTTP (`tests/driver_api_*.rs`) để khóa cứng hợp đồng JSON.
- [Upload ảnh multipart lớn làm chậm request ghi mốc] → Giới hạn dung lượng ảnh theo cấu hình upload, lưu storage rồi truyền `photo_paths` xuống `checkpoints::record`.

## Migration Plan

Thêm crate `zip` vào `Cargo.toml`, triển khai middleware → DTO tương thích → handlers và đăng ký route trong `src/routes/api.rs` và `src/routes/web.rs`.
