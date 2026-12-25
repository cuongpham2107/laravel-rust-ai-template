# Proposal

## Why

Database đã có bảng đơn, chuyến và lộ trình, nhưng chưa có code nào tạo đơn, gán xe hay đổi trạng thái chuyến. Đây là giai đoạn 2 ở mục 7.3 của [tài liệu thiết kế](../../../docs/thiet-ke-database.md). Giai đoạn 3 (ca, mốc, km) cần hàm đổi trạng thái của giai đoạn này.

## What Changes

- **Tạo đơn** kèm lộ trình: nhiều điểm lấy, nhiều điểm trả theo thứ tự.
- **Gán xe** cho đơn nháp, tạo ra chuyến chờ chạy. Hai người gán cùng một đơn thì chỉ một người được.
- **Gửi lệnh** cho lái xe. Gán và gửi là hai bước, làm chung một lần cũng được.
- **Thu hồi** đơn về Nháp khi lái xe chưa bắt đầu.
- **Hủy** đơn nháp hoặc đơn có chuyến chưa chạy, luôn ghi giờ hủy.
- **Trạng thái đơn** tính từ chuyến theo bảng ở mục 3.6, không lưu riêng.
- **Một hàm duy nhất** đổi trạng thái chuyến. Bước nào không có trong bảng thì bị từ chối.

**Khác tài liệu thiết kế, theo trả lời của người dùng ngày 25/12/2026:**

| Chỗ | Tài liệu ghi | Làm trong thay đổi này |
| --- | --- | --- |
| Cuối mục 5.5 | Lúc gán xe phải có cả điểm lấy và điểm trả | Chỉ bắt buộc điểm lấy. Lái xe chọn điểm trả sau, như app cũ |
| Bảng mục 3.6 | Chỉ đơn Đã gửi mới thu hồi được | Đơn Đã gán cũng thu hồi được, miễn lái xe chưa bắt đầu |

**Chưa làm trong thay đổi này:**

- Nhập đơn từ Excel, API, giao diện, phân quyền.
- Hủy chuyến đã chạy. Phải nhập số km lúc hủy, nên làm cùng phần km ở giai đoạn 3.
- Mốc, ca, km, đảo lái, chuyến rỗng, chuyến bảo dưỡng. Hàm đổi trạng thái đã hỗ trợ sẵn các bước của chúng.
- Báo cho lái xe khi gán, thu hồi, hủy (giai đoạn 6). Tính cước khi giao xong (giai đoạn 4).
- Gán lại xe giữ nguyên mã chuyến, sửa đơn, xóa đơn nháp, sao chép đơn. App cũ có, nhưng yêu cầu không nhắc tới.

## Capabilities

### New Capabilities

- `order-dispatch`: tạo đơn và lộ trình, gán xe, gửi lệnh, thu hồi, hủy, và trạng thái đơn tính từ chuyến.
- `trip-status`: các bước chuyến được phép chuyển, giờ được ghi ở mỗi bước, và hai thao tác cùng lúc trên một chuyến.

### Modified Capabilities

Không có. Các đặc tả của `tms-database` giữ nguyên.

## Impact

- **Code mới:** `src/actions/` (hàm nghiệp vụ), thêm trạng thái đơn vào `src/models/order.rs`, hai file test trong `tests/`.
- **Database:** không thêm hay sửa bảng, cột, ràng buộc nào.
- **Thư viện:** không thêm.
- **Người dùng:** chưa thấy gì mới, vì chưa có màn hình và API.
- **Thay đổi khác:** `tms-ca-moc-dao-lai` sẽ gọi hàm đổi trạng thái ở đây. Các giả định về phần chung nằm ở `design.md`.
- **App TMS cũ:** không bị ảnh hưởng.
