# Tasks

- [ ] 1. Đối chiếu các commit `11959133`, `b66cb4be`, `3eafda89`, `e91d4d32`, `84d335da` trong `tms-asgt` (chỉ đọc).
- [ ] 2. Cập nhật `src/actions/timesheet.rs`, `src/admin/pages/driver_timesheet.rs`, `src/services/exports/timesheet.rs` (5 dòng tổng ngày/đêm, cờ `is_mismatch` theo `shift_type`, dữ liệu `raw_shifts`, sheet Excel 2 `"Dữ liệu chấm vào-ra"`) và `resources/js/pages/Admin/DriverTimesheetReport.tsx`.
- [ ] 3. Cập nhật `src/admin/pages/driver_monthly_km.rs`, `src/services/exports/driver_km.rs` (lọc biển số, phân trang server-side, xuất Excel 3 sheet & tích hợp `ExportDriverMonthlyKmExcelJob`) và `resources/js/pages/Admin/DriverMonthlyKmReport.tsx`.
- [ ] 4. Chuyển `ActivityLogResource` sang `AdminNavGroup::Configuration` trong `src/admin/resources/activity_logs.rs`.
- [ ] 5. Cập nhật/thêm tests trong `tests/shift_schedule_timesheet.rs`, `tests/km_reports.rs`, `tests/admin_navigation_parity.rs` và chạy `npm run build && npm run check && npm run types:check && cargo clippy --all-targets -- -D warnings && cargo test`.
