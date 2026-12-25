# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nghiệp vụ nằm ở ba đặc tả `trip-pricing`, `waiting-fees` và `charge-management`. **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md) (mục 3.4, 3.5, 7.1, 7.2 và 7.3). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

Hiện trạng:

- Các bảng lớp 1 (`freight_rates`, `freight_rate_tiers`, `waiting_fee_rates`, `waiting_fee_tiers`, `fee_types`, `fee_rates`, `fee_rate_places`, `route_travel_times`) và lớp 2 (`trip_charges`, `trip_charge_notes`, `trip_charge_waits`, `trip_charge_fees`) đã có từ `tms-database`, kèm trigger khóa cước đã chốt (`trip_charges_settled_check`).
- App cũ đặt công thức ở `OrderChargeCalculator` (742 dòng), `TravelTimeFormula` (135 dòng) và kích hoạt qua `OrderObserver`, `RateChangeObserver`, `RouteTravelTimeObserver`.

## Goals / Non-Goals

**Goals:**

- Tách phần tính toán tiền và thời gian thành hàm thuần trong `src/support/pricing.rs` (không truy vấn DB, dễ test từng đồng và quy tắc làm tròn `HalfUp` / làm tròn lên hàng nghìn).
- Thay toàn bộ observer tính cước cũ bằng lời gọi rõ ràng trong `src/actions/charges.rs` và 3 job nền trong `src/jobs/charges.rs`.
- Bảo đảm chuyến đã chốt cước hoặc đã được kế toán sửa tay không bao giờ bị job nền ghi đè.

**Non-Goals:**

- Chốt cước, hóa đơn, hủy bản chốt và xuất Excel bảng kê (`tms-chot-cuoc`).
- Nhập Excel bảng giá/định mức (`tms-bao-cao-excel`).
- Màn hình CRUD bảng giá và chỉnh sửa tay cước tạm tính.

## Decisions

### D1. Tách hàm thuần `src/support/pricing.rs` và thao tác DB `src/actions/charges.rs`

