# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Luồng Dashboard, báo cáo và trang theo dõi công khai phải có test trình duyệt trong `tests/admin_reports_maps.e2e.ts` dùng exact locators (không dùng agent steps).

## 1. Dashboard và 16+ widget tổng quan (`dashboard-widgets-ui`)

- [ ] 1.1 Viết `tests/admin_dashboard.rs` cho `dashboard-widgets-ui`: số liệu "Tháng này" lúc `01:00` sáng ngày mùng 1 giờ VN, đầy đủ nhóm widget vận hành/tài chính/cảnh báo giấy tờ/vượt km, và xác nhận vai trò không có quyền Cước không nhận dữ liệu doanh thu. Kiểm tra: `cargo test --test admin_dashboard` hỏng
- [ ] 1.2 Cài đặt `src/admin/widgets/` và `src/admin/pages/dashboard.rs` cùng React components tương ứng. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Năm trang báo cáo và `ActivityLogResource` (`reports-and-activity-ui`)

- [ ] 2.1 Viết `tests/admin_reports_activity.rs` cho 5 trang báo cáo (`DriverDuty`, `DriverMonthlyKm`, `DriverTimesheet`, `VehicleKm` + tab rà lỗi, `VehicleKmCycle` + Import km đầu kỳ tháng 12 tính lại tháng 11) và `ActivityLogResource` (tìm biển số/mã đơn, 403 cho `Nhân viên thanh toán`). Kiểm tra: `cargo test --test admin_reports_activity` hỏng
- [ ] 2.2 Cài đặt 5 trang báo cáo trong `src/admin/pages/`, `src/admin/resources/activity_logs.rs` và các trang React tương ứng. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Bản đồ `GoogleMapTracking` và 2 trang theo dõi công khai (`live-and-public-maps-ui`)

- [ ] 3.1 Viết `tests/admin_and_public_maps.rs` cho `GoogleMapTracking` (GPS trực tuyến vs `is_stale = true` sau 15 phút, 403 khi thiếu quyền) và 2 trang công khai `/theo-doi/{trip}`, `/vi-tri-xe/{vehicle}` (chịu tham số `zarsrc` Zalo, ẩn `current_position` khi `is_finished = true`, 403 khi hết hạn chữ ký). Kiểm tra: `cargo test --test admin_and_public_maps` hỏng
- [ ] 3.2 Cài đặt thư viện chart & Google Maps React, `src/admin/pages/google_map_tracking.rs`, `src/http/handlers/public_tracking.rs`, `resources/js/pages/Admin/GoogleMapTracking.tsx` và `resources/js/pages/Public/{TripTracking,VehicleTracking}.tsx`. Kiểm tra: toàn bộ test ở 3.1 đạt
- [ ] 3.3 Viết test trình duyệt `tests/admin_reports_maps.e2e.ts` (exact locators: mở Dashboard xác nhận thẻ thống kê, mở `DriverTimesheetReport` kiểm tra ô `X`/`!`, mở link `/theo-doi/{trip}` có chữ ký xác nhận hiển thị trạng thái chuyến). Kiểm tra: `npm run test:e2e` đạt

## 4. Kiểm tra chung

- [ ] 4.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
