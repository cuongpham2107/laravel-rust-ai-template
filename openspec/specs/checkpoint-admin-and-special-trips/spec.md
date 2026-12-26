# checkpoint-admin-and-special-trips Specification

## Purpose

Quy định điều hành tạo chuyến rỗng và chuyến bảo dưỡng, cũng như sửa giờ/km hoặc xóa mốc lịch sử của chuyến sao cho bước chuyến và chặng lái luôn khớp sau khi sửa.

## Requirements

### Requirement: Tạo chuyến rỗng và chuyến bảo dưỡng
Điều hành SHALL tạo được chuyến rỗng (`TripKind::Empty`) và chuyến bảo dưỡng (`TripKind::Maintenance`) ở trạng thái `pending` không gắn đơn hàng, kèm tùy chọn điểm đầu (`StopKind::Start`) và điểm cuối (`StopKind::End`). Xe và lái xe được chọn MUST còn dùng và sẵn sàng (tương tự điều kiện gán xe của `tms-dieu-phoi`).

#### Scenario: Tạo chuyến rỗng có điểm đầu và điểm cuối
- **WHEN** điều hành tạo chuyến rỗng cho xe 29C-12345 và anh A đi từ kho NCTS đến bãi xe ASGT
- **THEN** chuyến được lưu với `kind = empty`, `order_id = NULL`, `status = pending`, có đúng 1 điểm `start` và 1 điểm `end`

### Requirement: Điều hành sửa hoặc xóa mốc lịch sử của chuyến
Điều hành SHALL sửa `adjusted_at` (giữ nguyên `occurred_at` gốc), sửa km hoặc xóa mốc ghi nhầm. Chuỗi mốc sau sửa MUST không ngược giờ hoặc ngược km; hệ thống SHALL tính lại bước chuyến qua `trips::derive_status` → `trips::change_status` (kể cả lùi bước), tính lại `trip_legs` qua `trips::sync_legs` và đóng báo sai km đang chờ nếu có.

#### Scenario: Xóa mốc rời điểm lấy ghi nhầm làm lùi bước chuyến
- **GIVEN** chuyến đang ở bước `delivering` (đã có mốc `started`, `arrived_pickup`, `left_pickup`)
- **WHEN** điều hành xóa mốc `left_pickup` ghi nhầm
- **THEN** mốc bị xóa, bước chuyến lùi về `started` qua `trips::change_status` và các chặng được tính lại

#### Scenario: Sửa mốc làm km chạy ngược bị từ chối
- **GIVEN** chuyến có mốc 10.000 → 10.020 → 10.080
- **WHEN** điều hành sửa mốc giữa thành 10.090
- **THEN** hệ thống từ chối và không lưu thay đổi nào

#### Scenario: Hai điều hành cùng sửa mốc của một chuyến cùng lúc
- **GIVEN** chuyến có 4 mốc
- **WHEN** hai điều hành cùng gửi danh sách sửa mốc cùng lúc
- **THEN** giao dịch khóa dòng chuyến chạy lần lượt, không tạo trạng thái mốc lẫn lộn
