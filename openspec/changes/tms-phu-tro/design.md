# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở bốn đặc tả `maintenance-workflow`, `driver-notifications`, `activity-logging` và `public-tracking-and-lookup`. **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md) (mục 7.2, 7.3). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

## Goals / Non-Goals

**Goals:**

- Thay các hook ngầm trong `TripObserver` bằng lời gọi tường minh cho bảo dưỡng, thông báo và nhật ký.
- Đảm bảo job đẩy FCM ngoài không gửi trùng khi bước ghi DB sau nó bị lỗi và chạy lại.
- Tách sạch dữ liệu trả ra công khai (Kakao bot & bản đồ theo dõi chuyến) để không bao giờ rò rỉ dữ liệu nội bộ hay vị trí xe của chuyến khác.

**Non-Goals:**

- Giao diện web/app, đăng ký/gán quyền người dùng, trợ lý AI.

## Decisions

### D1. Bổ sung 2 bảng phụ trợ (`notifications` và `activity_logs`)

- **Đã duyệt 25/12/2026:** `tms-database` chỉ gồm 34 bảng nghiệp vụ TMS. Bổ sung hai migration forward-only cho bảng phụ trợ:
  - `notifications(id, user_id, kind, title, body, data jsonb, dedupe_key unique, fcm_sent_at, read_at, created_at)`
  - `activity_logs(id, actor_id, subject_type, subject_id, event, description, properties jsonb, ip_address, user_agent, created_at)` với index theo `(subject_type, subject_id)` và `created_at`.

### D2. Bảo đảm đẩy FCM an toàn khi thử lại (retry-safe)

- Khi nghiệp vụ phát sinh thông báo (vd `orders::send` đã commit):
  1. Lưu dòng `notifications` với `dedupe_key` duy nhất (`ON CONFLICT (dedupe_key) DO NOTHING`) — bảo đảm chỉ 1 dòng thông báo cho mỗi sự kiện + người nhận.
  2. Sau commit, xếp job `SendFcmNotification { notification_id }` với `#[job(tries = 3, backoff = [10.seconds(), 60.seconds()])]`.
  3. Khi job chạy: đọc dòng `notifications`; nếu `fcm_sent_at.is_some()` hoặc `users.fcm_token.is_none()` thì thoát ngay (idempotent). Gọi HTTP POST tới FCM qua `laravel::client`.
  4. **Trường hợp bước ghi DB `fcm_sent_at` sau lời gọi FCM bị lỗi và job chạy lại:** để tránh gửi lặp vô hạn, giới hạn tối đa `tries = 3` và đặt `notification_id` làm `collapse_key` / `tag` trên payload FCM để thiết bị điện thoại tự gộp nếu lỡ nhận bản trùng. Nếu FCM trả `UNREGISTERED`, cập nhật `users.fcm_token = NULL` và đánh dấu hoàn tất (không retry).

### D3. Đồng thời ở phiếu bảo dưỡng

- `maintenance::complete_job` chạy trong `db::transaction_with_attempts(3, ...)`, khóa dòng `vehicle_maintenance_jobs` rồi `vehicles` bằng `.lock_for_update()`. Kiểm tra trạng thái hiện tại là `Pending` hoặc `InProgress`; nếu đã `Completed`/`Cancelled` thì trả `MaintenanceError::AlreadyClosed`.

### D4. Tra cứu công khai an toàn

- `PublicVehicleLookupService` và `TripTrackingMapService` chỉ map ra các DTO công khai (`PublicVehicleCard`, `PublicTripMap`) không kế thừa struct model `Vehicle`/`Trip`/`Order`, nên về mặt kiểu dữ liệu Rust không thể vô tình serialize `password`, `email` hay `trip_charges`.
- Khi `trip.status` là `Completed` hoặc `Cancelled`, `build_trip_map` đặt `is_finished = true` và `current_position = None` (không truy vấn `vehicle_positions`).

## Rust interface

```rust
// src/actions/maintenance.rs
#[derive(Debug, thiserror::Error, Status)]
pub enum MaintenanceError {
    #[status(409)] TripAlreadyStarted,
    #[status(409)] AlreadyClosed,
}
```
Lỗi khi cố sửa kế hoạch chuyến bảo dưỡng đã chạy hoặc hoàn thành lại phiếu đã đóng.

```rust
pub async fn create_job_with_trip(input: NewMaintenanceJob, creator: &User) -> laravel::Result<Trip>;
pub async fn update_planned_trip(trip_id: u64, input: UpdateMaintenancePlan) -> laravel::Result<Trip>;
pub async fn sync_from_trip_status(trip: &Trip) -> laravel::Result<()>;
pub async fn complete_job(job_id: u64, input: CompleteMaintenanceJob) -> laravel::Result<VehicleMaintenanceJob>;
```
Bốn hàm nghiệp vụ đầy đủ cho vòng đời phiếu và chuyến bảo dưỡng.

