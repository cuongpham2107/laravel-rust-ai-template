# Design — `tms-parity-dashboard-reports-nav`

## Context

`src/admin/mod.rs` đang còn 3 mục điều hướng trỏ tới URL chưa tồn tại (`/admin/trip-km-reports`, `/admin/trip-charges`, `/admin/trip-settlements` trả `404`), `AdminDashboard` chưa có bộ lọc kỳ và mới dừng ở 12 widget rút gọn, còn các trang báo cáo và `GoogleMapTracking` thiếu một số modal thao tác và thẻ tóm tắt so với `tms-asgt`.

## Decisions

1. **Thanh điều hướng 7 nhóm chuẩn xác không link chết:**
   - Gỡ sạch 3 mục URL không tồn tại trong `src/admin/mod.rs`; sắp xếp đúng 7 nhóm (`Tổng quan`, `Vận hành`, `Cước vận chuyển`, `Quản lý`, `Bảo dưỡng`, `Hoạt động`, `Cấu hình`) với đúng `navigation_sort`, `navigation_group`, nhãn tiếng Việt, icon và badge đếm (`navigation_badge`) trên `OrderResource` (đơn chờ điều phối), `TripResource` (báo sai km chờ xử lý), `OvertimeRegistrationResource` (đăng ký tăng ca chờ duyệt).
2. **Bộ lọc kỳ & đủ 17 Widget trên `AdminDashboard`:**
   - Thêm `DashboardPeriodFilters` (`this_month`, `last_month`, `this_quarter`, `this_year`, `custom` với `from_date`/`to_date`) sử dụng ranh giới ngày theo `Asia/Ho_Chi_Minh`.
   - Cài đặt đủ 13 widget vận hành và 4 widget cước (`BillingOverviewStatsWidget`, `ExternalRevenueChartWidget`, `VehicleKmOverCostTrendChartWidget`, `TopCustomerBillingWidget`) trong `src/admin/widgets/mod.rs`; toàn bộ 4 widget cước gắn điều kiện hiển thị kiểm tra quyền `Cước vận chuyển` để không lộ dữ liệu doanh thu qua props/JSON.
3. **Modal & thẻ tóm tắt trên Báo cáo và `GoogleMapTracking`:**
   - `DriverMonthlyKmReport`: thêm API/handler trả timeline mốc của chuyến để mở modal `openTripTimeline` ngay trong trang.
   - `VehicleKmCycleReport`: thêm action `POST /admin/vehicle-km-cycle-reports/{cycle}/limit` (`editKmLimitAction`) cập nhật `km_limit` & `over_fee_per_km` kèm tính lại `over_fee` nguyên tử trong transaction có `lock_for_update()`, cùng modal `importStartKmAction` gọi `services::imports::import_cycle_start_km`.
   - `DriverDutyReport`: bổ sung hàng thẻ `DriverDutySummaryWidget` (tổng ca, tổng công X, tổng giờ làm, tổng giờ chờ kho, tổng báo sai km).
   - `GoogleMapTracking`: bổ sung hàng thẻ `GoogleMapStatsOverview` (xe đang chạy, xe dừng, mất tín hiệu GPS `> 15` phút, tổng chuyến đang chạy), danh sách tìm/lọc xe bên cạnh bản đồ và popup chi tiết xe/chuyến.
4. **Đồng thời & toàn vẹn:**
   - Sửa định mức kỳ km (`editKmLimitAction`) và nhập km đầu kỳ (`importStartKmAction`) khóa hàng `vehicle_km_cycles` bằng `lock_for_update()` để tránh ghi đè lẫn nhau khi hai kế toán thao tác cùng lúc.

## Rust interface

```rust
// --- src/admin/pages/dashboard.rs ---

/// Bộ lọc kỳ hiển thị trên Trang tổng quan, quy đổi ranh giới ngày theo giờ Việt Nam.
pub struct DashboardPeriodFilter {
    pub preset: DashboardPeriodPreset,
    pub from_date: Option<String>,
    pub to_date: Option<String>,
}

/// Các mốc kỳ chọn nhanh giống `period-select` của `tms-asgt`.
pub enum DashboardPeriodPreset {
    ThisMonth,
    LastMonth,
    ThisQuarter,
    ThisYear,
    Custom,
}

// --- src/actions/km_cycles.rs ---

/// Cập nhật định mức km và đơn giá vượt cho một kỳ km xe, đồng thời tính lại tiền vượt định mức.
pub async fn update_cycle_limit(
    cycle_id: u64,
    km_limit: Decimal,
    over_fee_per_km: Decimal,
    actor: &User,
) -> laravel::Result<VehicleKmCycle>;

// --- src/admin/pages/google_map_tracking.rs ---

/// Thống kê nhanh hiển thị trên hàng thẻ `GoogleMapStatsOverview`.
pub struct GoogleMapStats {
    pub moving_vehicles: usize,
    pub stopped_vehicles: usize,
    pub stale_gps_vehicles: usize,
    pub active_trips: usize,
}
```
