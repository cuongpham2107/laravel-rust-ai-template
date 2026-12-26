# dashboard-and-reports-parity-ui Specification

## Purpose

Đảm bảo Trang tổng quan (`AdminDashboard`) có đầy đủ bộ lọc kỳ và các widget KPI/biểu đồ vận hành & cước theo `tms-asgt`, đồng thời 5 trang báo cáo và trang `GoogleMapTracking` có đủ các modal hành động và thẻ tổng quan như bản FilamentPHP cũ.

## Requirements

### Requirement: Trang tổng quan có bộ lọc kỳ và đầy đủ widget vận hành cùng cước phân quyền chặt
Hệ thống SHALL bổ sung bộ lọc kỳ theo giờ Việt Nam (`tháng này`, `tháng trước`, `quý này`, `năm nay`, `tùy chọn`) trên `AdminDashboard` và hiển thị đủ 13 widget vận hành cùng 4 widget cước (`BillingOverviewStatsWidget`, `ExternalRevenueChartWidget`, `VehicleKmOverCostTrendChartWidget`, `TopCustomerBillingWidget`) theo `Dashboard.php` của `tms-asgt`.

#### Scenario: Đổi bộ lọc kỳ lúc 01:00 đầu tháng giờ Việt Nam cập nhật số liệu đồng bộ
- **WHEN** quản trị viên mở `/admin` lúc `2026-12-01 01:00+07:00` rồi chuyển kỳ lọc giữa `Tháng này` (`12/2026`) và `Tháng trước` (`11/2026`)
- **THEN** các widget KPI và biểu đồ tính đúng ranh giới tháng theo `Asia/Ho_Chi_Minh` và đổi số liệu tương ứng với kỳ đã chọn

#### Scenario: Vai trò không có quyền Cước vận chuyển không thấy 4 widget doanh thu/cước
- **WHEN** điều phối viên không có quyền `Cước vận chuyển` tải `/admin`
- **THEN** toàn bộ `4` widget cước (`BillingOverviewStatsWidget`, `ExternalRevenueChartWidget`, `VehicleKmOverCostTrendChartWidget`, `TopCustomerBillingWidget`) đều bị ẩn khỏi phản hồi

### Requirement: Đầy đủ modal và thẻ tổng quan trên 5 trang báo cáo và GoogleMapTracking
Hệ thống SHALL bổ sung các tương tác còn thiếu theo `tms-asgt`: modal xem dòng thời gian chuyến (`openTripTimeline`) trên `DriverMonthlyKmReport`, modal sửa định mức (`editKmLimitAction`) và nhập km đầu kỳ (`importStartKmAction`) trên `VehicleKmCycleReport`, hàng thẻ tổng hợp `DriverDutySummaryWidget` trên `DriverDutyReport`, cùng hàng thẻ `GoogleMapStatsOverview` và bộ lọc danh sách xe trên `GoogleMapTracking`.

#### Scenario: Sửa định mức km kỳ và xem timeline chuyến ngay trong modal báo cáo
- **WHEN** quản lý mở `/admin/vehicle-km-cycle-reports`, bấm `Sửa định mức` đổi giới hạn từ `4000` km sang `4500` km, và mở `/admin/driver-monthly-km-reports` bấm vào một chuyến để mở modal dòng thời gian
- **THEN** định mức kỳ được cập nhật và tính lại tiền vượt định mức ngay lập tức, đồng thời modal timeline hiển thị đủ các mốc và số km của chuyến

#### Scenario: GoogleMapTracking hiển thị thẻ tổng quan chính xác trạng thái đội xe
- **WHEN** hệ thống có `1` xe đang chạy GPS mới và `1` xe có tín hiệu GPS cũ `25` phút, điều phối mở `/admin/google-map-tracking`
- **THEN** `GoogleMapStatsOverview` hiển thị đúng `1` xe đang chạy và `1` xe mất tín hiệu GPS (`> 15` phút)

#### Scenario: Người không có quyền không được sửa định mức km kỳ hoặc mở bản đồ trực tiếp
- **WHEN** tài khoản không có quyền tương ứng gửi yêu cầu `editKmLimitAction` hoặc mở `/admin/google-map-tracking`
- **THEN** hệ thống trả về mã `403`
