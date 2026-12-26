# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nghiệp vụ nằm ở bốn đặc tả `driver-shifts`, `trip-checkpoints`, `trip-handover` và `km-reports`. **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md) (mục 3.6, 3.8, 3.9, 5.5, 6.4, 7.1, 7.2, 7.3 và 9). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

Hiện trạng:

- Các bảng `driver_shifts`, `shift_vehicles`, `trip_legs`, `trip_checkpoints`, `trip_photos`, `trip_km_reports`, `trips`, `route_stops`, `vehicles`, `drivers` đã có từ `tms-database`, kèm các chỉ mục duy nhất có điều kiện (`driver_shifts_one_open_unique`, `shift_vehicles_one_open_unique`, `trip_legs_one_open_unique`, `trip_checkpoints_once_per_stop_unique`, `trip_km_reports_one_pending_unique`, `trips_one_running_driver_unique`, `trips_one_running_vehicle_unique`) và hai trigger `driver_shifts_open_leg_check`, `trip_legs_shift_open_check`.
- `tms-tinh-km` cung cấp hàm thuần tính chặng và km (`src/support/km.rs`).
- `tms-dieu-phoi` cung cấp hàm duy nhất đổi trạng thái chuyến (`src/actions/trips.rs`).
- App cũ tách bàn giao làm hai luồng khác nhau giữa app (tự đóng ca người giao, không kiểm tra km) và web (không đóng ca người giao, ghi mốc `driver_swap` gắn người giao thay vì người nhận), đồng thời có nhiều chỗ ghi đè đồng hồ xe làm đồng hồ có thể giảm.

## Goals / Non-Goals

**Goals:**

- Gom toàn bộ thao tác ca, mốc, bàn giao và báo sai km vào bốn module hàm thường trong `src/actions/`, không dùng observer ngầm.
- Dùng đúng một hàm `handovers::hand_over` cho cả app, web và kết thúc ca hộ; chặng cũ đóng và chặng mới mở đúng tại một số km.
- Mọi thay đổi bước chuyến đều đi qua `trips::change_status` của `tms-dieu-phoi`; mọi tính toán `trip_legs` đều đi qua `support::km::trip_legs` của `tms-tinh-km`.
- Mọi thao tác đổi trạng thái đều an toàn khi hai yêu cầu đến cùng lúc bằng khóa dòng theo thứ tự cố định kết hợp ràng buộc database.
- Lịch tự kết thúc ca chạy mỗi 30 phút bằng `laravel::schedule`, tính hạn theo múi giờ `Asia/Ho_Chi_Minh`.

**Non-Goals:**

- GPS, kiểm tra bán kính địa điểm (`geofence`), dữ liệu EUP, tải file ảnh (hàm chỉ nhận đường dẫn ảnh đã lưu sẵn).
- Kỳ km xe (`vehicle_km_cycles`), bảng công, tăng ca, tính cước (giai đoạn 4), thông báo/email (giai đoạn 6).
- Điều hành thêm/sửa/xóa mốc tùy ý ngoài luồng xử lý báo sai km (làm cùng màn hình sửa chuyến).
- Chuyến không có lái xe công ty và tạo chuyến rỗng/bảo dưỡng.
- Phân quyền theo vai trò trên API/giao diện (mỗi hàm kiểm tra đúng người sở hữu/người được giao như `driver_id` ở tầng nghiệp vụ; phân quyền điều hành sẽ kiểm tra ở middleware/policy khi mở HTTP).

## Decisions

### D1. Bốn file trong `src/actions/` và hai hàm dùng chung trong `src/actions/trips.rs`

- `src/actions/shifts.rs`: mở ca, nhận xe, trả xe, kết thúc ca, điều hành kết thúc ca hộ, tính hạn ca và tự kết thúc ca đến hạn.
- `src/actions/checkpoints.rs`: ghi mốc, thêm điểm trả, kết thúc chuyến, hủy chuyến đang chạy.
- `src/actions/handovers.rs`: bàn giao chuyến, chọn/đổi người nhận, nhận chuyến.
- `src/actions/km_reports.rs`: báo sai km, xử lý sửa km, từ chối báo cáo.
- Thêm hai hàm phụ vào `src/actions/trips.rs` (của `tms-dieu-phoi`):
  - `derive_status(kind, pickup_stops, delivery_stops, marks) -> TripStatus`: tính bước đích của chuyến từ danh sách mốc đã lưu (mục 7.2), rồi mới gọi `trips::change_status`. Đang giao khi số `stop_id` khác nhau của mốc `LeftPickup` đạt `pickup_stops`; đã giao khi số `stop_id` khác nhau của mốc `Completed` đạt `delivery_stops`.
  - `sync_legs(trip_id) -> laravel::Result<Vec<TripLeg>>`: gom mốc và các lần bàn giao hiện có của chuyến, truyền `Crew::HiredVehicle` nếu `vehicle.ownership == VehicleOwnership::Rent` (ngược lại truyền `Crew::CompanyVehicle`), gọi `support::km::trip_legs`, cập nhật `start_km`, `end_km`, `loaded_km` của các dòng `trip_legs` trong giao dịch hiện tại.
- **Lý do chọn:** tách rõ ranh giới từng nghiệp vụ, bỏ hẳn observer; mọi nơi sửa mốc hay bàn giao đều gọi trực tiếp `sync_legs` và `derive_status` → `change_status`.

