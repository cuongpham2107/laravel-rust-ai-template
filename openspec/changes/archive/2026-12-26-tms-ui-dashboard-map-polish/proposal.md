# Proposal

## Why

Trên dữ liệu thật ngày `25/12/2026`, Dashboard (`/admin`) đang báo sai `Doanh thu tháng này = 0` và `Doanh thu theo ngày = Chưa có dữ liệu` vì chỉ đếm `trip_settlements` thay vì tổng `trip_charges.total` (`434.8 triệu đ`), đồng thời thiếu chỉ số đội xe công ty sẵn sàng (`34/74`) và tài xế đang trong ca (`52/112`). Trang `/admin/google-map-tracking` không hiển thị bản đồ do phụ thuộc Google Maps API key (rỗng) và đếm lẫn 884 xe thuê ngoài vào tổng đội xe công ty.

## What Changes

- Sửa các widget doanh thu và biểu đồ trên Dashboard (`src/admin/widgets/`) đọc doanh thu tạm tính từ `trip_charges.total` (loại trừ đơn hủy), bổ sung số đơn thiếu giá/tải trọng, số đơn chưa khoá/đã khoá bảng kê, biểu đồ cột so sánh cước hàng ngoài theo 3 tháng gần nhất, và bổ sung chỉ số `Xe công ty sẵn sàng X/Y` + `Tài xế trong ca X/Y` trong `OperationalStatsWidget`.
- Chuyển `/admin/google-map-tracking` sang **Leaflet** (dùng tile Google/OpenStreetMap miễn phí không cần API key), cấu hình CSP `Directive::ImgSrc` trên `Panel` để cho phép tải tile bản đồ, lọc mặc định theo đội xe công ty (`ownership = 'company'`, kèm công tắc xem xe thuê ngoài), hiển thị đủ 5 thẻ KPI gọn 1 hàng, danh sách xe bên trái kèm checkbox/badge trạng thái/SĐT lái xe/mã chuyến, cụm marker màu và thanh chú giải.

## Capabilities

### New Capabilities

### Modified Capabilities
- `dashboard-and-reports-parity-ui`: Cập nhật yêu cầu tính doanh thu tạm tính từ `trip_charges`, hiển thị `Xe công ty sẵn sàng` / `Tài xế trong ca` trên Dashboard và hiển thị bản đồ Leaflet tương tác (không cần API key) lọc đúng đội xe công ty tại `/admin/google-map-tracking`.

## Impact

- `src/admin/mod.rs` (CSP `ImgSrc` cho tile bản đồ), `src/admin/widgets/`, `src/admin/pages/google_map_tracking.rs`, `resources/js/pages/Admin/GoogleMapTracking.tsx`, `resources/css/halogen/theme.css` (import `leaflet/dist/leaflet.css`), `tests/dashboard_reports_parity.rs`, `tests/admin_and_public_maps.rs`.
