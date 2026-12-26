# Spec Delta

## ADDED Requirements

### Requirement: Hàng KPI ngang 4 thẻ và đầy đủ cột hành trình, xe/lái xe, trạng thái màu trên /admin/orders
Trang `/admin/orders` SHALL gom 4 chỉ số tổng quan đơn hàng vào đúng `1` widget ngang 4 thẻ (`Tổng đơn`, `Chờ điều phối`, `Đang vận chuyển`, `Hoàn thành`) để bảng dữ liệu hiển thị ngay không bị đẩy xuống đáy; bảng đơn hàng MUST hiển thị biển số xe và tên lái xe thực tế, cột `Hành trình` (điểm nhận → điểm giao), badge màu `Trạng thái`, `Trọng tải tính cước` (cảnh báo khi đơn hàng ngoài chưa nhập), `Ghi chú` và `Người tạo`.

#### Scenario: Mở danh sách đơn hàng có đơn đã gán xe và đơn hàng ngoài thiếu tải trọng
- **WHEN** điều phối viên mở `/admin/orders` có đơn đã gán xe biển số `20C05328` lái xe `Nguyễn Mạnh Linh` và đơn hàng ngoài chưa nhập `chargeable_weight`
- **THEN** trang chỉ render `1` header widget ngang chứa đủ `4` chỉ số, bảng hiển thị `20C05328` và `Nguyễn Mạnh Linh` (không hiển thị chuỗi `Xe #`), cột `Hành trình` hiển thị điểm nhận → điểm giao và cột `Trọng tải tính cước` báo `Chưa nhập` màu cảnh báo

#### Scenario: Tài khoản không có quyền xem đơn hàng bị từ chối
- **WHEN** tài khoản lái xe gửi yêu cầu tới `/admin/orders`
- **THEN** hệ thống từ chối truy cập với mã `403`