### D2. Một hàm bàn giao duy nhất và nguyên tắc giữ ca/đồng hồ

- `handovers::hand_over` xử lý cả ba đường vào (app, web, kết thúc ca hộ):
  1. Kiểm tra bước chuyến là `started` hoặc `delivering` (cho phép khi đang có báo sai km chờ xử lý như app cũ).
  2. Kiểm tra km bàn giao không nhỏ hơn mốc trước và đồng hồ xe, không vượt quá `+100 km` (`DELTA_SHORT`).
  3. Đóng chặng đang mở của người giao ở km bàn giao (`end_km`, `ended_at`, `handover_reason`, `note`), ghi một mốc `driver_swap` gắn `driver_id` và `shift_id` của **người giao**, đóng `shift_vehicles` của người giao cho xe đó ở km bàn giao, nâng đồng hồ xe nếu km mới cao hơn, gọi `trips::change_status(trip_id, TripStatus::Handover, at)`, gọi `trips::sync_legs`.
  4. **Không tự kết thúc ca của người giao.** Người giao tự kết thúc hoặc chờ tự kết thúc ca.
  5. Nếu truyền `receiver_id`: kiểm tra không trùng `(driver_id, shift_id)` vừa đóng; gán `trips.driver_id = Some(receiver_id)`. Nếu người nhận đang có ca mở và không có chuyến hàng/bảo dưỡng khác đang chạy thì gọi luôn phần mở chặng của `receive` trong cùng giao dịch (`leg2.start_km = leg1.end_km`, ca người nhận giữ xe của chuyến, `change_status` về bước tính từ `derive_status`). Nếu chưa mở ca thì giữ bước `handover` chờ người nhận.
- **Tự nhận xe khi bắt đầu hoặc nhận chuyến:** khi ca của lái xe chưa giữ xe của chuyến, hệ thống trả xe cũ đang giữ ở km cuối cùng mà ca này đã ghi cho xe cũ (hoặc `start_km` nếu chưa ghi km nào; từ chối nếu xe cũ còn chuyến đang chạy), rồi mở dòng `shift_vehicles` mới cho xe của chuyến với `start_km = vehicles.odometer_km`.
- **Điều hành kết thúc ca hộ (`shifts::end_on_behalf`):** với từng chuyến còn mở của ca đó:
  - Đang ở `started` hoặc `delivering` → gọi `handovers::hand_over` với `HandoverReason::ShiftHandover`, `receiver_id: None`, đúng km cuối đã nhập.
  - Đang ở `delivered` (đã giao xong mọi điểm nhưng chưa bấm Kết thúc) → gọi `checkpoints::complete` với đúng km cuối đã nhập.
  - Sau đó đóng `shift_vehicles` còn mở ở km cuối và ghi `ended_at` cho ca. Toàn bộ nằm trong một giao dịch nên nếu km không hợp lệ thì không thay đổi gì.
- **Đồng hồ xe chỉ đi lên, trừ lúc xử lý báo sai km:** mọi thao tác ghi mốc, trả xe, kết thúc chuyến, bàn giao, hủy chuyến chỉ cập nhật `vehicles.odometer_km` khi `km > odometer_km`. Duy nhất `km_reports::resolve` được phép hạ `vehicles.odometer_km` xuống số km lớn nhất mới của chuyến nếu đó là chuyến mới nhất của xe.
- **Lịch sử mốc `End` hệ thống cũ bị bỏ:** khi trả xe hoặc kết thúc ca không còn ghi mốc `End` không gắn chuyến; km trả xe nằm thẳng ở `shift_vehicles.end_km` (mục 3.9 và 6.4).

### D3. Xử lý hai thao tác cùng lúc và thứ tự khóa

Mọi hàm ghi chạy trong `db::transaction_with_attempts(3, async |tx| ...)` (framework tự thử lại khi PostgreSQL trả deadlock `40P01`), khóa dòng bằng `.lock_for_update()` rồi mới đọc lại và kiểm tra điều kiện.

**Thứ tự khóa thống nhất trên toàn bộ thay đổi:**
1. Dòng `driver_shifts` (nếu cần khóa hai ca như người giao và người nhận thì khóa theo `id` tăng dần). Không bao giờ khóa `orders` sau khi đã khóa `trips`, nên không xung đột với thứ tự `orders → trips` của `tms-dieu-phoi`.
2. Dòng `trips` (nếu `km_reports::resolve` sửa cả chuyến liền trước của xe thì khóa hai dòng `trips` theo `id` tăng dần).
3. Dòng `trip_km_reports` (nếu đang xử lý báo cáo).
4. Dòng `vehicles` (nếu cần khóa hai xe khi đổi xe thì theo `id` tăng dần).

