# trip-pricing Specification

## Purpose

Quy định cách tra bảng giá cước theo tuyến, ngày hiệu lực, loại hàng, loại xe và tải trọng, cùng quy tắc làm tròn giá gốc, phụ phí nhiên liệu và VAT để kết quả khớp đến đồng.

## Requirements

### Requirement: Tra bảng giá theo tuyến, ngày Việt Nam và loại hàng
Hệ thống SHALL tra bảng giá theo khách, vùng đi → vùng của điểm trả đầu tiên, ngày dự kiến đóng hàng (quy đổi sang ngày `Asia/Ho_Chi_Minh`) và loại giá. Không có chiều đi thì thử chiều ngược. Hàng `DGR` không có giá riêng thì dự phòng bằng giá `GCR`.

#### Scenario: Tra chiều ngược và dự phòng GCR cho hàng DGR
- **GIVEN** khách ASG chỉ có bảng giá `GCR` tuyến Núi Pháo → NỘI BÀI (hiệu lực 01/01/2026 – 31/12/2026)
- **WHEN** tính cước đơn hàng `DGR` đi NỘI BÀI → Núi Pháo ngày 15/06/2026
- **THEN** hệ thống tìm đúng bảng giá đó

#### Scenario: Đổi bảng giá lúc 01:00 sáng ngày đầu tháng giờ Việt Nam
- **GIVEN** bảng giá cũ hết hạn 30/06/2026 giá 1.000.000 đ, bảng giá mới từ 01/07/2026 giá 1.200.000 đ
- **WHEN** tính cước đơn có giờ đóng hàng `2026-07-01T01:00:00+07:00` (tức 18:00 UTC ngày 30/06)
- **THEN** hệ thống áp dụng bảng giá mới 1.200.000 đ

#### Scenario: Chưa có bảng giá cho tuyến
- **WHEN** tính cước tuyến chưa khai báo bảng giá
- **THEN** giá gốc để trống (`None`) và không báo lỗi

### Requirement: Chọn dòng giá theo loại xe, số tấn cố định hoặc khoảng tấn
Với bảng giá theo xe, hệ thống SHALL ưu tiên dòng khớp đúng `vehicle_type` trước dòng mọi loại xe (`vehicle_type = NULL`). Với khoảng tấn, mốc nằm giữa hai khoảng thuộc khoảng sau (`từ <= tải < đến`), riêng khoảng cuối cùng tính cả mốc trên (`từ <= tải <= đến`), và tổng giá cộng từng phiếu giao hàng.

#### Scenario: Ưu tiên giá xe cánh dơi hơn giá chung
- **GIVEN** bảng giá có dòng 10 tấn mọi loại xe 2.125.000 đ và dòng 10 tấn cánh dơi 2.645.000 đ
- **WHEN** tính cước cho xe cánh dơi 10 tấn và xe thường 10 tấn
- **THEN** xe cánh dơi lấy 2.645.000 đ, xe thường lấy 2.125.000 đ

#### Scenario: Mốc biên khoảng tấn và cộng theo phiếu giao hàng
- **GIVEN** bảng giá có khoảng 3–4 tấn giá 800.000 đ và khoảng 4–7 tấn giá 1.200.000 đ
- **WHEN** chuyến có 2 phiếu giao hàng nặng 4.000 kg (4 tấn) và 7.000 kg (7 tấn)
- **THEN** cả hai phiếu đều thuộc khoảng 4–7 tấn và tổng giá là 2.400.000 đ

### Requirement: Làm tròn giá gốc, phụ phí nhiên liệu và tổng sau VAT
Giá gốc SHALL bằng đơn giá × hệ số quay đầu (nếu là hàng quay đầu) × hệ số hủy (nếu là chuyến hủy), làm tròn đến đồng theo quy tắc 0,5 ra xa số 0. Giá sau phụ phí nhiên liệu MUST làm tròn lên hàng nghìn. Tiền VAT làm tròn đến đồng theo quy tắc 0,5 ra xa số 0; tổng tiền bằng cộng trước VAT cộng tiền VAT.

#### Scenario: Ví dụ chuẩn từ tài liệu thiết kế
- **GIVEN** giá gốc 1.250.000 đ, phụ phí nhiên liệu 3,5%, phí chờ 200.000 đ, phí khác 0 đ, VAT 8%
- **WHEN** tính tổng tiền chuyến
- **THEN** giá sau phụ phí là 1.294.000 đ (từ 1.293.750 làm tròn lên hàng nghìn), cộng trước VAT 1.494.000 đ, VAT 119.520 đ, tổng 1.613.520 đ

#### Scenario: Làm tròn 0,5 ra xa số 0 không về số chẵn
- **GIVEN** đơn giá 1.250.001 đ, hàng quay đầu tính 50%
- **WHEN** tính giá gốc
- **THEN** kết quả là 625.001 đ (từ 625.000,5), không phải 625.000 đ
