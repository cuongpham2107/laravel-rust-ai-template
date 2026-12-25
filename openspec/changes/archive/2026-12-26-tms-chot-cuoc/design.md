# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nghiệp vụ nằm ở hai đặc tả `trip-settlement-actions` và `billing-statement-export`. **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md) (mục 3.7 và 7.3). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

Hiện trạng:

- `trip_settlements` và `trip_settlement_items` đã có trigger bất biến (`protect_settlement`, `protect_settlement_item`, `lock_charge_to_settle`, chặn `TRUNCATE`) trong `openspec/specs/trip-settlement/spec.md`.
- App cũ cho xuất bảng kê từ `order_charges` chưa khóa, khiến tải lại bảng kê tháng trước bị nhảy số/tên khách/địa chỉ. Bản mới bắt buộc chốt thành `trip_settlements` rồi xuất bảng kê đọc 100% từ bảng chốt.

## Goals / Non-Goals

**Goals:**

- Thao tác chốt cước đọc khóa dòng `trips → trip_charges`, kiểm tra tồn tại `trip_charges` (vá triệt để W2 từ `tms-database`) và kiểm tra đủ `waiting_mode`, rồi chèn `trip_settlements` + `trip_settlement_items` trong đúng một giao dịch.
- Giữ toàn bộ cấu trúc mẫu cột theo khách hàng từ `BillingStatementTemplates` nhưng đổi nguồn dữ liệu sang `trip_settlements` + `trip_settlement_items`.
- Đọc số tiền bằng chữ tiếng Việt thành hàm thuần dễ kiểm thử trong `src/support/money_words.rs`.

**Non-Goals:**

- Giao diện màn hình bảng kê, gửi email bảng kê cho khách, tích hợp xuất hóa đơn điện tử.
- Khóa hàng loạt bằng tùy chọn tắt/mở như app cũ (bản mới chốt là khóa cố định).

## Decisions

### D1. Bố trí code theo quy ước framework

- `src/support/money_words.rs`: hàm thuần `vnd_to_vietnamese_words(amount: Decimal) -> String`.
- `src/actions/settlements.rs`: `settle`, `attach_invoice`, `void`.
- `src/services/billing_statement.rs`: định nghĩa mẫu bảng kê theo khách (`StatementTemplate`) và sinh bytes `.xlsx` bằng `rust_xlsxwriter`.

### D2. Thứ tự khóa và đồng thời khi chốt/hủy

- `settle(trip_id, actor)` chạy trong `db::transaction_with_attempts(3, async |tx| ...)`:
  1. Khóa dòng `trips` rồi khóa dòng `trip_charges` bằng `.lock_for_update()`.
  2. Nếu không còn `trip_charges` → trả `SettlementError::MissingCharge` (ngăn trường hợp W2: xóa cước xong rồi chốt).
  3. Kiểm tra chưa có `trip_settlements` hiệu lực (`voided_at IS NULL`) → nếu có trả `SettlementError::AlreadySettled`.
  4. Nếu khách có bảng phí chờ nổ máy/không nổ máy mà bất kỳ dòng `trip_charge_waits` nào có `waiting_mode IS NULL` → trả `SettlementError::MissingWaitingMode`.
  5. Chép toàn bộ tiền, tên khách, biển số, địa chỉ (từ `locations.statement_address` hoặc `address` lúc chốt), `run_on` theo `Asia/Ho_Chi_Minh`, chèn `trip_settlements` và các `trip_settlement_items` trong cùng giao dịch để thỏa `created_in = pg_current_xact_id()`.
- `attach_invoice` và `void` khóa dòng `trip_settlements` bằng `.lock_for_update()`, kiểm tra `voided_at IS NULL` rồi mới ghi.
- **Không gọi dịch vụ ngoài:** xuất Excel chạy hoàn toàn trong bộ nhớ, trả `Vec<u8>`, không phát sinh retry ngoài.

### D3. Xuất bảng kê bằng `rust_xlsxwriter`

- Dùng crate `rust_xlsxwriter` (thuần Rust, không cần C library, hỗ trợ merge header 2 tầng, định dạng số `#,##0`, `dd/mm/yyyy`, `[h]:mm`, độ rộng cột và công thức `SUM`).
- Nguồn dữ liệu xuất là danh sách `settlement_id` (chỉ nhận bản chốt `voided_at IS NULL`); mọi chữ tên khách, biển số, địa chỉ, tiền đều đọc từ `trip_settlements` và `trip_settlement_items`.

## Rust interface

```rust
// src/support/money_words.rs
use laravel::numeric::Decimal;

/// Đọc số tiền VND thành chữ tiếng Việt (vd 1.613.520 → "Một triệu, sáu trăm mười ba nghìn, năm trăm hai mươi đồng chẵn").
#[must_use]
pub fn vnd_to_vietnamese_words(amount: Decimal) -> String;
```
Chuyển số tiền VND sang chữ tiếng Việt theo chuẩn kế toán bảng kê.