| Hai việc cùng lúc | Khóa / ràng buộc bảo vệ | Kết quả |
| --- | --- | --- |
| Mở ca hai lần cùng lúc | Khóa theo tài xế (hoặc bắt vi phạm `driver_shifts_one_open_unique`) | Đúng một ca mở, yêu cầu kia nhận `ShiftError::AlreadyOpen` |
| Trả xe và bắt đầu chuyến | Khóa dòng ca trước, sau đó chuyến | Lưu trước thắng; nếu bắt đầu trước thì trả xe nhận `ShiftError::HasUnfinishedTrip` |
| Kết thúc ca và nhận chuyến | Khóa dòng ca trước (đúng mục 5.5 R9/R11) + trigger `driver_shifts_open_leg_check` / `trip_legs_shift_open_check` | Đúng một việc thành công |
| Lái xe và điều hành cùng kết thúc ca | Khóa dòng ca | Người lưu trước thắng, người sau nhận ca đã kết thúc (với app là trả lại ca đã kết thúc không đổi gì) |
| Tự kết thúc ca và lái xe kết thúc / bắt đầu chuyến | Khóa dòng ca | Tự kết thúc ca kiểm tra lại `ended_at IS NULL` và không có chặng mở sau khi khóa; nếu có chuyến mới mở thì bỏ qua |
| Bấm trùng một mốc cùng lúc | Khóa dòng chuyến + `trip_checkpoints_once_per_stop_unique` | Một mốc được lưu; yêu cầu trùng trả kết quả đã lưu (idempotent) |
| Ghi mốc và báo sai km | Khóa dòng chuyến | Nếu báo sai lưu trước thì ghi mốc nhận `CheckpointError::TripPaused` |
| Kết thúc chuyến và bàn giao | Khóa dòng chuyến | Đúng một việc thành công, việc còn lại nhận lỗi trạng thái không hợp lệ |
| Hủy chuyến đang chạy và kết thúc chuyến | Khóa dòng chuyến | Đúng một việc thành công; nếu hủy trước khi kết thúc nhưng sau khi `delivered_at` đã có thì đơn vẫn Hoàn thành |
| Hai người cùng bàn giao một chuyến | Khóa dòng chuyến | Người lưu trước thắng, người sau nhận `HandoverError::InvalidTripStatus` |
| Hai lái xe cùng nhận chuyến chưa chỉ định người | Khóa dòng ca + dòng chuyến + `trip_legs_one_open_unique` | Đúng một người mở được chặng 2 |
| Nhận chuyến và điều hành đổi người nhận | Khóa dòng chuyến | Nếu nhận trước thì đổi người nhận bị từ chối; nếu đổi trước thì người cũ nhận `HandoverError::NotAssignedReceiver` |
| Gửi hai báo sai km cùng lúc | Khóa dòng chuyến + `trip_km_reports_one_pending_unique` | Một báo cáo `pending`, yêu cầu kia nhận `KmReportError::AlreadyPending` |
| Hai điều hành cùng xử lý / từ chối báo sai km | Khóa dòng `trip_km_reports` | Người lưu trước thắng, người sau nhận `KmReportError::AlreadyHandled` |

### D4. Lịch tự kết thúc ca và múi giờ Việt Nam

- Đăng ký trong `src/console/mod.rs`:
  ```rust
  schedule
      .call(actions::shifts::auto_end_due)
      .name("auto-end-driver-shifts")
      .every_thirty_minutes()
      .without_overlapping_for(25.minutes())
      .on_one_runner();
  ```
- Giờ hiện tại luôn lấy qua `laravel::now()`, đổi sang múi giờ `Asia/Ho_Chi_Minh` khi tính ngày làm việc (08:00 – 08:00, được vào sớm 2 giờ nên mốc chuyển ngày là 06:00 VN) và tính giờ hạn (20:00 với `MorningHalf`, 08:00 hôm sau với `Full` và `NightHalf`; lùi 24 giờ nếu `Full`/`NightHalf` cách giờ vào `<= 4` giờ; lùi 12 giờ nếu `MorningHalf` vào sau hạn).
- `auto_end_due` lấy danh sách ID các ca đang mở đã quá hạn, xử lý **từng ca trong một giao dịch riêng**: một ca gặp lỗi thì ghi log lỗi bằng `tracing::error!` và tiếp tục các ca còn lại.
- Không có email, thanh toán hay gọi dịch vụ ngoài, nên không phát sinh bài toán chạy lại job sau lời gọi ngoài.

### D5. Giới hạn km và thời gian khi ghi mốc

- `DELTA_SHORT = 100` km áp dụng cho: `ArrivedPickup → LeftPickup`, `ArrivedDelivery → Completed`, và mọi `DriverSwap`.
- `DELTA_LONG = 600` km áp dụng cho: các chặng di chuyển khác, `End`, `Cancelled` và trả xe giữa ca.
- Mốc cơ sở kiểm tra tối thiểu là `max(km mốc gần nhất, đồng hồ xe)`; trần tối đa là `mốc cơ sở + delta`.
- Riêng mốc `ArrivedDelivery` và `Completed` phải có `km > km của mốc LeftPickup gần nhất` (lớn hơn hẳn).
- `occurred_at` của mốc (khi truyền giờ tùy chọn) không được ở tương lai (`> laravel::now()`) và không được sớm hơn mốc trước đó của chuyến, áp dụng thống nhất cho cả app và web (đã chốt với người dùng 25/12/2026).
- **Không chạy song song chuyến rỗng:** theo quyết định người dùng 25/12/2026, tại một thời điểm mỗi xe và mỗi lái xe chỉ được chạy tối đa một chuyến bất kể là chuyến hàng, chuyến rỗng hay bảo dưỡng (ràng buộc DB R5 ở `tms-database` được cập nhật để chặn cả `empty`). Do đó không còn quy tắc nâng `start_km` của chuyến rỗng chạy song song khi kết thúc chuyến hàng.

