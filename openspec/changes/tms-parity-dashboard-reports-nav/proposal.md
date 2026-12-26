# Proposal

## Why

Khi mở thanh điều hướng `/admin` hiện tại, còn 3 mục menu trỏ tới URL chưa có trang (`/admin/trip-km-reports`, `/admin/trip-charges`, `/admin/trip-settlements` gây 404), thứ tự và nhãn nhóm menu chưa khớp `tms-asgt`, thiếu badge đếm số việc cần xử lý. Đồng thời Trang tổng quan (`Dashboard`) chưa có bộ lọc kỳ báo cáo và chưa đủ các biểu đồ vận hành/cước như `tms-asgt`; các trang báo cáo (`DriverMonthlyKmReport`, `VehicleKmCycleReport`, `DriverDutyReport`, `DriverTimesheetReport`, `VehicleKmReport`) và `GoogleMapTracking` còn thiếu các modal hành động tại chỗ (`openTripTimeline`, `editKmLimitAction`, `importStartKmAction`, thẻ tổng quan `GoogleMapStatsOverview` và `DriverDutySummaryWidget`).

## What Changes

- Chuẩn hóa toàn bộ cây menu sidebar trong `src/admin/mod.rs`: gỡ sạch các đường dẫn chết/404, sắp đúng 7 nhóm menu tiếng Việt, nhãn, icon, thứ tự và badge đếm số đơn/báo sai km/tăng ca chờ duyệt khớp 1-to-1 với `tms-asgt`.
- Nâng cấp `AdminDashboard` với bộ lọc kỳ (tháng này / tháng trước / quý / năm / khoảng ngày theo giờ Việt Nam) và bổ sung đầy đủ các widget biểu đồ & KPI đối chiếu `Dashboard.php` của `tms-asgt` (phân quyền chặt nhóm Cước vận chuyển).
- Bổ sung các modal, widget tóm tắt và bộ lọc còn thiếu trên 5 trang báo cáo và `GoogleMapTracking`.

## Capabilities

### New Capabilities
- `admin-navigation-parity`: Cây điều hướng 7 nhóm chuẩn xác 100% theo `tms-asgt`, không có đường dẫn 404, hiển thị badge số liệu theo thời gian thực và ẩn đúng theo quyền của người dùng.
- `dashboard-and-reports-parity-ui`: Trang tổng quan có bộ lọc kỳ + đủ nhóm KPI/biểu đồ vận hành & cước theo `tms-asgt`, cùng các modal & widget còn thiếu trên 5 trang báo cáo và `GoogleMapTracking`.

### Modified Capabilities

## Impact

- `src/admin/mod.rs`, `src/admin/pages/dashboard.rs`, `src/admin/widgets/mod.rs`
- `src/admin/pages/{reports,driver_duty,driver_monthly_km,driver_timesheet,vehicle_km,vehicle_km_cycle,google_map_tracking}.rs`
- `resources/js/pages/Admin/{DriverDutyReport,DriverMonthlyKmReport,DriverTimesheetReport,VehicleKmReport,VehicleKmCycleReport,GoogleMapTracking}.tsx`
- `tests/admin_navigation_parity.rs`, `tests/dashboard_reports_parity.rs`, `tests/admin_dashboard_reports_parity.e2e.ts`
