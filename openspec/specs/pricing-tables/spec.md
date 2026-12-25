# pricing-tables Specification

## Purpose

Lưu bảng giá cước, phí chờ và phí khác theo khách, vùng, địa điểm và số tấn, sao cho mỗi trường hợp không bao giờ có hai giá đè lên nhau.

## Requirements

### Requirement: Giá cước cùng tuyến không trùng ngày
Hai bảng giá cùng khách, vùng đi, vùng đến, loại hàng và loại giá MUST NOT có ngày hiệu lực chồng lên nhau. Ngày đầu và ngày cuối đều được tính. Để trống ngày nghĩa là không giới hạn. Ngày cuối MUST NOT trước ngày đầu.

#### Scenario: Trùng nửa năm
- **GIVEN** khách ASG có giá NỘI BÀI đến Núi Pháo từ 01/01/2026 đến 31/12/2026
- **WHEN** thêm giá cùng tuyến từ 01/07/2026
- **THEN** hệ thống từ chối

#### Scenario: Trùng đúng một ngày
- **GIVEN** giá cũ có hiệu lực đến hết 30/06/2026
- **WHEN** thêm giá mới cùng tuyến từ 30/06/2026
- **THEN** hệ thống từ chối

#### Scenario: Giá nối tiếp nhau
- **GIVEN** giá cũ có hiệu lực đến hết 30/06/2026
- **WHEN** thêm giá mới cùng tuyến từ 01/07/2026
- **THEN** hệ thống lưu cả hai

#### Scenario: Ngày cuối trước ngày đầu
- **WHEN** lưu giá có hiệu lực từ 01/07/2026 đến 30/06/2026
- **THEN** hệ thống từ chối

#### Scenario: Giá chỉ có hiệu lực một ngày
- **WHEN** lưu giá có hiệu lực từ 30/06/2026 đến 30/06/2026
- **THEN** hệ thống lưu bình thường

#### Scenario: Hai người cùng lưu giá trùng ngày
- **WHEN** hai người cùng lúc lưu hai giá trùng ngày cho một tuyến
- **THEN** chỉ một giá được lưu

### Requirement: Mỗi dòng giá cước theo số tấn hoặc khoảng tấn
Mỗi dòng giá cước MUST có số tấn cố định hoặc khoảng tấn, không có cả hai. Khoảng tấn có thể không có mốc trên. Mốc trên MUST lớn hơn mốc dưới và giá MUST NOT âm.

#### Scenario: Vừa cố định vừa khoảng
- **WHEN** lưu dòng giá 5 tấn kèm khoảng từ 4 đến 7 tấn
- **THEN** hệ thống từ chối

#### Scenario: Khoảng không có mốc trên
- **WHEN** lưu dòng giá từ 7 tấn trở lên
- **THEN** hệ thống lưu bình thường

#### Scenario: Khoảng ngược
- **WHEN** lưu dòng giá từ 7 đến 4 tấn
- **THEN** hệ thống từ chối

#### Scenario: Giá âm
- **WHEN** lưu dòng giá 10 tấn với giá -1.000 đồng
- **THEN** hệ thống từ chối

### Requirement: Không có hai giá cước cho cùng số tấn và loại xe
Trong một bảng giá, mỗi cặp số tấn và loại xe MUST có tối đa một giá. Các khoảng tấn của cùng loại xe MUST NOT đè lên nhau. Mốc chung giữa hai khoảng thuộc khoảng sau nên không tính là đè.

#### Scenario: Giá chung và giá riêng cánh dơi
- **WHEN** lưu 10 tấn mọi loại xe giá 2.125.000 đồng và 10 tấn cánh dơi giá 2.645.000 đồng
- **THEN** hệ thống lưu cả hai

#### Scenario: Hai giá chung cùng số tấn
- **GIVEN** bảng giá có dòng 10 tấn, mọi loại xe
- **WHEN** thêm dòng 10 tấn, mọi loại xe với giá khác
- **THEN** hệ thống từ chối

#### Scenario: Hai khoảng đè nhau
- **GIVEN** bảng giá có khoảng từ 3 đến 5 tấn, mọi loại xe
- **WHEN** thêm khoảng từ 4 đến 7 tấn, mọi loại xe
- **THEN** hệ thống từ chối

#### Scenario: Hai khoảng nối nhau
- **GIVEN** bảng giá có khoảng từ 3 đến 4 tấn, mọi loại xe
- **WHEN** thêm khoảng từ 4 đến 7 tấn, mọi loại xe
- **THEN** hệ thống lưu cả hai

### Requirement: Phí chờ đặt theo khách và nơi chờ
Bảng phí chờ SHALL đặt được cho một địa điểm, một vùng hoặc mọi nơi, và cho lấy hàng, trả hàng hoặc cả hai. Mỗi bảng MUST có tối đa một nơi chờ. Bảng áp dụng cho mọi khách MUST có nơi chờ.

