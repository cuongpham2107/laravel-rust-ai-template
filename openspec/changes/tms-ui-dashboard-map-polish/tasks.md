## 1. Sửa widget doanh thu & đội xe trên Dashboard

- [x] 1.1 Cập nhật test trong `tests/dashboard_reports_parity.rs` kiểm tra tổng doanh thu đọc từ `trip_charges.total` khi chưa chốt `trip_settlements` và các chỉ số `Xe công ty sẵn sàng`, `Tài xế trong ca`
- [x] 1.2 Cập nhật `src/admin/widgets/` và `src/admin/pages/dashboard.rs` để tính đúng doanh thu cước từ `trip_charges`, biểu đồ doanh thu theo tháng/ngày và chỉ số đội xe công ty / tài xế trong ca

## 2. Bản đồ Leaflet tương tác tại /admin/google-map-tracking

- [x] 2.1 Cập nhật test trong `tests/admin_and_public_maps.rs` và `tests/dashboard_reports_parity.rs` cho bộ lọc mặc định `ownership = 'company'` và 5 thẻ thống kê đội xe
- [x] 2.2 Cập nhật `src/admin/mod.rs` (CSP `Directive::ImgSrc` cho tile OSM/Google), `src/admin/pages/google_map_tracking.rs`, `resources/css/halogen/theme.css` (`leaflet.css`) và viết lại `resources/js/pages/Admin/GoogleMapTracking.tsx` dùng Leaflet với marker màu, danh sách xe checkbox, popup chi tiết và chú giải
- [x] 2.3 Chạy `npm run build`, `npm run check`, `npm run types:check`, `cargo fmt`, `cargo clippy --all-targets -- -D warnings` và test liên quan
