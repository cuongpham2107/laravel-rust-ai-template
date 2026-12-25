# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Thiết kế từng bảng, bằng chứng và đối chiếu cột cũ nằm ở [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md), gọi tắt là **tài liệu gốc**. File này chỉ ghi quyết định chính, cách làm bằng laravel-rust và những chỗ tài liệu gốc chưa ghi.

Hiện trạng: project mới, chỉ có bảng `users` và các bảng hệ thống, chạy SQLite, chưa triển khai ở đâu.

## Goals / Non-Goals

**Goals:**

- Mọi quy tắc trong đặc tả do database giữ, không dựa vào code nhớ kiểm tra.
- Cách viết model, enum, factory giống `src/models/user.rs` đang có.

**Non-Goals:**

- Hàm tính toán hoặc tra giá. Thứ tự chọn giá ở mục 3.5 của tài liệu gốc sẽ làm ở thay đổi tính cước.
- Các bảng quyền, nhật ký, thông báo, AI. Làm khi có chức năng cần đến.
- Các cột in riêng cho tờ bảng kê. Thêm ở thay đổi chốt cước.

## Decisions

### Quyết định về nghiệp vụ, đã duyệt

| Quyết định | Tài liệu gốc |
| --- | --- |
| `users` chỉ để đăng nhập, hồ sơ ở `drivers`, mọi giấy tờ ở `documents` | 3.1, 3.2 |
| Đơn và chuyến 1–1, khóa nằm ở `trips.order_id` | 3.3 |
| Khu vực để phân loại đơn, vùng để tính giá | 3.4 |
| Giá theo số tấn hoặc khoảng tấn và loại xe; phí chờ theo nơi, lấy/trả hàng, kiểu chờ | 3.5 |
| Không lưu trạng thái đơn, chỉ lưu trạng thái chuyến | 3.6 |
| Bản chốt `trip_settlements` không sửa được | 3.7 |
| Lộ trình ở `route_stops`, việc đã xảy ra ở `trip_checkpoints` | 3.8 |
| Km thuộc chặng `trip_legs`, không lưu tổng ở chuyến và ca | 3.9 |

Địa điểm trùng mã DBG và RQ xem như đã đồng ý gộp, giữ bản ghi 1170 và 1171. Việc gộp làm khi chuyển dữ liệu.

### D1. PostgreSQL 16 cho mọi môi trường

Dùng tính năng `database-postgres` có sẵn. `src/config/database.rs` chỉ còn `Database::from_env(env)`.

- Không giữ SQLite cho test: SQLite không có ràng buộc chống trùng ngày, và app cũ từng sót lỗi giá xe cánh dơi vì test bằng SQLite.
- `compose.yaml` chỉ có một dịch vụ `postgres:16`. Ai đã có PostgreSQL thì không cần.
- Test trình duyệt dùng database riêng tên `laravel_e2e`, mỗi lần chạy tạo lại bằng `migrate:fresh --force`.
- Người dùng database cần quyền tạo database, vì framework tạo một bản sao cho mỗi test chạy song song.

### D2. Dùng schema builder trước, SQL thường cho phần còn thiếu

| Cần | Cách làm |
| --- | --- |
| Bảng, khóa ngoại, unique, check, cột tự tính, danh sách giá trị | Schema builder |
| Unique có điều kiện, `NULLS NOT DISTINCT`, unique hoãn kiểm tra, chống trùng khoảng, trigger, sequence | `tx.query(sql).statement()` trong cùng migration |

- Migration chia theo nhóm bảng, khoảng 10 file, theo thứ tự khóa ngoại. Sửa thẳng migration `users` vì app chưa triển khai.
- Chống trùng khoảng cần extension `btree_gist`. PostgreSQL 16 cho chủ database tự bật, không cần quyền quản trị cao nhất.
- Mọi ràng buộc viết bằng SQL đều đặt tên rõ. Trigger báo lỗi mã `23514` kèm tên ràng buộc, nên code nhận ra bằng `db::is_check_violation`.

### D3. Kiểu dữ liệu

