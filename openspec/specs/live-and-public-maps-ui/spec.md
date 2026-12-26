# live-and-public-maps-ui Specification

## Purpose

Quy định màn hình theo dõi đội xe trực tiếp (`GoogleMapTracking`) và hai trang bản đồ công khai cho khách hàng (`/theo-doi/{trip}`, `/vi-tri-xe/{vehicle}`) sử dụng Google Maps.

## Requirements

### Requirement: Trang quản trị theo dõi đội xe trực tiếp (`GoogleMapTracking`)
Trang `GoogleMapTracking` SHALL hiển thị tổng quan trạng thái đội xe (`GoogleMapStatsOverview`) và bản đồ Google Maps (`VehicleTrackingMap`) đọc vị trí từ `vehicle_positions`, phân biệt xe đang chạy / đang đỗ / GPS cũ (`> 15 phút`), hỗ trợ làm mới vị trí định kỳ và vẽ tuyến đường OSRM khi chọn một chuyến đang chạy. Người dùng không có quyền xem vận hành MUST bị từ chối (403).

#### Scenario: Hiển thị đội xe với cảnh báo GPS cũ trên bản đồ quản trị
- **GIVEN** xe 1 có tọa độ cập nhật cách đây 2 phút và xe 2 cập nhật cách đây 25 phút
- **WHEN** điều hành mở trang `GoogleMapTracking`
- **THEN** dữ liệu trả về 2 xe trên bản đồ, xe 1 ở trạng thái trực tuyến và xe 2 gắn cờ `is_stale = true`

### Requirement: Hai trang bản đồ công khai cho khách hàng không lộ dữ liệu chuyến khác
`GET /theo-doi/{trip}` và `GET /vi-tri-xe/{vehicle}` (bảo vệ bằng `ValidateTrackingSignature`, không yêu cầu đăng nhập) SHALL render trang Inertia React dùng Google Maps hiển thị lộ trình điểm lấy/trả và tự động gọi endpoint `/vi-tri` cập nhật vị trí xe. Khi chuyến đã `completed` hoặc `cancelled`, trang `/theo-doi/{trip}` MUST hiện trạng thái hoàn thành và không gọi hoặc hiển thị vị trí hiện tại của xe trên chuyến khác.

#### Scenario: Khách mở trang `/theo-doi/{trip}` của chuyến đã hoàn thành
- **GIVEN** link `/theo-doi/{trip}` còn hạn chữ ký cho một chuyến đã `completed`
- **WHEN** khách mở link trên trình duyệt (kể cả có tham số `zarsrc` từ Zalo)
- **THEN** trang trả 200, hiển thị trạng thái đã hoàn thành và `current_position` bằng `null`
