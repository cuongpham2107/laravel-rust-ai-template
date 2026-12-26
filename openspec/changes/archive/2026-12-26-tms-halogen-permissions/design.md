# Design — `tms-halogen-permissions`

## Context

`halogen-permissions` v0.3.0 đăng ký `spatie-laravel-permission` cùng bộ migration `2026_12_19_000000_create_permission_tables.rs` (`roles`, `permissions`, `role_has_permissions`, `model_has_roles`, `model_has_permissions`), mount `RoleResource` tại `/admin/roles`, tự gắn cột/bộ lọc/hành động **Vai trò** lên `StaffAccountResource` và gắn authorization hook với cache theo từng request.

## Decisions

1. **Một nguồn dữ liệu duy nhất qua `spatie-laravel-permission`:**
   - Gỡ tạo 4 bảng RBAC tự viết trong `database/migrations/2026_12_25_100800_create_rbac_and_token_tables.rs`, chỉ giữ bảng `personal_access_tokens` trong migration đó để tránh xung đột với migration `2026_12_19_000000_create_permission_tables.rs` của `halogen-permissions`.
   - Cả ứng dụng sử dụng `halogen_permissions::spatie_permission::{PermissionRegistrar, Subject}` (guard `"admin"`). Khi chạy `laravel migrate:fresh` hoặc trong mỗi test database mới, `halogen-permissions` tự tạo đủ bảng Spatie trước khi `2026_12_25_100800` tạo `personal_access_tokens`.
2. **Tương thích 100% với 22 `#[policy]` và các test hiện có:**
   - Giữ nguyên API `User::has_role(&str)`, `User::has_permission(&str)`, `User::is_super_admin()`, `User::can_access_admin_panel()`, `actions::roles::sync_user_roles(...)` nhưng cài đặt bên dưới gọi `spatie_permission::PermissionRegistrar` (và bảng `roles`/`permissions`/`model_has_roles`/`role_has_permissions` của Spatie).
   - Trong `seeders::roles()`, seed đồng thời các tên quyền domain hiện có (`ViewAny:Order`, `Update:TripCharge`, ...) lẫn các tên ability của Halogen (`OrderPolicy::view_any`, `TripPolicy::update`, ...) cho từng vai trò chuẩn để cả `User::has_permission` lẫn hook tự động của `halogen-permissions` đều khớp 100%.
3. **Đồng thời & bảo toàn dữ liệu:**
   - `PermissionRegistrar::find_or_create_role` và `find_or_create_permission` dùng unique constraint `(name, guard_name)` ở DB; gán vai trò chạy trong transaction và không bao giờ cho phép gỡ vai trò `super_admin` khỏi người nắm giữ cuối cùng.

## Rust interface

```rust
// --- src/actions/roles.rs ---

/// Gán tập vai trò theo ID cho một người dùng thông qua `spatie_permission::PermissionRegistrar`, từ chối nếu gỡ `super_admin` cuối cùng.
pub async fn sync_user_roles(user_id: u64, role_ids: &[u64]) -> laravel::Result<()>;

/// Gán vai trò theo tên trên guard `admin` cho một người dùng.
pub async fn assign_role_by_name(user: &User, role_name: &str) -> laravel::Result<()>;

/// Kiểm tra người dùng có sở hữu một trong các quyền theo tên trên guard `admin` hay không.
pub async fn user_has_permission(user: &User, permission: &str) -> laravel::Result<bool>;
```
