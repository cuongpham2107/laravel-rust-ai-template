# Spec Delta

## ADDED Requirements

### Requirement: Đặt Nhật ký hoạt động trong nhóm Cấu hình
Thanh điều hướng quản trị SHALL đặt mục `Nhật ký hoạt động` (`ActivityLogResource`) trong nhóm `Cấu hình` (`AdminNavGroup::Configuration`) khớp với `tms-asgt`.

#### Scenario: Kiểm tra nhóm điều hướng của Nhật ký hoạt động
- **WHEN** quản trị viên mở bảng điều khiển `/admin`
- **THEN** mục `Nhật ký hoạt động` nằm trong nhóm `Cấu hình`
