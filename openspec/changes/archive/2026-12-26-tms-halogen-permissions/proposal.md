# Proposal

## Why

Hệ thống hiện đang tự viết thủ công `RoleResource` và 4 bảng RBAC (`roles`, `permissions`, `role_permissions`, `user_roles`). Halogen cung cấp sẵn plugin chính thức **`halogen-permissions` v0.3.0** (chạy trên `spatie-laravel-permission`, có sẵn tiếng Việt `lang/vi.json`) tương đương Filament Shield trong `tms-asgt`: tự động dựng ma trận phân quyền theo từng Panel / Resource / Page / Action, tự gắn cột/bộ lọc/hành động gán Vai trò lên danh sách nhân viên, tự cache quyền theo từng request và bảo vệ vai trò `super_admin`.

## What Changes

- Cài `halogen-permissions` (`0.3.0`) và đăng ký `Permissions::new().super_admin("super_admin").navigation_group(AdminNavGroup::Configuration)` vào `Panel` trong `src/admin/mod.rs`.
- Chuyển tầng lưu trữ và kiểm tra vai trò/quyền của ứng dụng (`src/models/user.rs`, `src/actions/roles.rs`, `database/seeders/roles.rs`, `database/migrations/2026_12_25_100800_create_rbac_and_token_tables.rs`) sang dùng bảng và `PermissionRegistrar` của `spatie-laravel-permission` do `halogen-permissions` cung cấp, vẫn giữ nguyên 7 vai trò chuẩn (`super_admin`, `driver`, và 5 vai trò nghiệp vụ), bảng `personal_access_tokens` và toàn bộ 22 `#[policy]`.
- Gỡ bỏ `RoleResource` tự viết trùng lặp và thay bằng trang Vai trò chính thức `/admin/roles` của `halogen-permissions`.

## Capabilities

### New Capabilities
- `halogen-permissions-plugin`: Tích hợp plugin `halogen-permissions` (trên `spatie-laravel-permission`) cho trang ma trận phân quyền `/admin/roles`, gán vai trò trên `StaffAccountResource`, bảo vệ `super_admin` và request-scoped caching cho toàn bộ 7 vai trò chuẩn.

### Modified Capabilities

## Impact

- `Cargo.toml`, `Cargo.lock`
- `database/migrations/2026_12_25_100800_create_rbac_and_token_tables.rs`
- `database/seeders/roles.rs`, `database/seeders/mod.rs`
- `src/admin/mod.rs`, `src/admin/resources/roles.rs`, `src/admin/resources/staff_accounts.rs`, `src/admin/resources/mod.rs`
- `src/models/role.rs`, `src/models/user.rs`, `src/actions/roles.rs`
- `tests/rbac_and_policies.rs`, `tests/halogen_panel_shell.rs`, `tests/admin_auth_rbac.e2e.ts`
