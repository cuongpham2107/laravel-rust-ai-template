# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc tính và ví dụ bằng số nằm ở hai đặc tả [trip-km/spec.md](specs/trip-km/spec.md) và [shift-kpi/spec.md](specs/shift-kpi/spec.md). **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md) (mục 3.6, 3.8, 3.9, 7.1, 7.2 và 9). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

Hiện trạng:

- Các bảng `trip_legs`, `trip_checkpoints`, `shift_vehicles`, `driver_shifts`, `trips` và model tương ứng đã có ở `tms-database`, kèm ràng buộc R11 (km không ngược, có km cuối thì phải có km đầu, chặng lái xe công ty đã đóng phải có km cuối, km có hàng không vượt tổng km).
- `trips` và `driver_shifts` không có cột lưu tổng km; toàn bộ số km được cộng từ `trip_legs` và `shift_vehicles`.
- Chưa có thư mục `src/support/` và chưa có hàm tính km nào.
- App cũ tách tính km ở ba dịch vụ (`TripKmCalculatorService`, `TripKmSplitService`, `ShiftKmCalculatorService`) cùng `HandoverKmService`, dẫn tới trùng km khi cùng lái xe nhận lại chuyến ở ca sau và không tính km ngoài chuyến.

## Goals / Non-Goals

**Goals:**

- Gộp ba nơi tính km cũ thành một nhóm hàm thuần trong `src/support/km.rs`: không đọc hay ghi database, không đọc giờ hệ thống, không tạo tác dụng phụ.
- Bảo đảm bất biến cơ bản: các chặng nối liền nhau, tổng km và tổng km có hàng của các chặng luôn bằng của cả chuyến, và mỗi chặng thuộc đúng một ca.
- Dùng `laravel::numeric::Decimal` cho mọi phép tính km để giữ chính xác đến 0,1 km, khớp kiểu `numeric(12,1)` của database.
- Trả lỗi rõ ràng thay vì tự đoán hoặc tính thành 0 khi thiếu km quan trọng hoặc km chạy ngược.

**Non-Goals:**

- Ghi mốc, mở/đóng chặng trong database, khóa dòng khi hai người thao tác cùng lúc (`tms-ca-moc-dao-lai`).
- Đổi trạng thái chuyến (`tms-dieu-phoi`).
- Kỳ km xe, bảng công tổng hợp nhiều ngày theo tháng, báo cáo Excel, API và giao diện.
- Chuyển dữ liệu từ hệ thống cũ (có chuyến cũ thiếu `shift_id` hoặc thiếu `shift_vehicles`, nhưng ở đây chỉ xử lý đúng qua `Option<u64>` và `OutsideKm::Unknown`, không tự suy đoán lại lịch sử).

## Decisions

### D1. Đặt trong `src/support/km.rs`, hàm thuần không phụ thuộc database

Theo quy ước của `laravel-rust`, kiểu giá trị dùng chung và hàm tính thuần đặt trong `src/support/` (thêm `src/support/mod.rs` và `src/support/km.rs`, khai báo `pub mod support;` trong `src/lib.rs`).

- **Lý do chọn:** hàm thuần chỉ nhận dữ liệu đã tải vào, nên kiểm thử rất nhanh (không cần Postgres cho từng ca tính), dễ dùng lại ở `tms-ca-moc-dao-lai` (mỗi lần ghi mốc/đảo lái/sửa báo sai km) và ở các màn hình báo cáo sau này.
- **Phương án đã bỏ:** viết thành service đọc thẳng từ database (gắn chặt vào query, khó thử hàng chục ca số biên, và trộn trách nhiệm với bước khóa dòng của `tms-ca-moc-dao-lai`).

### D2. Một thuật toán chia chặng duy nhất cho mọi loại chuyến

Hàm `trip_legs(run: &TripRun) -> Result<Vec<Leg>, KmError>` chạy theo năm bước cố định:

1. **Chuyến xe thuê ngoài (`Crew::HiredVehicle`):** mọi chuyến dùng xe thuê ngoài (kể cả khi do lái xe công ty lái, theo quyết định người dùng 25/12/2026) trả về đúng một chặng để trống `driver`, `start_km`, `end_km` và `loaded_km = 0`, bỏ qua mọi số km ghi trên mốc. Cách này vừa không cộng vào KPI ca vừa thỏa mãn ràng buộc R11 của database (chặng đã đóng có `driver_id` bắt buộc có `end_km`).
2. **Chuyến chưa bắt đầu:** nếu không có mốc nào (hoặc chỉ có mốc `Cancelled` không kèm km và không có mốc `Started`), trả về danh sách rỗng `Vec::new()` không lỗi.
3. **Kiểm tra dữ liệu vào và thứ tự theo thời gian:**
   - Mốc `Started` (nếu có) phải có `km > 0`; nếu thiếu hoặc bằng 0 thì trả `KmError::MissingStartKm`. Nếu đã có mốc khác mà không có km bắt đầu hợp lệ, cũng trả `MissingStartKm`.
   - Mọi mốc `End` hoặc `Cancelled` (khi chuyến đã bắt đầu) phải có `km`; nếu thiếu thì trả `KmError::MissingEndKm`.
   - Mọi lần bàn giao trong `handovers` phải có `km`; nếu thiếu thì trả `KmError::MissingHandoverKm`.
   - Gom tất cả mốc có km (trừ `End` và `Cancelled`) cùng các lần bàn giao, sắp theo `(at, km)` tăng dần. Nếu km của phần tử sau nhỏ hơn phần tử trước thì trả `KmError::KmWentBackwards { from, to }`. Cách xếp theo `(at, km)` giúp hai mốc cùng một phút vẫn hợp lệ theo thứ tự km, giống đặc tả.
   - Km cuối của chuyến là giá trị lớn nhất trong: km bắt đầu, km của mọi mốc (gồm `End`/`Cancelled`), và km của mọi lần bàn giao. Với chuyến đang chạy chưa có `End`/`Cancelled`, km cuối tạm chính là km lớn nhất đã ghi đến thời điểm hiện tại.
   - Bàn giao trùng đúng `(driver_id, shift_id)` với người đang lái bị gộp (không mở chặng mới). Bàn giao cho cùng `driver_id` nhưng khác `shift_id` vẫn mở chặng mới.
   - Nếu lần bàn giao cuối có `to: None` (đang chờ người nhận) mà km cuối của chuyến lớn hơn km bàn giao đó thì trả `KmError::NoReceiver { from, to }`; ngược lại dừng ở chặng vừa đóng, không tạo chặng mới.
4. **Tính đúng một khoảng có hàng `[loaded_start, loaded_end]`:**
   - Nếu `kind` là `Empty` hoặc `Maintenance`: không có khoảng có hàng (`loaded_km = 0` cho mọi chặng).
   - Nếu `kind` là `Cargo`:
     - Tìm mốc `ArrivedPickup` đầu tiên có km (`first_pickup`) và tất cả mốc `Completed` có km (`completed_kms`).
     - Không có `first_pickup` và không có `completed_kms`: không có khoảng có hàng.
     - Không có `first_pickup` nhưng có ít nhất một `completed_kms`: `loaded_start = start_km` (coi như có hàng từ đầu chuyến).
     - Có `first_pickup`: `loaded_start = first_pickup`.
     - Nếu `delivery_stops > 0` và số mốc `Completed` có km đạt `>= delivery_stops` (đã trả xong mọi điểm): `loaded_end` là km lớn nhất trong `completed_kms`. Ngược lại (chưa trả xong, đang chạy, hoặc bị hủy sau khi lấy hàng): `loaded_end = trip_end_km`.
     - Trường hợp `loaded_end < loaded_start` (ví dụ mốc hoàn thành thiếu hoặc trùng): khoảng có hàng rỗng.
5. **Cắt khoảng có hàng cho từng chặng `[leg_start, leg_end]`:**
   - `overlap_start = max(leg_start, loaded_start)`, `overlap_end = min(leg_end, loaded_end)`.
   - `loaded_km = max(0, overlap_end - overlap_start)`.
   - Nhờ các chặng nối liền `[s0, s1], [s1, s2], ..., [s_{n-1}, s_n]` bao trọn `[start_km, trip_end_km]`, tổng `end_km - start_km` luôn bằng `trip_end_km - start_km` và tổng `loaded_km` luôn bằng `loaded_end - loaded_start`.

- **Lý do bỏ sắp mốc theo km như app cũ (`loadedRanges`):** app cũ sắp mốc `arrived_pickup`/`completed` theo km để đoán khoảng có hàng, nên khi km bị ngược vẫn chạy tiếp rồi ra tổng sai. Ở bản mới, km đã được kiểm tra không giảm trước khi cắt chặng, và mỗi chuyến chỉ có một đơn (mục 3.3) nên chỉ có đúng một khoảng có hàng từ điểm lấy đầu tiên đến khi trả xong điểm cuối (mục 3.8).

### D3. KPI ca chỉ cộng theo `shift_id`, gồm đầy đủ km, giờ làm, công, giờ chờ và báo sai km

`ShiftKpi::new(shift, trips, vehicles, km_reports_count)`:

