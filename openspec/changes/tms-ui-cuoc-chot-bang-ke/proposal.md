# Proposal

## Why

Trong app cũ, toàn bộ công việc kế toán cước — xem bảng tổng hợp chuyến, sửa cước tạm tính, chọn kiểu chờ, thêm phí tay, khóa/chốt cước và xuất bảng kê Excel — nằm dồn trong một trang Filament `TripStatisticsReport` dài 2.770 dòng. Thay đổi này xây dựng màn hình kế toán & chốt cước sạch sẽ trên **Halogen Custom Page + React**, gọi thẳng xuống các module đã thiết kế ở `tms-tinh-cuoc`, `tms-chot-cuoc` và `tms-bao-cao-excel`.

## What Changes

- **Màn hình Kế toán cước & Chốt cước (`TripStatisticsReport` — Halogen Custom Page + React):**
  - Bảng tổng hợp chuyến lọc theo khoảng ngày giờ Việt Nam, khách hàng, khu vực, loại đơn và trạng thái chốt (`chưa chốt`, `đã chốt`, `đã hủy chốt`).
  - Modal chi tiết cước tạm tính: nhập phiếu giao hàng (`trip_charge_notes`), thêm/sửa/xóa phí nhập tay (`is_auto = false`), chọn kiểu chờ nổ máy/không nổ máy từng điểm (`charges::set_waiting_mode`), sửa tay giá (ghi `manually_updated_at`) và bấm tính lại (`charges::calculate`).
  - Thao tác chốt cước đơn lẻ hoặc nhiều chuyến (`settlements::settle`), gắn thông tin hóa đơn (`settlements::attach_invoice`), hủy bản chốt có lý do (`settlements::void`) và xem lịch sử bản chốt cũ.
  - Xuất bảng kê cước theo mẫu từng khách (bắt buộc đã chốt theo quyết định 25/12/2026), xuất tổng hợp chuyến (trực tiếp hoặc chạy lô nền) và nhập bổ sung chuyến hoàn thành từ Excel.

**Chưa làm trong thay đổi này:**

- Dashboard biểu đồ tài chính và các báo cáo km/bảng công (`tms-ui-bao-cao-ban-do`).

## Capabilities

### New Capabilities

- `billing-and-settlement-ui`: màn hình kế toán xem/sửa cước tạm tính, chọn kiểu chờ, chốt cước, gắn hóa đơn, hủy bản chốt và xuất Excel bảng kê/tổng hợp chuyến.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** `src/actions/charge_edits.rs` (thêm/sửa phí tay, phiếu giao, sửa tay giá cước), `src/admin/pages/trip_statistics.rs`, `resources/js/pages/Admin/TripStatistics.tsx`, test HTTP Rust và test trình duyệt `tests/admin_billing_settlement.e2e.ts`.
- **Database:** không đổi.
- **Thư viện:** không thêm.
- **Phải làm trước:** `tms-auth-rbac`, `tms-tinh-cuoc`, `tms-chot-cuoc` và `tms-bao-cao-excel`.
