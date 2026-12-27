# admin-navigation-parity Specification

## Purpose

Đảm bảo thanh điều hướng sidebar của `/admin` khớp chính xác 7 nhóm menu, nhãn tiếng Việt, thứ tự, huy hiệu đếm số việc cần xử lý và quyền truy cập theo `tms-asgt`, đồng thời không còn bất kỳ mục menu nào dẫn tới trang lỗi 404.

## Requirements

### Requirement: Cây điều hướng 7 nhóm chuẩn xác và không có liên kết 404
Hệ thống SHALL cấu hình thanh điều hướng `/admin` trong `src/admin/mod.rs` khớp 7 nhóm menu của `tms-asgt` (`Tổng quan`, `Vận hành`, `Cước vận chuyển`, `Quản lý`, `Bảo dưỡng`, `Hoạt động`, `Cấu hình`), gỡ bỏ toàn bộ mục menu trỏ tới URL chưa tồn tại (`/admin/trip-km-reports`, `/admin/trip-charges`, `/admin/trip-settlements`) và gắn huy hiệu đếm số đơn chờ điều phối, báo sai km chờ xử lý và đăng ký tăng ca chờ duyệt.

#### Scenario: Mọi đường dẫn hiển thị trên sidebar của super_admin đều phản hồi 200 OK
- **WHEN** tài khoản `super_admin` tải `/admin` và lần lượt truy cập tất cả các URL xuất hiện trong thanh điều hướng
- **THEN** mọi đường dẫn đều trả về mã `200` (hoặc chuyển hướng hợp lệ tới trang có thật), không có bất kỳ đường dẫn nào trả `404` hoặc `500`

#### Scenario: Huy hiệu menu hiển thị đúng số lượng bản ghi đang chờ xử lý
- **WHEN** hệ thống đang có `3` đơn chưa gán xe và `2` báo sai km ở trạng thái `pending`
- **THEN** mục menu `Đơn hàng` hiển thị badge `3` và mục `Chuyến đi` hiển thị badge `2`

#### Scenario: Nhân viên bị ẩn đúng các nhóm menu ngoài phân quyền
- **WHEN** nhân viên chỉ có vai trò `Nhân viên cước` mở `/admin`
- **THEN** thanh điều hướng hiển thị nhóm `Cước vận chuyển` và ẩn nhóm `Cấu hình` (`Vai trò`, `Tài khoản nhân viên`) và `Nhật ký hoạt động`

### Requirement: Đặt Nhật ký hoạt động trong nhóm Cấu hình
Thanh điều hướng quản trị SHALL đặt mục `Nhật ký hoạt động` (`ActivityLogResource`) trong nhóm `Cấu hình` (`AdminNavGroup::Configuration`) khớp với `tms-asgt`.

#### Scenario: Kiểm tra nhóm điều hướng của Nhật ký hoạt động
- **WHEN** quản trị viên mở bảng điều khiển `/admin`
- **THEN** mục `Nhật ký hoạt động` nằm trong nhóm `Cấu hình`
