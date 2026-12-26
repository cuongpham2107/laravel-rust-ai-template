# Tasks — `tms-halogen-permissions`

## 1. Tích hợp `halogen-permissions` v0.3.0 & đồng bộ RBAC/Seeder

- [x] 1.1 Cập nhật `tests/rbac_and_policies.rs` và `tests/halogen_panel_shell.rs` bổ sung kiểm thử plugin `halogen-permissions` (bảng Spatie, trang `/admin/roles` từ plugin, bảo vệ `super_admin`, kiểm tra `seeders::roles` chạy 2 lần idempotent và ma trận 5 vai trò nghiệp vụ). Kiểm tra: `cargo test --test rbac_and_policies --test halogen_panel_shell` hỏng trước khi cài plugin.
- [x] 1.2 Thêm `halogen-permissions = "0.3"` vào `Cargo.toml`, cập nhật `database/migrations/2026_12_25_100800_create_rbac_and_token_tables.rs` (chỉ giữ `personal_access_tokens` vì `halogen-permissions` cung cấp bảng Spatie), đăng ký `Permissions::new().super_admin("super_admin").navigation_group(AdminNavGroup::Configuration)` trong `src/admin/mod.rs`, cập nhật `src/models/role.rs`, `src/models/user.rs`, `src/actions/roles.rs`, `src/admin/resources/staff_accounts.rs`, và `database/seeders/roles.rs`. Kiểm tra: `cargo test --test rbac_and_policies --test halogen_panel_shell --test admin_navigation_parity` đạt.

## 2. Xác minh toàn bộ test Rust, E2E trình duyệt (10/10 file) & kiểm tra chất lượng

- [x] 2.1 Cập nhật `tests/admin_auth_rbac.e2e.ts` và sửa toàn bộ lỗi locator/seed trên các file E2E (`admin_dashboard_reports_parity.e2e.ts`, `admin_dispatch_billing_parity.e2e.ts`, `admin_ops_master_parity.e2e.ts`, `admin_orders_trips_parity.e2e.ts`, `admin_reports_maps.e2e.ts`, `welcome.e2e.ts`) để toàn bộ `npm run test:e2e` đạt 100%.
- [x] 2.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run build`, `npm run test:e2e`. Kiểm tra: tất cả đạt 100%.
