# trip-settlement Specification

## Purpose

Tách cước tạm tính (còn sửa được) khỏi cước đã chốt (không gì sửa được), để bảng kê gửi khách luôn ra đúng số cũ dù giá hay tên khách đổi sau đó.

## Requirements

### Requirement: Mỗi chuyến có một cước tạm tính và tổng luôn khớp
Mỗi chuyến MUST có tối đa một cước tạm tính. Cộng trước VAT MUST bằng cước cộng phí chờ cộng phí khác. Tổng MUST bằng cộng trước VAT cộng tiền VAT.

#### Scenario: Số cộng đúng
- **WHEN** lưu cước 1.294.000, phí chờ 100.000, phí khác 440.000, cộng trước VAT 1.834.000, VAT 146.720 và tổng 1.980.720 đồng
- **THEN** hệ thống lưu bình thường

#### Scenario: Số cộng sai
- **WHEN** lưu cước 1.294.000, phí chờ 100.000, phí khác 440.000 nhưng cộng trước VAT là 1.800.000 đồng
- **THEN** hệ thống từ chối

#### Scenario: Cước tạm tính thứ hai
- **GIVEN** chuyến đã có cước tạm tính
- **WHEN** thêm cước tạm tính khác cho chuyến đó
- **THEN** hệ thống từ chối

### Requirement: Phí gắn với cả chuyến hoặc một điểm
Mỗi dòng phí khác SHALL thuộc cả chuyến hoặc riêng một điểm lấy, điểm trả. Giờ chờ MUST gắn với một điểm, mỗi điểm một dòng, kèm kiểu chờ. Kiểu chờ được để trống khi kế toán chưa chọn.

#### Scenario: Phí theo điểm và phí cả chuyến
- **WHEN** lưu phí nâng hạ 200.000 đồng cho điểm lấy và vé cao tốc 90.000 đồng cho cả chuyến
- **THEN** hệ thống lưu cả hai và biết phí nâng hạ thuộc điểm lấy nào

#### Scenario: Hai dòng giờ chờ cho một điểm
- **GIVEN** cước tạm tính đã có giờ chờ của điểm lấy số 1
- **WHEN** thêm dòng giờ chờ khác cho điểm lấy số 1
- **THEN** hệ thống từ chối

#### Scenario: Chưa chọn kiểu chờ
- **WHEN** lưu giờ chờ 120 phút của điểm lấy mà chưa chọn kiểu chờ
- **THEN** hệ thống lưu và để trống kiểu chờ

### Requirement: Mỗi chuyến có tối đa một bản chốt còn hiệu lực
Mỗi chuyến MUST có tối đa một bản chốt chưa hủy. Các bản đã hủy vẫn được giữ lại.

#### Scenario: Chốt hai lần
- **GIVEN** chuyến có bản chốt 1.980.720 đồng còn hiệu lực
- **WHEN** chốt thêm lần nữa
- **THEN** hệ thống từ chối

#### Scenario: Hai kế toán chốt cùng lúc
- **GIVEN** chuyến chưa có bản chốt
- **WHEN** hai kế toán chốt chuyến đó cùng lúc
- **THEN** chỉ một bản chốt được lưu

#### Scenario: Chốt lại sau khi hủy
- **GIVEN** bản chốt 1.980.720 đồng đã hủy với lý do "Sai phí nâng hạ"
- **WHEN** chốt bản mới 1.872.720 đồng
- **THEN** hệ thống lưu bản mới và vẫn giữ bản đã hủy

### Requirement: Số tiền của bản chốt phải cộng đúng
Cộng trước VAT của bản chốt MUST bằng cước cộng phí chờ cộng phí khác, và tổng MUST bằng cộng trước VAT cộng tiền VAT. Bản chốt chuyển từ app cũ được giữ nguyên số đã gửi khách, kể cả khi cộng không khớp.

#### Scenario: Chốt với tổng cộng sai
- **WHEN** chốt cước 1.000.000, VAT 80.000 nhưng tổng ghi 1.800.000 đồng
- **THEN** hệ thống từ chối