- Mốc thời gian: `timestamptz`, trong Rust là `Timestamp`. Ngày: `date`.
- Tiền: `numeric(14,2)`. Km: `numeric(12,1)`. Trong Rust là `Decimal`, không dùng `f64`. Tọa độ GPS không phải tiền hay km, dùng `numeric(10,7)`.
- Trạng thái và loại: enum Rust, database chặn giá trị lạ bằng `enumeration`. Một test lưu thử mọi giá trị của từng enum để hai danh sách không lệch nhau.
- `rate_type` và `surcharge_type` vẫn là chữ tự do, vì kế toán đang tự đặt tên.

### D4. Cách xóa

- Khóa ngoại mặc định **từ chối xóa**.
- Xóa theo cha chỉ dùng cho phần không có nghĩa khi đứng riêng: dòng giá và nơi áp dụng, chi tiết cước tạm tính, điểm lộ trình, ảnh của mốc, vị trí hiện tại của xe. Điểm lộ trình đã có mốc thì vẫn bị từ chối.
- `customers`, `vehicles`, `documents`, `vehicle_maintenance_jobs` có `deleted_at` để ẩn đi. Framework không tự lọc, nên mỗi model có điều kiện lọc `is_not_deleted()`.

### D5. Mã đơn, mã chuyến do database cấp

Hai sequence và một trigger. Số lấy từ sequence nên hai người tạo cùng lúc không bao giờ trùng; đổi lại số có thể nhảy cách. Trigger lấy ngày từ `created_at` theo giờ Việt Nam. Cách cũ "lấy số lớn nhất cộng 1" bị bỏ vì hai người có thể nhận cùng một số.

Mã có sẵn chỉ dùng khi chuyển dữ liệu, và chuyển xong phải đặt sequence cao hơn số lớn nhất của app cũ. Service và màn hình sau này không nhận mã từ người dùng: nếu ai đó nhập tay một số chưa cấp, người tạo đơn sau sẽ bị từ chối vì trùng mã.

### D6. Hai yêu cầu đến cùng lúc

| Quy tắc | Database giữ bằng | Khi hai yêu cầu đến cùng lúc |
| --- | --- | --- |
| Một chuyến mỗi đơn, một ca mở, một chuyến đang chạy, một kỳ km mở, một báo cáo chờ, một bản chốt | Unique, có điều kiện nếu cần | Yêu cầu sau đợi yêu cầu trước lưu xong rồi bị từ chối |
| Giá không trùng ngày, khoảng tấn không đè nhau | Ràng buộc chống trùng khoảng | Như trên |
| Không kết thúc ca khi còn chặng; không thêm chặng vào ca đã đóng | Hai trigger, cùng khóa dòng ca | Việc nào khóa dòng ca trước thì được lưu, việc kia đợi rồi bị từ chối |
| Chốt cước và sửa cước | Các trigger cùng khóa dòng `trip_charges`; lúc chốt và lúc thêm cước mới thì khóa cả dòng `trips`, vì cước chưa có thì không có dòng nào để khóa | Chốt đợi sửa xong. Sửa đến sau thì bị từ chối. Khóa loại độc quyền (`FOR NO KEY UPDATE`), để hai người cùng sửa không khóa chéo nhau. Xóa cước không khóa dòng `trips`, vì chốt khóa `trips` trước rồi mới đến cước |
| Ghi một mốc hai lần | Unique `NULLS NOT DISTINCT` | Lần sau bị từ chối |

Khi hai người lưu giá trùng ngày đúng cùng lúc, đôi khi PostgreSQL hủy một bên vì khóa chéo (`40P01`) thay vì báo trùng (`23P01`). Dữ liệu vẫn đúng. Service lưu giá phải dùng `db::transaction_with_attempts`, để lần chạy lại nhận đúng lỗi trùng.

Trigger chỉ bảo đảm không ai sửa cước sau khi chốt. Service chốt cước sau này phải khóa dòng `trip_charges` **trước khi đọc số tiền** và từ chối nếu dòng `trip_charges` vừa bị xóa trước đó.

Thay đổi này không gửi email, không thanh toán và không gọi dịch vụ ngoài, nên không có việc phải chạy lại.

### D7. Bổ sung so với tài liệu gốc

Khi thử trên PostgreSQL, tôi thấy cần thêm các điểm nhỏ sau:

