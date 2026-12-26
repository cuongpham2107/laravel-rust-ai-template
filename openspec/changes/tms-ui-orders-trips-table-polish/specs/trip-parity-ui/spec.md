# Spec Delta

## ADDED Requirements

### Requirement: Đầy đủ cột vận hành, tuyến đường, KM, đảo lái, báo sai km và GPS trên /admin/trips
Bảng `/admin/trips` SHALL hiển thị đầy đủ các cột vận hành tương đương `tms-asgt`: `Giờ gửi lệnh` (`sent_at`), `BSX` (biển số kèm loại/tải trọng), `Trạng thái` (badge có màu), `Điểm đi`, `Điểm đến`, `Đơn hàng` (mã đơn hoặc nhãn `BDSC`), `Lái xe`, `Đảo lái` (badge `Có` khi có từ `2` chặng trở lên), `KM` (tổng km từ `trip_legs`), `Báo sai Km` (badge cảnh báo khi có báo cáo `pending`), `Tốc độ` và `Vị trí GPS` (từ `vehicle_positions` cho chuyến chưa hoàn thành).

#### Scenario: Mở danh sách chuyến xe có chuyến chở hàng, chuyến đảo lái và chuyến báo sai km
- **WHEN** điều phối viên mở `/admin/trips` có chuyến chở hàng `2` chặng có báo sai km `pending` và xe đang có tọa độ GPS với tốc độ `35.5 km/h`
- **THEN** bảng hiển thị đầy đủ `Giờ gửi lệnh`, `BSX`, badge màu `Trạng thái`, `Điểm đi`, `Điểm đến`, badge `Đảo lái = Có`, tổng `KM`, badge `Báo sai Km` và `35.5 km/h`

#### Scenario: Chuyến đã hoàn thành không hiển thị tốc độ GPS thời gian thực
- **WHEN** điều phối viên xem dòng chuyến có trạng thái `completed`
- **THEN** cột `Tốc độ` và `Vị trí GPS` hiển thị `—` thay vì dữ liệu GPS thời gian thực hiện tại của xe
