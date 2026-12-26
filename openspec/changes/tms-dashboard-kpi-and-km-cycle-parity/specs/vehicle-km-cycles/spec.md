# Spec Delta

## ADDED Requirements

### Requirement: Lọc danh sách Chốt KM Over theo đúng cặp tháng/năm đã chọn
Trang `/admin/vehicle-km-cycle-report` SHALL lọc các bản ghi `VehicleKmCycle` theo đúng kỳ `(year, month)` người dùng chọn (tính theo `Asia/Ho_Chi_Minh`) và tự đồng bộ cặp `(year, month)` đó vào biểu mẫu import KM đầu kỳ trên giao diện.

#### Scenario: Chọn tháng 11/2026 trên trang Chốt KM Over không trả về chu kỳ tháng 12/2026
- **WHEN** kế toán mở `/admin/vehicle-km-cycle-report?year=2026&month=11` khi DB có chu kỳ cho cả tháng `11/2026` và tháng `12/2026`
- **THEN** danh sách chỉ trả về các chu kỳ thuộc tháng `11/2026` và modal import mặc định chọn `year = 2026`, `month = 11`