- **R17 mở rộng:** khóa cả phiếu giao, giờ chờ và phí khác khi đã chốt, kể cả lệnh `TRUNCATE` khi đang có bản chốt hiệu lực. Tài liệu gốc chỉ khóa dòng tổng, nên vẫn sửa được chi tiết bên dưới.
- **R18, R19 mở rộng:** dòng chi tiết chỉ được thêm trong cùng giao dịch tạo bản chốt (cột nội bộ `created_in`, model không đọc). `TRUNCATE` cũng bị chặn. Lý do hủy phải có ít nhất một ký tự không phải khoảng trắng (chặn cả xuống dòng, tab và dấu cách không ngắt `U+00A0`).
- **R5 mở rộng (chốt 25/12/2026):** chặn chạy song song áp dụng cho mọi loại chuyến gồm cả chuyến rỗng (`empty`).
- **Mốc và điểm dừng:** mốc tại điểm lấy/trả bắt buộc có `stop_id`, mốc bắt đầu/đổi lái/kết thúc/hủy bắt buộc để trống `stop_id`, nên một chuyến không thể ghi hai mốc bắt đầu.
- **R1 mở rộng:** `email` và `employee_code` không trùng theo chữ không phân biệt hoa/thường (`lower(...)`), `phone` không trùng. `users.is_active` mặc định `false` có chủ ý để tài khoản mới phải được kích hoạt trước khi dùng.
- **Chặn số âm và giờ ngược:** đồng hồ xe, định mức km, tải trọng, số phút chờ, phí và km không âm; giờ kết thúc chặng/xe/kỳ km không nhỏ hơn giờ bắt đầu; ca đã đóng không nhận thêm xe; mã đơn/mã chuyến không để trống.
- **R18 mở rộng:** số tiền của bản chốt phải cộng đúng, vì chốt rồi thì không sửa được. Dòng `is_migrated` được miễn, để giữ nguyên số app cũ đã gửi khách.
- **R11 mở rộng:** chặng có km cuối phải có km đầu. Thiếu km đầu thì km tổng thành 0 và KPI sai mà không ai biết.
- **R11, km cuối:** chặng đã kết thúc phải có km cuối, cùng lý do trên. Chặng không có `driver_id` là của xe thuê ngoài, có thể không có số km và không tính KPI, nên được miễn.
- **R13, R15 mở rộng:** ngày cuối không được trước ngày đầu. Không có ràng buộc riêng thì PostgreSQL vẫn từ chối, nhưng bằng mã `22000` mà code không nhận ra.
- **R9 mở rộng:** từ chối thêm chặng đang chạy vào ca đã đóng.
- **R1 mở rộng:** `phone` và `employee_code` không được trùng, vì đều dùng để đăng nhập.
- **Giờ chờ:** mỗi điểm một dòng trong một cước tạm tính.
- **Tăng ca:** một đăng ký cho mỗi lái xe, ngày và loại ca, như app cũ.

### D8. Cột của các bảng mà tài liệu gốc chưa liệt kê đủ

Mọi bảng có `id`, và `created_at`, `updated_at` nếu dòng được sửa sau khi tạo.

