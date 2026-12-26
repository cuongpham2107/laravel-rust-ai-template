# Tasks — `tms-parity-ops-master-resources`

Mỗi nhóm viết test trước (xác nhận test hỏng), rồi mới cài đặt mã nguồn; kiểm tra đối chiếu 1-to-1 với `tms-asgt/app/Filament/Resources/`.

## 1. Hoàn thiện 4 Resource vận hành & theo dõi (`DriverShifts`, `OvertimeRegistrations`, `VehicleMaintenanceJobs`, `ActivityLogs`)

- [x] 1.1 Viết `tests/ops_resources_parity.rs` kiểm thử: trang lịch `/admin/driver-shifts/calendar` tháng `12/2026` lúc `01:00` giờ VN + `DriverShiftInfolist` + 6 bộ lọc `DriverShifts`; 6 bộ lọc + modal duyệt/từ chối `OvertimeRegistrations`; đủ 12 trường form + `VehicleMaintenanceJobInfolist` + modal hoàn thành 6 trường + bộ lọc `VehicleMaintenanceJobs`; 6 bộ lọc + modal `Chi tiết` diff/timeline của `ActivityLogs`; phân quyền `403` cho vai trò không được phép và test đồng thời duyệt/từ chối tăng ca. Kiểm tra: `cargo test --test ops_resources_parity` hỏng.
- [x] 1.2 Nâng cấp `src/admin/resources/{driver_shifts,overtime_registrations,vehicle_maintenance_jobs,activity_logs}.rs`, thêm `src/admin/pages/driver_shift_calendar.rs` và `resources/js/pages/Admin/DriverShiftCalendar.tsx` (đăng ký trong `halogen-extensions.ts` và `AssetModule`). Kiểm tra: `cargo test --test ops_resources_parity` đạt.

## 2. Hoàn thiện 14 Resource danh mục, nhân sự & bảng giá/định mức

- [x] 2.1 Viết `tests/master_pricing_parity.rs` kiểm thử: geofence hình chữ nhật + tab khu vực của `Locations`, `CustomerInfolist` + `% điều chỉnh giá dầu` của `Customers`, đầy đủ trường + `Xuất Excel` + 3 bộ lọc của `Vehicles`, `VehicleDocumentInfolist` + `Tải file mẫu` + bộ lọc của `VehicleDocuments`, bộ lọc chứng chỉ sắp hết hạn trong `30` ngày lúc `01:00` đầu tháng giờ VN + đổi mật khẩu/khóa nhanh thu hồi token của `Drivers`/`StaffAccounts`, bộ lọc đầy đủ + tải mẫu trên 5 Resource bảng giá/định mức, và phân quyền `403`. Kiểm tra: `cargo test --test master_pricing_parity` hỏng.
- [x] 2.2 Thêm `src/services/exports/templates.rs`, bổ sung `reset_user_password`/`set_user_active` vào `src/actions/auth.rs`, và nâng cấp toàn bộ 14 Resource trong `src/admin/resources/{areas,zones,locations,customers,vehicles,documents,drivers,staff_accounts,roles,freight_rates,waiting_fee_rates,fee_types,fee_rates,route_travel_times}.rs`. Kiểm tra: `cargo test --test master_pricing_parity` đạt.

## 3. Kiểm thử trình duyệt E2E & kiểm tra toàn cục

- [x] 3.1 Viết `tests/admin_ops_master_parity.e2e.ts` (exact locators) kiểm thử trình duyệt: mở `/admin/driver-shifts` chuyển sang `Xem dạng lịch`, mở `/admin/activity-logs` bấm `Chi tiết` xem modal diff, và mở `/admin/locations` lọc theo tab khu vực. Kiểm tra: `npm run test:e2e` đạt.
- [x] 3.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --test ops_resources_parity --test master_pricing_parity --test admin_master_resources --test admin_pricing_resources`, `npm run types:check`, `npm run check`, `npm run build`. Kiểm tra: tất cả đạt.