- **Km trong chuyến (`in_trips`):** chỉ cộng các `Leg` có `driver.shift_id == Some(shift.shift_id)`. Chặng không gắn ca (`None`, gồm mọi chuyến xe thuê ngoài) hoặc thuộc ca khác bị bỏ qua.
- **Số chuyến (`trips`):** đếm số `ShiftTrip` có ít nhất một chặng thuộc `shift.shift_id`, mỗi `trip_id` chỉ đếm một lần dù ca lái nhiều chặng của chuyến đó. Tính cả chuyến hoàn thành, chuyến hủy đã chạy, chuyến rỗng và chuyến bảo dưỡng.
- **Số điểm đã giao (`delivered_stops`):** đếm số phần tử trong `delivered_in_shifts` bằng `shift.shift_id`.
- **Km ngoài chuyến (`outside`):**
  - Nếu `vehicles` rỗng mà ca có ít nhất một chặng (hoặc bất kỳ `VehicleUse` nào thiếu `start_km` hay `end_km`, hoặc có `end_km < start_km`): trả `OutsideKm::Unknown`. Nếu `vehicles` rỗng và ca không có chặng nào: trả `OutsideKm::Known(0)`.
  - Nếu đủ số đồng hồ của mọi lần nhận xe: tính `odometer_total = Σ(end_km - start_km)` và `legs_total = in_trips.total()`.
    - `odometer_total >= legs_total` → `OutsideKm::Known(odometer_total - legs_total)`.
    - `odometer_total < legs_total` (khi số liệu đồng hồ lệch thấp hơn tổng chặng) → `OutsideKm::LegsExceedOdometer(legs_total - odometer_total)`.
- **`ShiftKpi::km()`:** cộng `in_trips.empty` thêm `outside` khi là `OutsideKm::Known(d)`; khi là `Unknown` hoặc `LegsExceedOdometer(_)` thì cộng 0, không trừ ngược vào km các chặng.
- **Giờ làm và công thực tế (`work`):** quy đổi `started_at` và `effective_end` sang giờ Việt Nam (`Asia/Ho_Chi_Minh`). Ngày công là ngày của `started_at - 6 giờ` (khớp quy tắc 08:00 – 08:00, vào sớm 2 giờ). Với ca đang mở (`ended_at: None`), `effective_end = min(as_of, 08:00 ngày hôm sau)`. Tính số phút giao với khung ngày `[08:00, 20:00]` (`day_minutes`) và khung đêm `[20:00, 08:00 hôm sau]` (`night_minutes`). Mỗi khung `>= 360` phút (6 giờ) đạt nửa công → `Full` (1,0), `MorningHalf` (0,5), `NightHalf` (0,5), hoặc `None` (thiếu giờ). Ca đang mở chưa đủ 360 phút ở cả hai khung tạm chọn nửa công của khung có số phút lớn hơn hoặc bằng (giống `DriverTimesheetService::classify`).
- **Giờ chờ ở kho (`waiting_minutes`):** với mỗi chuyến, cắt từng khoảng chờ kho (`ArrivedPickup → LeftPickup` và `ArrivedDelivery → Completed`) theo phần giao với các khoảng cầm lái `[started_at, ended_at]` của các chặng thuộc `shift.shift_id`, rồi cộng tổng số phút. Khoảng trống chờ người nhận khi chưa có chặng nào mở tự động không giao với chặng nào nên không cộng cho ai.
- **Số lần báo sai km (`km_reports`):** tổng số báo sai km phát sinh trong ca (mọi trạng thái).

### D4. Đồng thời và gọi dịch vụ ngoài

- **Hai yêu cầu đến cùng lúc:** thay đổi này chỉ chứa hàm tính thuần trong bộ nhớ, không đổi trạng thái, không ghi database và không có quy tắc duy nhất hay giới hạn lưu trữ. Việc khóa dòng ca, chuyến và ghi đè `trip_legs` thuộc thay đổi `tms-ca-moc-dao-lai`.
- **Email, thanh toán, dịch vụ ngoài:** không có, nên không phát sinh bài toán chạy lại job sau lỗi.

## Rust interface

Toàn bộ khai báo đặt trong `src/support/km.rs` (được re-export từ `src/support/mod.rs`).

```rust
use laravel::numeric::Decimal;
use laravel::time::Timestamp;
use laravel::time::civil::Date;

use crate::models::{CheckpointType, ShiftType, TripKind};

/// Một chuyến, với đủ thông tin để tính km.
pub struct TripRun {
    pub kind: TripKind,
    pub delivery_stops: usize,
    pub marks: Vec<Mark>,
    pub crew: Crew,
}
```
Dữ liệu đầu vào của một chuyến cần tính km, gồm loại chuyến, số điểm trả của đơn, danh sách mốc và thông tin xe/người lái.

```rust
/// Một mốc đã xảy ra. `at` là giờ kế toán đã sửa, nếu có.
pub struct Mark {
    pub kind: CheckpointType,
    pub at: Timestamp,
    pub km: Option<Decimal>,
}
```
Một mốc thời gian trên hành trình; caller truyền `adjusted_at.unwrap_or(occurred_at)` vào `at`.

```rust
/// Phân loại xe công ty hay xe thuê ngoài.
pub enum Crew {
    HiredVehicle,
    CompanyVehicle { first: ShiftDriver, handovers: Vec<Handover> },
}
```
Phân biệt mọi chuyến dùng xe thuê ngoài (`HiredVehicle`, không tính km chặng và không tính vào KPI ca kể cả khi lái xe công ty lái) với chuyến dùng xe công ty (`CompanyVehicle`).