```rust
// src/actions/settlements.rs
pub struct InvoiceDetails {
    pub symbol: Option<String>,
    pub number: String,
    pub date: Date,
}
```
Thông tin hóa đơn gắn thêm sau khi đã chốt cước.

```rust
#[derive(Debug, thiserror::Error, Status)]
pub enum SettlementError {
    #[status(409)] AlreadySettled,
    #[status(409)] AlreadyVoided,
    #[status(422)] MissingCharge,
    #[status(422)] MissingWaitingMode,
    #[status(422)] MissingVoidReason,
    #[status(422)] UnknownTemplate { key: String },
    #[status(422)] UnsettledTrips { trip_ids: Vec<u64> },
}
```
Các lỗi nghiệp vụ của chốt cước, hóa đơn, hủy chốt và xuất bảng kê.

```rust
pub async fn settle(trip_id: u64, actor: &User) -> laravel::Result<TripSettlement>;
```
Khóa chuyến và cước tạm tính, kiểm tra đủ điều kiện rồi lưu `trip_settlements` cùng `trip_settlement_items` trong một giao dịch.

```rust
pub async fn attach_invoice(
    settlement_id: u64,
    invoice: InvoiceDetails,
) -> laravel::Result<TripSettlement>;
```
Cập nhật ký hiệu, số và ngày hóa đơn cho bản chốt hiệu lực mà không đổi số tiền.

```rust
pub async fn void(
    settlement_id: u64,
    reason: String,
    actor: &User,
) -> laravel::Result<TripSettlement>;
```
Hủy bản chốt hiệu lực với lý do bắt buộc, mở khóa lại cước tạm tính.

```rust
// src/services/billing_statement.rs
pub struct ExportOptions {
    pub title: Option<String>,
    pub sign_date: Option<Date>,
    pub invoice: Option<InvoiceDetails>,
}
```
Tùy chọn tiêu đề, ngày ký và dòng hóa đơn trên đầu tờ bảng kê Excel.

```rust
pub struct BuiltStatement {
    pub xlsx_bytes: Vec<u8>,
    pub settlement_ids: Vec<u64>,
    pub unmapped_fees: Vec<String>,
}
```
Kết quả sinh file Excel gồm dữ liệu nhị phân `.xlsx`, danh sách ID bản chốt đã xuất và tên phí chưa có cột riêng.

```rust
pub async fn build_xlsx(
    customer_id: u64,
    template_key: &str,
    settlement_ids: &[u64],
    options: &ExportOptions,
) -> laravel::Result<BuiltStatement>;
```
Sinh file `.xlsx` theo mẫu khách hoàn toàn từ các bản chốt hiệu lực.

```rust
pub async fn build_xlsx_for_trips(
    customer_id: u64,
    template_key: &str,
    trip_ids: &[u64],
    options: &ExportOptions,
) -> laravel::Result<BuiltStatement>;
```
Tìm bản chốt hiệu lực cho danh sách chuyến rồi sinh file `.xlsx`; từ chối nếu bất kỳ chuyến nào chưa có bản chốt hiệu lực.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `VietnameseMoneyWordsTest` | Mọi mốc đọc số: 0, hàng trăm linh, nghìn, triệu, tỷ, mốt, lăm |
| `BillingStatementExportTest` | Xuất đúng cấu trúc cột mẫu khách, gộp phí `fee:*`, dồn `fee_rest`, dòng tổng và dòng tiền bằng chữ |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `BillingStatementExportTest`: xuất bảng kê khi chuyến chưa khóa | Xuất trực tiếp từ `order_charges`, khóa sau là tùy chọn mặc định tắt | Phải chốt cước trước (`settle`), xuất bảng kê chỉ đọc từ `trip_settlements`; đổi tên khách/giá sau chốt không làm đổi file xuất | Mục 3.7 tài liệu thiết kế |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Phần nút bấm / modal Filament trong `BillingStatementExportTest` | Thuộc thay đổi làm giao diện |

## Risks / Trade-offs

- [Khách thay đổi mẫu cột Excel trong tương lai] → Giữ danh sách mẫu gọn trong code như app cũ (`BillingStatementTemplates`), chỉ chuyển sang bảng cấu hình khi nghiệp vụ thực sự cần admin tự sửa cột.
- [Chốt cước thất bại giữa chừng khi đang chèn các dòng `trip_settlement_items`] → Toàn bộ nằm trong một transaction duy nhất nên rollback sạch, không bao giờ có bản chốt thiếu dòng chi tiết.

## Migration Plan

Không có migration database. Thêm crate `rust_xlsxwriter` vào `Cargo.toml`, triển khai `src/support/money_words.rs` → `src/actions/settlements.rs` → `src/services/billing_statement.rs`.
