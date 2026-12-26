# ops-resources-parity-ui Specification

## Purpose

Đảm bảo 4 Resource vận hành và theo dõi (`DriverShifts`, `OvertimeRegistrations`, `VehicleMaintenanceJobs`, `ActivityLogs`) đạt đủ biểu mẫu, modal, bộ lọc, trang chi tiết `Infolist` và lịch ca trực (`CalendarDriverShifts`) tương đương 1-to-1 với FilamentPHP trong `tms-asgt`.

## Requirements

### Requirement: Lịch ca trực, Infolist timeline và bộ lọc đầy đủ cho Ca lái xe
Hệ thống SHALL bổ sung cho `DriverShiftResource`: trang `Xem dạng lịch` (`/admin/driver-shifts/calendar`) có nút chuyển qua lại giữa bảng và lịch, `DriverShiftInfolist` hiển thị thông tin ca/km và dòng thời gian các chuyến/mốc trong ca, modal `Kết thúc ca` (`EndShiftAction`) và đủ 6 bộ lọc (`tìm kiếm`, `tài xế`, `loại ca`, `trạng thái mở/đóng`, `từ ngày`, `đến ngày` theo giờ Việt Nam).

#### Scenario: Chuyển qua lại giữa danh sách bảng và lịch ca trực theo tháng Việt Nam
- **WHEN** điều phối mở `/admin/driver-shifts` vào lúc `2026-12-01 01:00+07:00`, bấm `Xem dạng lịch` và lọc theo tài xế
- **THEN** trang lịch hiển thị đúng các ca trực trong tháng `12/2026` giờ Việt Nam của tài xế đó và bấm vào từng ca mở chi tiết `Infolist` cùng các chuyến trong ca

#### Scenario: Nhân viên không có quyền kết thúc ca bị từ chối EndShiftAction
- **WHEN** nhân viên chỉ có quyền xem ca lái gửi yêu cầu `Kết thúc ca`
- **THEN** hệ thống trả về mã `403`

### Requirement: Bộ lọc và hành động duyệt tăng ca, bảo dưỡng 12 trường và chi tiết Nhật ký hoạt động
Hệ thống SHALL bổ sung đủ 6 bộ lọc và modal `Xác nhận`/`Từ chối` cho `OvertimeRegistrationResource`, đủ 12 trường form kèm `Infolist`, bộ lọc và modal `Hoàn thành BDSC` 6 trường cho `VehicleMaintenanceJobResource`, cùng 6 bộ lọc và modal `Chi tiết` xem diff cũ/mới bằng nhãn tiếng Việt và timeline lịch sử đối tượng cho `ActivityLogResource`.

#### Scenario: Mở modal Chi tiết trên Nhật ký hoạt động xem diff cũ/mới và dòng thời gian đối tượng
- **WHEN** quản trị viên lọc `ActivityLogResource` theo sự kiện và bấm `Chi tiết` trên một bản ghi sửa đơn hàng
- **THEN** modal hiển thị bảng so sánh trường cũ và mới bằng nhãn tiếng Việt cùng các sự kiện lịch sử khác của cùng đối tượng

#### Scenario: Hoàn thành công việc bảo dưỡng nhập đủ 6 thông số thực tế trong modal
- **WHEN** quản lý đội xe mở modal `Hoàn thành BDSC`, nhập ngày hoàn thành, km lúc làm `85000`, chi phí thực tế `4500000`, garage, kỹ thuật viên và ghi chú rồi xác nhận
- **THEN** công việc bảo dưỡng chuyển sang hoàn thành với đầy đủ `6` trường đã lưu

#### Scenario: Nhân viên cước không được xem Nhật ký hoạt động hoặc duyệt tăng ca
- **WHEN** nhân viên cước truy cập `ActivityLogResource` hoặc gửi lệnh duyệt tăng ca
- **THEN** hệ thống trả về mã `403`
