# Spec Delta

## ADDED Requirements

### Requirement: Quy đổi bậc tải trọng xe khi tra phí chờ cho đơn theo khoảng cân và chặn tràn tải trọng
Hệ thống tính cước SHALL quy đổi trọng lượng tính cước của đơn `ByWeightRange` (kg → tấn) sang bậc tải trọng xe (`<2T → 2.5T`, `<3T → 3.5T`, `<4T → 5.0T`, `4..=7T → 8.0T`) khi tra `WaitingFeeRate`, đồng thời giới hạn `chargeable_tonnage` trong `[0, 999.99]`.

#### Scenario: Đơn khoảng cân 2.400 kg tra đúng bậc phí chờ xe 3.5 tấn
- **WHEN** tính cước chuyến có đơn `ByWeightRange` nặng `2.400` kg (`2.4` tấn)
- **THEN** hệ thống tra `WaitingFeeRate` theo bậc xe `3.5` tấn và không tràn giá trị `chargeable_tonnage`

### Requirement: Bảo vệ phụ phí thủ công và tính lại phí chờ khi xoá định mức thời gian di chuyển
Hệ thống tính cước SHALL bỏ qua phụ phí tự động nếu chuyến đã có khoản phí thủ công (`is_auto = false`) trùng `FeeType.code`, và MUST kích hoạt `RecalculateWaitingAfterBenchmarkChange` khi xoá `RouteTravelTime`.

#### Scenario: Kế toán nhập tay phụ phí trùng mã với quy tắc phụ phí tự động
- **WHEN** chuyến đã có khoản phí thủ công mã `BXL` (`is_auto = false`) và chạy tính lại cước có quy tắc tự động mã `BXL`
- **THEN** hệ thống giữ khoản thủ công và không tạo thêm phụ phí tự động trùng mã `BXL`