- `src/support/pricing.rs`: chứa công thức làm tròn `round_half_away_from_zero` (khớp `round()` của PHP, không dùng banker's rounding), `ceil_to_thousand` (làm tròn lên bội 1.000 đ cho giá sau phụ phí nhiên liệu), `split_travel_time` (công thức `TravelTimeFormula` gồm cờ `excess_travel_as_loading`), chọn bậc giá cước, chia khối phí chờ theo nhóm `(unit_price, block_minutes, grace_minutes)` và tính tổng `subtotal`, `vat_amount`, `total`.
- `src/actions/charges.rs`: nạp dữ liệu chuyến/bảng giá từ PostgreSQL, gọi hàm thuần ở `support::pricing`, rồi lưu `trip_charges`, `trip_charge_waits` và các dòng `trip_charge_fees` có `is_auto = true` trong một giao dịch. Các dòng `trip_charge_fees` có `is_auto = false` luôn được giữ nguyên và cộng vào `other_fees_total`.
- **Khác bản cũ (đã duyệt ở mục 3.5):**
  - Ưu tiên dòng khớp đúng `vehicle_type` trước dòng mọi loại xe (`NULL`) — sửa lỗi `ORDER BY` trên PostgreSQL của app cũ.
  - Đơn giá `0` đồng ở mức cụ thể hơn (khách riêng hoặc địa điểm/vùng cụ thể) ghi đè và miễn phí thay vì rơi về giá chung.

### D2. Ba job nền dùng `#[job(unique_for = ...)]` của `laravel-rust`

- `CalculateTripCharge { trip_id }`: được `trips::change_status` (hoặc tầng gọi) đẩy bằng `.after_commit()` khi `delivered_at` được ghi lần đầu. Bỏ qua nếu chuyến đã có `trip_charges` đã sửa tay hoặc đã chốt.
- `RecalculateCustomerCharges { customer_id, scope }`: `#[job(unique_for = 10.minutes())]`, `unique_id = format!("customer-charges-{}-{}", self.customer_id, self.scope)`. Đọc theo lô 200 dòng các `trip_charges` chưa chốt (không có `trip_settlements` hiệu lực) và `manually_updated_at IS NULL`.
- `RecalculateWaitingAfterBenchmarkChange`: `#[job(unique_for = 10.minutes())]`, `unique_id = "route-travel-benchmarks"`. Gọi `charges::refresh_waiting` theo lô 200 dòng.
- **Không gọi dịch vụ ngoài:** không gửi email, thanh toán hay gọi HTTP ngoài, nên chạy lại job sau lỗi là idempotent hoàn toàn (chỉ tính lại và ghi đè giá trị tạm tính trên các chuyến chưa chốt).

### D3. Xử lý đồng thời và khóa dòng

- Mọi thao tác tính/lưu cước chạy trong `db::transaction_with_attempts(3, async |tx| ...)`, khóa dòng `trips` rồi `trip_charges` bằng `.lock_for_update()` — trùng khớp đúng thứ tự khóa `trips → trip_charges` của trigger `lock_charge_to_settle` trong `tms-database`.
- Nếu có yêu cầu chốt cước chạy cùng lúc: trigger database bảo vệ thêm một lớp (`trip_charges_settled_check`), biến lỗi vi phạm thành `ChargeError::AlreadySettled` (và job nền bắt lỗi này để bỏ qua an toàn).

## Rust interface

```rust
// src/support/pricing.rs
use laravel::numeric::Decimal;

/// Làm tròn đến đồng theo quy tắc 0,5 ra xa số 0 (khớp `round()` của PHP).
#[must_use]
pub fn round_vnd(amount: Decimal) -> Decimal;
```
Làm tròn tiền VND đến số nguyên gần nhất, với phần thập phân đúng 0,5 làm tròn ra xa 0.

```rust
/// Làm tròn lên bội số 1.000 đồng cho giá sau phụ phí nhiên liệu.
#[must_use]
pub fn ceil_thousand_vnd(amount: Decimal) -> Decimal;
```
Làm tròn số tiền lên hàng nghìn gần nhất (vd 1.293.750 → 1.294.000).

```rust
/// Kết quả tách thời gian di chuyển theo định mức tuyến.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TravelSplit {
    pub moving_minutes: u32,
    pub warehouse_entry_minutes: u32,
    pub extra_loading_minutes: u32,
}
```
Số phút di chuyển, chờ vào kho và phần cộng vào đóng hàng (nếu khu vực bật `excess_travel_as_loading`).

```rust
#[must_use]
pub fn split_travel_time(
    actual_travel_minutes: u32,
    standard_minutes: Option<u32>,
    excess_as_loading: bool,
) -> TravelSplit;
```
Tách thời gian di chuyển thực tế thành di chuyển định mức và chờ vào kho hoặc đóng hàng.

```rust
/// Một nhóm phút chờ cùng đơn giá, độ dài khối và phút miễn lẻ.
pub struct WaitingGroup {
    pub billable_minutes: u32,
    pub unit_price: Decimal,
    pub block_minutes: u32,
    pub grace_minutes: u32,
}
```
Dữ liệu đầu vào của một nhóm điểm chờ cùng mức giá để chia khối trên tổng phút.

```rust
#[must_use]
pub fn waiting_fee_for_group(group: &WaitingGroup) -> Decimal;
```
Tính phí chờ cho một nhóm: số khối nguyên cộng 1 nếu phần dư lớn hơn `grace_minutes`.

```rust
/// Kết quả tính tổng tiền một chuyến.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChargeTotals {
    pub base_price: Option<Decimal>,
    pub adjusted_price: Option<Decimal>,
    pub waiting_fee: Decimal,
    pub other_fees_total: Decimal,
    pub subtotal: Decimal,
    pub vat_amount: Decimal,
    pub total: Decimal,
}
```
Toàn bộ các dòng tiền của một chuyến, đảm bảo `subtotal = adjusted_price + waiting_fee + other_fees_total` và `total = subtotal + vat_amount`.

```rust
// src/actions/charges.rs
#[derive(Debug, thiserror::Error, Status)]
pub enum ChargeError {
    #[status(409)] AlreadySettled,
    #[status(422)] NotCargoTrip,
}
```
Lỗi khi cố tính lại chuyến đã chốt cước hoặc chuyến không phải chuyến chở hàng.

```rust
pub async fn calculate(trip_id: u64) -> laravel::Result<TripCharge>;
```
Tính và lưu toàn bộ cước tạm tính (giá gốc, phụ phí, giờ chờ từng điểm, phí tự cộng, VAT) cho một chuyến; giữ nguyên phí nhập tay.

```rust
pub async fn refresh_waiting(trip_id: u64) -> laravel::Result<bool>;
```
Chỉ tính lại giờ chờ và tổng tiền của một chuyến chưa chốt và chưa sửa tay; trả `true` nếu số tiền thay đổi.

```rust
pub async fn set_waiting_mode(
    trip_charge_wait_id: u64,
    mode: WaitingMode,
) -> laravel::Result<TripCharge>;
```
Gán kiểu chờ (nổ máy / không nổ máy) cho một điểm chờ và tính lại ngay phí chờ và tổng cước tạm tính.

```rust
// src/jobs/charges.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecalculateScope {
    Freight,
    Waiting,
}
```
Phạm vi tính lại khi bảng giá của khách thay đổi: giá cước hoặc phí chờ.

```rust
#[job]
pub struct CalculateTripCharge {
    pub trip_id: u64,
}
```
Job nền tự động tính cước cho chuyến vừa giao xong.

```rust
#[job(unique_for = 10.minutes())]
pub struct RecalculateCustomerCharges {
    pub customer_id: u64,
    pub scope: RecalculateScope,
}
```
Job nền tính lại theo lô 200 chuyến chưa chốt, chưa sửa tay của một khách.

```rust
#[job(unique_for = 10.minutes())]
pub struct RecalculateWaitingAfterBenchmarkChange;
```
Job nền duy nhất tính lại giờ chờ sau khi thay đổi định mức tuyến.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `OrderChargeCalculatorTest` | Tra tuyến xuôi/ngược, DGR dự phòng GCR, khoảng tấn biên, giá gốc × % quay đầu × % hủy, làm tròn 0,5 ra xa 0, phụ phí làm tròn lên hàng nghìn, chia khối phí chờ, giữ phí nhập tay, bỏ qua chuyến đã chốt/sửa tay |
| `TravelTimeFormulaTest` | Tách thời gian di chuyển định mức (`86'` vs `60'` → `60' + 26'`, `40'` vs `60'` → `40' + 0'`), nhiều điểm trả nối tiếp, khu vực `excess_travel_as_loading` (`30' + 90'` vs `60'` → `60' + 60' + 0'`) |
| `TripStatisticsChargeTest` (phần nghiệp vụ tính lại & chọn kiểu chờ) | Chọn kiểu chờ nổ máy/không nổ máy tính lại ngay phí chờ |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `OrderChargeCalculatorTest`: tuyến có cả giá chung và giá xe cánh dơi | Trên Postgres đôi khi lấy giá chung trước vì `ORDER BY` | Luôn ưu tiên dòng khớp đúng `vehicle_type` trước `NULL` | Mục 3.5 tài liệu thiết kế |
| `OrderChargeCalculatorTest`: phí khác / phí chờ 0 đồng tại vùng riêng | Bỏ qua dòng 0 đồng và rơi về giá chung | Dòng 0 đồng ở mức cụ thể hơn ghi đè và miễn phí | Mục 3.5 tài liệu thiết kế |
| `OrderChargeCalculatorTest`: phí chờ chia theo nhiều điểm khác đơn giá | Chỉ có một bảng phí chờ theo khách | Cộng phút theo từng nhóm `(unit_price, block_minutes, grace_minutes)` rồi chia khối | Mục 3.5 tài liệu thiết kế |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| `AddVfcColdFreightRatesMigrationTest`, `FixVfcColdFreightRatesMigrationTest` | Migration dữ liệu một lần của app PHP cũ |
| Phần Filament UI trong `FreightRateResourcesTest`, `TripStatisticsChargeTest` | Thuộc thay đổi làm giao diện |

## Risks / Trade-offs

- [Làm tròn tiền trong Rust `Decimal` mặc định có thể dùng `HalfEven`] → Bắt buộc viết hàm `round_vnd` riêng dùng `HalfUp` (0,5 ra xa 0) và có test biên `1.250.001 × 50% = 625.001` để chặn sai lệch.
- [Cước 6 tuyến có giá xe cánh dơi sẽ cao hơn bản cũ] → Đã ghi nhận rõ ở mục 3.5; cước cũ đã chốt được chép nguyên không tính lại.

## Migration Plan

Không có migration database. Triển khai theo thứ tự: `src/support/pricing.rs` → `src/actions/charges.rs` → `src/jobs/charges.rs` → nối gọi xếp job `CalculateTripCharge` khi `trips::change_status` ghi `delivered_at`.
