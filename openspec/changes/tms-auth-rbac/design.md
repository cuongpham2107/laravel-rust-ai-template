# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở hai đặc tả `rbac-and-policies` và `halogen-panel-shell`. Hệ thống dùng `laravel-rust` 0.5.0 kết hợp **Halogen** (`halogen` + `halogen-react`) render trên Inertia v3 + React 19 + Tailwind v4.

## Goals / Non-Goals

**Goals:**

- Cài đặt khung Panel Halogen chuẩn tại `/admin`, dùng session guard duy nhất trên `User` (đúng skill `auth-and-authorization`).
- Lưu vai trò và quyền động trong PostgreSQL tương đương Spatie, nạp cache nhẹ trong request để 22 Policy model + `AdminPolicy` (tổng 23 struct Policy) chạy nhanh, không N+1.
- Có sẵn bảng `personal_access_tokens` (hash SHA-256) để `tms-api-driver` dùng lại cho xác thực Bearer token của app mobile.

**Non-Goals:**

- Giao diện 18 Resource nghiệp vụ và các Custom Page vận hành/cước/báo cáo (nằm ở 4 thay đổi `tms-ui-*`).
- Endpoint API mobile (nằm ở `tms-api-driver`).

## Decisions

### D1. Bốn bảng RBAC động và bảng token cá nhân

- Thêm migration tạo 5 bảng mới (không sửa bảng `users` hay 34 bảng TMS):
  - `roles(id, name unique, created_at, updated_at)`
  - `permissions(id, name unique, group_name, label_vi, created_at)`
  - `role_permissions(role_id, permission_id, PRIMARY KEY (role_id, permission_id))`
  - `user_roles(user_id, role_id, PRIMARY KEY (user_id, role_id))`
  - `personal_access_tokens(id, user_id, name, token_hash unique, last_used_at, expires_at, created_at)`
- Tên quyền bám đúng định dạng cũ (`ViewAny:Order`, `View:Order`, `Create:Order`, `Update:Order`, `Delete:Order`, `View:StaffAccounts`, …) để ma trận 5 vai trò từ `RolePermissionMatrixSeeder` ánh xạ 1–1 không sai sót.

### D2. Tích hợp Halogen Panel (`src/admin/`)

- Đăng ký `HalogenServiceProvider::<halogen_react::React>::new()` trong `src/app.rs` với đường dẫn gốc `/admin`, middleware `web` + `auth` + `EnsurePanelAccess` (chặn `is_active == false` hoặc vai trò `driver`).
- Đặt mỗi `#[policy]` cạnh model tương ứng trong `src/models/<model>.rs` đúng quy ước `AGENTS.md` và `STYLE.md`, dùng helper chung `user.has_permission("...")` / `user.has_role("...")` ở `src/models/user.rs`.
- Đăng nhập dùng `rate_limit::check`/`hit`/`clear` (`Limit::per_minute(5)` theo cặp định danh+IP và theo IP) kết hợp giải mã định danh qua `auth::resolve_active_user` (`email` / `phone` chuẩn hóa `84→0` / `employee_code` không phân biệt hoa/thường), kiểm tra `hash::check`, kiểm tra `can_access_admin_panel()` và đăng nhập phiên bằng `auth.login(&user).remember(...)`.

### D3. Đồng thời và gọi dịch vụ ngoài

- Cập nhật quyền của một vai trò (`roles::sync_permissions`) chạy trong `db::transaction` với `.lock_for_update()` trên dòng `roles`, tránh hai admin ghi đè chéo nhau.
- Không có gọi dịch vụ ngoài hay email trong thay đổi này.

## Rust interface

```rust
// src/models/user.rs (bổ sung helper RBAC)
impl User {
    pub async fn has_role(&self, role_name: &str) -> laravel::Result<bool>;
    pub async fn has_permission(&self, permission_name: &str) -> laravel::Result<bool>;
    pub async fn can_access_admin_panel(&self) -> laravel::Result<bool>;
}
```
Ba hàm kiểm tra vai trò, quyền động và điều kiện truy cập Panel `/admin` (`is_active == true`, không phải `driver`).

```rust
// src/actions/auth.rs
pub struct LoginCredentials {
    pub identifier: String,
    pub password: String,
}

pub async fn resolve_active_user(identifier: &str) -> laravel::Result<Option<User>>;
pub async fn issue_api_token(user: &User, name: &str) -> laravel::Result<String>;
pub async fn revoke_api_token(raw_token: &str, actor: &User) -> laravel::Result<()>;
```
Tìm tài khoản theo email/SĐT/mã nhân viên (chuẩn hóa `84→0`, không phân biệt hoa/thường), cấp và thu hồi token SHA-256 cho API mobile.

```rust
// src/actions/roles.rs
pub async fn sync_permissions(role_id: u64, permission_ids: &[u64]) -> laravel::Result<Role>;
pub async fn sync_user_roles(user_id: u64, role_ids: &[u64]) -> laravel::Result<()>;
```
Cập nhật tập quyền của vai trò (khóa dòng vai trò) và gán vai trò cho tài khoản nhân viên.

```rust
// src/admin/mod.rs
pub fn panel() -> halogen::Panel;
```
Khai báo Halogen Panel `/admin`, 7 nhóm menu tiếng Việt, trang `StaffAccounts` và `RoleResource`.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `RolePermissionMatrixTest` | Ma trận 5 vai trò × 6 nhóm menu (`X`/`Y`/`Z`), `Quản lý điều phối` chỉ xem Cấu hình |
| `FilamentLoginTest` | Đăng nhập bằng email/SĐT/mã NV, chặn tài khoản khóa và tài khoản lái xe |
| `StaffAccountsPageTest` | Chỉ hiển thị nhân viên văn phòng (ẩn lái xe), tạo/sửa/khóa tài khoản, chặn người không có quyền |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| Gói `spatie/laravel-permission` + Filament Shield | Bảng Spatie PHP và Livewire | 4 bảng RBAC thuần PostgreSQL + 22 `#[policy]` model & `AdminPolicy` (tổng 23 struct Policy) Rust + Halogen React | Chốt 25/12/2026: dùng Halogen + RBAC động |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Test nội bộ Filament Shield/Livewire widget | Không dùng PHP/Livewire |

## Risks / Trade-offs

- [Phiên bản crate `halogen` và `halogen-react` cần khớp chính xác `laravel-rust` 0.5.0] → Kiểm tra tương thích `cargo check` ngay ở việc 1.1 trước khi viết các resource.
- [22 Policy model + `AdminPolicy` (tổng 23 struct Policy) gọi truy vấn quyền lặp lại trên 1 trang bảng nhiều dòng] → Nạp sẵn danh sách quyền của `User` một lần trong middleware request (request-scoped cache) để tránh N+1.

## Migration Plan

1. Cài `halogen`, `halogen-react` (Cargo) và `@halogenhq/core`, `@halogenhq/react` (npm).
2. Chạy migration 5 bảng RBAC + token và seeder `RolePermissionMatrixSeeder`.
3. Cài đặt 22 Policy model + `AdminPolicy` (tổng 23 struct Policy), Panel `/admin`, `RoleResource` và `StaffAccounts`.
