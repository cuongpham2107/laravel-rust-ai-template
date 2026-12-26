# Spec Delta

## ADDED Requirements

### Requirement: 5 dòng tổng ca ngày/đêm và cờ lệch ca theo shift_type trên Bảng chấm công tài xế
Trang `/admin/driver-timesheet-report` SHALL tính `5` dòng tổng theo từng ngày (`Tổng X`, `Tổng X/2`, `Tổng Y/2`, `Tổng làm ca ngày`, `Tổng làm ca đêm`) và gắn cờ `is_mismatch` khi ca tính theo giờ làm thực tế khác với `shift_type` tài xế đã chọn.

#### Scenario: Tài xế chọn ca ngày nhưng làm đủ khung ca đêm được gắn cờ lệch ca
- **WHEN** ca trực có `shift_type = day` nhưng chỉ đạt `>= 6` giờ trong khung đêm `20:00–08:00`
- **THEN** dòng chấm công gắn cờ `is_mismatch = true` và được cộng vào `Tổng làm ca đêm`

### Requirement: Bảng dữ liệu chấm vào-ra tương tác và sheet Excel thứ 2
Trang `/admin/driver-timesheet-report` SHALL hiển thị bảng `Dữ liệu chấm vào-ra` lọc theo ô chấm công đang chọn và xuất workbook `.xlsx` gồm `2` sheet (`Bảng chấm công` và `Dữ liệu chấm vào-ra`).

#### Scenario: Xuất Excel bảng chấm công có đủ 2 sheet
- **WHEN** kế toán xuất tệp Excel bảng chấm công tháng
- **THEN** tệp `.xlsx` chứa đủ sheet `Bảng chấm công` và sheet `Dữ liệu chấm vào-ra`