```rust
/// Một lái xe trong một ca. Chuyến cũ có thể không gắn với ca nào.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShiftDriver {
    pub driver_id: u64,
    pub shift_id: Option<u64>,
}
```
Cặp định danh người lái và ca chạy; dùng để quyết định bàn giao có mở chặng mới hay không và cộng km vào đúng ca.

```rust
/// Một lần bàn giao. `to` để trống khi chưa có người nhận.
pub struct Handover {
    pub at: Timestamp,
    pub km: Option<Decimal>,
    pub to: Option<ShiftDriver>,
}
```
Một điểm cắt chặng khi đảo lái; `km` là đồng hồ lúc bàn giao, `to` là người nhận nếu đã có.

```rust
/// Một chặng lái, khớp với các cột của `TripLeg`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub driver: Option<ShiftDriver>,
    pub start_km: Option<Decimal>,
    pub end_km: Option<Decimal>,
    pub loaded_km: Decimal,
}
```
Kết quả một chặng sau khi chia, ánh xạ thẳng sang các cột `driver_id`, `shift_id`, `start_km`, `end_km`, `loaded_km` của bảng `trip_legs`.

```rust
/// Km có hàng và không hàng.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Km {
    pub loaded: Decimal,
    pub empty: Decimal,
}
```
Cặp số km có hàng và không hàng để cộng dồn cho chặng, chuyến hoặc ca.

```rust
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum KmError {
    #[error("Chuyến thiếu km lúc bắt đầu.")]
    MissingStartKm,
    #[error("Lần bàn giao thiếu km.")]
    MissingHandoverKm,
    #[error("Chuyến đã kết thúc hoặc bị hủy nhưng thiếu km kết thúc.")]
    MissingEndKm,
    #[error("Km bị ngược: từ {from} xuống {to}.")]
    KmWentBackwards { from: Decimal, to: Decimal },
    #[error("Xe chạy thêm từ km {from} đến {to} khi chưa có người nhận chuyến.")]
    NoReceiver { from: Decimal, to: Decimal },
}
```
Năm lỗi nghiệp vụ trả về khi thiếu km bắt buộc, km giảm theo thời gian, hoặc có km chạy tiếp trong lúc chưa có người nhận chuyến.

```rust
/// Chia một chuyến thành các chặng lái, theo thứ tự.
pub fn trip_legs(run: &TripRun) -> Result<Vec<Leg>, KmError>;
```
Hàm duy nhất nhận dữ liệu một chuyến và trả về danh sách các chặng nối liền nhau hoặc lỗi km.

```rust
/// Cộng km của các chặng.
#[must_use]
pub fn total_km<'a>(legs: impl IntoIterator<Item = &'a Leg>) -> Km;
```
Cộng tổng km có hàng và không hàng của một tập chặng bất kỳ (thường là các chặng của một chuyến).

```rust
impl Leg {
    /// Km của chặng; bằng 0 khi chặng để trống km.
    #[must_use]
    pub fn km(&self) -> Km;
}
```
Tính km có hàng và không hàng của riêng một chặng từ `start_km`, `end_km` và `loaded_km`.

```rust
impl Km {
    /// Có hàng cộng không hàng.
    #[must_use]
    pub fn total(&self) -> Decimal;
}
```
Trả về tổng km (`loaded + empty`).

```rust
/// Một khoảng thời gian chờ đóng hàng hoặc hạ hàng tại kho.
pub struct WaitWindow {
    pub from: Timestamp,
    pub to: Timestamp,
}
```
Khoảng chờ thực tế tại một điểm lấy (`arrived_pickup` → `left_pickup`) hoặc điểm trả (`arrived_delivery` → `completed`).

```rust
/// Khoảng thời gian một chặng đang được cầm lái trong một ca.
pub struct LegSpan {
    pub shift_id: u64,
    pub started_at: Timestamp,
    pub ended_at: Timestamp,
}
```
Khoảng thời gian của một chặng lái dùng để cắt phần giờ chờ ở kho thuộc đúng ca cầm chặng đó.

```rust
/// Một chuyến có liên quan đến ca. `delivered_in_shifts` là ca đã bấm hoàn thành từng điểm trả.
pub struct ShiftTrip {
    pub trip_id: u64,
    pub legs: Vec<Leg>,
    pub leg_spans: Vec<LegSpan>,
    pub wait_windows: Vec<WaitWindow>,
    pub delivered_in_shifts: Vec<u64>,
}
```
Thông tin rút gọn của một chuyến đưa vào tính KPI ca, gồm các chặng, khoảng cầm lái, khoảng chờ kho và danh sách ca đã bấm hoàn thành từng điểm trả.

```rust
/// Thông tin thời gian của ca cần tính giờ làm và công.
pub struct ShiftWindow {
    pub shift_id: u64,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    pub as_of: Timestamp,
}
```
Khung giờ vào/ra của ca; `as_of` dùng làm mốc tính tạm khi ca chưa kết thúc (`ended_at` trống).