| Bảng | Cột |
| --- | --- |
| `customers` | `code` (không trùng), `name`, `phone`, `email`, `address`, `contact_person`, `tax_code`, `fuel_adjustment_percent`, `cancel_trip_percent`, `is_active`, `deleted_at` |
| `customer_location` | `customer_id`, `location_id`, `loc_type`, `is_default` |
| `vehicle_owners` | `name` (không trùng), `tracks_km_over` |
| `vehicles` | `plate_number` (không trùng), `registration_number`, `vehicle_type`, `owner_id`, `ownership`, `availability`, `make`, `model_year`, `load_capacity`, `door_count`, `cargo_volume`, `odometer_km`, `km_limit` (mặc định 3.000), `external_driver_name`, `notes`, `is_active`, `deleted_at` |
| `vehicle_positions` | `vehicle_id` (không trùng), `lat`, `lng`, `speed`, `direction`, `address`, `car_status`, `idle_engine_since`, `recorded_at`, `source` |
| `vehicle_gps_logs` | `vehicle_id`, `lat`, `lng`, `speed`, `direction`, `car_status`, `address`, `recorded_at` |
| `vehicle_maintenance_jobs` | `vehicle_id`, `job_type`, `priority`, `title`, `description`, `planned_date`, `remind_before_days` (mặc định 3), `estimated_cost`, `actual_cost`, `garage`, `technician`, `km_at_service`, `next_service_date`, `notes`, `status`, `completed_at`, `created_by`, `deleted_at` |
| `vehicle_km_cycles` | `vehicle_id`, `cycle_start`, `cycle_end`, `start_km`, `end_km`, `km_run`, `tracks_km_over`, `km_limit`, `over_km`, `over_fee_per_km`, `over_fee`, `vehicle_owner`, `start_km_confirmed_at` |
| `orders` | `order_code`, `type`, `area_id`, `customer_id`, `cargo_name`, `cargo_type`, `total_packages`, `total_weight`, `chargeable_weight`, `planned_loading_at`, `is_return_load`, `rate_type`, `bill_number`, `pallet_count`, `notes`, `created_by`, `cancelled_at`, `cancel_reason` |
| `trips` | Cột ở mục 3.8 của tài liệu gốc, thêm `planned_at`, `note`, `maintenance_types`, `maintenance_job_id`, `created_by` |
| `route_stops` | `order_id`, `trip_id`, `kind`, `sequence`, `location_id`, `address`, `is_driver_added` |
| `trip_checkpoints` | `trip_id`, `stop_id`, `checkpoint_type`, `occurred_at`, `adjusted_at`, `km_reading`, `gps_lat`, `gps_lng`, `gps_accuracy`, `eup_lat`, `eup_lng`, `eup_recorded_at`, `eup_speed`, `vehicle_distance_m`, `vehicle_geo_status`, `location_distance_m`, `location_geo_status`, `voice_note`, `driver_id`, `shift_id`, `vehicle_id` |
| `trip_photos` | `trip_checkpoint_id`, `photo_path` |
| `trip_km_reports` | `trip_id`, `checkpoint_id`, `driver_id`, `vehicle_id`, `reported_km`, `system_km`, `photo_path`, `note`, `status`, `admin_note`, `resolved_by`, `resolved_at` |
| `driver_shifts` | Cột ở mục 3.9 của tài liệu gốc, tọa độ là `start_lat`, `start_lng`, `end_lat`, `end_lng` |
| `overtime_registrations` | `driver_id`, `shift_type`, `overtime_date`, `status`, `confirmed_at`, `confirmed_by`, `notes` |
| `route_travel_times` | `from_location_id`, `to_location_id`, `standard_minutes`, `is_active`, `note` |
| `freight_rates` | `customer_id`, `origin_zone_id`, `destination_zone_id`, `cargo_type`, `rate_type` (mặc định chuỗi rỗng), `pricing_method`, `effective_from`, `effective_to`, `notes` |
| `freight_rate_tiers` | `freight_rate_id`, `vehicle_type`, `tonnage`, `from_ton`, `to_ton`, `price`, `label` |
| `waiting_fee_rates` | `customer_id`, `surcharge_type`, `stop_kind`, `waiting_mode`, `location_id`, `zone_id`, `block_minutes`, `grace_minutes`, `effective_from`, `effective_to` |
| `waiting_fee_tiers` | `waiting_fee_rate_id`, `tonnage`, `from_ton`, `to_ton`, `fee`, `free_minutes` |
| `fee_types` | `code` (không trùng), `name`, `sort_order`, `is_active`, `description` |
| `fee_rates` | `fee_type_id`, `customer_id`, `label`, `calc_method`, `amount`, `auto_apply`, `pickup_location_id`, `destination_zone_id`, `location_match_mode`, `sort_order`, `is_active`, `description` |
| `fee_rate_places` | `fee_rate_id`, `location_id`, `zone_id` |
| `trip_charges` | `trip_id`, `customer_id`, `freight_rate_id`, `price_code`, `cargo_type`, `rate_type`, `surcharge_type`, `chargeable_tonnage`, `is_return_load`, `return_load_percent`, `is_cancelled_trip`, `cancel_trip_percent`, `base_price`, `fuel_adjustment_percent`, `adjusted_price`, `waiting_minutes`, `waiting_fee`, `other_fees_total`, `subtotal`, `vat_percent`, `vat_amount`, `total`, `note`, `manually_updated_at` |
| `trip_charge_notes` | `trip_charge_id`, `sequence`, `number`, `actual_kg`, `chargeable_kg` |
| `trip_charge_waits` | `trip_charge_id`, `stop_id`, `waiting_mode`, `service_minutes`, `queue_minutes`, `free_minutes`, `billable_minutes`, `unit_price`, `waiting_fee_rate_id` |
| `trip_charge_fees` | `trip_charge_id`, `fee_type_id`, `fee_rate_id`, `stop_id`, `quantity`, `unit_price`, `amount`, `note`, `is_auto` |
| `trip_settlements` | `trip_id`, `customer_id`, tiền (`base_price`, `adjusted_price`, `waiting_fee`, `other_fees_total`, `subtotal`, `vat_percent`, `vat_amount`, `total`), chữ chép lại (`customer_name`, `plate_number`, `vehicle_type`, `tonnage`, `origin_zone_name`, `destination_zone_name`, `pickup_address`, `delivery_address`, `run_on`), `settled_at`, `settled_by`, `invoice_symbol`, `invoice_number`, `invoice_date`, `voided_at`, `voided_by`, `void_reason`, `is_migrated` |
| `trip_settlement_items` | `trip_settlement_id`, `kind`, `description`, `waiting_mode`, `quantity`, `unit_price`, `amount` |