```rust
// src/services/notifications.rs & src/jobs/notifications.rs
pub struct NewNotification {
    pub user_id: u64,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub data: serde_json::Value,
    pub dedupe_key: String,
}
```
Thông báo nội bộ kèm khóa chống trùng trước khi đẩy FCM.

```rust
pub async fn notify(input: NewNotification) -> laravel::Result<()>;
pub async fn mark_read(notification_id: u64, actor: &User) -> laravel::Result<()>;

#[job(tries = 3, backoff = [10.seconds(), 60.seconds()])]
pub struct SendFcmNotification {
    pub notification_id: u64,
}
```
Lưu thông báo, đánh dấu đã đọc có kiểm tra chủ sở hữu, và job nền gửi đẩy FCM.

```rust
// src/services/activity_log.rs
pub struct ActivityEntry {
    pub actor_id: Option<u64>,
    pub subject_type: String,
    pub subject_id: u64,
    pub event: String,
    pub description: String,
    pub properties: serde_json::Value,
}
```
Một dòng nhật ký thao tác hoặc ngữ cảnh xóa bản ghi.

```rust
pub async fn record(entry: ActivityEntry) -> laravel::Result<()>;
pub fn format_field_label(field: &str) -> &'static str;
pub async fn search_by_order_or_plate(query: &str, limit: usize) -> laravel::Result<Vec<ActivityRecord>>;
```
Ghi nhật ký, đổi tên cột kỹ thuật sang tiếng Việt và tra cứu theo mã đơn hoặc biển số chuẩn hóa.

```rust
// src/services/public_tracking.rs
pub const GPS_STALE_MINUTES: i64 = 15;
pub const DEFAULT_CENTER_HANOI: (f64, f64) = (21.0285, 105.8542);

pub async fn lookup_vehicles(raw_search: &str, limit: usize) -> laravel::Result<Vec<PublicVehicleCard>>;
pub async fn build_trip_map(trip_id: u64) -> laravel::Result<PublicTripMap>;
```
Hai hàm công khai cho Kakao bot và bản đồ theo dõi chuyến khách hàng.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `MaintenanceWorkflowTest` | Tạo phiếu kèm chuyến, sửa kế hoạch khi `pending`, chặn khi đã chạy, hoàn thành đưa xe về `available` |
| `AssignTransportNotificationTest`, `TripDeliveredNotificationTest`, `DatabaseNotificationsTest`, `DriverFcmNotificationTest` | Gửi thông báo đúng sự kiện, quyền đọc thông báo, dọn `fcm_token` khi `UNREGISTERED` |
| `ActivityLogCoverageTest`, `ActivityLogsTableTest` | Ghi nhật ký + ngữ cảnh xóa, nhãn tiếng Việt, tìm theo mã đơn và biển số chuẩn hóa |
| `PublicVehicleLookupTest`, `PublicTripTrackingTest`, `GoogleMapTrackingTest` | Chuẩn hóa biển số, giới hạn 10 xe, mốc GPS cũ 15 phút, ẩn vị trí xe khi chuyến đã hoàn thành, tâm mặc định Hà Nội |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `MaintenanceWorkflowTest`: đồng bộ trạng thái phiếu qua `TripObserver` | Observer tự kích hoạt ngầm khi lưu `Trip` | Gọi rõ ràng `maintenance::sync_from_trip_status` khi chuyến đổi bước | Mục 7.2 tài liệu thiết kế |
| `ActivityLogCoverageTest`: dùng gói Spatie Activitylog tự móc model event | Tự ghi ngầm trên mọi Eloquent event | Ghi rõ ràng qua `activity_log::record` ở các hàm nghiệp vụ | Không chép cấu trúc PHP/Observer |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Phần render bảng Filament / nút bấm Livewire trong `ActivityLogsTableTest`, `CustomerQuickEditTest` | Thuộc thay đổi làm giao diện |

## Risks / Trade-offs

- [FCM có thể nhận tin trùng nếu ghi `fcm_sent_at` sau lời gọi HTTP thất bại] → Dùng `collapse_key` theo `notification_id` để điện thoại gộp tin, và kiểm chứng bằng test giả lập lỗi ghi DB sau HTTP trong bước verify.
- [Thêm 2 bảng mới `notifications` và `activity_logs`] → Đã được duyệt 25/12/2026; không sửa bất kỳ bảng nào trong 34 bảng nghiệp vụ đã lưu trữ.

## Migration Plan

1. Tạo migration cho `notifications` và `activity_logs`.
2. Triển khai lần lượt `maintenance` → `notifications` → `activity_log` → `public_tracking`.
3. Nối các điểm gọi `notifications::notify`, `maintenance::sync_from_trip_status` và `activity_log::record` từ các action ở giai đoạn 2–5.
