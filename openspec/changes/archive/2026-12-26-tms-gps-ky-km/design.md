# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở bốn đặc tả `gps-geofence`, `vehicle-km-cycles`, `shift-schedule-timesheet` và `checkpoint-admin-and-special-trips`. **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md) (mục 3.10, 7.1, 7.2, 7.3). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

## Goals / Non-Goals

**Goals:**

- Dùng `laravel::client`, `laravel::cache` và `laravel::schedule` có sẵn của framework cho EUP GPS, OSRM và lịch chốt kỳ ngày 23 (tính theo `Asia/Ho_Chi_Minh`).
- Gom cấu hình định mức vượt km (`default_km_limit = 3000`, `over_fee_per_km = 10000`) và geofence/EUP/OSRM vào `src/config/tms.rs` thay vì hardcode rải rác.
- Tái sử dụng `ShiftWork::classify` (`tms-tinh-km`), `trips::change_status` (`tms-dieu-phoi`), `trips::derive_status` và `trips::sync_legs` (`tms-ca-moc-dao-lai`).

**Non-Goals:**

- Nhập Excel km đầu kỳ (`tms-bao-cao-excel`), xuất Excel bảng công (`tms-bao-cao-excel`), quy trình phiếu bảo dưỡng (`tms-phu-tro`), giao diện web và API.

## Decisions

### D1. Dịch vụ ngoài (EUP GPS & OSRM) và hành vi khi lỗi / chạy lại

- **EUP GPS (`src/services/gps.rs`):** đăng ký lịch chạy mỗi 30 giây bằng `schedule.call(sync_eup_positions).name("sync-eup-gps").every_thirty_seconds().on_one_runner()`. Chỉ gọi GET sang EUP, sau đó upsert `vehicle_positions` theo `vehicle_id` và chỉ insert `vehicle_gps_logs` khi khoảng cách Haversine `>= 30 m`. Nếu bước ghi DB lỗi và lần sau chạy lại: lời gọi GET EUP không có tác dụng phụ ngoài, upsert `vehicle_positions` là idempotent, và kiểm tra khoảng cách tránh ghi trùng log.
- **OSRM (`src/services/osrm.rs`):** gọi GET công khai đến `router.project-osrm.org`, cache kết quả 30 phút bằng `laravel::cache` theo khóa tọa độ đã làm tròn 5 chữ số thập phân. Khi OSRM lỗi mạng/timeout, tự động rơi về Haversine để không chặn luồng nghiệp vụ; gọi lại an toàn vì hoàn toàn chỉ đọc.

### D2. Kỳ km xe ngày 23 và đồng thời

- Đăng ký lịch trong `src/console/mod.rs`: `05:00 UTC` ngày 23 hàng tháng (`monthly_on(23, "05:00")`, tức `12:00` ngày 23 giờ Việt Nam) với `.on_one_runner()`.
- `km_cycles::record_cycle_end(vehicle_id, end_km, cycle_start, cycle_end)` chạy trong `db::transaction_with_attempts(3, ...)`, khóa dòng `vehicles` bằng `.lock_for_update()` rồi mới đọc/đóng kỳ cũ và mở kỳ mới (ràng buộc `vehicle_km_cycles_one_open_unique` và `vehicle_km_cycles_vehicle_id_cycle_start_unique` bảo vệ thêm ở DB).
- Nếu kỳ kế tiếp đã tồn tại và có `start_km_confirmed_at IS NOT NULL`, giữ nguyên `start_km` đã kế toán chốt.

### D3. Sửa/xóa mốc lịch sử và tăng ca

- `checkpoint_edits::apply_edits` khóa dòng `trips` bằng `.lock_for_update()` (thứ tự `trips → vehicles`), kiểm tra chuỗi mốc/km hợp lệ qua `support::km::trip_legs`, cập nhật `adjusted_at`/`km_reading`/xóa mốc, gọi `trips::derive_status` → `trips::change_status`, gọi `trips::sync_legs`, và đóng các `trip_km_reports` đang `pending` của chuyến nếu có.
- `overtime::review` khóa dòng `overtime_registrations` bằng `.lock_for_update()`, chỉ cho chuyển từ `Pending` sang `Confirmed`/`Rejected` một lần.