`users`, `drivers`, `documents`, `areas`, `zones`, `locations`, `shift_vehicles`, `trip_legs` theo đúng tài liệu gốc.

## Rust interface

Mỗi bảng có một file trong `src/models/`, gồm model, enum riêng và factory. Dưới đây là các kiểu chính; những bảng còn lại theo cùng mẫu, với cột ở D8.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TripKind { Cargo, Empty, Maintenance }
```
Loại chuyến: có hàng, rỗng, bảo dưỡng.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum TripStatus { Pending, Started, Delivering, Delivered, Handover, Completed, Cancelled }
```
Bảy trạng thái của chuyến; `Handover` là chờ đổi lái.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StopKind { Pickup, Delivery, Start, End }
```
Loại điểm: lấy hàng, trả hàng, điểm đầu, điểm cuối.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum WaitingMode { Normal, EngineOn, EngineOff }
```
Kiểu chờ: không phân biệt, nổ máy, không nổ máy.

```rust
#[model]
pub struct Trip {
    pub id: u64,
    #[default]
    pub trip_code: String,
    pub kind: TripKind,
    pub status: TripStatus,
    pub order_id: Option<u64>,
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub delivered_at: Option<Timestamp>,
    // các cột còn lại theo D8

    #[belongs_to]
    pub order: BelongsTo<Option<Order>>,
    #[belongs_to]
    pub vehicle: BelongsTo<Vehicle>,
    #[belongs_to]
    pub driver: BelongsTo<Option<Driver>>,
    #[has_many]
    pub legs: HasMany<TripLeg>,
    #[has_many]
    pub checkpoints: HasMany<TripCheckpoint>,
    #[has_one]
    pub charge: HasOne<Option<TripCharge>>,
    #[has_many]
    pub settlements: HasMany<TripSettlement>,
}
```
Chuyến, tối đa một đơn. Không điền `trip_code` thì database tự cấp.

```rust
#[model]
pub struct TripLeg {
    pub id: u64,
    pub trip_id: u64,
    pub sequence: i16,
    pub driver_id: Option<u64>,
    pub shift_id: Option<u64>,
    pub start_km: Option<Decimal>,
    pub end_km: Option<Decimal>,
    #[default]
    pub loaded_km: Decimal,
    #[default]
    pub total_km: Decimal,
    #[default]
    pub empty_km: Decimal,
    pub started_at: Option<Timestamp>,
    pub ended_at: Option<Timestamp>,
    // ...
}
```
Một chặng do một người lái trong một ca. `total_km` và `empty_km` do database tính, sửa xong phải đọc lại.

```rust
#[model]
pub struct DriverShift {
    pub id: u64,
    pub driver_id: u64,
    pub shift_type: ShiftType,
    pub started_at: Timestamp,
    pub ended_at: Option<Timestamp>,
    #[default]
    pub work_date: civil::Date,
    // ...
    #[has_many(foreign_key = "shift_id")]
    pub vehicles: HasMany<ShiftVehicle>,
    #[has_many(foreign_key = "shift_id")]
    pub legs: HasMany<TripLeg>,
}
```
Ca trực; `work_date` do database tính, đổi ngày lúc 06:00.

