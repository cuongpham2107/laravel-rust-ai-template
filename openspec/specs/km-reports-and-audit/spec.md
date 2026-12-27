# km-reports-and-audit Specification

## Purpose

Quy định báo cáo km tháng theo lái xe, báo cáo km theo xe (tính cả chuyến hủy để khớp hai báo cáo) và công cụ rà lỗi số km bất thường trong một khoảng thời gian.

## Requirements

### Requirement: Báo cáo km tháng theo lái xe
Báo cáo km theo lái xe SHALL lọc theo khoảng ngày tính theo giờ Việt Nam (`Asia/Ho_Chi_Minh`), cộng km trực tiếp từ `trip_legs` (mỗi km thuộc đúng một lái xe và một ca, bỏ qua xe thuê ngoài), đếm số chuyến và đánh dấu bất thường về thời gian hoàn thành (`< 5 phút` hoặc `> 720 phút`).

#### Scenario: Chuyến hoàn thành lúc 01:00 sáng ngày đầu tháng giờ Việt Nam
- **GIVEN** chuyến hoàn thành lúc `2026-12-01T01:00:00+07:00` (18:00 UTC ngày 30/11) dài 80 km
- **WHEN** chạy báo cáo km tháng 12/2026 (01/12 – 31/12) và tháng 11/2026
- **THEN** chuyến nằm trong báo cáo tháng 12/2026 (80 km) và không nằm trong tháng 11/2026

#### Scenario: Chuyến đảo lái có tổng km lái xe khớp tổng km chuyến
- **GIVEN** chuyến 100 km gồm chặng anh A 40 km (20 có hàng) và anh B 60 km (50 có hàng)
- **WHEN** chạy báo cáo km tháng theo lái xe
- **THEN** anh A ghi nhận 40 km (20 có hàng), anh B ghi nhận 60 km (50 có hàng), tổng đúng 100 km

### Requirement: Báo cáo km theo xe tính cả chuyến hủy
Báo cáo km theo xe SHALL tổng hợp km có hàng và không hàng theo từng xe từ `trip_legs`, bao gồm cả chuyến hoàn thành, chuyến hủy đã chạy, chuyến rỗng và chuyến bảo dưỡng, sao cho tổng km báo cáo xe khớp báo cáo lái xe.

#### Scenario: Xe có một chuyến hoàn thành và một chuyến hủy
- **GIVEN** xe 29C-12345 có 1 chuyến hoàn thành 150 km (100 có hàng) và 1 chuyến hủy đã chạy 40 km (30 có hàng)
- **WHEN** chạy báo cáo km theo xe
- **THEN** xe 29C-12345 có tổng 190 km gồm 130 km có hàng và 60 km không hàng

### Requirement: Công cụ rà lỗi nhập km bất thường
Công cụ rà lỗi SHALL quét các chuyến trong khoảng ngày và gắn cờ các bất thường: tổng chuyến `> 600 km` (nguy hiểm) hoặc `> 200 km` (cảnh báo), khe hở giữa hai chuyến liên tiếp của cùng xe `> 100 km`, tốc độ suy ra `> 110 km/h`, hoặc tăng `>= 30 km` trong vòng `<= 5 phút`, đồng thời chỉ rõ nguồn nhập (`staff` hay `driver`).

#### Scenario: Phát hiện khe hở giữa hai chuyến liên tiếp và tốc độ bất thường
- **GIVEN** chuyến 1 của xe 29C-12345 kết thúc ở 10.000 km lúc 08:00, chuyến 2 bắt đầu ở 10.150 km lúc 08:10 (lệch 150 km) và chạy thêm 40 km trong 4 phút
- **WHEN** chạy công cụ rà lỗi km
- **THEN** hệ thống báo cả lỗi khe hở `> 100 km` (150 km) và lỗi nhảy km trong `<= 5 phút`

### Requirement: Lọc biển số, phân trang bảng kê và xuất Excel 3 sheet qua queue trên Báo cáo KM lái xe
Trang `/admin/driver-monthly-km-report` SHALL:
1. Hỗ trợ lọc theo biển số xe (`plate`) và phân trang phía server cho danh sách bảng kê chuyến.
2. Nâng cấp file Excel xuất ra gồm 3 sheet: `1. Tổng hợp km`, `2. Bảng kê chuyến`, `3. Đánh giá lái xe`.
3. Cho phép đẩy tác vụ xuất Excel lớn vào `ExportDriverMonthlyKmExcelJob` và cung cấp trạng thái/đường dẫn tải xuống an toàn sau khi hoàn tất.

#### Scenario: Lọc theo biển số và xuất workbook 3 sheet
- **WHEN** quản lý lọc báo cáo KM lái xe theo biển số `29H-12345` và xuất Excel
- **THEN** kết quả chỉ gồm các chuyến của xe `29H-12345` và tệp `.xlsx` chứa đủ `3` sheet (`1. Tổng hợp km`, `2. Bảng kê chuyến`, `3. Đánh giá lái xe`)
