# Proposal

## Why

Bảng quản trị `/admin` hiện chỉ nạp stylesheet mặc định đóng gói sẵn của Halogen (`/vendor/halogen-react/app.css`) nên toàn bộ class Tailwind của 10 trang custom React bị thiếu, khiến nút bấm thành chữ trơn, bộ lọc bị xếp dọc và bảng bị co nhỏ giữa màn hình. Đồng thời Panel chưa áp dụng bộ nhận diện thương hiệu TMS - ASGT (logo, màu chủ đạo xanh `#008fd5`, sidebar xanh navy `#0f1623`, header bảng navy `#1e3a5f`, khung nội dung toàn chiều rộng `Width::Full`, mật độ gọn `Density::Compact`) và các modal tạo/sửa đơn hàng, chuyến xe vẫn xếp 1 cột hẹp phải cuộn dài.

## What Changes

- Tạo nguồn theme Tailwind cho Halogen tại `resources/css/halogen/theme.css`, biên dịch chung `@halogenhq/react/app.css` với toàn bộ class Tailwind của `resources/js/pages/Admin/` và `resources/js/components/` ra `public/halogen-theme/theme.css` thông qua `vite.halogen-theme.config.ts` và script `npm run build:halogen`.
- Áp dụng bộ nhận diện TMS - ASGT cho `Panel` trong `src/admin/mod.rs`: `brand_name("TMS - ASGT")`, `brand_logo("/images/ASG.png")`, `colors(Colors::new().primary("#008fd5"))`, `theme("/halogen-theme/theme.css")`, `max_content_width(Width::Full)`, `density(Density::Compact)`.
- Nâng cấp bố cục modal và form trong `OrderResource` và `TripResource` lên modal rộng (`Width::FiveExtraLarge` / `Width::FourExtraLarge`) với lưới 2 cột (`columns(2)`) để giảm cuộn dọc và đồng bộ màu nút tạo đơn hàng ngoài (`Success`) và tạo nhiều đơn (`Gray`) như `tms-asgt`.
- Mở rộng toàn chiều rộng (`w-full`) cho các trang báo cáo, lịch ca, bản đồ và dòng thời gian (`DriverDutyReport`, `DriverMonthlyKmReport`, `DriverTimesheetReport`, `VehicleKmReport`, `VehicleKmCycleReport`, `DriverShiftCalendar`, `GoogleMapTracking`, `TripTimeline`) cùng thanh lọc `ReportFilters` dạng thẻ và header bảng navy thống nhất.

## Capabilities

### New Capabilities

### Modified Capabilities
- `halogen-panel-shell`: Bổ sung yêu cầu biên dịch theme Tailwind tích hợp cho Panel Halogen + trang custom, nhận diện thương hiệu TMS - ASGT (`Width::Full`, `Density::Compact`, sidebar navy, màu chủ đạo `#008fd5`, header bảng `#1e3a5f`) và bố cục lưới nhiều cột cho modal tạo/sửa đơn hàng và chuyến xe.

## Impact

- Backend/Admin: `src/admin/mod.rs`, `src/admin/resources/orders.rs`, `src/admin/resources/trips.rs`.
- Frontend/Theme & Build: `resources/css/halogen/theme.css`, `vite.halogen-theme.config.ts`, `package.json`, `public/images/ASG.png`, `public/halogen-theme/theme.css`, `resources/js/components/ReportFilters.tsx`, 8 trang dưới `resources/js/pages/Admin/`.
- Không thay đổi schema cơ sở dữ liệu hay logic nghiệp vụ.
