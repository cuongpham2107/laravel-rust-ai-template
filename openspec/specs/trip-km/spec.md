# trip-km Specification

## Purpose

Từ các mốc và lần bàn giao của một chuyến, tính ra từng chặng lái và km có hàng, không hàng, sao cho mỗi km thuộc đúng một người lái.

## Requirements

### Requirement: Các chặng nối liền và cộng lại bằng cả chuyến
Hệ thống SHALL chia chuyến thành các chặng tại mỗi km bàn giao. Chặng sau MUST bắt đầu đúng ở km chặng trước kết thúc. Tổng km và km có hàng của chuyến MUST bằng tổng của các chặng. Km không hàng là km tổng trừ km có hàng.

#### Scenario: Chuyến không đảo lái
- **GIVEN** chuyến bắt đầu ở km 10.000, đến điểm lấy ở 10.010, trả xong ở 10.090, kết thúc ở 10.100
- **WHEN** tính km
- **THEN** chuyến có một chặng 10.000 – 10.100: tổng 100 km, có hàng 80 km, không hàng 20 km

#### Scenario: Đảo lái một lần
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy ở 1.020, trả xong ở 1.090, kết thúc ở 1.100
- **AND** anh A bàn giao cho anh B ở km 1.040
- **WHEN** tính km
- **THEN** anh A có chặng 1.000 – 1.040: tổng 40, có hàng 20, không hàng 20
- **AND** anh B có chặng 1.040 – 1.100: tổng 60, có hàng 50, không hàng 10
- **AND** cả chuyến là 100 km, có hàng 70, không hàng 30

#### Scenario: Đảo lái năm lần
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy ở 1.010, trả xong ở 1.150, kết thúc ở 1.300
- **AND** bàn giao A → B ở 1.050, B → C ở 1.100, C → A ở 1.200, A → D ở 1.230, D → E ở 1.260
- **WHEN** tính km
- **THEN** sáu chặng lần lượt dài 50, 50, 100, 30, 30, 40 km
- **AND** km có hàng lần lượt là 40, 50, 50, 0, 0, 0
- **AND** cả chuyến là 300 km, có hàng 140, không hàng 160

#### Scenario: Km lẻ một phần mười
- **GIVEN** chuyến rỗng bắt đầu ở km 1.000,1, bàn giao ở 1.000,3, kết thúc ở 1.000,6
- **WHEN** tính km
- **THEN** hai chặng dài đúng 0,2 km và 0,3 km, cả chuyến đúng 0,5 km

### Requirement: Chặng mới chỉ mở khi đổi người lái hoặc đổi ca
Bàn giao cho đúng người đang lái trong cùng ca MUST NOT tạo chặng mới. Bàn giao cho cùng người lái nhưng ở ca khác MUST tạo chặng mới.

#### Scenario: Bàn giao cho chính mình trong cùng ca
- **GIVEN** chuyến bắt đầu ở km 100.000, đến điểm lấy ở 100.050, chưa trả hàng, kết thúc ở 100.140
- **AND** bàn giao A → B ở 100.100, B → A ở 100.110, A → B ở 100.120, B → B cùng ca ở 100.130
- **WHEN** tính km
- **THEN** có bốn chặng dài 100, 10, 10, 20 km, có hàng 50, 10, 10, 20
- **AND** anh A có 110 km gồm 60 có hàng, anh B có 30 km đều có hàng

#### Scenario: Nhận lại chính chuyến mình đã bàn giao, ở ca sau
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy ở 1.020, trả xong ở 1.090, kết thúc ở 1.100
- **AND** anh A trong ca 1 bàn giao cho anh B ở 1.040, anh B bàn giao lại cho anh A trong ca 3 ở 1.070
- **WHEN** tính km
- **THEN** ca 1 của anh A có 40 km gồm 20 có hàng
- **AND** ca của anh B có 30 km đều có hàng
- **AND** ca 3 của anh A có 30 km gồm 20 có hàng
- **AND** cả chuyến là 100 km, có hàng 70