```rust
/// Giờ làm và công tính theo giờ Việt Nam (`Asia/Ho_Chi_Minh`).
/// Chỉ derive `PartialEq` vì `ShiftType` ở model chưa derive `Eq`.
#[derive(Clone, Debug, PartialEq)]
pub struct ShiftWork {
    pub work_date: Date,
    pub day_minutes: u32,
    pub night_minutes: u32,
    pub credit: Option<ShiftType>,
}
```
Kết quả phân loại công của một ca: ngày công, số phút trong khung ngày (08–20), số phút trong khung đêm (20–08) và loại công đạt được (`None` là thiếu giờ).

```rust
/// Số đồng hồ lúc nhận và lúc trả xe trong ca.
pub struct VehicleUse {
    pub start_km: Option<Decimal>,
    pub end_km: Option<Decimal>,
}
```
Một lần nhận và trả xe của ca, khớp với `start_km` và `end_km` trong `shift_vehicles`.

```rust
/// Km chạy ngoài mọi chuyến của ca.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutsideKm {
    Unknown,
    Known(Decimal),
    LegsExceedOdometer(Decimal),
}
```
Trạng thái km ngoài chuyến: chưa đủ số đồng hồ (`Unknown`), tính được bình thường (`Known`), hoặc tổng các chặng vượt đồng hồ cần kiểm tra (`LegsExceedOdometer`).

```rust
/// KPI của một ca.
/// Chỉ derive `PartialEq` vì `ShiftWork` chứa `ShiftType` chưa derive `Eq`.
#[derive(Clone, Debug, PartialEq)]
pub struct ShiftKpi {
    pub in_trips: Km,
    pub outside: OutsideKm,
    pub trips: usize,
    pub delivered_stops: usize,
    pub work: ShiftWork,
    pub waiting_minutes: u32,
    pub km_reports: usize,
}
```
Kết quả KPI đầy đủ của một ca gồm km trong chuyến, km ngoài chuyến, số chuyến, số điểm đã giao, giờ làm và công, tổng phút chờ ở kho và số lần báo sai km.

```rust
impl ShiftWork {
    /// Phân loại giờ làm và công của ca theo khung 08:00–20:00 và 20:00–08:00 giờ Việt Nam.
    #[must_use]
    pub fn classify(window: &ShiftWindow) -> Self;

    /// Giá trị công: 1,0 cho `Full`, 0,5 cho `MorningHalf`/`NightHalf`, 0 nếu thiếu giờ.
    #[must_use]
    pub fn credit_value(&self) -> Decimal;
}
```
Hàm thuần tính ngày công, số phút ngày/đêm, loại công và hệ số công (1,0 / 0,5 / 0) của một ca.

```rust
impl ShiftKpi {
    /// Tính KPI đầy đủ của ca `window.shift_id`; chặng của ca khác bị bỏ qua.
    #[must_use]
    pub fn new(
        window: &ShiftWindow,
        trips: &[ShiftTrip],
        vehicles: &[VehicleUse],
        km_reports: usize,
    ) -> Self;

    /// Km của cả ca, gồm km ngoài chuyến và tính km này là không hàng.
    #[must_use]
    pub fn km(&self) -> Km;
}
```
Tính toàn bộ KPI của một ca từ khung giờ ca, danh sách chuyến, lần nhận xe và số báo sai km; trả tổng km của ca gồm cả km ngoài chuyến.

## Những chỗ kết quả khác bản cũ

Mọi khác biệt giữa kết quả mới và app `tms-asgt` đều bám các quyết định đã duyệt trong `docs/thiet-ke-database.md`:

| # | Tình huống | Kết quả bản cũ | Kết quả bản mới | Quyết định giải thích |
| --- | --- | --- | --- | --- |
| 1 | Lái xe nhận lại chính chuyến mình đã bàn giao ở ca sau (vd chuyến 100 km: A ca 1 chạy 40, B ca 2 chạy 30, A ca 3 chạy 30; hoặc A→B→A 2.000/2.020/2.045/2.050) | `ShiftKmCalculatorService` cộng theo `shift_id` **hoặc** `driver_id`, nên ca 1 và ca 3 của A đều nhận 70 km (cộng trùng 140 thay vì 70); ca A→B→A hai ca của A đều nhận 25 km (tổng 50 thay vì 25) | Mỗi ca chỉ nhận đúng chặng của mình: ca 1 là 40 km (20 có hàng), ca 3 là 30 km (20 có hàng); ca A→B→A lần lượt là 20 km và 5 km | Mục 3.9 (`ShiftKmCalculatorService.php:188-194`): km ca chỉ cộng theo `shift_id`, ca nào từng cộng trùng sẽ giảm xuống đúng thực tế |
| 2 | Km chạy sau chuyến cuối về bãi (vd nhận xe 10.000, chuyến 10.000→10.050 có hàng 40, trả xe 10.080) | Tổng km ca là 50 (40 có hàng, 10 không hàng); bỏ 30 km về bãi | KPI ca có thêm 30 km ngoài chuyến (tính không hàng): tổng ca 80 (40 có hàng, 40 không hàng); chuyến vẫn giữ 50 km | Mục 3.9 và mục 9 #5: KPI ca gồm km ngoài chuyến = đồng hồ `shift_vehicles` trừ tổng các chặng |
| 3 | Đổi xe giữa ca (V1 10.000→10.050 trả 10.070; V2 50.000→50.080 trả 50.100) | Cộng chỉ hai chuyến: 130 km (110 có hàng, 20 không hàng) | Cộng thêm 20 + 20 = 40 km ngoài chuyến: tổng ca 170 km (110 có hàng, 60 không hàng) | Mục 3.9 và mục 9 #5 |
| 4 | Bàn giao thiếu số km | `HandoverKmService` trả 0 và bỏ qua điểm bàn giao, dồn toàn bộ km của người giao cho người nhận | Báo lỗi `KmError::MissingHandoverKm`, không dồn km | Mục 5.5 R11 và đặc tả `shift-km-records`: chặng đã đóng của lái xe công ty bắt buộc có km cuối |
| 5 | Thiếu km bắt đầu hoặc km bắt đầu bằng 0 (nhưng có mốc sau) | `TripKmCalculatorService` lấy km mốc nhỏ nhất làm km đầu hoặc để trống không tính; `TripKmSplitService` dùng 0 nên ra tổng km bị phồng (vd 0→1.040 = 1.040 km) | Báo lỗi `KmError::MissingStartKm` | Mục 5.5 R11 (có km cuối phải có km đầu) và nguyên tắc không tự đoán số |
| 6 | Km chạy ngược theo thời gian (vd lấy hàng 1.050 lúc 09:00, bàn giao 1.040 lúc 10:00) | Âm thầm kẹp chặng âm về 0, dẫn tới tổng các chặng khác tổng chuyến hoặc km có hàng lớn hơn tổng km | Báo lỗi `KmError::KmWentBackwards { from: 1050, to: 1040 }` (trừ riêng mốc `End`/`Cancelled` nhỏ hơn mốc trước vẫn lấy số lớn nhất theo mục 7.1) | Mục 5.5 R11 (km không ngược) và yêu cầu tổng các chặng luôn bằng tổng chuyến |
| 7 | Tổng chặng vượt đồng hồ do số liệu lệch (vd đồng hồ 100, các chặng 140) | Không tính km ngoài chuyến nên không phát hiện | `OutsideKm::LegsExceedOdometer(40)`, km ngoài chuyến lấy 0, không tự trừ chặng nào | Mục 3.9: báo số lệch thay vì âm |
| 8 | Lái xe công ty lái xe thuê ngoài (vd `FullWorkflowTest` S6: 100.010→100.080) | Tính 70 km có hàng và cộng vào KPI lái xe | Không tính km chặng (để trống km đầu/cuối, `loaded_km = 0`) và không cộng vào KPI ca | Quyết định người dùng 25/12/2026: mọi chuyến dùng xe thuê ngoài đều bỏ qua km chặng và KPI ca |

## Phân loại test cũ

Chỉ xét các test liên quan đến tính km của chuyến, ca và KPI trong `~/Deverlop/ASGL/tms-asgt/tests/`.

### Giữ (giữ nguyên số đầu vào và kết quả)

