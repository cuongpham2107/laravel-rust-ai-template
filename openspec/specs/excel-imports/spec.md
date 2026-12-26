# excel-imports Specification

## Purpose

Quy định sáu luồng nhập dữ liệu từ file Excel với kiểm tra hợp lệ từng dòng, báo rõ dòng lỗi, và tự động tính lại kỳ km, cước hoặc giờ chờ sau khi lưu thành công.

## Requirements

### Requirement: Nhập Excel giấy tờ xe và cân kiện đơn hàng
Hệ thống SHALL đọc file `.xlsx` theo tên cột tiêu đề (không phụ thuộc vị trí cột) để: (1) nhập giấy tờ xe theo biển số (thêm bản ghi lịch sử mới, không ghi đè giấy cũ), và (2) cập nhật `total_packages` (PCS) và `total_weight` (GW) cho đơn hàng theo `order_code`. Dòng thiếu biển số/mã đơn hoặc sai kiểu số MUST được báo lỗi theo số dòng mà không làm hỏng các dòng hợp lệ khác.

#### Scenario: Cập nhật PCS/GW cho đơn hợp lệ và báo lỗi dòng sai mã đơn
- **GIVEN** file Excel có dòng 2 mã `ASG-100` (12 kiện, 450 kg) và dòng 3 mã `ASG-KHONG-TON-TAI`
- **WHEN** chạy nhập cân kiện đơn hàng
- **THEN** đơn `ASG-100` được cập nhật 12 kiện và 450 kg; báo cáo trả về 1 thành công và 1 lỗi ở dòng 3

### Requirement: Nhập Excel chuyến đã hoàn thành bổ sung và km đầu kỳ kế toán chốt
Nhập chuyến hoàn thành bổ sung SHALL tạo đơn + chuyến `completed` + các mốc A/B/C/D + tính `trip_legs` trong một giao dịch cho mỗi dòng. Nhập km đầu kỳ kế toán chốt SHALL cập nhật `start_km` kèm `start_km_confirmed_at` cho kỳ tháng chọn, đồng thời cập nhật `end_km` và tính lại `km_run`, `over_km`, `over_fee` của kỳ liền trước.

#### Scenario: Nhập km đầu kỳ tháng 12 tự tính lại kỳ tháng 11
- **GIVEN** xe 29C-12345 (chủ xe `tracks_km_over = true`, định mức 3.000 km, đơn giá 10.000 đ/km) có kỳ tháng 11 từ `start_km = 100.000`
- **WHEN** kế toán nhập Excel km đầu kỳ tháng 12 là `103.400`
- **THEN** kỳ tháng 12 lưu `start_km = 103.400` có `start_km_confirmed_at`, và kỳ tháng 11 cập nhật `end_km = 103.400`, `km_run = 3.400`, `over_km = 400`, `over_fee = 4.000.000` đ

### Requirement: Nhập Excel bảng giá cước và định mức thời gian di chuyển
Nhập bảng giá cước SHALL chuẩn hóa `rate_type = "Chuẩn"` thành chuỗi rỗng `""` theo mục 6.3, kiểm tra không trùng ngày/khoảng tấn, và xếp job `RecalculateCustomerCharges` sau commit cho các khách bị ảnh hưởng. Nhập định mức tuyến SHALL cập nhật `route_travel_times` và xếp đúng một job `RecalculateWaitingAfterBenchmarkChange` sau commit.

#### Scenario: Nhập 20 dòng định mức tuyến chỉ xếp một job tính lại giờ chờ
- **GIVEN** file Excel có 20 cặp địa điểm định mức hợp lệ
- **WHEN** chạy nhập định mức tuyến
- **THEN** cả 20 dòng được lưu vào `route_travel_times` và chỉ có đúng một job `RecalculateWaitingAfterBenchmarkChange` được đẩy vào hàng đợi
