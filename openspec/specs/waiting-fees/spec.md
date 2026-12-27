# waiting-fees Specification

## Purpose

Quy định công thức thời gian di chuyển định mức, thời gian chờ vào kho và cách tính phí giờ chờ theo từng điểm, kiểu chờ và chia khối trên tổng phút tính tiền.

## Requirements

### Requirement: Thời gian di chuyển định mức và chờ vào kho
Với mỗi chặng giữa hai điểm có định mức trong `route_travel_times`, thời gian di chuyển SHALL là `min(định mức, thực tế)` và phần vượt ra là thời gian chờ vào kho (`max(0, thực tế - định mức)`). Phút chờ vào kho MUST được cộng vào thời gian hạ hàng của điểm đến. Riêng đơn HHHK thuộc khu vực có `excess_travel_as_loading = true` và có 1 điểm trả, phần vượt được cộng vào thời gian đóng hàng thay vì chờ vào kho.

#### Scenario: Đi chậm hơn định mức ở khu vực thường
- **GIVEN** tuyến kho A → kho B có định mức 60 phút, xe đi thực tế 86 phút rồi hạ hàng 50 phút
- **WHEN** tính thời gian điểm trả
- **THEN** di chuyển 60 phút, chờ vào kho 26 phút, tổng hạ hàng tính phí chờ là 76 phút

#### Scenario: Đi nhanh hơn định mức hoặc chưa có định mức
- **GIVEN** định mức là 60 phút nhưng xe đi thực tế 40 phút
- **WHEN** tính thời gian điểm trả
- **THEN** di chuyển 40 phút và chờ vào kho 0 phút

#### Scenario: Khu vực ASG có cờ excess_travel_as_loading
- **GIVEN** đơn HHHK một điểm trả thuộc khu vực có `excess_travel_as_loading = true`, đóng hàng 30 phút, đi 90 phút, định mức 60 phút
- **WHEN** tính thời gian
- **THEN** đóng hàng là 60 phút, di chuyển 60 phút và chờ vào kho 0 phút

### Requirement: Chọn bảng phí chờ theo nơi chờ và chia khối theo tổng phút
Hệ thống SHALL chọn dòng phí chờ cho từng điểm theo thứ tự ưu tiên: địa điểm cụ thể → vùng → mọi nơi, và khách riêng → mọi khách, khớp `stop_kind` và ngày hiệu lực theo giờ Việt Nam. Mỗi điểm trừ phút miễn phí riêng, sau đó MUST cộng tổng phút tính tiền của các điểm có cùng đơn giá, khối và thời gian miễn thêm trước khi chia khối (`phút / khối`, phần dư lớn hơn `grace_minutes` tính thêm 1 khối).

#### Scenario: Ba điểm cùng đơn giá cộng phút rồi mới chia khối
- **GIVEN** khối 60 phút, cho qua 29 phút lẻ, đơn giá 100.000 đ/khối; điểm lấy vượt 30 phút, điểm trả 1 vượt 40 phút, điểm trả 2 vượt 0 phút
- **WHEN** tính phí chờ
- **THEN** tổng phút tính tiền là 70 phút, chia thành 1 khối (dư 10 <= 29), phí chờ là 100.000 đ (không phải 200.000 đ)

#### Scenario: Phần lẻ vượt thời gian miễn thêm
- **GIVEN** khối 60 phút, cho qua 29 phút lẻ, đơn giá 100.000 đ/khối, tổng phút tính tiền là 90 phút
- **WHEN** tính phí chờ
- **THEN** phần dư 30 > 29 nên tính thành 2 khối, phí chờ là 200.000 đ

#### Scenario: Miễn phí chờ tại một vùng cụ thể
- **GIVEN** khách ASG có phí chờ 100.000 đ mọi nơi và dòng 0 đ riêng cho vùng NBA
- **WHEN** điểm lấy nằm ở vùng NBA và vượt 90 phút
- **THEN** điểm lấy áp dụng dòng 0 đ nên phí chờ điểm đó là 0 đ

### Requirement: Phí chờ theo kiểu chờ nổ máy hoặc không nổ máy
Khi khách có bảng phí chờ riêng cho kiểu chờ `engine_on` và `engine_off`, từng điểm chưa chọn `waiting_mode` MUST được đánh dấu là chưa chọn kiểu chờ và chưa tính tiền điểm đó. Khi đã chọn `waiting_mode`, điểm đó dùng đúng đơn giá, phút miễn phí và khối của kiểu đã chọn.

#### Scenario: Khách có hai mức giá nổ máy và không nổ máy
- **GIVEN** khách có mức nổ máy 100.000 đ (miễn 30 phút) và không nổ máy 50.000 đ (miễn 60 phút), khối 60 phút, miễn lẻ 0 phút
- **WHEN** điểm trả chờ 90 phút và kế toán chọn kiểu không nổ máy
- **THEN** phút tính tiền là 30 phút, tính 1 khối với đơn giá 50.000 đ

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