| Test cũ | Đầu vào & kết quả được giữ |
| --- | --- |
| `TripKmSplitServiceTest` | 100.660, lấy 100.680, bàn giao 100.680 & 100.690, trả xong 100.700, km kết thúc cũ 100.690 → A 20/0, B 10/10, C 10/10 (có hàng 100.680–100.700) |
| `ShiftKmCalculatorTest`: lái qua lại và tự bàn giao | 100.000, lấy 100.050, A→B 100.100, B→A 100.110, A→B 100.120, B→B cùng ca 100.130, kết thúc 100.140 → A 110/60/50, B 30/30/0, tổng 140 |
| `ShiftKmCalculatorTest`: hai điểm trả có đảo lái | 100.000, lấy 100.050, trả 1 ở 100.100, bàn giao 100.150, trả 2 ở 100.180, kết thúc 100.200 → A 150/100/50, B 50/30/20 |
| `ShiftKmCalculatorTest`: ca mới không nhận km ca cũ | Ca trước 100 km → ca mới chưa chạy là 0/0/0; chạy thêm chuyến 50 km có hàng → 50/50/0 |
| `TripMultiDriverSwapKmTest` | 1.000, lấy 1.010, trả 1.150, kết thúc 1.300; A→B 1.050, B→C 1.100, C→A 1.200, A→D 1.230, D→E 1.260 → 50/40, 50/50, 100/50, 30/0, 30/0, 40/0 (tổng 300/140); sửa B→C thành 1.105 → B 55/55, C 95/45 |
| `TripMultiPointSwapKmTest` | 2 điểm trả: 610, lấy 635, trả 1 ở 670, bàn giao 718 → có hàng 83; trả 2 ở 724 → có hàng 89 (A 83, B 6) |
| `TripKmTest` | 10.000/10.010/10.090 → 90/80/10; 30.000/30.010/30.060 → 60/50/10; 40.000/40.010/40.090 → 90/80/10; từng bước 10.000→0, 10.020→20/0/20, 10.025→25/5/20, 10.080→80/60/20, 10.085→85/65/20, 10.100→100/65/35; chuyến rỗng 292.069→292.107 = 38/0/38 |
| `DriverMonthlyKmReportTest` (đảo lái) | 2.000, lấy 2.010, bàn giao 2.060, trả 2.080, kết thúc 2.100 → A 60/50/10, B 40/20/20 |
| `TripWebCompletionKmTest` (S1, S2, S3, S5) | S1: 100.000/100.020/100.100 → 100/80/20; S2: bàn giao 100.050, trả 100.120 → A 50/30/20, B 70/70/0; S3 thiếu mốc lấy hàng: bàn giao 100.050, trả 100.150 → A 50/50, B 100/100; S5: End 100.120 → 120 |
| `FullWorkflowTest` (S1, S2, S4, S5, S7) | S1 50.000/50.010/50.080 → 80/70/10; S2 60.000/60.015/60.055 → 55/40/15; S4 80.000/80.010, bàn giao 80.030, 80.100 → 100/90/10; S5 chuyến rỗng 90.070→90.100 có mốc `completed` → 30/0/30; S7 20.000/20.020/20.090 → 90/70/20 |
| `DriverTimesheetTest` (phần phân loại từng ca) | Khung 08:00–20:00 và 20:00–08:00 giờ Việt Nam, tối thiểu 6 giờ/khung → X / X/2 / Y/2 / thiếu giờ; ca đang mở tạm tính theo khung nhiều giờ hơn |
| `TripSwapWaitingTimeTest` (phần chia phút chờ kho theo chặng) | Chuyến không đảo lái: đóng 40' + hạ 50' = 90'; chuyến đảo lái qua đêm `CD-2026-11-28-2436`: Thảo 80' + 337' = 417', Nam 344', bỏ khoảng trống 175' |
| `OrderFullFlowTest`, `OrderFlowHHHKTest` | 10.000/10.010/10.090/10.100 → 100/80/20; bàn giao 10.060 → A 60/50/10, B 40/30/10; 15.000/15.005/15.060/15.100 → 100/55/45 |
| `BdscTripWorkflowTest` | Bảo dưỡng 10.000→10.035 = 35/0/35; bàn giao 10.020, kết thúc 10.045 → A 20/0/20, B 25/0/25 |
| `EndVehicleCheckpointTest` (test 1) | 90/80/10 |
| `TripStatsTest` | Hoàn thành 150/100/50 + hủy 100/0/100 = 250/100/150; đảo lái không có mốc lấy/trả 20.000/20.040/20.100 → A 40/0/40, B 60/0/60 |
| `TripKmReportTest:1080` (5 trường hợp sửa mốc) | Tổng/có hàng: 90/50, 90/70, 90/65, 90/55, 70/50 |
| `EmptyRunWorkflowTest`, `TripEditKmRecalculationTest`, `AutoEndDriverShiftsCommandTest` | Chuyến rỗng 445.080→445.095 = 15; sửa mốc 100.000→100.120/150/180; tự kết thúc ca 1.000→1.080 = 80 |
| `TripStatisticsReportTest` | 153.892 / lấy+bàn giao 153.895 / trả 153.901 → 9/6/3; 154.359 / lấy+bàn giao 154.361 / bàn giao 154.371 / trả 154.374 / End 154.378 → 19/13/6 |
| `DynamicMultiDeliveryPointsTest` | Lấy 1.005, trả 1 ở 1.015, thêm điểm trả 2 ở 1.030, End 1.035 → có hàng 25 |
| `TripCancellationServiceTest`, `CancelTripActionTest` | Hủy 1.000→1.030 = 30/0/30; 100→250 = 150 |

### Đổi có chủ ý

