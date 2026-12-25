# Proposal

## Why

Database đã có bảng giá, phí chờ, phí khác và bảng cước tạm tính (`trip_charges` cùng 3 bảng chi tiết), nhưng chưa có phần tính tiền cho chuyến. Đây là **giai đoạn 4** ở mục 7.3 của [tài liệu thiết kế](../../../docs/thiet-ke-database.md), cần có trước khi làm chốt cước (giai đoạn 5).

## What Changes

- **Hàm tính thuần cho cước và thời gian di chuyển:** tra bảng giá (vùng đi → vùng đến, thử chiều ngược, DGR dự phòng GCR, ưu tiên đúng loại xe), tính giá gốc (làm tròn 0,5 ra xa 0), phụ phí nhiên liệu (làm tròn lên hàng nghìn), thời gian di chuyển định mức và chờ vào kho (kể cả quy tắc khu vực `excess_travel_as_loading`), phí chờ theo từng điểm rồi gộp phút chia khối, phí khác tự cộng (phí 0 đồng ghi đè phí chung, giữ nguyên phí nhập tay), VAT và tổng tiền.
- **Lưu cước tạm tính (`trip_charges` + phiếu giao + giờ chờ + phí khác):** tính và lưu trong một giao dịch, tự động bỏ qua chuyến đã chốt cước.
- **Ba job nền tính và tính lại cước:** tự động tính cước khi chuyến giao xong; tính lại khi bảng giá/phí chờ của khách đổi; tính lại giờ chờ khi định mức tuyến đổi (luôn bỏ qua chuyến đã chốt và chuyến kế toán đã sửa tay).

**Chưa làm trong thay đổi này:**

- Chốt cước, hóa đơn, hủy bản chốt và xuất Excel bảng kê (`tms-chot-cuoc`).
- Nhập Excel bảng giá và định mức tuyến (`tms-bao-cao-excel`).
- API, giao diện màn hình bảng giá và màn hình sửa cước.

## Capabilities

### New Capabilities

- `trip-pricing`: tra bảng giá cước theo tuyến, loại hàng, loại xe, số tấn hoặc khoảng tấn, làm tròn giá gốc, phụ phí nhiên liệu và VAT.
- `waiting-fees`: tính thời gian di chuyển định mức, chờ vào kho, phí chờ theo từng điểm, kiểu chờ và chia khối theo tổng phút.
- `charge-management`: áp dụng phí khác tự cộng, lưu cước tạm tính cùng chi tiết, bảo vệ phí nhập tay và ba job nền tính lại.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** `src/support/pricing.rs` (hàm tính thuần), `src/actions/charges.rs`, `src/jobs/charges.rs`, và ba file test trong `tests/`.
- **Database:** không đổi bảng, cột hay ràng buộc nào.
- **Thư viện:** không thêm.
- **Phải làm trước:** `tms-dieu-phoi` (đổi trạng thái ghi `delivered_at` để xếp job tính cước).