## Rust interface

```rust
// src/actions/trips.rs (bổ sung hai hàm vào file của tms-dieu-phoi)
pub fn derive_status(
    kind: TripKind,
    pickup_stops: usize,
    delivery_stops: usize,
    marks: &[TripCheckpoint],
) -> TripStatus;
```
Tính bước đích của chuyến từ loại chuyến, số điểm lấy, số điểm trả và toàn bộ mốc đã ghi.

```rust
pub async fn sync_legs(trip_id: u64) -> laravel::Result<Vec<TripLeg>>;
```
Tải mốc và các lần bàn giao của chuyến, gọi `support::km::trip_legs` và lưu lại `start_km`, `end_km`, `loaded_km` cho từng chặng.

```rust
// src/actions/shifts.rs
pub struct OpenShift {
    pub driver_id: u64,
    pub shift_type: ShiftType,
    pub vehicle_id: Option<u64>,
    pub lat: Option<Decimal>,
    pub lng: Option<Decimal>,
}
```
Dữ liệu mở ca mới; không truyền `vehicle_id` thì lấy xe mặc định của lái xe.

```rust
pub struct AutoEndSummary {
    pub checked: usize,
    pub ended: usize,
    pub skipped_unfinished: usize,
    pub failed: usize,
}
```
Thống kê một lần chạy tự kết thúc ca (dùng cho log và kiểm thử, không thay đổi dữ liệu khi `dry_run` = true).

```rust
pub async fn open(input: OpenShift) -> laravel::Result<DriverShift>;
```
Mở ca mới cho lái xe và tự nhận xe với số đồng hồ gần nhất nếu có xe.

```rust
pub async fn leave_vehicle(
    shift_id: u64,
    driver_id: u64,
    end_km: Decimal,
) -> laravel::Result<ShiftVehicle>;
```
Trả xe đang giữ giữa ca ở `end_km` sau khi kiểm tra không còn chuyến chưa xong và km trong giới hạn `+600 km`.

```rust
pub async fn take_vehicle(
    shift_id: u64,
    driver_id: u64,
    vehicle_id: u64,
) -> laravel::Result<ShiftVehicle>;
```
Nhận xe mới giữa ca với `start_km` tự lấy từ đồng hồ xe; từ chối nếu ca vẫn đang giữ xe khác.

```rust
pub async fn end(
    driver_id: u64,
    end_km: Option<Decimal>,
    lat: Option<Decimal>,
    lng: Option<Decimal>,
) -> laravel::Result<DriverShift>;
```
Lái xe tự kết thúc ca đang mở (trả lại ca vừa đóng nếu bấm lặp); từ chối nếu còn chuyến chưa hoàn thành hoặc thiếu km cuối khi đã chạy chuyến.

```rust
pub async fn end_on_behalf(
    shift_id: u64,
    end_km: Decimal,
    dispatcher: &User,
) -> laravel::Result<DriverShift>;
```
Điều hành kết thúc ca hộ: tự bàn giao các chuyến đang chạy, hoàn thành các chuyến đã giao xong, rồi đóng xe và đóng ca trong một giao dịch.

```rust
#[must_use]
pub fn deadline_for(shift_type: ShiftType, started_at: Timestamp) -> Timestamp;
```
Tính hạn tự kết thúc ca theo giờ Việt Nam (20:00 cho `MorningHalf`, 08:00 hôm sau cho `Full` và `NightHalf`, kèm quy tắc lùi 24 giờ / 12 giờ).

```rust
pub async fn auto_end_due() -> laravel::Result<AutoEndSummary>;
```
Hàm được scheduler gọi mỗi 30 phút để tự kết thúc mọi ca đã đến hạn và không còn chuyến chưa xong.

```rust
#[derive(Debug, thiserror::Error, Status)]
pub enum ShiftError {
    #[status(409)] AlreadyOpen { started_at: Timestamp },
    #[status(404)] NoShiftFound,
    #[status(403)] NotShiftOwner,
    #[status(409)] HasUnfinishedTrip { vehicle_plate: String, order_code: String, driver_name: String },
    #[status(409)] AlreadyHoldingVehicle,
    #[status(409)] NoActiveVehicle,
    #[status(422)] MissingEndKm,
    #[status(422)] KmBelowOdometer { entered: Decimal, odometer: Decimal },
    #[status(422)] KmExceedsLimit { entered: Decimal, max_allowed: Decimal },
}
```
Các lỗi nghiệp vụ của ca và nhận/trả xe, kèm thông báo tiếng Việt thành câu.

```rust
// src/actions/checkpoints.rs
pub struct RecordCheckpoint {
    pub trip_id: u64,
    pub driver_id: u64,
    pub checkpoint_type: CheckpointType,
    pub stop_id: Option<u64>,
    pub km_reading: Option<Decimal>,
    pub occurred_at: Option<Timestamp>,
    pub voice_note: Option<String>,
    pub photo_paths: Vec<String>,
}
```
Thông tin một mốc hành trình lái xe gửi lên (không bao gồm GPS).

