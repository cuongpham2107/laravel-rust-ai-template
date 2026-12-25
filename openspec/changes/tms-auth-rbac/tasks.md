# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Luồng đăng nhập Panel và quản lý vai trò/nhân viên phải có test trình duyệt trong `tests/admin_auth_rbac.e2e.ts` dùng locator chính xác (không dùng agent step).

## 1. Cài Halogen, migration RBAC & token cá nhân

- [ ] 1.1 Thêm `halogen`, `halogen-react` vào `Cargo.toml` và `@halogenhq/core`, `@halogenhq/react` vào `package.json`, tạo migration 5 bảng (`roles`, `permissions`, `role_permissions`, `user_roles`, `personal_access_tokens`) và các model tương ứng. Kiểm tra: `cargo check --all-targets` và `npm run types:check` biên dịch thành công

## 2. Ma trận 5 vai trò, 22 Policy và token API (`rbac-and-policies`)

- [ ] 2.1 Viết `tests/rbac_and_policies.rs` cho mọi scenario của `rbac-and-policies`: seeder ma trận 5 vai trò × 6 menu, `Nhân viên thanh toán` bị chặn 403 ở Cấu hình, `Quản lý điều phối` bị chặn tự sửa quyền, chặn tài khoản khóa và tài khoản `driver` vào Panel, cấp/thu hồi token SHA-256 (401 sau đăng xuất), và test đồng thời hai admin cùng sửa quyền một vai trò qua `on_own_database` + `overlap`. Kiểm tra: `cargo test --test rbac_and_policies` hỏng vì chưa có seeder/actions/policies
- [ ] 2.2 Cài đặt `src/seeders/roles.rs`, `src/actions/auth.rs`, `src/actions/roles.rs` và 22 `#[policy]` trong các file model tương ứng. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Khung Panel Halogen `/admin`, RoleResource và StaffAccounts (`halogen-panel-shell`)

- [ ] 3.1 Viết `tests/halogen_panel_shell.rs` cho đăng nhập bằng email/SĐT/mã NV (không phân biệt hoa/thường), rate-limit 5 lần/phút trả 429, 7 nhóm menu ẩn hiện theo quyền, CRUD `RoleResource` và trang `/admin/nhan-vien` (ẩn lái xe, 403 cho người không có quyền). Kiểm tra: `cargo test --test halogen_panel_shell` hỏng
- [ ] 3.2 Đăng ký `HalogenServiceProvider` trong `src/app.rs`, cấu hình `@halogenhq/react` trong `resources/js/`, cài đặt `src/admin/mod.rs`, `RoleResource` và trang `StaffAccounts`. Kiểm tra: toàn bộ test ở 3.1 đạt
- [ ] 3.3 Viết test trình duyệt `tests/admin_auth_rbac.e2e.ts` (dùng exact locators: đăng nhập `/admin/login` bằng mã nhân viên viết thường, tạo vai trò mới tick quyền `ViewAny:Order`, gán cho nhân viên ở `/admin/nhan-vien`, xác nhận hiển thị đúng menu). Kiểm tra: `npm run test:e2e` đạt

## 4. Kiểm tra chung

- [ ] 4.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
