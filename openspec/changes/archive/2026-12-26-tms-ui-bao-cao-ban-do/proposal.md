# Proposal

## Why

Hoàn tất 100% việc chuyển giao diện từ FilamentPHP sang **Halogen** và Inertia React: Dashboard tổng quan điều hành (16 widget thống kê & biểu đồ), 5 trang báo cáo chuyên sâu, màn hình nhật ký hoạt động, màn hình theo dõi đội xe trực tiếp bằng Google Maps (`GoogleMapTracking`) và 2 trang theo dõi công khai cho khách hàng (`/theo-doi/{trip}`, `/vi-tri-xe/{vehicle}`).

## What Changes

- **Dashboard điều hành (`Tổng quan`):** chuyển toàn bộ nhóm thẻ thống kê và biểu đồ của `Dashboard.php` sang Halogen Widgets & React Charts (vận hành, doanh thu/cước, cảnh báo giấy tờ hết hạn, xu hướng chuyến/km/giờ chạy/xe thuê ngoài/sản lượng HHHK/vượt km), ẩn các widget tài chính với vai trò không có quyền xem Cước.
- **5 trang báo cáo và `ActivityLogResource`:** `DriverDutyReport` (KPI ca), `DriverMonthlyKmReport` (+ xuất Excel), `DriverTimesheetReport` (bảng công tháng + xuất Excel), `VehicleKmReport` (+ rà lỗi km), `VehicleKmCycleReport` (+ nhập km đầu kỳ kế toán chốt) và `ActivityLogResource` (tìm theo mã đơn/biển số).
- **Bản đồ Google Maps trực tiếp & công khai (theo chốt 25/12/2026):** trang quản trị `GoogleMapTracking` (hiển thị toàn bộ vị trí xe từ `vehicle_positions`, vẽ tuyến OSRM, cảnh báo GPS cũ > 15 phút) và 2 trang công khai Inertia React (`/theo-doi/{trip}`, `/vi-tri-xe/{vehicle}`) không lộ vị trí xe khi chuyến đã kết thúc.

**Chưa làm trong thay đổi này:**

- Công cụ chuyển dữ liệu thật từ hệ thống cũ (giai đoạn 7).

## Capabilities

### New Capabilities

- `dashboard-widgets-ui`: bảng điều hành tổng quan với nhóm widget KPI và biểu đồ phân quyền theo vai trò và múi giờ Việt Nam.
- `reports-and-activity-ui`: 5 trang báo cáo vận tải/km/công/kỳ km và `ActivityLogResource`.
- `live-and-public-maps-ui`: màn hình theo dõi đội xe `GoogleMapTracking` và 2 trang bản đồ công khai cho khách hàng dùng Google Maps.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** `src/admin/widgets/`, `src/admin/pages/` (`dashboard.rs`, `driver_duty.rs`, `driver_monthly_km.rs`, `driver_timesheet.rs`, `vehicle_km.rs`, `vehicle_km_cycle.rs`, `google_map_tracking.rs`), `src/admin/resources/activity_logs.rs`, `src/http/handlers/public_tracking.rs`, các trang React trong `resources/js/pages/Admin/` & `resources/js/pages/Public/`, test HTTP Rust và test trình duyệt `tests/admin_reports_maps.e2e.ts`.
- **Database:** không đổi.
- **Thư viện:** thêm gói React chart nhẹ (vd `recharts`) và loader Google Maps (`@vis.gl/react-google-maps` hoặc `@googlemaps/js-api-loader`) vào `package.json`.
- **Phải làm trước:** `tms-auth-rbac`, `tms-api-driver`, `tms-tinh-km`, `tms-gps-ky-km`, `tms-bao-cao-excel` và `tms-phu-tro`.
