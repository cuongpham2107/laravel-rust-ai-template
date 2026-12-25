# Proposal

## Why

Database đã có hai bảng chốt cước (`trip_settlements`, `trip_settlement_items`) và trigger khóa chặt cước đã chốt, nhưng chưa có phần nghiệp vụ thực hiện chốt, ghi hóa đơn, hủy bản chốt và xuất Excel bảng kê từ dữ liệu đã chốt. Đây là **giai đoạn 5** ở mục 7.3 của [tài liệu thiết kế](../../../docs/thiet-ke-database.md).

## What Changes

- **Chốt cước chuyến:** khóa dòng chuyến và cước tạm tính, kiểm tra đủ điều kiện (còn cước tạm tính, đã chọn đủ kiểu chờ nếu khách dùng nổ máy/không nổ máy), chép toàn bộ tiền, tên khách, biển số, địa chỉ, ngày chạy và các dòng chi tiết vào `trip_settlements` + `trip_settlement_items` trong đúng một giao dịch.
- **Cập nhật thông tin hóa đơn** (ký hiệu, số, ngày hóa đơn) cho bản chốt còn hiệu lực.
- **Hủy bản chốt** kèm lý do bắt buộc (không chấp nhận chuỗi trống/chỉ khoảng trắng), mở khóa lại cước tạm tính để sửa rồi chốt bản mới.
- **Đọc số tiền bằng chữ tiếng Việt** (`VietnameseMoneyWords`) đúng chính tả (`linh`, `mốt`, `lăm`, `không trăm`).
- **Xuất Excel bảng kê cước theo mẫu từng khách hàng** đọc hoàn toàn từ `trip_settlements` + `trip_settlement_items` đã chốt, nên đổi giá hay đổi tên khách sau đó tải lại vẫn ra đúng số cũ.

**Chưa làm trong thay đổi này:**

- Màn hình quản lý bảng kê, phân quyền kế toán/duyệt chốt và giao diện tải file.
- Xuất Excel báo cáo chuyến tổng hợp hoặc báo cáo km (`tms-bao-cao-excel`).

## Capabilities

### New Capabilities

- `trip-settlement-actions`: chốt cước chuyến, gắn hóa đơn và hủy bản chốt kèm kiểm tra điều kiện và đồng thời.
- `billing-statement-export`: đọc số tiền bằng chữ tiếng Việt và xuất file Excel bảng kê theo mẫu khách từ bản chốt.

### Modified Capabilities

Không có. Các quy tắc khóa bất biến của `openspec/specs/trip-settlement/spec.md` giữ nguyên.

## Impact

- **Code mới:** `src/support/money_words.rs`, `src/actions/settlements.rs`, `src/services/billing_statement.rs`, và ba file test trong `tests/`.
- **Database:** không đổi bảng, cột hay ràng buộc nào.
- **Thư viện:** thêm crate `rust_xlsxwriter` vào `Cargo.toml` để xuất file `.xlsx`.
- **Phải làm trước:** `tms-tinh-cuoc` (tạo và tính cước tạm tính `trip_charges`).
