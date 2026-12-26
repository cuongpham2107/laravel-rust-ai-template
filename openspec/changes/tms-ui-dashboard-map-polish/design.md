# Design

## Context

Xem `proposal.md`. `leaflet` và `@types/leaflet` đã được cài vào `package.json`. Halogen hỗ trợ `.content_security_policy(Directive::ImgSrc, [...])` trên `Panel` để cho phép trình duyệt tải ảnh tile từ OpenStreetMap / Google Maps tiles mà không vi phạm CSP mặc định.

## Goals / Non-Goals

**Goals:**
- Dashboard phản ánh đúng doanh thu `trip_charges.total`, trạng thái khoá/chưa khoá bảng kê, đội xe công ty sẵn sàng và tài xế đang trực ca.
- `GoogleMapTracking.tsx` vẽ bản đồ thật bằng Leaflet + marker màu theo trạng thái xe + popup chi tiết xe/tài xế/chuyến + polyline lộ trình khi chọn xe.

**Non-Goals:**
- Không đổi quyền hay URL `/admin/google-map-tracking`.

## Rust interface

```rust
// Props trang bản đồ theo dõi bổ sung thống kê 5 trạng thái đội xe công ty và bộ lọc ownership.
#[derive(Serialize)]
pub struct GoogleMapTrackingProps { /* summary_5_cards, fleet_scope, vehicles, routes */ }
```

## Risks / Trade-offs

- [Import `leaflet/dist/leaflet.css` cần xuất hiện trong `theme.css`] → Thêm `@import 'leaflet/dist/leaflet.css';` sau `@import '@halogenhq/react/app.css';` trong `resources/css/halogen/theme.css` và chạy `npm run build:halogen`.
- [SSR/headless test không có `window`] → Khởi tạo `L.map(...)` bên trong `useEffect` (client-only) và kiểm tra cleanup `map.remove()` khi unmount.
