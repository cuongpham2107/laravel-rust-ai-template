# halogen-panel-shell Specification

## Purpose

Quy định khung Panel quản trị bằng Halogen (`/admin`), luồng đăng nhập nhiều định danh có giới hạn tốc độ, 7 nhóm menu tiếng Việt, màn hình quản lý vai trò và màn hình quản lý tài khoản nhân viên.

## Requirements

### Requirement: Đăng nhập Panel bằng email, số điện thoại hoặc mã nhân viên
Trang `/admin/login` SHALL chấp nhận đăng nhập bằng email, số điện thoại (chuẩn hóa `84...` → `0...`) hoặc mã nhân viên (không phân biệt hoa/thường) kèm mật khẩu, với giới hạn tốc độ `5 lần/phút` theo tài khoản và IP. Đăng nhập sai quá 5 lần trong 1 phút MUST bị chặn tạm thời (429).

#### Scenario: Đăng nhập bằng mã nhân viên viết thường thành công
- **GIVEN** nhân viên văn phòng có `employee_code = "NV001"`, `is_active = true`
- **WHEN** đăng nhập trên `/admin/login` bằng `"nv001"` và đúng mật khẩu
- **THEN** hệ thống chuyển hướng vào `/admin` và hiển thị menu phù hợp vai trò

#### Scenario: Đăng nhập sai mật khẩu 6 lần liên tiếp trong 1 phút
- **WHEN** gửi 6 yêu cầu đăng nhập sai mật khẩu liên tiếp từ cùng một IP
- **THEN** yêu cầu thứ 6 bị từ chối do vượt giới hạn `5 lần/phút`

### Requirement: Điều hướng 7 nhóm menu, RoleResource và trang StaffAccounts
Panel `/admin` SHALL tổ chức điều hướng theo 7 nhóm tiếng Việt (`Tổng quan`, `Vận hành`, `Cước vận chuyển`, `Quản lý`, `Hoạt động`, `Bảo dưỡng`, `Cấu hình`) và chỉ hiện mục người dùng có quyền xem. `RoleResource` cho phép tạo/sửa vai trò và tick quyền động; trang `StaffAccounts` (`/admin/nhan-vien`) chỉ liệt kê và quản lý tài khoản nhân viên (loại trừ tài khoản mang vai trò `driver`).

#### Scenario: Admin tạo vai trò mới và gán cho nhân viên trên giao diện
- **GIVEN** `super_admin` đăng nhập vào `/admin`
- **WHEN** tạo vai trò mới có quyền `ViewAny:Order` ở `RoleResource` rồi gán cho nhân viên B ở `/admin/nhan-vien`
- **THEN** nhân viên B chỉ thấy mục Đơn hàng trong nhóm Vận hành và không thấy nhóm Cấu hình

#### Scenario: Nhân viên không có quyền truy cập `/admin/nhan-vien`
- **GIVEN** tài khoản `Nhân viên thanh toán` (nhóm Cấu hình không có quyền)
- **WHEN** mở trực tiếp URL `/admin/nhan-vien`
- **THEN** hệ thống trả 403 Forbidden