### Requirement: Có hàng từ điểm lấy đầu tiên đến khi trả xong mọi điểm
Với chuyến chở hàng, km có hàng SHALL tính từ mốc đến điểm lấy đầu tiên đến mốc hoàn thành cuối cùng. Chỉ khi số mốc hoàn thành đủ số điểm trả thì xe mới hết hàng; chưa đủ thì km sau đó vẫn là có hàng.

#### Scenario: Hai điểm lấy
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy thứ nhất ở 1.020, điểm lấy thứ hai ở 1.035, trả xong ở 1.090, kết thúc ở 1.100
- **WHEN** tính km
- **THEN** km có hàng là 70, không hàng là 30

#### Scenario: Hai điểm trả và có đảo lái
- **GIVEN** chuyến có hai điểm trả, bắt đầu ở km 100.000, đến điểm lấy ở 100.050, trả điểm thứ nhất ở 100.100, trả điểm thứ hai ở 100.180, kết thúc ở 100.200
- **AND** anh A bàn giao cho anh B ở 100.150
- **WHEN** tính km
- **THEN** anh A có 150 km gồm 100 có hàng, anh B có 50 km gồm 30 có hàng

#### Scenario: Mới trả một trong hai điểm
- **GIVEN** chuyến có hai điểm trả, bắt đầu ở km 610, đến điểm lấy ở 635, trả điểm thứ nhất ở 670
- **AND** anh A bàn giao cho anh B ở 718
- **WHEN** tính km
- **THEN** km có hàng là 83, từ 635 đến 718

#### Scenario: Trả nốt điểm thứ hai
- **GIVEN** chuyến ở scenario "Mới trả một trong hai điểm", anh B trả điểm thứ hai ở km 724
- **WHEN** tính km
- **THEN** km có hàng của cả chuyến là 89: anh A 83, anh B 6

#### Scenario: Lái xe thêm điểm trả
- **GIVEN** chuyến có một điểm trả, bắt đầu ở km 1.000, đến điểm lấy ở 1.005, trả xong ở 1.015
- **WHEN** lái xe thêm một điểm trả, trả xong điểm đó ở 1.030 và kết thúc ở 1.035
- **THEN** km có hàng là 25, từ 1.005 đến 1.030

### Requirement: Thiếu mốc lấy hàng thì coi như có hàng từ đầu chuyến
Chuyến chở hàng có mốc hoàn thành mà không có mốc đến điểm lấy SHALL được tính là có hàng từ km bắt đầu. Mốc đến điểm lấy hoặc mốc hoàn thành không có số km MUST được coi như không có. Không có cả hai mốc thì cả chuyến là không hàng.

#### Scenario: Có mốc hoàn thành, thiếu mốc lấy hàng
- **GIVEN** chuyến bắt đầu ở km 100.000, không có mốc đến điểm lấy, trả xong và kết thúc ở 100.150
- **AND** anh A bàn giao cho anh B ở 100.050
- **WHEN** tính km
- **THEN** anh A có 50 km đều có hàng, anh B có 100 km đều có hàng

#### Scenario: Mốc lấy hàng không có số km
- **GIVEN** chuyến bắt đầu ở km 1.000, có mốc đến điểm lấy nhưng không ghi km, trả xong ở 1.090, kết thúc ở 1.100
- **WHEN** tính km
- **THEN** km có hàng là 90, từ 1.000 đến 1.090

#### Scenario: Không có mốc lấy hàng và mốc hoàn thành
- **GIVEN** chuyến bắt đầu ở km 20.000, bàn giao ở 20.040, kết thúc ở 20.100
- **WHEN** tính km
- **THEN** hai chặng dài 40 km và 60 km, đều không hàng

### Requirement: Km cuối là số lớn nhất đã ghi
Km cuối của chuyến SHALL là số lớn hơn giữa km kết thúc và km của mốc cuối. Chuyến đang chạy SHALL dùng km của mốc mới nhất làm km cuối tạm.

