# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Quy tắc nằm ở `billing-and-settlement-ui`. Màn hình này thay thế `TripStatisticsReport.php` (2.770 dòng) và `TripStatisticsTable.php` bằng một Halogen Custom Page mỏng + React UI nối thẳng vào `actions::charges`, `actions::settlements`, `services::billing_statement` và `services::exports::trips`.

## Goals / Non-Goals

**Goals:**

- Giữ trọn trải nghiệm xử lý nhanh cho kế toán (chọn nhiều chuyến chốt một lượt, chọn kiểu chờ inline, modal chi tiết phí/phiếu giao, xuất bảng kê theo mẫu khách, xuất tổng hợp chuyến theo lô nền) nhưng tách sạch logic tính/chốt ở backend.
- Đảm bảo mọi thao tác sửa cước tay (thêm phí tay, sửa phiếu giao, sửa tay số tiền) đều ghi `manually_updated_at = laravel::now()` để các job tính lại bảng giá không ghi đè công sức kế toán.

**Non-Goals:**

- Quy tắc tính tiền (`tms-tinh-cuoc`), quy tắc chốt/hủy (`tms-chot-cuoc`) và định dạng file Excel (`tms-chot-cuoc`, `tms-bao-cao-excel`).

## Decisions

### D1. Bổ sung `src/actions/charge_edits.rs` cho thao tác sửa tay của kế toán

- `charge_edits::upsert_manual_fee`, `charge_edits::delete_manual_fee`, `charge_edits::replace_delivery_notes`, `charge_edits::override_amounts`: mọi hàm chạy trong `db::transaction_with_attempts(3, ...)`, khóa dòng `trips → trip_charges`, kiểm tra chưa có `trip_settlements` hiệu lực, tính lại `other_fees_total`/`subtotal`/`vat_amount`/`total` (thỏa R16), và đặt `manually_updated_at = Some(laravel::now())`.
- **Chốt nhiều chuyến (`settlements::settle_batch`):** lặp qua từng `trip_id` trong giao dịch riêng để một chuyến thiếu `waiting_mode` không hủy cả lô, trả `BatchSettleResult { settled_ids, failures }`.
- **Không gọi dịch vụ ngoài:** xuất file bảng kê trả stream `.xlsx` trực tiếp; xuất tổng hợp chuyến lớn xếp job nền `BuildTripExcelChunkJob` trả mã tải 24h.

## Rust interface

```rust
// src/actions/charge_edits.rs
pub struct ManualFeeInput {
    pub fee_type_id: u64,
    pub stop_id: Option<u64>,
    pub quantity: Option<Decimal>,
    pub unit_price: Option<Decimal>,
    pub amount: Decimal,
    pub note: Option<String>,
}
```
Dữ liệu một dòng phí nhập tay do kế toán thêm hoặc sửa trên cước tạm tính.

```rust
pub async fn save_manual_fee(trip_id: u64, fee_id: Option<u64>, input: ManualFeeInput) -> laravel::Result<TripCharge>;
pub async fn delete_manual_fee(trip_id: u64, fee_id: u64) -> laravel::Result<TripCharge>;
pub async fn replace_notes(trip_id: u64, notes: Vec<DeliveryNoteInput>) -> laravel::Result<TripCharge>;
```
Thêm/sửa/xóa phí nhập tay và cập nhật phiếu giao hàng, tự tính lại tổng cước và đánh dấu `manually_updated_at`.

```rust
// src/actions/settlements.rs (bổ sung chốt hàng loạt)
pub struct BatchSettleResult {
    pub settled_ids: Vec<u64>,
    pub failures: Vec<(u64, String)>,
}

pub async fn settle_batch(trip_ids: &[u64], actor: &User) -> laravel::Result<BatchSettleResult>;
```
Chốt lần lượt nhiều chuyến, trả danh sách chuyến thành công và lý do lỗi từng chuyến không đạt điều kiện.

```rust
// src/admin/pages/trip_statistics.rs
pub fn register_billing_page(panel: &mut halogen::Panel);
```
Đăng ký Custom Page `TripStatisticsReport` vào nhóm `Cước vận chuyển` của Panel `/admin`.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `TripStatisticsReportTest`, `TripStatisticsChargeTest`, `TripStatisticsBulkEditTest`, `TripStatisticsReportEditOrderTest` | Lọc bảng tổng hợp, sửa cước tạm tính, thêm phí tay, chọn kiểu chờ, chốt hàng loạt, xuất Excel |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `TripStatisticsReport`: khóa sau khi xuất bảng kê là checkbox tùy chọn mặc định tắt | Xuất thẳng từ tạm tính không khóa | Phải bấm Chốt cước trước, rồi mới xuất bảng kê chính thức từ `trip_settlements` | Mục 3.7 và chốt 25/12/2026 |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Test Livewire table action của Filament PHP | Thay bằng test Halogen HTTP + browser E2E |

## Risks / Trade-offs

- [Bảng tổng hợp có nhiều cột tiền, giờ, km trên một màn hình] → Dùng bảng cố định cột đầu (`sticky`) bên React và tải dữ liệu chi tiết modal theo yêu cầu (lazy/endpoint riêng) để trang chính tải nhanh.

## Migration Plan

Không có migration database. Cài đặt `src/actions/charge_edits.rs` + `settlements::settle_batch` → `src/admin/pages/trip_statistics.rs` + `resources/js/pages/Admin/TripStatistics.tsx` → test HTTP và `tests/admin_billing_settlement.e2e.ts`.