#### Scenario: Chuyển bản chốt cũ cộng không khớp
- **GIVEN** app cũ đã gửi khách tổng 1.090.000 đồng cho cước 1.000.000 và VAT 80.000
- **WHEN** chuyển bản đó sang, đánh dấu là dữ liệu cũ
- **THEN** hệ thống lưu đúng tổng 1.090.000 đồng

### Requirement: Bản chốt không sửa, không xóa được
Hệ thống MUST từ chối mọi thay đổi số tiền, chữ đã chép và dòng chi tiết của bản chốt, và từ chối xóa bản chốt. Chỉ thông tin hóa đơn và thông tin hủy được cập nhật.

#### Scenario: Sửa tổng tiền
- **GIVEN** bản chốt có tổng 1.980.720 đồng
- **WHEN** sửa tổng thành 2.000.000 đồng
- **THEN** hệ thống từ chối và tổng vẫn là 1.980.720 đồng

#### Scenario: Sửa dòng chi tiết
- **WHEN** sửa số tiền của một dòng chi tiết trong bản chốt
- **THEN** hệ thống từ chối

#### Scenario: Xóa bản chốt
- **WHEN** xóa một bản chốt hoặc một dòng chi tiết của nó
- **THEN** hệ thống từ chối

#### Scenario: Thêm số hóa đơn sau khi chốt
- **WHEN** ghi số hóa đơn 00000123 vào bản chốt còn hiệu lực
- **THEN** hệ thống lưu số hóa đơn và số tiền không đổi

#### Scenario: Đổi tên khách sau khi chốt
- **GIVEN** bản chốt ghi tên khách "Công ty A"
- **WHEN** đổi tên khách thành "Công ty B"
- **THEN** bản chốt vẫn ghi "Công ty A"

### Requirement: Hủy bản chốt phải có lý do và chỉ hủy một lần
Bản chốt bị hủy MUST có lý do. Bản đã hủy MUST NOT được sửa hoặc khôi phục.

#### Scenario: Hủy không có lý do
- **WHEN** hủy một bản chốt mà không ghi lý do
- **THEN** hệ thống từ chối

#### Scenario: Khôi phục bản đã hủy
- **GIVEN** một bản chốt đã hủy
- **WHEN** bỏ đánh dấu hủy của bản đó
- **THEN** hệ thống từ chối

### Requirement: Cước tạm tính bị khóa khi đã chốt
Khi chuyến có bản chốt còn hiệu lực, hệ thống MUST từ chối thêm, sửa, xóa cước tạm tính cùng phiếu giao, giờ chờ và phí khác của nó. Hủy bản chốt thì sửa lại được.

#### Scenario: Tính lại cước đã chốt
- **GIVEN** chuyến có bản chốt còn hiệu lực
- **WHEN** sửa phí chờ của cước tạm tính từ 100.000 thành 200.000 đồng
- **THEN** hệ thống từ chối

#### Scenario: Thêm phí sau khi chốt
- **GIVEN** chuyến có bản chốt còn hiệu lực
- **WHEN** thêm dòng phí bốc xếp 150.000 đồng vào cước tạm tính
- **THEN** hệ thống từ chối

#### Scenario: Sửa sau khi hủy bản chốt
- **GIVEN** bản chốt của chuyến đã hủy
- **WHEN** sửa phí nâng hạ từ 200.000 thành 100.000 đồng
- **THEN** hệ thống lưu số mới

#### Scenario: Sửa cước và chốt cùng lúc
- **GIVEN** chuyến có cước tạm tính và chưa chốt
- **WHEN** một người đang sửa cước thì người khác bấm chốt
- **THEN** việc chốt phải đợi sửa xong, không chốt giữa chừng

#### Scenario: Chốt và xóa cước cùng lúc
- **GIVEN** chuyến có cước tạm tính và chưa chốt
- **WHEN** một người đang chốt thì người khác xóa cước tạm tính
- **THEN** việc xóa phải đợi chốt xong rồi bị từ chối
