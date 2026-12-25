# charge-management Specification

## Purpose

Quy định việc tự động áp dụng phí khác, lưu cước tạm tính kèm chi tiết, giữ nguyên dữ liệu kế toán nhập tay và ba job nền tính lại cước khi đơn xong hoặc bảng giá đổi.

## Requirements

### Requirement: Áp dụng phí khác tự cộng và bảo vệ phí nhập tay
Khi tính lại cước, hệ thống SHALL áp dụng các đơn giá `fee_rates` có `auto_apply = true` khớp khách (ưu tiên khách riêng hơn dùng chung) và khớp nơi áp dụng (địa điểm → vùng → mọi nơi). Đơn giá 0 đồng ở mức cụ thể hơn MUST ghi đè và miễn phí đó thay vì rơi về giá chung. Phí do kế toán nhập tay (`is_auto = false`) MUST NOT bị xóa hay ghi đè khi tính lại.

#### Scenario: Đơn giá 0 đồng tại vùng NBA miễn phí chung
- **GIVEN** phí bốc xếp tự cộng 200.000 đ mọi nơi và 0 đ riêng tại vùng NBA
- **WHEN** tính phí khác cho điểm nằm ở vùng NBA
- **THEN** phí bốc xếp cho điểm đó là 0 đ

#### Scenario: Tính lại không làm mất phí nhập tay
- **GIVEN** cước tạm tính đã có phí vé cao tốc 90.000 đ do kế toán nhập tay (`is_auto = false`)
- **WHEN** hệ thống tính lại cước của chuyến
- **THEN** phí vé cao tốc 90.000 đ giữ nguyên và tổng `other_fees_total` bao gồm cả phí này

### Requirement: Lưu cước tạm tính và chặn ghi khi đã chốt
Lưu cước tạm tính SHALL ghi `trip_charges`, `trip_charge_waits` và `trip_charge_fees` (phần tự cộng) trong một giao dịch. Nếu chuyến đã có bản chốt hiệu lực, hệ thống MUST từ chối (hoặc bỏ qua đối với job nền) mà không làm đổi số tiền nào.

#### Scenario: Chuyến đã chốt không bị tính lại
- **GIVEN** chuyến đã có bản chốt cước hiệu lực tổng 1.980.720 đ
- **WHEN** gọi tính lại cước cho chuyến đó
- **THEN** hệ thống từ chối với lỗi chuyến đã chốt và cước tạm tính giữ nguyên

#### Scenario: Tính cước và chốt cước diễn ra cùng lúc
- **GIVEN** chuyến có cước tạm tính chưa chốt
- **WHEN** một yêu cầu tính lại cước chạy cùng lúc một yêu cầu chốt cước
- **THEN** hai giao dịch chạy lần lượt theo khóa dòng; nếu chốt cước lưu trước thì tính lại bị từ chối

### Requirement: Ba job nền tự động tính và tính lại cước
Hệ thống SHALL có ba job nền: (1) tính cước cho một chuyến khi giao xong (`CalculateTripCharge`), (2) tính lại cước cho các chuyến chưa chốt và chưa sửa tay (`manually_updated_at IS NULL`) của một khách khi đổi bảng giá hoặc phí chờ (`RecalculateCustomerCharges`), (3) tính lại giờ chờ cho các chuyến chưa chốt và chưa sửa tay khi đổi định mức tuyến (`RecalculateWaitingAfterBenchmarkChange`). Các job tính lại theo lô MUST có khóa chống xếp trùng (`unique_for`).

#### Scenario: Đổi định mức tuyến không đụng chuyến đã sửa tay hoặc đã chốt
- **GIVEN** có 3 chuyến: chuyến 1 tự động chưa chốt, chuyến 2 đã sửa tay (`manually_updated_at` có giá trị), chuyến 3 đã chốt
- **WHEN** job `RecalculateWaitingAfterBenchmarkChange` chạy sau khi đổi định mức
- **THEN** chỉ chuyến 1 được tính lại giờ chờ; chuyến 2 và chuyến 3 giữ nguyên

#### Scenario: Đẩy nhiều lần job tính lại định mức cùng lúc
- **WHEN** import 100 dòng định mức trong một đợt và xếp job `RecalculateWaitingAfterBenchmarkChange` sau khi lưu
- **THEN** chỉ một job duy nhất được xếp vào hàng đợi nhờ khóa `unique_id`
