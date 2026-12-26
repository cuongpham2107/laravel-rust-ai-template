# rbac-and-policies Specification

## Purpose

Quy định mô hình vai trò và quyền động trong database, ma trận 5 vai trò chuẩn, 22 Policy của hệ thống và cơ chế cấp/thu hồi token cho API mobile.

## Requirements

### Requirement: Vai trò và quyền động theo ma trận 6 nhóm menu
Hệ thống SHALL lưu danh sách vai trò (`roles`), quyền (`permissions`), gắn quyền vào vai trò (`role_permissions`) và gắn vai trò vào tài khoản (`user_roles`). Seeder chuẩn SHALL tạo đủ `super_admin`, `driver` và 5 vai trò nghiệp vụ theo ma trận mức `X` (chỉ xem), `Y` (xem/tạo/sửa/hủy), `Z` (đầy đủ gồm xóa). Tài khoản mang `super_admin` vượt qua mọi kiểm tra quyền.

#### Scenario: Nhân viên thanh toán chỉ truy cập 3 nhóm menu được cấp
- **GIVEN** tài khoản nhân viên thanh toán được gán vai trò `Nhân viên thanh toán`
- **WHEN** kiểm tra quyền tạo đơn (Vận hành), chốt cước (Cước) và sửa vai trò (Cấu hình)
- **THEN** được phép tạo đơn và chốt cước, nhưng bị từ chối sửa vai trò (403)

#### Scenario: Quản lý điều phối không thể tự nâng quyền vai trò của mình
- **GIVEN** tài khoản mang vai trò `Quản lý điều phối` (nhóm Cấu hình mức `X` chỉ xem)
- **WHEN** gửi yêu cầu cập nhật quyền của vai trò `Quản lý điều phối`
- **THEN** hệ thống từ chối (403) và danh sách quyền không đổi

#### Scenario: Hai quản trị cùng sửa quyền một vai trò cùng lúc
- **GIVEN** hai tài khoản `super_admin` cùng cập nhật danh sách quyền của vai trò `Nhân viên điều phối`
- **WHEN** hai yêu cầu chạy đồng thời
- **THEN** giao dịch khóa dòng vai trò chạy lần lượt, không để lại tập quyền bị trộn nửa vời

### Requirement: Bảo vệ truy cập Panel và 22 Policy theo tài nguyên
Mọi tài nguyên và trang quản trị MUST kiểm tra quyền qua `#[policy]` tương ứng (22 Policy khớp hệ thống cũ). Tài khoản có `is_active = false` hoặc chỉ mang vai trò `driver` MUST bị từ chối đăng nhập và truy cập Panel `/admin`.

#### Scenario: Tài khoản bị khóa hoặc là lái xe truy cập Panel
- **GIVEN** tài khoản có `is_active = false` và một tài khoản lái xe (`driver`)
- **WHEN** hai tài khoản đăng nhập vào `/admin/login` hoặc gọi trang `/admin`
- **THEN** hệ thống từ chối truy cập Panel và không tạo phiên quản trị

### Requirement: Cấp và thu hồi token truy cập API cá nhân
Hệ thống SHALL lưu token API mobile trong `personal_access_tokens` dưới dạng mã băm SHA-256 (chỉ trả bản rõ đúng một lần khi đăng nhập). Thu hồi token MUST vô hiệu hóa ngay mọi yêu cầu dùng token đó; người dùng khác MUST NOT thu hồi được token không thuộc về mình.

#### Scenario: Dùng token sau khi đã đăng xuất
- **GIVEN** lái xe đăng nhập lấy được token Bearer và sau đó gọi đăng xuất
- **WHEN** tiếp tục gửi yêu cầu API bằng token cũ
- **THEN** hệ thống từ chối với mã 401