## Rust interface

```rust
// src/config/tms.rs
#[derive(Clone, Debug)]
pub struct TmsConfig {
    pub default_km_limit: i32,
    pub over_fee_per_km: Decimal,
    pub eup_base_url: String,
    pub eup_api_key: String,
    pub osrm_base_url: String,
    pub enforce_geofence: bool,
}
```
Cấu hình nghiệp vụ dùng chung đọc từ biến môi trường (định mức 3.000 km, đơn giá vượt 10.000 đ/km, URL EUP/OSRM, cờ `enforce_geofence` mặc định `false` — chỉ ghi cảnh báo, bật chặn qua cấu hình khi cần).

```rust
// src/services/gps.rs
pub struct EupSyncSummary {
    pub vehicles_updated: usize,
    pub logs_inserted: usize,
}
```
Thống kê một lượt đồng bộ GPS từ EUP.

```rust
pub async fn sync_eup_positions() -> laravel::Result<EupSyncSummary>;
```
Lấy vị trí mới nhất từ EUP, cập nhật `vehicle_positions` và ghi `vehicle_gps_logs` khi xe di chuyển >= 30 m.

```rust
pub struct GeofenceOutcome {
    pub vehicle_distance_m: Option<i32>,
    pub vehicle_status: GeoCheckStatus,
    pub location_distance_m: Option<i32>,
    pub location_status: GeoCheckStatus,
}
```
Kết quả đối chiếu tọa độ điện thoại với vị trí xe EUP và địa điểm mốc.

```rust
pub async fn check_geofence(
    trip_id: u64,
    checkpoint_type: CheckpointType,
    stop_id: Option<u64>,
    lat: Option<Decimal>,
    lng: Option<Decimal>,
) -> laravel::Result<GeofenceOutcome>;
```
Kiểm tra khoảng cách geofence cho một mốc hành trình (trả `Skipped` với `DriverSwap`).

```rust
// src/services/osrm.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OsmSegmentStatus { Valid, Warning, Danger, NoGps, Unknown, NoData }
```
Mức độ khớp giữa quãng đường đường bộ OSRM và hiệu số đồng hồ km giữa hai mốc.

```rust
pub async fn road_distance_km(from: (f64, f64), to: (f64, f64)) -> f64;
```
Tra khoảng cách đường bộ qua OSRM (cache 30 phút), tự dự phòng bằng Haversine nếu OSRM lỗi.

```rust
pub async fn validate_trip_segments(trip_id: u64) -> laravel::Result<Vec<OsmSegmentStatus>>;
```
Đối soát toàn bộ các chặng liên tiếp giữa các mốc của một chuyến.

```rust
// src/actions/km_cycles.rs
#[must_use]
pub fn cycle_bounds_for(at: Timestamp) -> (Timestamp, Timestamp);
```
Trả về cặp `(cycle_start, cycle_end)` theo mốc 12:00 ngày 23 giờ Việt Nam.

```rust
pub async fn record_cycle_end(
    vehicle_id: u64,
    end_km: Decimal,
    cycle_start: Timestamp,
    cycle_end: Timestamp,
) -> laravel::Result<VehicleKmCycle>;
```
Chốt kỳ km cũ, tính tiền vượt định mức và mở kỳ mới mà không ghi đè `start_km` đã xác nhận.

```rust
// src/actions/overtime.rs
#[derive(Debug, thiserror::Error, Status)]
pub enum OvertimeError {
    #[status(409)] AlreadyRegistered,
    #[status(409)] AlreadyReviewed,
    #[status(403)] Forbidden,
}
```
Lỗi nghiệp vụ của đăng ký và duyệt tăng ca.

```rust
pub async fn register(driver_id: u64, shift_type: ShiftType, date: Date, notes: Option<String>) -> laravel::Result<OvertimeRegistration>;
pub async fn review(registration_id: u64, approve: bool, reviewer: &User) -> laravel::Result<OvertimeRegistration>;
```
Đăng ký tăng ca cho lái xe và duyệt/từ chối đơn tăng ca đang chờ.