| Test cũ | Số cũ | Số mới | Quyết định trong docs |
| --- | --- | --- | --- |
| `EndVehicleCheckpointTest`: "km after last order is not added to shift totals" | Ca 50/40/10 (bỏ 30 km về bãi 10.050→10.080) | KPI ca 80/40/40 (30 km ngoài chuyến); chuyến giữ 50/40/10 | Mục 3.9 và 9 #5 |
| `EndVehicleCheckpointTest`: đổi xe giữa ca | Ca 130/110/20 | KPI ca 170/110/60 (40 km ngoài chuyến) | Mục 3.9 và 9 #5 |
| `TripSwapWaitingTimeTest` / `ShiftKmCalculatorTest`: cùng lái xe nhận lại chuyến ở ca sau (2.000/2.020/2.045/2.050) | Ca 1 và ca 3 của A đều nhận 25 km (tổng 50) | Ca 1 nhận 20 km, ca 3 nhận 5 km (tổng 25) | Mục 3.9 (`ShiftKmCalculatorService.php:188-194`) |
| `HandoverKmResolverTest`: "returns 0" khi bàn giao thiếu km | Bỏ qua bàn giao, trả 0, dồn km sang người nhận | Trả lỗi `KmError::MissingHandoverKm` | Mục 5.5 R11 và đặc tả `shift-km-records` |
| `TripKmTest`: thiếu `start_km` hoặc `start_km = 0` | Bỏ qua không tính (null) hoặc dùng 0 | Trả lỗi `KmError::MissingStartKm` khi chuyến đã bắt đầu | Mục 5.5 R11 |
| Km chạy ngược giữa hai mốc/bàn giao | Kẹp đoạn âm về 0 | Trả lỗi `KmError::KmWentBackwards` | Mục 5.5 R11 và quyết định người dùng 25/12/2026 |
| `FullWorkflowTest` S6: lái xe công ty lái xe thuê ngoài (100.010→100.080) | 70 km có hàng | Chặng để trống km, 0 km, không cộng vào KPI ca | Quyết định người dùng 25/12/2026 |

### Bỏ

| Test cũ | Lý do bỏ |
| --- | --- |
| `HandoverKmResolverTest` (đoán km bàn giao từ nhiều nguồn) | Không còn bảng `driver_swaps` rời rạc; bàn giao bắt buộc nhập km ở nguồn duy nhất |
| `TripMultiDriverSwapKmTest`: stale swap km, liên kết swap–checkpoint, trùng dòng swap, `created_at` UTC cũ | Bảng `driver_swaps` bị bỏ; phần làm sạch dữ liệu cũ thuộc bước chuyển dữ liệu |
| `TripKmTest`: khóa chống gọi lặp (re-entry guard) | Hàm thuần không giữ trạng thái hay tự gọi lại observer |
| `TripKmTest`: đồng bộ `start_km` chuyến rỗng khi kết thúc chuyến hàng | Là nghiệp vụ ghi mốc/kết thúc chuyến, thuộc `tms-ca-moc-dao-lai` |
| `TripKmLimitValidationTest`, test form sửa km trên web | Là quy tắc nhập liệu khi ghi mốc, thuộc `tms-ca-moc-dao-lai` và UI |
| `AuditTripKmCommandTest`, `CheckTripKmToolTest` | Công cụ rà soát lỗi của cấu trúc tính km cũ |
| `VehicleKmReportTest` | Báo cáo theo xe thuộc giai đoạn 6 (tài liệu đã chốt sẽ tính cả chuyến hủy) |
| `DriverSwapServiceTest` (đổi trạng thái), test khung tháng, kỳ km, xuất Excel | Thuộc các thay đổi khác (`tms-dieu-phoi`, `tms-ca-moc-dao-lai`, giai đoạn 6) |

## Risks / Trade-offs

- [Chuyến đang chạy chưa có mốc `End` trả về km cuối tạm trên chặng đang mở] → Khớp cột `trip_legs.end_km` (database cho phép `end_km` có giá trị khi `ended_at IS NULL`), giữ đúng con số từng bước như `TripKmTest`. `tms-ca-moc-dao-lai` cần lưu đúng `ended_at = None` cho chặng cuối đang chạy.
- [Mốc của chuyến có thể có nhiều mốc cùng phút do nhập tay hoặc kế toán sửa `adjusted_at`] → Sắp theo `(at, km)` tránh báo ngược giả khi cùng phút, nhưng nếu hai mốc khác phút mà kế toán sửa giờ làm đảo thứ tự thì vẫn trả `KmWentBackwards` để điều hành xử lý rõ ràng.
- [Tổng chặng vượt đồng hồ khi dữ liệu đồng hồ bị lệch] → Trả `OutsideKm::LegsExceedOdometer(excess)` và giữ `outside = 0` trong tổng ca thay vì âm hoặc tự cắt km của chuyến nào. Giao diện KPI sau này cần hiện cảnh báo dựa trên biến thể này.
- [Dữ liệu cũ sau khi chuyển có thể thiếu `shift_id` trên chặng hoặc thiếu `shift_vehicles`] → `ShiftDriver.shift_id` là `Option<u64>`, và `ShiftKpi` trả `OutsideKm::Unknown` thay vì 0 để không làm lệch báo cáo lịch sử.

## Migration Plan

Không có migration database và không sửa code hiện có. Khi triển khai:

1. Khai báo `pub mod support;` trong `src/lib.rs`, tạo `src/support/mod.rs` và `src/support/km.rs`.
2. Thêm hai file test `tests/trip_km.rs` và `tests/shift_kpi.rs`.
3. Các thay đổi sau (`tms-ca-moc-dao-lai`, báo cáo giai đoạn 6) gọi trực tiếp `crate::support::km::*`.
