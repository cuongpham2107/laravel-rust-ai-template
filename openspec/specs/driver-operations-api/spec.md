# driver-operations-api Specification

## Purpose

Quy định toàn bộ endpoint vận hành `/api/driver/*` cho app điện thoại lái xe (ca, xe, đơn, chuyến, mốc, hoàn thành, báo sai km, tăng ca, địa điểm, OSRM), giữ tương thích ngược 100% tên trạng thái và định dạng JSON với app hiện tại.

## Requirements

### Requirement: Tương thích ngược đường dẫn và tên trạng thái cũ trên JSON
Tất cả endpoint `/api/driver/*` (ca, xe, địa điểm, đơn, chuyến, mốc, hoàn thành, báo sai km, tăng ca, OSRM) MUST giữ đúng đường dẫn và ánh xạ trạng thái mới sang tên trạng thái mà app hiện tại đang đọc (`handover` → `"driver_swap"`, suy ra `"arrived_pickup"` / `"arrived_delivery"` từ mốc hiện có, chuyến rỗng đang chạy → `"return_trip"`). Mọi thao tác ghi MUST gọi xuống các hàm nghiệp vụ Rust đã có, không chứa logic nghiệp vụ riêng trong handler.

#### Scenario: Trả tên trạng thái cũ cho chuyến đang chờ đổi lái và chuyến vừa đến điểm lấy
- **GIVEN** chuyến 1 đang ở `TripStatus::Handover` và chuyến 2 đang ở `TripStatus::Started` đã có mốc `arrived_pickup`
- **WHEN** app gọi `GET /api/driver/trips/{id}` cho từng chuyến
- **THEN** JSON trả về trạng thái lần lượt là `"driver_swap"` và `"arrived_pickup"`

#### Scenario: Ghi mốc kèm tải ảnh trên app
- **GIVEN** anh A đang có ca mở và được giao chuyến chờ chạy
- **WHEN** app gửi `POST /api/driver/trips/{trip}/checkpoints` dạng multipart gồm loại mốc `arrived_pickup`, km `10.020`, tọa độ GPS và 1 file ảnh
- **THEN** ảnh được lưu vào storage, geofence được ghi nhận, mốc được lưu qua `actions::checkpoints::record` và trả 200 với JSON tương thích app cũ

### Requirement: Cách ly dữ liệu giữa các lái xe và thống kê theo giờ Việt Nam
Lái xe chỉ được xem, ghi mốc, hoàn thành, báo sai km cho chuyến của chính mình và chỉ được xóa đăng ký tăng ca của chính mình; thao tác lên bản ghi của lái xe khác MUST trả 403 hoặc 404. Thống kê "hôm nay" và "tháng này" ở `GET /api/driver/orders/stats` và `GET /api/driver/trips/stats` MUST tính theo múi giờ `Asia/Ho_Chi_Minh`.

#### Scenario: Lái xe B gửi mốc cho chuyến của lái xe A
- **GIVEN** chuyến đang được giao cho anh A
- **WHEN** anh B dùng token của mình gọi `POST /api/driver/trips/{trip}/checkpoints` hoặc xóa đơn tăng ca của anh A
- **THEN** hệ thống từ chối (403) và dữ liệu không đổi

#### Scenario: Xem thống kê tháng này lúc 01:00 sáng ngày mùng 1 giờ Việt Nam
- **GIVEN** lúc `2026-12-01T01:00:00+07:00`, anh A có 1 chuyến hoàn thành lúc `00:30` ngày 01/12 và 1 chuyến ngày 30/11
- **WHEN** anh A gọi `GET /api/driver/trips/stats`
- **THEN** thống kê "hôm nay" và "tháng này" chỉ tính chuyến ngày 01/12 (1 chuyến), không gộp sang tháng 11
