# Spec Delta

## ADDED Requirements

### Requirement: Timeline hành trình từng đơn hàng an toàn cho khách hàng trên trang theo dõi công khai
Trang `/theo-doi/{trip}` và endpoint `/theo-doi/{trip}/vi-tri` SHALL trả về timeline từng đơn hàng (xếp theo `planned_loading_at`, gồm các mốc `arrived_pickup`, `left_pickup`, `arrived_delivery`, `completed`, `cancelled` theo `Asia/Ho_Chi_Minh`) và nhãn giai đoạn hiện tại. Dữ liệu MUST KHÔNG lộ mốc nội bộ (`driver_swap`/`end`), số km, SĐT lái xe hay cước.

#### Scenario: Khách hàng mở link theo dõi khi chuyến có mốc nội bộ và cước
- **WHEN** khách hàng mở `/theo-doi/{trip}` của chuyến có mốc `arrived_pickup`, mốc nội bộ `driver_swap` và dữ liệu `trip_charges`
- **THEN** response chỉ trả các mốc khách hàng được xem, không chứa `driver_swap`, số km, SĐT lái xe hay giá cước

### Requirement: Bộ đếm thời gian chờ trực tiếp trên trang theo dõi công khai
Endpoint `/theo-doi/{trip}` và `/theo-doi/{trip}/vi-tri` SHALL trả về trường `active_wait` (`Đang chờ đóng hàng` khi đã `arrived_pickup` chưa `left_pickup`, hoặc `Đang chờ hạ hàng` khi đã `arrived_delivery` chưa `completed`) kèm mốc bắt đầu để giao diện đếm trực tiếp mỗi giây.

#### Scenario: Đơn nhiều điểm giao hiển thị đúng bộ đếm chờ hạ hàng tại điểm đang dừng
- **WHEN** đơn có `2` điểm giao trong đó điểm `1` đã `completed` và điểm `2` đang ở `arrived_delivery`
- **THEN** `active_wait` chỉ vào `Đang chờ hạ hàng` tại điểm `2` và tự đồng bộ khi poll `/theo-doi/{trip}/vi-tri`
