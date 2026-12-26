# order-parity-ui Specification

## Purpose

Đảm bảo màn hình quản trị Đơn hàng (`OrderResource`) trên Halogen cung cấp đầy đủ biểu mẫu, modal thao tác, 11 hành động nghiệp vụ, 4 widget thống kê đầu trang, tab và bộ lọc tương đương 1-to-1 với FilamentPHP trong `tms-asgt`.

## Requirements

### Requirement: Biểu mẫu và các modal tạo đơn hàng đầy đủ như bản cũ
Hệ thống SHALL cung cấp `OrderForm` đầy đủ các trường (loại đơn HHHK/hàng ngoài, khu vực, mức ưu tiên, khách hàng, điểm nhận, điểm giao lặp nhiều chặng, tên hàng, loại hàng, tải trọng tính cước, kiện/tấn, giờ đóng hàng dự kiến, chuyến quay đầu, ghi chú) cùng 3 modal tạo nhanh ở đầu bảng (`Tạo đơn hàng không`, `Tạo đơn hàng ngoài`, `Tạo nhiều đơn hàng`).

#### Scenario: Tạo đơn hàng không có gán luôn xe và lái xe trong một modal
- **WHEN** điều phối mở modal `Tạo đơn hàng không`, chọn khu vực `NBA`, khách hàng, điểm nhận, 2 điểm giao và chọn sẵn xe `29H-10001` cùng lái xe rồi bấm tạo
- **THEN** hệ thống tạo đơn `HHHK`, tự tạo chuyến gán xe `29H-10001` và hiển thị đơn mới ngay trên bảng

#### Scenario: Tạo nhiều đơn hàng loạt cùng tuyến trong một lần xác nhận
- **WHEN** điều phối mở modal `Tạo nhiều đơn hàng`, nhập số lượng `3` bản ghi cùng tuyến và thời gian đóng hàng `2026-12-26 09:00` giờ VN rồi xác nhận
- **THEN** hệ thống tạo nguyên tử đúng `3` đơn hàng riêng biệt mang mã tăng dần hợp lệ

#### Scenario: Nhân viên chỉ có quyền xem không thể tạo đơn
- **WHEN** người dùng chỉ có quyền `ViewAny:Order` gửi yêu cầu tạo đơn hoặc gọi modal tạo đơn HHHK
- **THEN** hệ thống từ chối với mã `403` và không tạo bản ghi nào

### Requirement: Đầy đủ hành động điều vận, quay đầu, gửi hàng loạt và xuất Excel trên đơn hàng
Hệ thống SHALL cung cấp đầy đủ các hành động trên từng dòng và hàng loạt của `OrderResource`: `Gán lái, xe` (modal có tùy chọn `Gán và Gửi`), `Gửi lệnh`, `Gửi lệnh hàng loạt`, `Thu hồi lệnh`, `Huỷ đơn` (modal nhập lý do), `Tạo quay đầu`, `Copy thông tin xe+lái`, `Xuất Excel` (modal chọn bộ lọc) và `Import cân/kiện`.

#### Scenario: Gán xe kèm Gửi lệnh ngay trong modal AssignTransport
- **WHEN** điều phối mở modal `Gán lái, xe` cho đơn nháp, chọn xe `29H-20002`, lái xe và bấm `Gán và Gửi`
- **THEN** hệ thống gán phương tiện, sinh chuyến ở trạng thái `pending` đã gửi lệnh (`sent_at` được ghi) và chuyển đơn sang trạng thái đã gửi

#### Scenario: Gửi lệnh hàng loạt và hủy đơn có lý do bắt buộc
- **WHEN** điều phối chọn `2` đơn đã gán để bấm `Gửi lệnh hàng loạt`, sau đó mở modal `Huỷ đơn` cho một đơn khác nhưng để trống lý do
- **THEN** cả `2` đơn hợp lệ đều được gửi lệnh, còn thao tác hủy thiếu lý do bị từ chối với lỗi xác thực `422`

#### Scenario: Nhân viên không có quyền điều vận bị chặn thực hiện hành động trên đơn
- **WHEN** kế toán chỉ có quyền xem đơn hàng gửi yêu cầu `Gán lái, xe`, `Gửi lệnh` hoặc `Huỷ đơn`
- **THEN** hệ thống trả về mã `403` và trạng thái đơn không đổi

### Requirement: Bộ lọc, tab trạng thái và 4 widget thống kê đầu trang đơn hàng
Hệ thống SHALL hiển thị 4 widget thống kê đầu trang (`Tổng đơn`, `Chờ điều phối`, `Đang vận chuyển`, `Hoàn thành`), huy hiệu đếm số đơn chờ trên sidebar, cùng bộ lọc đầy đủ theo trạng thái, loại đơn, khu vực, khách hàng, khoảng ngày bốc hàng theo giờ Việt Nam và công tắc `Chỉ đơn của tôi`.

#### Scenario: Lọc đơn hàng theo ngày bốc hàng lúc 01:00 giờ Việt Nam
- **WHEN** người dùng lọc khoảng ngày `2026-12-26` đến `2026-12-26` tại thời điểm `2026-12-26 01:00+07:00` (`2026-12-25 18:00 UTC`)
- **THEN** bảng và 4 widget chỉ tính các đơn có `planned_loading_at` thuộc ngày `2026-12-26` giờ Việt Nam và loại bỏ đơn ngày `2026-12-25`

#### Scenario: Lọc kết hợp loại đơn HHHK, khu vực và chỉ đơn của tôi
- **WHEN** điều phối bật bộ lọc loại đơn `HHHK`, khu vực `NBA` và `Chỉ đơn của tôi`
- **THEN** bảng chỉ hiển thị đúng các đơn do chính tài khoản đó tạo thỏa mãn đồng thời cả ba điều kiện

### Requirement: Hàng KPI ngang 4 thẻ và đầy đủ cột hành trình, xe/lái xe, trạng thái màu trên /admin/orders
Trang `/admin/orders` SHALL gom 4 chỉ số tổng quan đơn hàng vào đúng `1` widget ngang 4 thẻ (`Tổng đơn`, `Chờ điều phối`, `Đang vận chuyển`, `Hoàn thành`) để bảng dữ liệu hiển thị ngay không bị đẩy xuống đáy; bảng đơn hàng MUST hiển thị biển số xe và tên lái xe thực tế, cột `Hành trình` (điểm nhận → điểm giao), badge màu `Trạng thái`, `Trọng tải tính cước` (cảnh báo khi đơn hàng ngoài chưa nhập), `Ghi chú` và `Người tạo`.

#### Scenario: Mở danh sách đơn hàng có đơn đã gán xe và đơn hàng ngoài thiếu tải trọng
- **WHEN** điều phối viên mở `/admin/orders` có đơn đã gán xe biển số `20C05328` lái xe `Nguyễn Mạnh Linh` và đơn hàng ngoài chưa nhập `chargeable_weight`
- **THEN** trang chỉ render `1` header widget ngang chứa đủ `4` chỉ số, bảng hiển thị `20C05328` và `Nguyễn Mạnh Linh` (không hiển thị chuỗi `Xe #`), cột `Hành trình` hiển thị điểm nhận → điểm giao và cột `Trọng tải tính cước` báo `Chưa nhập` màu cảnh báo

#### Scenario: Tài khoản không có quyền xem đơn hàng bị từ chối
- **WHEN** tài khoản lái xe gửi yêu cầu tới `/admin/orders`
- **THEN** hệ thống từ chối truy cập với mã `403`
