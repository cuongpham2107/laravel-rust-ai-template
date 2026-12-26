# action-visibility-parity Specification

## Purpose

Quy định đầy đủ ma trận điều kiện ẩn/hiện (`visible_with`) của mọi record action trên các bảng Đơn hàng, Chuyến đi, Ca trực lái xe và Bảo dưỡng xe khớp đúng hành vi của `tms-asgt`, tránh hiển thị nút thao tác không hợp lệ theo trạng thái bản ghi.

## Requirements

### Requirement: Điều kiện ẩn hiện record actions theo trạng thái trên /admin/trips
Các action trên từng dòng của `/admin/trips` SHALL chỉ hiển thị khi bản ghi ở đúng trạng thái hợp lệ: `Gán lại` chỉ hiện ở `Pending`, `Gán lại tài xế` chỉ hiện ở `Handover`, `Đảo lái` chỉ hiện ở `Started` hoặc `Delivering`, `Huỷ chuyến` chỉ hiện khi khác `Completed` và `Cancelled`, `Xử lý báo sai Km` chỉ hiện khi có báo cáo `Pending`, và `Tải ảnh ZIP` chỉ hiện khi có ít nhất `1` ảnh.

#### Scenario: Dòng chuyến đã hoàn thành (Completed) ẩn toàn bộ action không hợp lệ
- **WHEN** điều phối viên mở `/admin/trips` có `1` chuyến ở trạng thái `Completed` không có báo sai km `Pending` và `0` ảnh
- **THEN** các action `Gán lại`, `Gán lại tài xế`, `Đảo lái`, `Huỷ chuyến`, `Xử lý báo sai Km` và `Tải ảnh ZIP` đều bị ẩn trên dòng chuyến đó

#### Scenario: Dòng chuyến ở trạng thái Handover và Pending hiển thị đúng action tương ứng
- **WHEN** điều phối viên mở `/admin/trips` có `1` chuyến `Pending` và `1` chuyến `Handover`
- **THEN** chuyến `Pending` hiển thị `Gán lại` và `Huỷ chuyến` (ẩn `Đảo lái`, `Gán lại tài xế`); chuyến `Handover` hiển thị `Gán lại tài xế` và `Huỷ chuyến` (ẩn `Gán lại`, `Đảo lái`)

#### Scenario: Người dùng không có quyền cập nhật chuyến không thấy nút thao tác sửa đổi
- **WHEN** tài khoản `Nhân viên thanh toán` mở `/admin/trips`
- **THEN** các action thay đổi trạng thái (`Gán lại`, `Đảo lái`, `Huỷ chuyến`) bị ẩn và nếu gửi POST trực tiếp sẽ bị từ chối `403`

### Requirement: Điều kiện ẩn hiện record actions trên /admin/orders, /admin/driver-shifts và /admin/vehicle-maintenance-jobs
Các action trên `/admin/orders`, `/admin/driver-shifts` và `/admin/vehicle-maintenance-jobs` SHALL tuân thủ điều kiện trạng thái: `Tạo quay đầu` chỉ hiện khi đơn ở trạng thái `Completed` và chưa phải chuyến quay đầu; `Kết thúc ca` chỉ hiện khi ca chưa có `ended_at`; `Sửa kế hoạch` và `Hoàn thành BDSC` chỉ hiện khi công việc ở trạng thái `Pending` hoặc `InProgress`.

#### Scenario: Đơn hàng Nháp không hiện Tạo quay đầu, còn đơn Hoàn thành có hiện
- **WHEN** điều phối viên xem `1` đơn `Draft` và `1` đơn `Completed` (không phải chuyến quay đầu) trên `/admin/orders`
- **THEN** đơn `Draft` hiển thị `Gán lái, xe`, `Xóa đơn nháp` và ẩn `Tạo quay đầu`, `Thu hồi lệnh`, `Copy thông tin xe+lái`; đơn `Completed` hiển thị `Tạo quay đầu` và ẩn `Gán lái, xe`, `Xóa đơn nháp`, `Huỷ đơn`

#### Scenario: Ca trực đã đóng và công việc BDSC đã hoàn thành ẩn nút kết thúc/sửa kế hoạch
- **WHEN** quản trị viên xem `1` ca trực đã có `ended_at` trên `/admin/driver-shifts` và `1` công việc BDSC trạng thái `Completed` trên `/admin/vehicle-maintenance-jobs`
- **THEN** ca trực đã đóng ẩn `Kết thúc ca` / `Kết thúc ca hộ`, và công việc BDSC `Completed` ẩn `Sửa kế hoạch` và `Hoàn thành BDSC`
