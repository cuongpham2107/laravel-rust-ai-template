# gps-geofence Specification

## Purpose

Quy định việc đồng bộ vị trí xe từ EUP mà không khóa bảng xe, kiểm tra bán kính kho và khoảng cách xe khi bấm mốc, và đối soát quãng đường thực tế giữa hai mốc qua OSRM.

## Requirements

### Requirement: Đồng bộ GPS EUP vào bảng vị trí tách riêng
Mỗi 30 giây, hệ thống SHALL lấy tọa độ xe mới nhất từ EUP và cập nhật vào `vehicle_positions` (không cập nhật bảng `vehicles`). Hệ thống SHALL ghi thêm dòng vào `vehicle_gps_logs` khi xe đã di chuyển ít nhất 30 mét so với vị trí trước đó. Khi EUP lỗi mạng hoặc quá thời gian chờ, hệ thống MUST giữ nguyên vị trí cũ và ghi log cảnh báo.

#### Scenario: Xe di chuyển 120 mét so với lần đồng bộ trước
- **GIVEN** xe 29C-12345 có vị trí cũ trong `vehicle_positions` cách vị trí mới từ EUP 120 mét
- **WHEN** tác vụ đồng bộ EUP chạy
- **THEN** `vehicle_positions` được cập nhật vị trí mới, một dòng mới được thêm vào `vehicle_gps_logs`, và `vehicles.updated_at` không đổi

#### Scenario: Xe đứng yên dưới 30 mét
- **GIVEN** tọa độ mới từ EUP chỉ cách vị trí cũ 12 mét
- **WHEN** tác vụ đồng bộ EUP chạy
- **THEN** `vehicle_positions` cập nhật `recorded_at` nhưng không thêm dòng mới vào `vehicle_gps_logs`

#### Scenario: EUP trả lỗi 503 hoặc hết thời gian chờ
- **WHEN** máy chủ EUP trả lỗi 503
- **THEN** tác vụ trả kết quả lỗi có kiểm soát, không làm mất dữ liệu vị trí cũ

### Requirement: Kiểm tra vị trí xe và địa điểm (geofence) khi bấm mốc
Khi ghi mốc (trừ `driver_swap`), hệ thống SHALL đo khoảng cách từ tọa độ điện thoại đến tọa độ EUP mới nhất của xe và đến địa điểm của mốc (hình tròn theo `geofence_radius_m` hoặc hình chữ nhật 4 biên), rồi trả kết quả `valid`, `out_of_range`, `unverified` (khi thiếu GPS) hoặc `skipped`. Khi bật chế độ chặn, kết quả `out_of_range` MUST từ chối lưu mốc.

#### Scenario: Lái xe bấm đến điểm lấy nằm trong bán kính kho
- **GIVEN** kho NCTS có bán kính `geofence_radius_m = 300` mét, điện thoại ở cách tâm kho 85 mét và cách xe EUP 15 mét
- **WHEN** kiểm tra geofence cho mốc `arrived_pickup`
- **THEN** `location_geo_status` là `valid` (85 m) và `vehicle_geo_status` là `valid` (15 m)

#### Scenario: Bấm mốc ngoài bán kính khi bật chế độ chặn
- **GIVEN** kho NCTS có bán kính 300 mét, chế độ chặn bật, điện thoại cách tâm kho 950 mét
- **WHEN** kiểm tra geofence
- **THEN** hệ thống trả `out_of_range` (950 m) và từ chối lưu mốc

#### Scenario: Bỏ qua kiểm tra cho mốc đổi lái
- **WHEN** kiểm tra geofence cho mốc `driver_swap`
- **THEN** hệ thống trả `skipped` và không chặn

### Requirement: Đối soát quãng đường giữa các mốc bằng OSRM
Hệ thống SHALL tính khoảng cách đường bộ giữa các cặp mốc liên tiếp qua OSRM (lưu cache 30 phút cho cùng cặp tọa độ) và so sánh với hiệu số đồng hồ km để phân loại `valid`, `warning`, `danger`, `no_gps` hoặc `no_data`. Khi OSRM không phản hồi, hệ thống SHALL dự phòng bằng công thức đường chim bay Haversine.

#### Scenario: Hai mốc có tọa độ hợp lệ và khớp quãng đường OSRM
- **GIVEN** mốc A và mốc B cách nhau 25 km theo OSRM và đồng hồ tăng 26 km
- **WHEN** đối soát chặng mốc
- **THEN** kết quả là `valid` và lần gọi thứ hai trong vòng 30 phút lấy từ cache không gọi lại OSRM

#### Scenario: OSRM gặp sự cố mạng
- **GIVEN** máy chủ OSRM trả lỗi 500
- **WHEN** đối soát chặng mốc
- **THEN** hệ thống dùng khoảng cách Haversine làm dự phòng và không trả lỗi 500
