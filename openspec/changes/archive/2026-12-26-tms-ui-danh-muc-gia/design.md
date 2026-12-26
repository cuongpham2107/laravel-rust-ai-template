# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở `master-data-resources` và `pricing-and-benchmark-resources`. Đây là 12 Halogen Resources thay thế nhóm danh mục & bảng giá của Filament cũ, bám cấu trúc bảng mới của `tms-database` (tách `Zone` khỏi `Area`, tách `FeeRate` + `FeeRatePlace` khỏi `FeeType`, bảng bậc giá chuẩn hóa `freight_rate_tiers` và `waiting_fee_tiers`).

## Goals / Non-Goals

**Goals:**

- Khai báo toàn bộ 12 Resource bằng Halogen typed Rust builders trong `src/admin/resources/`, gắn chặt với 12 Policy tương ứng.
- Chuyển mọi lỗi ràng buộc DB (`violated_constraint`) khi lưu hoặc xóa thành thông báo lỗi validation tiếng Việt dễ hiểu (422), không bao giờ rò lỗi 500 ra màn hình.
- Lưu cha-con (`FreightRate + tiers`, `WaitingFeeRate + tiers`, `FeeRate + places`, `Customer + locations`) trong một `db::transaction_with_attempts(3, ...)` rồi mới đẩy job tính lại bằng `.after_commit()`.

**Non-Goals:**

- Logic tính cước hoặc logic đọc Excel (gọi thẳng `src/services/imports/*` và `src/jobs/charges.rs` đã thiết kế ở các thay đổi trước).

## Decisions

### D1. Bố trí 12 Resource trong `src/admin/resources/`

- Nhóm `Quản lý`: `areas.rs`, `zones.rs`, `locations.rs`, `customers.rs`, `vehicles.rs`, `documents.rs`, `drivers.rs`.
- Nhóm `Cước vận chuyển`: `freight_rates.rs`, `waiting_fee_rates.rs`, `fee_types.rs`, `fee_rates.rs`, `route_travel_times.rs`.
- Các hành động Import Excel trên header table (`VehicleDocumentResource`, `FreightRateResource`, `RouteTravelTimeResource`) nhận file `.xlsx` upload qua Halogen Action modal, gọi thẳng `services::imports::*` rồi hiển thị flash tóm tắt số dòng thành công và danh sách lỗi theo dòng.

### D2. Ánh xạ ràng buộc DB sang lỗi form thân thiện

- Thêm hàm phụ dùng chung `src/admin/db_errors.rs::describe_constraint(constraint: &str) -> Option<&'static str>` dịch tên các constraint của `tms-database` (`freight_rates_dates_exclude`, `freight_rate_tiers_range_exclude`, `waiting_fee_rates_dates_exclude`, `*_foreign`, …) sang câu tiếng Việt để trả 422 ngay trên form.
- **Đồng thời & dịch vụ ngoài:** lưu bảng giá dùng `db::transaction_with_attempts(3, ...)` xử lý `40P01` khi hai kế toán lưu trùng khoảng ngày cùng lúc; không gọi dịch vụ ngoài.

## Rust interface

```rust
// src/admin/db_errors.rs
/// Dịch tên ràng buộc PostgreSQL sang thông báo tiếng Việt thân thiện cho form Halogen.
#[must_use]
pub fn describe_constraint(constraint: &str) -> Option<&'static str>;
```
Chuyển mã ràng buộc DB sang thông báo người dùng dễ hiểu khi lưu/xóa bị từ chối.

```rust
// src/admin/resources/mod.rs
pub fn register_master_and_pricing(panel: &mut halogen::Panel);
```
Đăng ký 12 Halogen Resources nhóm Danh mục và Bảng giá vào Panel `/admin`.

```rust
// src/actions/pricing_admin.rs
pub async fn save_freight_rate(input: SaveFreightRate) -> laravel::Result<FreightRate>;
pub async fn save_waiting_fee_rate(input: SaveWaitingFeeRate) -> laravel::Result<WaitingFeeRate>;
pub async fn save_fee_rate(input: SaveFeeRate) -> laravel::Result<FeeRate>;
pub async fn save_route_travel_time(input: SaveRouteTravelTime) -> laravel::Result<RouteTravelTime>;
```
Bốn hàm lưu nguyên tử cha-con trong giao dịch và đẩy job tính lại cước/giờ chờ sau commit.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `FreightRateResourcesTest` | Tạo/sửa bảng giá cước, chọn nhiều loại xe, kiểm tra lỗi trùng ngày/khoảng tấn, xếp job tính lại |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `FeeTypeResource` gộp cả đơn giá theo khách | Sửa chung trong một Resource | Tách `FeeTypeResource` (danh mục) và `FeeRateResource` (đơn giá + nơi áp dụng) | Mục 3.5 tài liệu thiết kế |
| `BillingZoneResource` | Bảng `billing_zones` tách rời khu vực | Đổi thành `ZoneResource` gắn `area_id` | Mục 3.4 tài liệu thiết kế |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Test Livewire nội bộ của Filament form repeater PHP | Chuyển sang test Halogen HTTP + browser E2E |

## Risks / Trade-offs

- [Bảng giá có nhiều dòng bậc `tiers` dễ nhập trùng khoảng tấn trên form] → Vừa kiểm tra nhanh trên form, vừa bắt lỗi `*_range_exclude` từ DB trả về thông báo rõ ràng.

## Migration Plan

Không có migration database. Triển khai `src/admin/db_errors.rs` + `src/actions/pricing_admin.rs` → 12 Resource → test HTTP + `tests/admin_master_pricing.e2e.ts`.
