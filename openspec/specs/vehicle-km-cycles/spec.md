# vehicle-km-cycles Specification

## Purpose

Quy định cách xác định kỳ km hàng tháng theo mốc 12:00 ngày 23 giờ Việt Nam, tự động chốt kỳ cũ và mở kỳ mới, tính tiền vượt định mức và bảo vệ số km đầu kỳ đã kế toán xác nhận.

## Requirements

### Requirement: Kỳ km tính từ 12:00 ngày 23 đến 12:00 ngày 23 tháng sau
Mốc bắt đầu kỳ km SHALL tính theo giờ Việt Nam (`Asia/Ho_Chi_Minh`): từ `12:00` ngày 23 trở đi thuộc kỳ bắt đầu ngày 23 tháng đó; trước `12:00` ngày 23 (gồm cả khung `00:00 – 07:00` ngày 23) thuộc kỳ bắt đầu ngày 23 tháng trước.

#### Scenario: Thời điểm lúc 01:00 sáng ngày 23 giờ Việt Nam
- **WHEN** xác định kỳ km cho thời điểm `2026-12-23T01:00:00+07:00`
- **THEN** kỳ km bắt đầu từ `2026-11-23T12:00:00+07:00` đến `2026-12-23T12:00:00+07:00`

#### Scenario: Thời điểm đúng 12:00 trưa ngày 23 giờ Việt Nam
- **WHEN** xác định kỳ km cho thời điểm `2026-12-23T12:00:00+07:00`
- **THEN** kỳ km bắt đầu từ `2026-12-23T12:00:00+07:00` đến `2027-01-23T12:00:00+07:00`

### Requirement: Chốt kỳ cũ, mở kỳ mới và tính tiền vượt định mức
Khi ghi nhận chốt kỳ cho một xe ở `end_km`, hệ thống SHALL đóng kỳ đang mở (`end_km`, `km_run = end_km - start_km`), tính `over_km = max(0, km_run - km_limit)` và `over_fee = over_km * over_fee_per_km` (mặc định định mức `3.000 km`, đơn giá `10.000 đ/km` từ cấu hình) nếu chủ xe có `tracks_km_over = true` (ngược lại `over_km = 0, over_fee = 0`), rồi mở kỳ kế tiếp với `start_km = end_km`. Kỳ có `start_km_confirmed_at` đã được kế toán xác nhận MUST NOT bị tự động ghi đè `start_km`.

#### Scenario: Xe ASGT chạy vượt định mức 3.000 km
- **GIVEN** xe thuộc chủ xe có `tracks_km_over = true`, `km_limit = 3.000`, đơn giá vượt 10.000 đ/km, kỳ mở từ `start_km = 100.000`
- **WHEN** chốt kỳ ở `end_km = 103.250`
- **THEN** kỳ cũ đóng với `km_run = 3.250`, `over_km = 250`, `over_fee = 2.500.000` đ, và kỳ mới mở với `start_km = 103.250`

#### Scenario: Xe thuộc chủ không theo dõi vượt km
- **GIVEN** xe thuộc chủ xe có `tracks_km_over = false`, chạy 4.000 km trong kỳ
- **WHEN** chốt kỳ
- **THEN** `km_run = 4.000`, `over_km = 0` và `over_fee = 0`

#### Scenario: Không tự ghi đè km đầu kỳ đã kế toán xác nhận
- **GIVEN** kỳ tháng 12 đã có `start_km = 103.200` và `start_km_confirmed_at` không rỗng
- **WHEN** hệ thống tự động chạy lại chốt kỳ tháng 11 ở `103.250`
- **THEN** `start_km` của kỳ tháng 12 vẫn giữ nguyên `103.200`

#### Scenario: Hai tiến trình cùng chốt một kỳ km của cùng xe
- **GIVEN** xe đang có một kỳ mở từ 23/11
- **WHEN** hai lệnh chốt kỳ ngày 23/12 chạy cùng lúc
- **THEN** chỉ một lần chốt mở đúng một kỳ mới cho 23/12 nhờ khóa dòng và `vehicle_km_cycles_one_open_unique`

### Requirement: Lọc danh sách Chốt KM Over theo đúng cặp tháng/năm đã chọn
Trang `/admin/vehicle-km-cycle-report` SHALL lọc các bản ghi `VehicleKmCycle` theo đúng kỳ `(year, month)` người dùng chọn (tính theo `Asia/Ho_Chi_Minh`) và tự đồng bộ cặp `(year, month)` đó vào biểu mẫu import KM đầu kỳ trên giao diện.

#### Scenario: Chọn tháng 11/2026 trên trang Chốt KM Over không trả về chu kỳ tháng 12/2026
- **WHEN** kế toán mở `/admin/vehicle-km-cycle-report?year=2026&month=11` khi DB có chu kỳ cho cả tháng `11/2026` và tháng `12/2026`
- **THEN** danh sách chỉ trả về các chu kỳ thuộc tháng `11/2026` và modal import mặc định chọn `year = 2026`, `month = 11`