```rust
pub struct DriverDeliveryStop {
    pub location_id: Option<u64>,
    pub address: Option<String>,
}
```
Điểm trả do lái xe tự thêm khi đơn không có điểm trả định sẵn; phải có ít nhất một trong hai trường.

```rust
pub async fn record(input: RecordCheckpoint) -> laravel::Result<TripCheckpoint>;
```
Ghi mốc hành trình (tự bắt đầu chuyến `pending` hoặc tự nhận chuyến `handover` nếu cần), kiểm tra thứ tự/km/thời gian, tính lại bước chuyến và chặng lái.

```rust
pub async fn add_delivery_stop(
    trip_id: u64,
    driver_id: u64,
    stop: DriverDeliveryStop,
) -> laravel::Result<RouteStop>;
```
Thêm điểm trả do lái xe chọn và mở lại bước `delivering` (xóa `delivered_at`) nếu chuyến vừa ở bước `delivered`.

```rust
pub async fn complete(
    trip_id: u64,
    driver_id: u64,
    end_km: Decimal,
    occurred_at: Option<Timestamp>,
    photo_paths: Vec<String>,
) -> laravel::Result<Trip>;
```
Kết thúc chuyến khi mọi điểm trả đã hoàn thành, đóng chặng, chuyển bước sang `completed` và nâng đồng hồ xe nếu km cuối cao hơn.

```rust
pub async fn cancel_running(
    trip_id: u64,
    cancel_km: Decimal,
    reason: String,
    dispatcher: &User,
) -> laravel::Result<Trip>;
```
Điều hành hủy chuyến đang chạy (`started`, `delivering`, `delivered`, `handover`) kèm số km bắt buộc, đóng chặng và chuyển trạng thái sang `cancelled`.

```rust
#[derive(Debug, thiserror::Error, Status)]
pub enum CheckpointError {
    #[status(403)] NotTripDriver,
    #[status(409)] ShiftRequired,
    #[status(409)] TripPaused,
    #[status(409)] VehicleHasPendingHandover,
    #[status(409)] AnotherDeliveryInProgress,
    #[status(409)] UnfinishedDeliveries,
    #[status(409)] CannotAddDeliveryStop,
    #[status(422)] StopNotAllowedForType,
    #[status(422)] StopNotInOrder,
    #[status(422)] MissingKm,
    #[status(422)] KmBelowBaseline { entered: Decimal, baseline: Decimal },
    #[status(422)] KmExceedsLimit { entered: Decimal, max_allowed: Decimal },
    #[status(422)] DeliveryKmNotAfterLeftPickup { entered: Decimal, left_pickup_km: Decimal },
    #[status(422)] InvalidTimestamp,
}
```
Các lỗi nghiệp vụ khi ghi mốc, thêm điểm trả, kết thúc hoặc hủy chuyến đang chạy.

```rust
// src/actions/handovers.rs
pub struct HandOver {
    pub trip_id: u64,
    pub km: Decimal,
    pub reason: HandoverReason,
    pub note: Option<String>,
    pub receiver_id: Option<u64>,
    pub occurred_at: Option<Timestamp>,
    pub photo_paths: Vec<String>,
}
```
Dữ liệu đầu vào duy nhất cho bàn giao chuyến từ app, web hoặc kết thúc ca hộ.

```rust
pub async fn hand_over(input: HandOver) -> laravel::Result<Trip>;
```
Hàm bàn giao duy nhất: đóng chặng cũ, ghi mốc `driver_swap`, trả xe của người giao, chuyển bước `handover` và mở ngay chặng mới nếu người nhận đã sẵn sàng.

```rust
pub async fn assign_receiver(trip_id: u64, receiver_id: u64) -> laravel::Result<Trip>;
```
Chỉ định hoặc đổi người nhận khi chuyến đang ở bước `handover` và chưa mở chặng mới.

```rust
pub async fn receive(trip_id: u64, driver_id: u64) -> laravel::Result<TripLeg>;
```
Người nhận mở chặng mới tại đúng km bàn giao, ca nhận xe của chuyến và đưa bước chuyến trở về bước trước khi bàn giao.

```rust
#[derive(Debug, thiserror::Error, Status)]
pub enum HandoverError {
    #[status(409)] InvalidTripStatus { status: TripStatus },
    #[status(409)] ReceiverAlreadyStarted,
    #[status(409)] NotAssignedReceiver,
    #[status(409)] ShiftRequired,
    #[status(422)] SameDriverInSameShift,
    #[status(422)] KmBelowBaseline { entered: Decimal, baseline: Decimal },
    #[status(422)] KmExceedsLimit { entered: Decimal, max_allowed: Decimal },
}
```
Các lỗi nghiệp vụ khi bàn giao, đổi người nhận hoặc nhận chuyến.

```rust
// src/actions/km_reports.rs
pub struct NewKmReport {
    pub trip_id: u64,
    pub driver_id: u64,
    pub checkpoint_id: Option<u64>,
    pub reported_km: Decimal,
    pub note: Option<String>,
    pub photo_path: Option<String>,
}
```
Dữ liệu lái xe gửi báo sai số km.

```rust
pub struct CheckpointCorrection {
    pub checkpoint_id: u64,
    pub new_km: Decimal,
}
```
Một mốc cần sửa lại số km khi điều hành xử lý báo cáo.

