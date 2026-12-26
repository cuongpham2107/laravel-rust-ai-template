# Design

## Reference Commits (`tms-asgt`)
- `11959133`, `b66cb4be`, `3eafda89`, `e91d4d32`, `84d335da`.

## Implementation Notes
1. **Driver Monthly Timesheet (`src/actions/timesheet.rs`, `src/admin/pages/driver_timesheet.rs`, `src/services/exports/timesheet.rs`, `DriverTimesheetReport.tsx`)**:
   - Mở rộng DTO trả về thêm `daily_totals: { full, morning_half, night_half, day_total, night_total }` (mảng theo từng ngày trong tháng) và `raw_shifts` (mã NV, tên tài xế, biển số, giờ vào/ra VN, số giờ khung ngày/đêm, ca chọn, ca tính, cờ `is_short`/`is_mismatch`, ghi chú).
   - Cập nhật `is_mismatch` so sánh ca tính (`X`, `X/2`, `Y/2`) với `driver_shift.shift_type`.
   - Thêm sheet 2 `"Dữ liệu chấm vào-ra"` vào `exports::timesheet`.
   - UI `DriverTimesheetReport.tsx`: hiển thị 5 dòng tổng cuối bảng chấm công và bảng chi tiết `Dữ liệu chấm vào-ra` lọc theo ô `(driver_id, day)` đang chọn.
2. **Driver Monthly KM (`src/admin/pages/driver_monthly_km.rs`, `src/services/exports/driver_km.rs`, `DriverMonthlyKmReport.tsx`)**:
   - Thêm query param `plate`, `page`, `per_page` để lọc biển số và phân trang server-side bảng kê chuyến.
   - Kết nối handler xuất Excel bất đồng bộ với `ExportDriverMonthlyKmExcelJob` (trả `export_id` / endpoint polling trạng thái + tải file ký tên hoặc tải trực tiếp cho tập nhỏ).
   - Nâng cấp `exports::driver_km` ghi đủ 3 sheet: `1. Tổng hợp km`, `2. Bảng kê chuyến`, `3. Đánh giá lái xe`.
3. **Navigation (`src/admin/resources/activity_logs.rs`)**:
   - Đổi `navigation_group = AdminNavGroup::Configuration`.
