# Tasks — `tms-parity-dashboard-reports-nav`

Mỗi nhóm viết test trước (xác nhận test hỏng), rồi mới cài đặt mã nguồn; kiểm tra đối chiếu 1-to-1 với `tms-asgt/app/Filament/Pages/{Dashboard,DriverDutyReport,DriverMonthlyKmReport,DriverTimesheetReport,VehicleKmReport,VehicleKmCycleReport,GoogleMapTracking}.php`.

## 1. Chuẩn hóa thanh điều hướng 7 nhóm & xóa toàn bộ đường dẫn 404

- [x] 1.1 Viết `tests/admin_navigation_parity.rs` kiểm thử: `super_admin` tải `/admin` lấy mọi URL trên sidebar và xác nhận 100% trả `200` (không có `/admin/trip-km-reports`, `/admin/trip-charges`, `/admin/trip-settlements` 404), kiểm tra badge đếm số đơn chờ và số báo sai km, và kiểm tra ẩn đúng nhóm `Cấu hình`/`Nhật ký hoạt động` với `Nhân viên cước`. Kiểm tra: `cargo test --test admin_navigation_parity` hỏng.
- [x] 1.2 Chuẩn hóa thanh điều hướng 7 nhóm, thứ tự, nhãn và badge trong `src/admin/mod.rs`, `src/admin/pages/reports.rs` và các Resource liên quan. Kiểm tra: `cargo test --test admin_navigation_parity` đạt.

## 2. Hoàn thiện Dashboard (bộ lọc kỳ + đủ 17 widgets) và 5 trang báo cáo + `GoogleMapTracking`

- [x] 2.1 Viết `tests/dashboard_reports_parity.rs` kiểm thử: đổi bộ lọc kỳ `Tháng này` / `Tháng trước` lúc `01:00` đầu tháng giờ VN trên Dashboard, kiểm tra ẩn cả `4` widget cước với vai trò không có quyền Cước, modal `openTripTimeline` trên `DriverMonthlyKmReport`, modal `editKmLimitAction` cập nhật định mức `4000 → 4500` km và tính lại `over_fee` (kèm test đồng thời), `DriverDutySummaryWidget` trên `DriverDutyReport`, `GoogleMapStatsOverview` đếm đúng xe chạy/mất tín hiệu `> 15` phút, và kiểm tra quyền `403`. Kiểm tra: `cargo test --test dashboard_reports_parity` hỏng.
- [x] 2.2 Thêm `update_cycle_limit` vào `src/actions/km_cycles.rs`, nâng cấp `src/admin/pages/dashboard.rs`, `src/admin/widgets/mod.rs`, 5 trang báo cáo trong `src/admin/pages/` & `resources/js/pages/Admin/`, và `google_map_tracking.rs` / `GoogleMapTracking.tsx`. Kiểm tra: `cargo test --test dashboard_reports_parity` đạt.

## 3. Kiểm thử trình duyệt E2E & kiểm tra toàn cục

- [x] 3.1 Viết `tests/admin_dashboard_reports_parity.e2e.ts` (exact locators) kiểm thử trình duyệt: đăng nhập admin, chuyển kỳ lọc trên Dashboard, mở `/admin/vehicle-km-cycle-reports` sửa định mức km trong modal, mở `/admin/driver-monthly-km-reports` bấm xem modal dòng thời gian chuyến và mở `/admin/google-map-tracking` thấy hàng thẻ tổng quan `GoogleMapStatsOverview`. Kiểm tra: `npm run test:e2e` đạt.
- [x] 3.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --test admin_navigation_parity --test dashboard_reports_parity --test admin_dashboard --test admin_reports_activity --test admin_and_public_maps`, `npm run types:check`, `npm run check`, `npm run build`. Kiểm tra: tất cả đạt.