```rust
pub struct ResolveKmReport {
    pub corrections: Vec<CheckpointCorrection>,
    pub pending_start_km: Option<Decimal>,
    pub previous_trip_correction: Option<CheckpointCorrection>,
    pub admin_note: Option<String>,
}
```
Danh sách sửa km cho chuyến hiện tại (hoặc km đầu cho chuyến chờ chạy chưa có mốc) và tùy chọn sửa mốc cuối chuyến liền trước của xe.

```rust
pub async fn report(input: NewKmReport) -> laravel::Result<TripKmReport>;
```
Lái xe hiện tại hoặc người đã từng bàn giao chuyến gửi báo sai km, đưa chuyến sang trạng thái tạm dừng.

```rust
pub async fn resolve(
    report_id: u64,
    input: ResolveKmReport,
    dispatcher: &User,
) -> laravel::Result<TripKmReport>;
```
Điều hành sửa km các mốc, kiểm tra không chạy ngược, tính lại chặng (và chuyến trước nếu có), cập nhật đồng hồ xe nếu là chuyến mới nhất và mở lại chuyến.

```rust
pub async fn reject(
    report_id: u64,
    admin_note: String,
    dispatcher: &User,
) -> laravel::Result<TripKmReport>;
```
Điều hành từ chối báo sai km kèm lý do bắt buộc và mở lại chuyến mà không đổi km.

```rust
#[derive(Debug, thiserror::Error, Status)]
pub enum KmReportError {
    #[status(403)] NotTripParticipant,
    #[status(409)] AlreadyPending,
    #[status(409)] AlreadyHandled { handled_by: String },
    #[status(422)] SameAsSystemKm { system_km: Decimal },
    #[status(422)] NegativeKm,
    #[status(422)] NoteTooLong,
    #[status(422)] MissingRejectReason,
    #[status(422)] KmOrderViolation { from: Decimal, to: Decimal },
    #[status(422)] PreviousTripCorrectionNotAllowed,
}
```
Các lỗi nghiệp vụ của quy trình báo sai và xử lý sửa km.

## Giả định về thay đổi khác

Ba thay đổi `tms-tinh-km`, `tms-dieu-phoi` và `tms-ca-moc-dao-lai` được lập kế hoạch song song. Các dòng dưới đây là giả định khi viết tài liệu này (sẽ rà soát chéo trước khi code):

| Thay đổi | Giả định |
| --- | --- |
| `tms-database` | Cập nhật hai chỉ mục R5 (`trips_one_running_driver_unique`, `trips_one_running_vehicle_unique`) để chặn cả `kind = 'empty'` chạy song song (quyết định người dùng 25/12/2026) |
| `tms-tinh-km` | Cung cấp `support::km::trip_legs(&TripRun) -> Result<Vec<Leg>, KmError>` và các kiểu `TripRun`, `Mark`, `Crew`, `ShiftDriver`, `Handover`, `Leg`, `KmError` để `trips::sync_legs` tính lại chặng sau mỗi mốc/bàn giao/sửa km |
| `tms-dieu-phoi` | Cung cấp `actions::trips::change_status(trip_id, to, at) -> laravel::Result<Trip>` và `TripStatus::can_become`; hàm này cho phép chuyển từ `started`/`delivering`/`delivered`/`handover` sang `cancelled` và từ `delivered` về `delivering` (xóa `delivered_at`) |
| `tms-dieu-phoi` | Thứ tự khóa bên điều phối là `orders` trước, `trips` sau; `tms-ca-moc-dao-lai` chỉ khóa `driver_shifts → trips → trip_km_reports → vehicles` và không bao giờ khóa `orders` sau `trips` |
| `tms-dieu-phoi` | `orders::cancel` chỉ hủy đơn nháp hoặc chuyến `pending`; hủy chuyến đã chạy đi qua `checkpoints::cancel_running` của thay đổi này (cần thống nhất ở bước rà soát chéo xem `orders::cancel` có giữ nguyên từ chối chuyến đã chạy hay trỏ sang `cancel_running`) |
| Thay đổi khác (giai đoạn 4 & 6) | Tạo chuyến rỗng/bảo dưỡng, tính cước khi giao xong, thông báo cho lái xe/điều hành, GPS và phân quyền HTTP không nằm trong thay đổi này |

## Phân loại test cũ

Chỉ xét các test trong `~/Deverlop/ASGL/tms-asgt/tests/` chạm tới ca, mốc, đảo lái, tự kết thúc ca và báo sai km.

### Giữ (giữ nguyên đầu vào và kết quả)

