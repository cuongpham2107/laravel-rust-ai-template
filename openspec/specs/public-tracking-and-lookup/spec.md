# public-tracking-and-lookup Specification

## Purpose

Quy định API tra cứu xe công khai cho hệ thống ngoài (Kakao bot) và dịch vụ dựng dữ liệu bản đồ theo dõi chuyến công khai cho khách hàng, chỉ trả thông tin an toàn và cảnh báo khi GPS quá hạn 15 phút.

## Requirements

### Requirement: Tra cứu xe công khai cho hệ thống ngoài (Kakao bot)
Hệ thống SHALL chuẩn hóa từ khóa biển số (bỏ khoảng trắng, gạch ngang, dấu chấm, không phân biệt hoa thường), trả tối đa 10 xe đang hoạt động kèm tên lái xe đang chạy, trạng thái chuyến hiện tại và tọa độ GPS từ `vehicle_positions`. Nếu `recorded_at` cách hiện tại quá `15 phút`, trạng thái GPS MUST đánh dấu là cũ (`is_stale = true`). Kết quả MUST NOT chứa thông tin nhạy cảm (email, mật khẩu, giá cước, dữ liệu khách khác).

#### Scenario: Tra cứu biển số và cảnh báo GPS cũ sau 15 phút
- **GIVEN** xe `29H-191.94` có bản ghi `vehicle_positions` ghi nhận cách hiện tại 20 phút
- **WHEN** hệ thống ngoài tra cứu với từ khóa `"29h19194"`
- **THEN** trả về thông tin xe `29H-191.94` với `is_stale = true` và không chứa trường giá cước hay mật khẩu

#### Scenario: Giới hạn tối đa 10 kết quả khi từ khóa ngắn
- **GIVEN** có 15 xe mang đầu biển số `29C`
- **WHEN** tra cứu với từ khóa `"29C"`
- **THEN** kết quả trả về tối đa 10 xe

### Requirement: Dựng dữ liệu bản đồ theo dõi chuyến công khai cho khách hàng
Dịch vụ bản đồ công khai SHALL trả về thông tin hành trình của một chuyến gồm các điểm lấy/trả, tọa độ hiện tại của xe (hoặc tâm mặc định Hà Nội `21.0285, 105.8542` khi chưa có GPS), cờ GPS cũ (`> 15 phút`) và cờ `is_finished` (`true` khi chuyến đã `completed` hoặc `cancelled`). Khi `is_finished = true`, dịch vụ MUST NOT trả tọa độ hiện tại đang chạy của xe trên chuyến khác sau đó.

#### Scenario: Chuyến đã hoàn thành không lộ vị trí hiện tại của xe
- **GIVEN** chuyến của khách đã ở bước `completed` và xe hiện đang chạy chuyến khác cho khách khác
- **WHEN** khách mở trang theo dõi chuyến cũ
- **THEN** `is_finished = true` và vị trí trực tiếp hiện tại của xe không được trả về

#### Scenario: Chuyến đang chạy chưa có dữ liệu GPS
- **GIVEN** chuyến đang ở bước `delivering` nhưng xe chưa có dòng trong `vehicle_positions`
- **WHEN** dựng dữ liệu bản đồ
- **THEN** tâm bản đồ mặc định là Hà Nội (`21.0285, 105.8542`) và không báo lỗi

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