#### Scenario: Km kết thúc nhỏ hơn mốc cuối
- **GIVEN** chuyến bắt đầu ở km 100.660, đến điểm lấy ở 100.680, trả xong ở 100.700, km kết thúc ghi 100.690
- **AND** bàn giao A → B ở 100.680 và B → C ở 100.690
- **WHEN** tính km
- **THEN** ba chặng dài 20, 10, 10 km, có hàng 0, 10, 10

#### Scenario: Chuyến đang chạy
- **GIVEN** chuyến bắt đầu ở km 10.000, đến điểm lấy ở 10.020, mốc mới nhất là đến điểm trả ở 10.080
- **WHEN** tính km
- **THEN** chuyến tạm có 80 km, có hàng 60, không hàng 20

#### Scenario: Vừa bắt đầu
- **GIVEN** chuyến chỉ có mốc bắt đầu ở km 10.000
- **WHEN** tính km
- **THEN** chuyến có một chặng 0 km

### Requirement: Chuyến hủy vẫn được tính km
Với chuyến hủy, km cuối SHALL là km lúc hủy. Trước điểm lấy là không hàng, từ điểm lấy đến lúc hủy là có hàng. Chuyến hủy khi chưa bắt đầu MUST NOT có chặng nào.

#### Scenario: Hủy trước khi lấy hàng
- **GIVEN** chuyến bắt đầu ở km 1.000, chưa đến điểm lấy
- **WHEN** hủy ở km 1.030
- **THEN** chuyến có 30 km, đều không hàng

#### Scenario: Hủy sau khi lấy hàng
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy ở 1.010, chưa trả hàng
- **WHEN** hủy ở km 1.040
- **THEN** chuyến có 40 km, có hàng 30, không hàng 10

#### Scenario: Hủy sau khi đã trả xong
- **GIVEN** chuyến có một điểm trả, bắt đầu ở km 1.000, đến điểm lấy ở 1.010, trả xong ở 1.040
- **WHEN** hủy ở km 1.060
- **THEN** chuyến có 60 km, có hàng 30, không hàng 30

#### Scenario: Hủy khi chưa bắt đầu
- **GIVEN** chuyến chưa có mốc bắt đầu
- **WHEN** hủy và không ghi km
- **THEN** chuyến không có chặng nào và không báo lỗi

### Requirement: Chuyến rỗng và chuyến bảo dưỡng luôn không hàng
Toàn bộ km của chuyến rỗng và chuyến bảo dưỡng MUST là không hàng, kể cả khi có mốc hoàn thành.

#### Scenario: Chuyến rỗng
- **GIVEN** chuyến rỗng bắt đầu ở km 292.069, kết thúc ở 292.107
- **WHEN** tính km
- **THEN** chuyến có 38 km, đều không hàng

#### Scenario: Chuyến rỗng có mốc hoàn thành
- **GIVEN** chuyến rỗng bắt đầu ở km 90.070, có mốc hoàn thành ở 90.100
- **WHEN** tính km
- **THEN** chuyến có 30 km, đều không hàng

#### Scenario: Chuyến bảo dưỡng có đảo lái
- **GIVEN** chuyến bảo dưỡng bắt đầu ở km 10.000, bàn giao ở 10.020, kết thúc ở 10.045
- **WHEN** tính km
- **THEN** hai chặng dài 20 km và 25 km, đều không hàng

### Requirement: Xe thuê ngoài không có km
Mọi chuyến dùng xe thuê ngoài (kể cả khi do lái xe công ty lái) SHALL có một chặng để trống người lái, ca, km đầu và km cuối, với km có hàng là 0. Hệ thống MUST NOT lấy km từ mốc cho chuyến xe thuê ngoài.

#### Scenario: Xe và lái xe thuê ngoài, không có km
- **GIVEN** chuyến của xe thuê ngoài, không có lái xe công ty, các mốc đều không có km
- **WHEN** tính km
- **THEN** chuyến có một chặng để trống km đầu và km cuối, km có hàng là 0, không báo lỗi

