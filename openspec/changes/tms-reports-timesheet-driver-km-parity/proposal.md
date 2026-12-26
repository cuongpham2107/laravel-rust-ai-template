# Proposal

## Why

Các phản hồi cuối cùng về báo cáo nhân sự & vận hành trên `tms-asgt` (`11959133`, `b66cb4be`, `3eafda89`, `e91d4d32`, `84d335da`) bổ sung bảng tổng hợp ngày/đêm & nhật ký chấm công vào-ra trên Bảng chấm công tài xế, báo cáo KM lái xe 3 sheet + lọc biển số + phân trang & xuất Excel bất đồng bộ qua queue, và chuyển Nhật ký hoạt động sang nhóm `Cấu hình`.

## What Changes

- **Bảng chấm công lái xe (`src/actions/timesheet.rs`, `src/admin/pages/driver_timesheet.rs`, `src/services/exports/timesheet.rs`, `resources/js/pages/Admin/DriverTimesheetReport.tsx`)**:
  - Tính đủ 5 dòng tổng cuối bảng theo từng ngày: `Tổng X`, `Tổng X/2`, `Tổng Y/2`, `Tổng làm ca ngày (X + X/2)`, `Tổng làm ca đêm (X + Y/2)`.
  - Chuẩn hoá cờ `is_mismatch` so sánh loại ca tính được với `shift_type` tài xế chọn trên app (thay vì so chẵn/lẻ ngày).
  - Bổ sung bảng nhật ký chấm công vào-ra thô (click ô trên bảng chấm công để lọc đúng ngày/lái xe, hiện giờ ngày/đêm, ca chọn vs ca tính, ghi chú lệch ca, biển số) và thêm sheet thứ 2 `"Dữ liệu chấm vào-ra"` trong file Excel xuất ra.
- **Báo cáo KM lái xe tháng (`src/admin/pages/driver_monthly_km.rs`, `src/services/exports/driver_km.rs`, `resources/js/pages/Admin/DriverMonthlyKmReport.tsx`)**:
  - Thêm bộ lọc tìm theo biển số xe (`plate_number`) và phân trang phía server cho bảng kê chuyến.
  - Kích hoạt job nền `ExportDriverMonthlyKmExcelJob` khi xuất Excel lớn kèm luồng kiểm tra trạng thái/tải file.
  - Nâng cấp file Excel xuất ra thành 3 sheet chuẩn: `1. Tổng hợp km`, `2. Bảng kê chuyến`, `3. Đánh giá lái xe`.
- **Điều hướng (`src/admin/resources/activity_logs.rs`)**:
  - Chuyển `ActivityLogResource` sang nhóm điều hướng `AdminNavGroup::Configuration` (`Cấu hình`).

## Capabilities

### New Capabilities

### Modified Capabilities
- `shift-schedule-timesheet`: Bổ sung 5 dòng tổng ngày/đêm, cờ lệch ca theo `shift_type`, bảng nhật ký chấm công vào-ra và sheet Excel thứ 2.
- `km-reports-and-audit`: Bổ sung lọc biển số, phân trang bảng kê, xuất Excel 3 sheet và luồng xuất qua queue trên Báo cáo KM lái xe tháng.
- `admin-navigation-parity`: Đưa Nhật ký hoạt động (`ActivityLogResource`) vào nhóm `Cấu hình`.

## Impact

- Backend: `src/actions/timesheet.rs`, `src/admin/pages/driver_timesheet.rs`, `src/services/exports/timesheet.rs`, `src/admin/pages/driver_monthly_km.rs`, `src/services/exports/driver_km.rs`, `src/admin/resources/activity_logs.rs`.
- Frontend: `resources/js/pages/Admin/DriverTimesheetReport.tsx`, `resources/js/pages/Admin/DriverMonthlyKmReport.tsx`.
- Tests: `tests/shift_schedule_timesheet.rs`, `tests/km_reports.rs`, `tests/admin_navigation_parity.rs`.
- Không thay đổi schema DB.