```rust
impl Customer {
    pub fn is_not_deleted() -> db::Condition;
}
```
Điều kiện lọc dòng chưa xóa; `Vehicle`, `Document`, `VehicleMaintenanceJob` cũng có.

```rust
impl TripFactory {
    pub fn empty_run(self) -> Self;
    pub fn started(self) -> Self;
    pub fn delivered(self) -> Self;
}
impl DriverShiftFactory {
    pub fn ended(self) -> Self;
}
impl TripSettlementFactory {
    pub fn voided(self) -> Self;
}
```
Các kiểu dữ liệu giả hay dùng. Factory chỉ có thêm trạng thái khi có test cần đến.

```rust
// src/testing.rs
pub fn violated_constraint(error: &laravel::Error) -> Option<&str>;
pub async fn rejected_by<T>(write: impl IntoFuture<Output = laravel::Result<T>>) -> String;
pub async fn on_own_database<T>(test: impl AsyncFnOnce() -> laravel::Result<T>) -> laravel::Result<T>;
pub async fn overlap<T, U>(first: impl AsyncFnOnce() -> laravel::Result<T>, second: impl AsyncFnOnce() -> laravel::Result<U>) -> laravel::Result<laravel::Result<U>>;
pub async fn race<T, U>(first: impl AsyncFnOnce() -> laravel::Result<T>, second: impl AsyncFnOnce() -> laravel::Result<U>) -> laravel::Result<String>;
```
- `violated_constraint` và `rejected_by` trả về tên ràng buộc bị vi phạm, để test biết dữ liệu bị từ chối đúng lý do.
- `on_own_database` chạy test trên database `laravel_race`, tạo mới mỗi lần. Cần nó vì framework bọc mọi kết nối của test trong một giao dịch không bao giờ lưu, nên hai kết nối không thấy dữ liệu của nhau.
- `overlap` cho việc thứ hai bắt đầu khi việc thứ nhất còn giữ khóa. `race` thêm yêu cầu việc thứ hai phải bị từ chối.

**Các trường hợp lỗi.** Không tạo kiểu lỗi mới. Service sau này đọc lỗi của framework:

| Lỗi | Nhận ra bằng |
| --- | --- |
| Trùng (đơn, ca, bản chốt, mã) | `db::is_unique_violation` |
| Còn dữ liệu liên quan, hoặc ca của người khác | `db::is_foreign_key_violation` |
| Sai quy tắc, gồm cả lỗi từ trigger | `db::is_check_violation` |
| Giá trùng ngày, khoảng tấn đè nhau | Mã `23P01`; framework chưa có hàm riêng |
| Hai giao dịch khóa chéo nhau | Mã `40P01`; `db::transaction_with_attempts` tự chạy lại |

## Risks / Trade-offs

- [Máy hiện chưa có PostgreSQL chạy, Docker đang tắt] → Việc 1.1 kiểm tra trước; chưa có PostgreSQL thì dừng, không viết tiếp.
- [Ràng buộc mới chỉ thử trên PostgreSQL trong bộ nhớ, một kết nối] → Có test hai kết nối thật cho các tình huống "cùng lúc".
- [Điểm của giờ chờ, phí khác hoặc mốc có thể thuộc đơn khác] → Database không chặn. Service ghi các bảng này phải kiểm tra.
- [Đơn thiếu điểm lấy hoặc điểm trả] → Được phép, vì đơn nháp có thể chưa đủ. Kiểm tra lúc gán xe, ở thay đổi điều phối.
- [Trigger khó thấy khi đọc code Rust] → Mỗi trigger có tên rõ và có test; danh sách ở D6.
- [Dữ liệu cũ vi phạm ràng buộc mới] → Chạy các câu kiểm tra ở mục 8 của tài liệu gốc trên bản sao trước khi chuyển.
- [38 bảng trong một thay đổi là nhiều] → Chia nhóm trong `tasks.md`; mỗi nhóm chạy được và có test riêng.

## Migration Plan

1. Mỗi người bật PostgreSQL, sửa hai dòng trong `.env`, rồi chạy `migrate`.
2. Chưa có bản đang chạy thật nên không có dữ liệu phải chuyển và không có thời gian dừng.
3. Quay lại: hoàn tác commit và đổi hai dòng `.env` về SQLite. File SQLite cũ không bị xóa.
