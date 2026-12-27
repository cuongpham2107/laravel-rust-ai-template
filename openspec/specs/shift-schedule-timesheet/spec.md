# shift-schedule-timesheet Specification

## Purpose

Quy định cách xác định ca chẵn/lẻ theo mốc 01/10/2026, quy trình đăng ký và duyệt tăng ca của lái xe, và tổng hợp bảng công tháng từ các ca đã phân loại.

## Requirements

### Requirement: Xác định ca chẵn và ca lẻ theo giờ Việt Nam
Ngày ca trực SHALL tính từ `08:00` đến `08:00` hôm sau theo giờ Việt Nam (`Asia/Ho_Chi_Minh`); trước `08:00` tính là ngày hôm trước. Mốc `01/10/2026` là **ca lẻ** (`WorkShift::Odd`); số ngày chênh lệch chẵn là ca lẻ, số ngày chênh lệch lẻ là ca chẵn (`WorkShift::Even`).

#### Scenario: Kiểm tra ngày mốc và lúc 01:30 sáng hôm sau
- **WHEN** kiểm tra ca trực lúc `2026-10-01T09:00:00+07:00`, `2026-10-02T01:30:00+07:00` và `2026-10-02T08:00:00+07:00`
- **THEN** hai thời điểm đầu đều là ca lẻ (`Odd` của ngày 01/10), thời điểm thứ ba là ca chẵn (`Even` của ngày 02/10)

### Requirement: Đăng ký và duyệt tăng ca
Lái xe SHALL đăng ký tăng ca cho chính mình (chặn trùng cùng lái xe, ngày và loại ca qua `overtime_registrations_once_unique`); lái xe khác MUST NOT đăng ký hộ hoặc tự duyệt đơn của mình. Điều hành SHALL duyệt (`confirmed`) hoặc từ chối (`rejected`) đơn ở trạng thái `pending` đúng một lần.

#### Scenario: Đăng ký và duyệt tăng ca thành công
- **GIVEN** anh A chưa có đăng ký tăng ca ngày 05/12/2026 loại ca X
- **WHEN** anh A đăng ký, sau đó điều hành duyệt đơn đó
- **THEN** đơn chuyển từ `pending` sang `confirmed` có ghi `confirmed_by` và `confirmed_at`

#### Scenario: Lái xe tự duyệt đơn tăng ca của mình
- **WHEN** lái xe không có quyền điều hành gọi duyệt đơn tăng ca
- **THEN** hệ thống từ chối và đơn vẫn ở `pending`

#### Scenario: Hai điều hành cùng duyệt và từ chối một đơn tăng ca cùng lúc
- **GIVEN** đơn tăng ca đang ở `pending`
- **WHEN** điều hành A bấm duyệt cùng lúc điều hành B bấm từ chối
- **THEN** đúng một thao tác thành công, thao tác còn lại nhận lỗi đơn đã được xử lý

### Requirement: Tổng hợp bảng công tháng cho lái xe
Hệ thống SHALL tổng hợp bảng công theo tháng (theo ngày `Asia/Ho_Chi_Minh`) bằng cách gọi `ShiftWork::classify` của `tms-tinh-km` cho từng ca, gộp nửa ngày (`X/2`) và nửa đêm (`Y/2`) trong cùng ngày thành `X` (1,0 công), đánh dấu ngày thiếu giờ (`short`) và ngày lệch loại ca đăng ký (`mismatch`), và sắp lái xe theo phần số trong mã nhân viên (không có mã xếp cuối).

#### Scenario: Gộp hai nửa ca trong cùng ngày thành 1 công X
- **GIVEN** trong ngày công 21/10/2026, anh A chạy ca sáng 08:00 – 16:00 (đạt `X/2`) và ca đêm 20:00 – 05:00 hôm sau (đạt `Y/2`)
- **WHEN** tổng hợp bảng công tháng 10/2026
- **THEN** ô ngày 21/10 của anh A là `X` và tổng công tháng tăng 1,0

#### Scenario: Sắp xếp lái xe theo phần số trong mã nhân viên
- **GIVEN** ba lái xe có mã `ASGT-60006`, `ASGT 00916` và `asgt0025`
- **WHEN** tổng hợp bảng công tháng
- **THEN** thứ tự hiển thị là `asgt0025`, `ASGT 00916`, `ASGT-60006`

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