| Test cũ | Hành vi & số liệu được giữ |
| --- | --- |
| `StartShiftVehicleTest` (5 test) | Mở ca tự nhận xe được giao ở đồng hồ hiện tại; chọn xe khác; không có xe vẫn mở được; chặn mở 2 ca cùng lúc |
| `EndVehicleCheckpointTest` (phần trả xe & đổi xe) | Trả xe giữa ca kiểm tra `km >= odometer` và `<= odometer + 600`; từ chối khi còn chuyến chưa xong; bấm kết thúc ca lặp lại là idempotent; đổi xe giữa ca tạo 2 `shift_vehicles` |
| `ShiftEndServiceTest` (1 test) | Chặn kết thúc ca khi còn chuyến đang chạy, thông báo rõ biển số, mã đơn, tên lái xe |
| `AutoEndDriverShiftsCommandTest` (phần hạn ca và bỏ qua chuyến chưa xong) | Hạn ca X/2 (08:30→20:00, 07:40→20:00, 20:30→08:00), ca X (08:15→08:00 hôm sau, 07:30→08:00 hôm sau), ca Y/2 (20:30→08:00, 01:30→08:00, 05:00→08:00 hôm sau nữa); giờ kết thúc lấy hạn hoặc việc cuối cùng nếu muộn hơn (20:12); bỏ qua khi còn chuyến chưa xong; chuyến đã bàn giao không chặn; chạy lỗi 1 ca vẫn chạy tiếp ca khác |
| `TripKmLimitValidationTest` (8 test) | Trần `+100 km` tại điểm bốc/dỡ và bàn giao, `+600 km` trên chặng di chuyển; chặn km lùi; chặn km giao `<=` km rời điểm lấy |
| `TripCheckpointTest` (phần nghiệp vụ mốc, bỏ phần GPS/geofence và UI) | Chặn lái xe khác; yêu cầu ca mở; tự bắt đầu chuyến `pending` sớm hơn 1 giây với đồng hồ xe và ghi `sent_at`; chặn đến điểm trả mới khi điểm trước chưa xong; bỏ qua bấm trùng; chặn xe có chuyến chờ đổi lái; chặn khi đang tạm dừng báo sai km |
| `DynamicMultiDeliveryPointsTest` (phần thêm điểm trả) | Đơn không có điểm trả định sẵn cho phép lái xe thêm điểm, mở lại `delivered → delivering` và xóa `delivered_at` (1.005 → 1.015 → 1.030 → 1.035 = 25 km có hàng); chặn khi đơn có sẵn điểm trả hoặc điểm trước chưa xong |
| `BdscTripWorkflowTest` | Chuyến bảo dưỡng bàn giao 10.000→10.020→10.045 |
| `ReassignDriverHandoverTest` (7 test) | Đổi người nhận khi chuyến còn ở bước `handover`; từ chối đổi sau khi người nhận đã mở chặng mới |
| `OrderFullFlowTest`, `OrderFlowHHHKTest`, `FullWorkflowTest` (phần chạy mốc và đảo lái) | Chạy đủ mốc, bàn giao 10.060 (A 60/50/10, B 40/30/10), 80.000/80.010/80.030/80.100 |
| `TripCancellationServiceTest`, `CancelTripActionTest` | Hủy chuyến đang chạy có km (1.000→1.030; 100→250) đóng chặng và đổi sang `cancelled` |
| `TripKmReportTest` (phần nghiệp vụ báo cáo, bỏ thông báo/UI/kỳ km) | Người lái hiện tại hoặc người đã bàn giao báo được; người khác 403; trùng `system_km` (108.000) bị từ chối; chặn km âm, ghi chú > 500 ký tự, hai báo cáo `pending`; bộ 6 mốc 108.000/108.020/108.020/108.080/108.080/108.090 với 5 ca sửa; sửa chuyến chờ chạy 108.000→108.150; sửa mốc đầu kèm hạ mốc cuối chuyến trước 108.100→107.950; từ chối cần lý do; người xử lý thứ hai bị chặn |

### Đổi có chủ ý

| Test cũ | Hành vi / số cũ | Hành vi / số mới | Quyết định trong docs |
| --- | --- | --- | --- |
| `DriverSwapServiceTest`: B nhận chuyến trên app | Tự động kết thúc ca của A và không kiểm tra giới hạn km | Không tự kết thúc ca của A; đi qua cùng hàm `hand_over` có kiểm tra km `<= +100 km` | Mục 3.9, 7.2 và quyết định người dùng 25/12/2026 |
| `DriverSwapServiceTest`: bàn giao trên app ghi người nhận vào mốc `driver_swap` | Mốc `driver_swap` gắn `driver_id` người nhận (app) hoặc người giao (web) | Mốc `driver_swap` luôn gắn người giao (vì km bàn giao là km kết thúc chặng của người giao) | Mục 9 và quyết định người dùng 25/12/2026 |
| `TripCompletionService` / `TripWebCompletionKmTest`: bấm Kết thúc khi chưa giao xong mọi điểm | Âm thầm biến thành bàn giao (`handover`) | Từ chối `UnfinishedDeliveries`, bắt buộc dùng hàm bàn giao | Mục 7.2: bàn giao tách thành hàm riêng rõ ràng |
| `EmptyRunWorkflowTest`, `TripOrderSequenceTest`, `TripCompletionService`: chạy chuyến hàng song song chuyến rỗng và đẩy `start_km` chuyến rỗng | Cho bắt đầu chuyến hàng khi đang chạy chuyến rỗng trên cùng xe, sau đó đẩy `start_km` chuyến rỗng lên `end_km` | Từ chối chạy song song mọi loại chuyến (gồm cả chuyến rỗng); bỏ logic đẩy `start_km` chuyến rỗng | Quyết định người dùng 25/12/2026: 1 xe / 1 lái xe chỉ chạy 1 chuyến tại một thời điểm |
| `EndVehicleCheckpointTest`: kết thúc ca / tự kết thúc ca | Ghi thêm mốc `End` hệ thống không gắn chuyến; đồng hồ xe có thể bị ghi đè giảm | Lưu vào `shift_vehicles.end_km` (không tạo mốc `End` không gắn chuyến); tự kết thúc ca lấy km cuối ca đã ghi cho xe và không đổi đồng hồ xe; đồng hồ chỉ giảm khi xử lý báo sai km | Mục 3.9, 6.4, 9 và quyết định người dùng 25/12/2026 |
| `EndVehicleCheckpointTest`: đổi xe giữa ca phải nhập `handover_km` cho xe mới | Lái xe nhập tay km nhận xe mới | Tự điền `start_km` từ đồng hồ hiện tại của xe mới | Mục 3.9: km nhận xe tự lấy đồng hồ, lái xe không nhập tay |
| `EndVehicleCheckpointTest`: km sau chuyến cuối (10.050 → 10.080) | Không tính vào ca (ca 50 km) | Ghi `shift_vehicles.end_km = 10.080` để `tms-tinh-km` tính 30 km ngoài chuyến (ca 80 km) | Mục 3.9 và 9 #5 |
| `DriverSwapServiceTest` / `EndShiftAction`: điều hành kết thúc ca hộ khi chuyến ở `delivered` | Bàn giao hoặc xử lý khác tùy đường vào | Chuyến `delivered` được kết thúc bằng `checkpoints::complete` ở km cuối; chuyến `started`/`delivering` đi qua `handovers::hand_over` | Mục 3.9, 3.6 và quyết định người dùng 25/12/2026 |
| `TripCheckpointTest`: gửi giờ mốc ở tương lai hoặc lùi giờ qua app/API | App/API bỏ qua, chỉ web chặn | Chặn thống nhất cả app và web (`CheckpointError::InvalidTimestamp`) | Quyết định người dùng 25/12/2026 |

