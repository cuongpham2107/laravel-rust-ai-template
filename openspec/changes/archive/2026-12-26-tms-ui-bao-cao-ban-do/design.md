# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở ba đặc tả `dashboard-widgets-ui`, `reports-and-activity-ui` và `live-and-public-maps-ui`. Người dùng đã chốt ngày 25/12/2026 giữ **Google Maps** cho màn hình theo dõi đội xe và hai trang công khai cho khách hàng.

## Goals / Non-Goals

**Goals:**

- Chuyển toàn bộ 16+ widget Dashboard, 5 trang báo cáo, `ActivityLogResource`, `GoogleMapTracking` và 2 trang công khai sang Halogen + Inertia React.
- Dùng Inertia deferred props cho các biểu đồ nặng trên Dashboard để trang `/admin` mở tức thì rồi mới tải các chuỗi biểu đồ.
- Tái sử dụng 100% dịch vụ tính toán đã có (`support::km::ShiftKpi`, `actions::timesheet`, `services::reports::*`, `services::exports::*`, `services::imports::*`, `services::public_tracking`, `services::activity_log`).

**Non-Goals:**

- Công cụ chuyển dữ liệu từ hệ thống PHP cũ sang PostgreSQL mới (giai đoạn 7).

## Decisions

### D1. Widget Dashboard phân quyền theo Policy và tải bất đồng bộ

- Mỗi widget trong `src/admin/widgets/` kiểm tra quyền truy cập qua `can_view(user)` (ví dụ nhóm `BillingOverviewStatsWidget`, `ExternalRevenueChartWidget`, `TopCustomerBillingWidget` kiểm tra quyền xem nhóm `Cước vận chuyển`).
- Các biểu đồ xu hướng (theo ngày/tháng) quy đổi toàn bộ ranh giới ngày/tháng theo `Asia/Ho_Chi_Minh` trong SQL (`AT TIME ZONE 'Asia/Ho_Chi_Minh'`), không dùng ngày UTC.

### D2. Google Maps trên React frontend

- Dùng `@vis.gl/react-google-maps` (hoặc `@googlemaps/js-api-loader`) đọc khóa công khai `GOOGLE_MAPS_BROWSER_KEY` truyền qua shared prop (không bao giờ truyền khóa server hay `EUP_API_KEY` ra frontend).
- Trang `/admin/google-map-tracking` và 2 trang công khai `/theo-doi/{trip}`, `/vi-tri-xe/{vehicle}` chỉ nhận DTO công khai/an toàn từ Rust; khi `is_finished = true` phía React dừng polling `/vi-tri` ngay lập tức.
- **Đồng thời & dịch vụ ngoài:** toàn bộ trang báo cáo và bản đồ là chỉ đọc (trừ hành động Import km đầu kỳ đã khóa dòng `vehicles` trong `tms-bao-cao-excel`). Test E2E mock/stub script Google Maps để không phụ thuộc mạng ngoài hay tốn quota API khi chạy CI.

## Rust interface

```rust
// src/admin/widgets/mod.rs
pub struct DashboardStats {
    pub today_trips: usize,
    pub month_trips: usize,
    pub month_km: Decimal,
    pub pending_handovers: usize,
    pub pending_km_reports: usize,
    pub expiring_documents: usize,
}
```
Thống kê tổng quan vận hành tính theo ngày/tháng Việt Nam cho Dashboard.

```rust
// src/admin/pages/reports.rs
pub fn register_dashboard_reports_and_maps(panel: &mut halogen::Panel);
```
Đăng ký Dashboard, 5 trang báo cáo, `ActivityLogResource` và trang `GoogleMapTracking` vào Panel `/admin`.

```rust
// src/http/handlers/public_tracking.rs
pub async fn show_trip(trip: Trip) -> laravel::Result<Page>;
pub async fn show_vehicle(vehicle: Vehicle) -> laravel::Result<Page>;
```
Hai handler Inertia render trang bản đồ công khai `/theo-doi/{trip}` và `/vi-tri-xe/{vehicle}` sau khi qua middleware `validate_tracking_signature`.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `DashboardWidgetsTest` | Số liệu widget vận hành/tài chính theo ngày/tháng VN, ẩn widget doanh thu khi không có quyền Cước |
| `DriverMonthlyKmReportTest`, `DriverMonthlyKmExportAndSearchTest`, `VehicleKmReportTest`, `VehicleKmCycleTest`, `DriverTimesheetTest` | Hiển thị đúng 5 trang báo cáo và hành động xuất/nhập Excel |
| `ActivityLogsTableTest` | Tra cứu nhật ký theo mã đơn/biển số, chặn 403 khi không có quyền |
| `GoogleMapTrackingTest`, `PublicTripTrackingTest` | Bản đồ quản trị, trạng thái GPS cũ > 15 phút, trang công khai ẩn vị trí khi chuyến hoàn thành |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `VehicleKmOverChartWidget`: hardcode định mức 3.000 km & 10.000 đ/km | Hằng số nằm trong widget PHP | Đọc từ `TmsConfig` và `vehicle_km_cycles` | Mục 7.2 tài liệu thiết kế |
| `VehicleKmReport`: bỏ qua chuyến hủy | Không cộng chuyến hủy | Cộng cả chuyến hủy để khớp báo cáo lái xe | Mục 3.9 tài liệu thiết kế |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Test Chart.js/Livewire nội bộ của Filament PHP | Thay bằng React Charts + Halogen + test trình duyệt E2E |

## Risks / Trade-offs

- [Google Maps cần API key thật khi chạy ở môi trường production nhưng không nên gọi thật trong CI] → Tách wrapper component `MapCanvas.tsx` có fallback hiển thị markers/trạng thái kiểm chứng được bằng locator khi `GOOGLE_MAPS_BROWSER_KEY` trống trong môi trường test E2E.

## Migration Plan

Không có migration database. Cài thư viện chart & Google Maps React vào `package.json` → cài đặt widgets Dashboard → 5 trang báo cáo & `ActivityLogResource` → `GoogleMapTracking` & 2 trang công khai → test HTTP và `tests/admin_reports_maps.e2e.ts`.