```rust
// src/actions/timesheet.rs
#[must_use]
pub fn work_shift_for(at: Timestamp) -> WorkShift;
```
Tính ca chẵn/lẻ cho một thời điểm theo mốc 01/10/2026 là ca lẻ và giờ Việt Nam 08:00–08:00.

```rust
pub async fn monthly_timesheet(year: i32, month: u8, station: Option<&str>) -> laravel::Result<MonthlyTimesheet>;
```
Tổng hợp bảng công tháng cho toàn bộ lái xe, gộp hai nửa ca trong ngày và sắp xếp theo số trong mã nhân viên.

```rust
// src/actions/special_trips.rs & src/actions/checkpoint_edits.rs
pub async fn create_special_trip(input: NewSpecialTrip, creator: &User) -> laravel::Result<Trip>;
pub async fn apply_checkpoint_edits(trip_id: u64, edits: CheckpointEdits, editor: &User) -> laravel::Result<Trip>;
```
Tạo chuyến rỗng/bảo dưỡng không gắn đơn, và điều hành sửa/xóa mốc lịch sử có kiểm tra thứ tự, lùi bước chuyến và đồng bộ lại chặng.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `EupGpsServiceTest` | Cập nhật `vehicle_positions`, ngưỡng ghi log 30 m, xử lý lỗi EUP an toàn |
| `CheckpointGeofenceServiceTest` | Bán kính hình tròn/hình chữ nhật, `valid`/`out_of_range`/`unverified`/`skipped` |
| `TripCheckpointOsmValidationTest` | Đối soát chặng OSRM, cache 30 phút, dự phòng Haversine |
| `VehicleKmCycleTest` | Mốc 12:00 ngày 23, vượt 3.000 km × 10.000 đ/km, khóa `start_km_confirmed_at` |
| `DriverWorkShiftPairingTest`, `OvertimeRegistrationTest`, `DriverTimesheetTest` | Mốc 01/10/2026 ca lẻ, chống trùng tăng ca, gộp X/2 + Y/2 thành X, sắp mã NV theo số |
| `TripCheckpointSequenceValidationTest`, `TripEditCheckpointCompletionTest`, `TripEditKmRecalculationTest`, `TripEditSyncTest` | Kiểm tra thứ tự khi sửa/xóa mốc, lùi bước `delivering → started → pending`, tính lại chặng |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `EupGpsServiceTest`: cập nhật cột GPS trực tiếp trên `vehicles` | Ghi vào bảng `vehicles` mỗi 30 giây | Ghi vào bảng tách riêng `vehicle_positions`, không chạm `vehicles` | Mục 3.10 |
| `VehicleKmCycleTest`: so chữ `owner == 'ASGT'` và cập nhật `vehicles.monthly_start_km` | So chuỗi tên chủ xe và lưu 2 nơi | Đọc `vehicle_owners.tracks_km_over` và chỉ lưu trong `vehicle_km_cycles` | Mục 3.10 |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| `TripGeofenceFilterTest` (bộ lọc bảng Filament) | Thuộc thay đổi làm giao diện |

## Risks / Trade-offs

- [EUP API hoặc OSRM public rate-limit hoặc gián đoạn] → Dùng `client::fake()` trong test, giới hạn timeout ngắn (10 giây), cache OSRM 30 phút và luôn có đường dự phòng (giữ vị trí cũ / Haversine) để không chặn nghiệp vụ lái xe.
- [Sửa mốc trên chuyến đã chốt cước] → Sửa mốc chỉ tính lại chặng km, không được chạm `trip_settlements` (đã bị trigger DB khóa cứng).

## Migration Plan

Không có migration database. Khai báo `src/config/tms.rs`, thêm các module dịch vụ/action và đăng ký hai lịch chạy (`sync-eup-gps` mỗi 30 giây và chốt kỳ ngày 23 lúc 05:00 UTC) trong `src/console/mod.rs`.
