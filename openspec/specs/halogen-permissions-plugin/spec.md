# halogen-permissions-plugin Specification

## Purpose

Tích hợp plugin chính thức `halogen-permissions` (chạy trên `spatie-laravel-permission`) vào bảng quản trị `/admin` để cung cấp trang ma trận phân quyền theo từng Resource/Page/Action, gán vai trò trực tiếp trên nhân viên và bảo vệ `super_admin` mà vẫn giữ trọn ma trận 7 vai trò chuẩn của TMS.

## Requirements

### Requirement: Đăng ký plugin halogen-permissions và trang ma trận phân quyền tại /admin/roles
Hệ thống SHALL đăng ký `halogen_permissions::Permissions::new().super_admin("super_admin").navigation_group(AdminNavGroup::Configuration)` vào `Panel` `/admin`, dùng các bảng chuẩn của `spatie-laravel-permission` (kèm bảng `personal_access_tokens` giữ nguyên), và cung cấp trang `/admin/roles` hiển thị ma trận quyền theo từng Resource/Page bằng tiếng Việt.

#### Scenario: Super admin mở trang /admin/roles và tạo vai trò mới từ ma trận quyền
- **WHEN** tài khoản `super_admin` mở `/admin/roles`, tạo vai trò mới chọn quyền xem `OrderResource` rồi gán vai trò đó cho một nhân viên
- **THEN** vai trò mới được lưu trong bảng của `spatie-laravel-permission` và nhân viên được gán chỉ nhìn thấy đúng mục menu tương ứng quyền đó

#### Scenario: Vai trò không phải super_admin không thể sửa hoặc xóa vai trò super_admin
- **WHEN** nhân viên không có vai trò `super_admin` gửi yêu cầu đổi tên, xóa hoặc gán vai trò `super_admin` cho người khác
- **THEN** hệ thống từ chối với mã `403` và giữ nguyên vai trò `super_admin`

### Requirement: Đồng bộ 7 vai trò chuẩn và ma trận 22 policy với spatie-laravel-permission
Hệ thống SHALL seed đủ 7 vai trò chuẩn (`super_admin`, `driver`, `Quản lý điều phối`, `Điều phối`, `Quản lý đội xe`, `Nhân viên cước`, `Kế toán`) vào guard `admin` (và `driver` cho lái xe) qua `PermissionRegistrar`, đồng thời giữ tương thích 100% với `User::has_role`, `User::has_permission`, `User::can_access_admin_panel` và toàn bộ 22 `#[policy]`.

#### Scenario: Kiểm tra quyền trên 5 vai trò nghiệp vụ qua spatie-laravel-permission
- **WHEN** chạy `seeders::roles` và kiểm tra quyền của tài khoản `Điều phối` và `Nhân viên cước`
- **THEN** `Điều phối` có đầy đủ quyền vận hành nhưng bị từ chối `403` khi sửa cước/bảng giá, còn `Nhân viên cước` mở được Bảng kê nhưng bị từ chối `403` tại `ActivityLogResource` và `/admin/roles`

#### Scenario: Chạy seeders::roles nhiều lần liên tiếp không tạo bản ghi trùng
- **WHEN** chạy `seeders::roles` `2` lần liên tiếp (kể cả trong môi trường đồng thời)
- **THEN** hệ thống vẫn giữ đúng `7` vai trò chuẩn không trùng tên và đầy đủ quyền tương ứng