#### Scenario: Xe thuê ngoài nhưng mốc có km
- **GIVEN** chuyến dùng xe thuê ngoài, mốc bắt đầu ghi km 1.000, mốc kết thúc ghi km 1.100
- **WHEN** tính km
- **THEN** km đầu và km cuối của chặng vẫn để trống và km có hàng là 0

#### Scenario: Lái xe công ty lái xe thuê ngoài
- **GIVEN** lái xe công ty chạy xe thuê ngoài, bắt đầu và đến điểm lấy ở km 100.010, trả xong ở 100.080
- **WHEN** tính km
- **THEN** chuyến có một chặng để trống người lái, ca, km đầu và km cuối, km có hàng là 0, và không được tính vào KPI ca

### Requirement: Thiếu km quan trọng thì báo lỗi
Với chuyến của lái xe công ty đã bắt đầu, hệ thống MUST báo lỗi khi thiếu km bắt đầu, km bàn giao hoặc km kết thúc, và nêu rõ thiếu km nào. Km bắt đầu bằng 0 được coi là thiếu. Hệ thống MUST NOT đoán km hoặc tính thành 0.

#### Scenario: Thiếu km bắt đầu
- **GIVEN** chuyến không có km bắt đầu, đến điểm lấy ở km 1.020, kết thúc ở 1.100
- **WHEN** tính km
- **THEN** hệ thống báo thiếu km bắt đầu

#### Scenario: Km bắt đầu bằng 0
- **GIVEN** chuyến có km bắt đầu là 0
- **WHEN** tính km
- **THEN** hệ thống báo thiếu km bắt đầu

#### Scenario: Bàn giao thiếu km
- **GIVEN** chuyến bắt đầu ở km 50.000, anh A bàn giao cho anh B mà không ghi km
- **WHEN** tính km
- **THEN** hệ thống báo thiếu km bàn giao, không dồn km của anh A cho anh B

#### Scenario: Kết thúc hoặc hủy mà thiếu km
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy ở 1.010
- **WHEN** chuyến kết thúc hoặc bị hủy mà không ghi km
- **THEN** hệ thống báo thiếu km kết thúc

### Requirement: Km chạy ngược thì báo lỗi
Xếp theo giờ, km của các mốc và lần bàn giao MUST NOT giảm; nếu giảm, hệ thống báo lỗi kèm hai số km bị ngược. Các mốc cùng giờ được xếp theo km. Riêng km kết thúc hoặc km hủy nhỏ hơn mốc trước thì theo quy tắc "Km cuối là số lớn nhất đã ghi".

#### Scenario: Km bàn giao nhỏ hơn mốc trước
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy ở 1.050 lúc 09:00
- **WHEN** bàn giao lúc 10:00 ghi km 1.040
- **THEN** hệ thống báo km bị ngược từ 1.050 xuống 1.040

#### Scenario: Hai mốc cùng một phút
- **GIVEN** chuyến bắt đầu ở km 1.000 lúc 08:00
- **WHEN** hai mốc cùng lúc 09:00 ghi km 1.021 và 1.020
- **THEN** hệ thống xếp 1.020 trước 1.021 và không báo lỗi

### Requirement: Chờ người nhận thì xe không được chạy thêm km
Khi đã bàn giao mà chưa có người nhận, hệ thống SHALL trả về các chặng đã xong. Nếu có km phát sinh sau km bàn giao, hệ thống MUST báo lỗi thiếu người nhận.

#### Scenario: Đang chờ người nhận
- **GIVEN** chuyến bắt đầu ở km 1.000, đến điểm lấy ở 1.020
- **WHEN** anh A bàn giao ở 1.040 và chưa có người nhận
- **THEN** chuyến có một chặng của anh A 40 km, có hàng 20

#### Scenario: Có km sau bàn giao mà chưa có người nhận
- **GIVEN** anh A đã bàn giao ở km 1.040 và chưa có người nhận
- **WHEN** có mốc ở km 1.060
- **THEN** hệ thống báo có km chạy khi chưa có người nhận
