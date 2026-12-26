# excel-exports Specification

## Purpose

Quy định năm luồng xuất file Excel (tổng hợp chuyến, chạy lô nền, báo cáo km tháng lái xe, bảng công tháng và bảng đơn giản) sao cho con số khớp hoàn toàn với báo cáo trên hệ thống.

## Requirements

### Requirement: Xuất Excel bảng tổng hợp chuyến và chạy lô nền
Hệ thống SHALL xuất file `.xlsx` tổng hợp chuyến gồm đầy đủ cột thời gian đóng hàng, di chuyển định mức, chờ vào kho, hạ hàng (từ `TravelTimeFormula`), km có hàng/không hàng (từ `trip_legs`) và chi tiết phút chờ cắt theo chặng (bỏ khoảng trống đảo lái). Với kỳ xuất lớn vượt ngưỡng cấu hình, hệ thống SHALL chia lô và chạy qua job batch nền (`BuildTripExcelChunkJob` → `FinalizeTripExcelExportJob`), ghép thành một file duy nhất.

#### Scenario: Xuất tổng hợp chuyến có đảo lái qua đêm
- **GIVEN** chuyến có anh Thảo cầm chặng 1 (417 phút chờ) và anh Nam cầm chặng 2 (344 phút chờ), khoảng trống 175 phút không người
- **WHEN** xuất Excel bảng tổng hợp chuyến
- **THEN** file `.xlsx` ghi tổng chờ đúng theo công thức và chi tiết chia từng lái xe bỏ khoảng trống 175 phút

#### Scenario: Xuất lô nền với nhiều chuyến
- **GIVEN** có 250 chuyến cần xuất với kích thước lô 100 chuyến
- **WHEN** chạy xuất lô nền
- **THEN** hệ thống tạo 3 lô con và ghép thành 1 file `.xlsx` hoàn chỉnh đủ 250 dòng dữ liệu

### Requirement: Xuất Excel báo cáo km tháng lái xe, bảng công tháng và bảng đơn giản
Hệ thống SHALL xuất được file `.xlsx` cho báo cáo km tháng theo lái xe (hỗ trợ chạy job nền), bảng công tháng (đúng ký hiệu `X`, `X/2`, `Y/2`, dấu `!` cho ngày thiếu giờ và dòng tổng công), và bộ xuất bảng đơn giản nhận danh sách tiêu đề + dòng dữ liệu.

#### Scenario: Xuất bảng công tháng khớp số liệu tổng hợp
- **GIVEN** bảng công tháng 10/2026 có anh A đạt 1 công `X` và 1 ngày thiếu giờ
- **WHEN** xuất Excel bảng công tháng
- **THEN** file `.xlsx` có ô `"X"`, ô `"!"` và cột tổng công là `1`
