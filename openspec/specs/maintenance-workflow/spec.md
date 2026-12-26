# maintenance-workflow Specification

## Purpose

Quy định quy trình tạo phiếu bảo dưỡng gắn chuyến bảo dưỡng, sửa kế hoạch khi chưa chạy, đồng bộ trạng thái phiếu với chuyến và hoàn thành phiếu bảo dưỡng.

## Requirements

### Requirement: Tạo phiếu bảo dưỡng kèm chuyến bảo dưỡng và sửa kế hoạch
Tạo phiếu bảo dưỡng SHALL lưu đồng thời dòng `vehicle_maintenance_jobs` (`status = pending`) và chuyến `TripKind::Maintenance` gắn `maintenance_job_id` trong cùng một giao dịch. Khi chuyến bảo dưỡng vẫn ở bước `pending`, điều hành SHALL cập nhật được kế hoạch (ngày dự kiến, gara, điểm đến, lái xe); khi chuyến đã bắt đầu thì MUST từ chối sửa kế hoạch qua hàm này.

#### Scenario: Tạo phiếu bảo dưỡng định kỳ kèm chuyến
- **WHEN** điều hành tạo phiếu bảo dưỡng định kỳ cho xe 29C-12345, dự kiến ngày 28/12/2026 tại gara Mỹ Đình, giao anh A
- **THEN** có một phiếu bảo dưỡng `pending` và một chuyến `maintenance` trạng thái `pending` gắn đúng `maintenance_job_id`

#### Scenario: Không sửa kế hoạch khi chuyến bảo dưỡng đã bắt đầu
- **GIVEN** chuyến bảo dưỡng đã chuyển sang `started`
- **WHEN** điều hành gọi sửa kế hoạch chuyến bảo dưỡng
- **THEN** hệ thống từ chối và giữ nguyên thông tin chuyến

### Requirement: Đồng bộ trạng thái phiếu bảo dưỡng và hoàn thành phiếu
Khi chuyến bảo dưỡng bắt đầu, phiếu gắn kèm SHALL chuyển sang `in_progress` (và xe chuyển `availability = maintenance`). Khi điều hành hoàn thành phiếu bảo dưỡng (ghi `actual_cost`, `km_at_service`, `next_service_date`), phiếu chuyển sang `completed` có `completed_at` và xe trở về `availability = available`. Phiếu đã hoàn thành hoặc đã hủy MUST NOT hoàn thành lại.

#### Scenario: Hoàn thành phiếu bảo dưỡng đưa xe về sẵn sàng
- **GIVEN** phiếu bảo dưỡng đang ở `in_progress`, xe 29C-12345 có `availability = maintenance`
- **WHEN** điều hành hoàn thành phiếu với chi phí 4.500.000 đ, km 125.000 và hẹn bảo dưỡng tiếp 28/03/2027
- **THEN** phiếu chuyển `completed`, lưu đủ chi phí/km/ngày hẹn và xe trở về `availability = available`

#### Scenario: Hai người cùng hoàn thành một phiếu bảo dưỡng cùng lúc
- **GIVEN** phiếu bảo dưỡng đang ở `in_progress`
- **WHEN** hai điều hành cùng bấm hoàn thành với hai mức chi phí khác nhau
- **THEN** đúng một thao tác thành công, thao tác còn lại nhận lỗi phiếu đã hoàn thành
