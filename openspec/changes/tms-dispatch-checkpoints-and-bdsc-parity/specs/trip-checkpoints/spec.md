# Spec Delta

## ADDED Requirements

### Requirement: Kiểm tra toàn diện trình tự, điều kiện tiên quyết và thời gian mốc trên admin
Khi quản trị viên thêm hoặc sửa mốc chuyến, hệ thống SHALL từ chối thời gian ở tương lai (`occurred_at > now`), ép `Started <= mọi mốc` và `End >= mọi mốc chưa hủy`, kiểm tra chuỗi tiên quyết (`ArrivedPickup -> LeftPickup -> ArrivedDelivery -> Completed` cùng điểm) và chặn trùng mốc.

#### Scenario: Chặn nhập mốc tương lai hoặc thiếu mốc tiên quyết
- **WHEN** điều phối thêm mốc `Completed` khi chưa có `ArrivedDelivery` tại cùng điểm giao, hoặc nhập mốc ở tương lai
- **THEN** hệ thống từ chối với mã `422` kèm lý do vi phạm trình tự/thời gian

### Requirement: Giới hạn lựa chọn mốc cho chuyến xe rỗng và BDSC
Thao tác thêm mốc trên `TripResource` SHALL giới hạn lựa chọn mốc của chuyến `Empty` và `Maintenance` trong `[Started, End, DriverSwap, Cancelled]` và tự đề xuất bước tiếp theo là `End` sau khi chuyến đã `Started`.

#### Scenario: Thêm mốc cho chuyến BDSC đang chạy
- **WHEN** điều phối mở modal thêm mốc cho chuyến BDSC đang ở trạng thái `Started`
- **THEN** danh sách chỉ hiển thị `Started`, `End`, `DriverSwap`, `Cancelled` và mặc định chọn `End`
