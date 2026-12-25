# Proposal

## Why

Hệ thống hiện chưa có bảng phân quyền động (vai trò và quyền), chưa có bộ 22 Policy theo mô hình ứng dụng cũ và chưa tích hợp khung quản trị **Halogen** (`halogen` + `halogen-react`). Cần dựng nền tảng xác thực, phân quyền và khung Panel `/admin` trước khi mở API mobile và chuyển 18 Resource + 10 trang giao diện Filament sang Halogen.

## What Changes

- **Phân quyền động (RBAC):** thêm 4 bảng (`roles`, `permissions`, `role_permissions`, `user_roles`) cùng bảng `personal_access_tokens` (lưu mã băm SHA-256 cho API mobile), seeder ma trận 5 vai trò nghiệp vụ (`Phó TP Vận Tải`, `Trưởng nhóm thanh toán`, `Nhân viên thanh toán`, `Quản lý điều phối`, `Nhân viên điều phối`) + `super_admin` + `driver`, và 22 `#[policy]` Rust tương ứng.
- **Khung Panel Halogen (`/admin`):** cài `halogen`, `halogen-react`, `@halogenhq/core`, `@halogenhq/react`, đăng ký `HalogenServiceProvider`, trang đăng nhập (email / số điện thoại / mã nhân viên, giới hạn 5 lần/phút), chặn tài khoản `is_active = false` hoặc vai trò `driver` vào Panel, và chia 7 nhóm menu tiếng Việt.
- **Quản lý vai trò và tài khoản nhân viên:** Halogen Resource `RoleResource` (tick quyền động trên giao diện) và trang `StaffAccounts` (`/admin/nhan-vien`, không hiển thị lái xe).

**Chưa làm trong thay đổi này:**

- Các endpoint API mobile (`/api/driver/*`, nằm ở `tms-api-driver`).
- Các Resource danh mục, giá cước, vận hành và màn hình báo cáo (`tms-ui-*`).

## Capabilities

### New Capabilities

- `rbac-and-policies`: bảng vai trò/quyền động, token API, ma trận 5 vai trò chuẩn và 22 Policy kiểm soát quyền.
- `halogen-panel-shell`: cài đặt Halogen Panel `/admin`, đăng nhập có giới hạn tốc độ, 7 nhóm menu, `RoleResource` và trang `StaffAccounts`.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** migration RBAC + token, `src/models/role.rs`, `src/models/permission.rs`, `src/models/personal_access_token.rs`, `src/seeders/roles.rs`, `src/admin/` (Panel, `RoleResource`, `StaffAccounts`), 22 Policy đặt cạnh các model tương ứng, `resources/js/` cấu hình `@halogenhq/react`, các file test Rust và `tests/admin_auth_rbac.e2e.ts`.
- **Database:** thêm 5 bảng mới (`roles`, `permissions`, `role_permissions`, `user_roles`, `personal_access_tokens`); không sửa 34 bảng nghiệp vụ TMS đã lưu trữ.
- **Thư viện:** thêm `halogen`, `halogen-react` (Cargo) và `@halogenhq/core`, `@halogenhq/react` (npm).