#### Scenario: ASG miễn phí chờ lấy hàng ở vùng NBA
- **WHEN** lưu phí chờ của khách ASG tại vùng NBA, chỉ lấy hàng, mọi số tấn, giá 0 đồng
- **THEN** hệ thống lưu bình thường, song song với phí chờ mọi nơi của ASG

#### Scenario: Vừa địa điểm vừa vùng
- **WHEN** lưu một bảng phí chờ có cả địa điểm DBG và vùng NBA
- **THEN** hệ thống từ chối

#### Scenario: Mọi khách, mọi nơi
- **WHEN** lưu bảng phí chờ không có khách và không có nơi chờ
- **THEN** hệ thống từ chối

### Requirement: Phí chờ có giá riêng theo kiểu chờ
Bảng phí chờ SHALL phân biệt nổ máy, không nổ máy hoặc không phân biệt. Hai bảng cùng khách, loại phụ phí, nơi chờ, lấy hay trả hàng và kiểu chờ MUST NOT trùng ngày hiệu lực. Ngày cuối MUST NOT trước ngày đầu.

#### Scenario: VFC có hai mức giá
- **WHEN** lưu cho khách ASGS xe 1,25 tấn: nổ máy 100.000 đồng, miễn phí 30 phút; không nổ máy 50.000 đồng, miễn phí 60 phút
- **THEN** hệ thống lưu cả hai mức

#### Scenario: Hai mức nổ máy trùng ngày
- **GIVEN** khách ASGS có phí chờ nổ máy từ 01/01/2026, không có ngày kết thúc
- **WHEN** thêm phí chờ nổ máy cùng nơi chờ từ 01/07/2026
- **THEN** hệ thống từ chối

#### Scenario: Phí chờ có ngày cuối trước ngày đầu
- **WHEN** lưu phí chờ có hiệu lực từ 01/07/2026 đến 30/06/2026
- **THEN** hệ thống từ chối

### Requirement: Mỗi số tấn có một mức phí chờ
Mỗi dòng phí chờ MUST là số tấn cố định, khoảng tấn hoặc mọi số tấn. Trong một bảng, số tấn cố định MUST NOT trùng, các khoảng MUST NOT đè nhau và có tối đa một dòng mọi số tấn. Giá và phút miễn phí MUST NOT âm.

#### Scenario: Một bảng có cả ba kiểu
- **WHEN** lưu trong một bảng phí chờ các dòng 5 tấn, từ 4 đến 7 tấn và mọi số tấn
- **THEN** hệ thống lưu cả ba dòng

#### Scenario: Trùng số tấn cố định
- **GIVEN** bảng phí chờ có dòng 5 tấn
- **WHEN** thêm dòng 5 tấn với giá khác
- **THEN** hệ thống từ chối

#### Scenario: Hai dòng mọi số tấn
- **GIVEN** bảng phí chờ có dòng mọi số tấn
- **WHEN** thêm một dòng mọi số tấn khác
- **THEN** hệ thống từ chối

#### Scenario: Hai khoảng phí chờ đè nhau
- **GIVEN** bảng phí chờ có khoảng từ 2 đến 4 tấn
- **WHEN** thêm khoảng từ 3 đến 5 tấn
- **THEN** hệ thống từ chối

### Requirement: Phí khác đặt theo khách và nơi áp dụng
Đơn giá phí khác SHALL đặt được cho một khách hoặc mọi khách, và cho nhiều nơi. Mỗi nơi áp dụng MUST là một địa điểm hoặc một vùng, không phải cả hai. Số tiền 0 đồng là hợp lệ và nghĩa là miễn phí.

#### Scenario: Miễn phí bốc xếp ở vùng NBA
- **WHEN** lưu phí bốc xếp 200.000 đồng cho mọi nơi và phí bốc xếp 0 đồng cho vùng NBA
- **THEN** hệ thống lưu cả hai

#### Scenario: Nơi áp dụng vừa địa điểm vừa vùng
- **WHEN** lưu một nơi áp dụng có cả địa điểm DBG và vùng NBA
- **THEN** hệ thống từ chối

### Requirement: Không xóa khách và loại phí đang có giá
Hệ thống MUST từ chối xóa khách đang có bảng giá và loại phí đang có đơn giá. Xóa một bảng giá thì các dòng giá của nó bị xóa theo.

#### Scenario: Xóa khách có phí riêng
- **GIVEN** khách ASG có phí bốc xếp riêng 200.000 đồng
- **WHEN** xóa khách ASG
- **THEN** hệ thống từ chối và phí riêng không biến thành phí chung

#### Scenario: Xóa bảng giá
- **GIVEN** một bảng giá có 2 dòng giá và chưa chuyến nào dùng
- **WHEN** xóa bảng giá đó
- **THEN** cả 2 dòng giá bị xóa theo