### Bỏ

| Test cũ | Lý do bỏ |
| --- | --- |
| `HandoverKmResolverTest` | Không còn đoán km bàn giao từ nhiều bảng |
| `TripCheckpointTest`: các test geofence / tọa độ GPS / EUP; `CheckpointGeofenceServiceTest` | Ngoài phạm vi (GPS làm ở giai đoạn sau) |
| `TripKmReportTest`: phần gửi thông báo, sửa `monthly_start_km`, lọc bảng Filament | Thông báo (giai đoạn 6), kỳ km (kỳ km xe), UI |
| `DriverShiftBulkCreateTest`, `DriverSwapResourceTest` (phần giao diện Filament) | Giao diện làm sau |

### Để cho thay đổi khác

| Test cũ | Nơi nhận |
| --- | --- |
| `ShiftKmCalculatorTest`, `TripKmSplitServiceTest`, `TripMultiDriverSwapKmTest` | `tms-tinh-km` |
| `TripCheckpointSequenceValidationTest`, `TripEditCheckpointCompletionTest` | Màn hình sửa mốc cho điều hành |
| `DriverTimesheetTest`, `OvertimeRegistrationTest` | Bảng công và tăng ca |
| `TripDeliveredNotificationTest` | Giai đoạn 6 (thông báo) |
| `DriverWorkShiftPairingTest` | Giai đoạn 1 (`tms-database`) |

## Risks / Trade-offs

- [Hai luồng `hand_over` và `end_on_behalf` đều cập nhật nhiều bảng trong một giao dịch] → Khóa cứng theo đúng thứ tự `driver_shifts (theo id) → trips (theo id) → trip_km_reports → vehicles (theo id)` và bọc `db::transaction_with_attempts(3, ...)` để tránh deadlock.
- [Hàm `sync_legs` phải đồng bộ chặng khớp với ràng buộc `trip_legs_one_open_unique` và `trip_legs_shift_open_check`] → Luôn ghi `ended_at` rõ ràng cho các chặng đã bàn giao trước khi mở chặng mới, và giữ `ended_at = None` chỉ cho chặng cuối khi chuyến chưa kết thúc/chưa bàn giao.
- [Thay đổi `tms-dieu-phoi` hiện từ chối hủy đơn đã chạy trong `orders::cancel`] → Trong thay đổi này, điều hành gọi `checkpoints::cancel_running` có nhập km. Cần rà soát chéo trước khi code để đảm bảo chỉ có một đường hủy chuyến đã chạy thống nhất.
- [Scheduler chạy bằng `without_overlapping` và `on_one_runner` yêu cầu cache store dùng chung ở production] → Ghi chú rõ trong triển khai (dùng `database` hoặc `redis` cache); ở test tích hợp gọi trực tiếp `actions::shifts::auto_end_due()` kèm `app.travel(...)` đúng hướng dẫn `scheduling.md`.

## Migration Plan

Không có migration database. Khi triển khai (sau khi `tms-tinh-km` và `tms-dieu-phoi` đã hoàn tất):

1. Bổ sung `derive_status` và `sync_legs` vào `src/actions/trips.rs`.
2. Thêm bốn module `shifts`, `checkpoints`, `handovers`, `km_reports` vào `src/actions/` và đăng ký lịch trong `src/console/mod.rs`.
3. Thêm bốn file test tích hợp tương ứng trong `tests/` (có test đồng thời qua `on_own_database` và `overlap`/`race`).
