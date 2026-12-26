# driver-shifts Specification

## Purpose

Quy định lái xe mở ca, nhận xe, trả xe và kết thúc ca ra sao, và khi nào hệ thống tự kết thúc ca, để mỗi km và mỗi giờ làm thuộc đúng một ca. Mọi giờ trong tài liệu này là giờ Việt Nam.

## Requirements

### Requirement: Mở ca
Lái xe SHALL mở được ca X, X/2 hoặc Y/2 khi chưa có ca nào đang mở. Đã có ca đang mở thì hệ thống MUST từ chối và giữ nguyên ca đó.

#### Scenario: Mở ca đầu tiên
- **GIVEN** anh A chưa có ca đang mở
- **WHEN** anh A mở ca X lúc 08:15 ngày 21/10/2026
- **THEN** ca được lưu với giờ vào 08:15 và ngày làm việc 21/10/2026

#### Scenario: Mở ca lúc nửa đêm
- **WHEN** anh A mở ca Y/2 lúc 01:30 ngày 22/10/2026
- **THEN** ca được lưu với ngày làm việc 21/10/2026

#### Scenario: Đã có ca đang mở
- **GIVEN** anh A có ca X mở từ 08:15
- **WHEN** anh A mở thêm ca Y/2
- **THEN** hệ thống từ chối và báo đang có ca mở từ 08:15

#### Scenario: Bấm mở ca hai lần cùng lúc
- **WHEN** điện thoại của anh A gửi hai yêu cầu mở ca cùng lúc
- **THEN** đúng một ca được lưu, yêu cầu kia bị từ chối với thông báo đang có ca mở

### Requirement: Nhận xe khi mở ca
Lái xe SHALL chọn được xe khi mở ca. Không chọn thì lấy xe đang được giao cho lái xe đó. Không có xe nào thì ca vẫn mở được. Km nhận xe SHALL tự lấy số đồng hồ gần nhất của xe.

#### Scenario: Dùng xe được giao
- **GIVEN** anh A được giao xe 51C-888.88, đồng hồ 10.000 km
- **WHEN** anh A mở ca mà không chọn xe
- **THEN** ca nhận xe 51C-888.88 ở km 10.000

#### Scenario: Chọn xe khác
- **GIVEN** anh A được giao xe 51C-888.88
- **WHEN** anh A mở ca và chọn xe 51C-777.77, đồng hồ 5.000 km
- **THEN** ca nhận xe 51C-777.77 ở km 5.000

#### Scenario: Chưa có xe
- **GIVEN** anh A không được giao xe nào
- **WHEN** anh A mở ca mà không chọn xe
- **THEN** ca được mở và chưa có lần nhận xe nào

### Requirement: Bắt đầu chuyến thì ca nhận luôn xe của chuyến
Khi lái xe bắt đầu hoặc nhận một chuyến, ca SHALL nhận xe của chuyến đó nếu chưa giữ. Xe đang giữ trước đó được trả ở số km cuối cùng mà ca này đã ghi cho xe đó. Xe cũ còn chuyến đang chạy thì hệ thống MUST từ chối.

#### Scenario: Chuyến dùng xe khác xe đang giữ
- **GIVEN** ca của anh A nhận xe thứ nhất ở km 10.000 và có mốc cuối trên xe đó ở 10.050
- **WHEN** anh A bắt đầu chuyến trên xe thứ hai, đồng hồ 50.000 km
- **THEN** xe thứ nhất được trả ở km 10.050 và ca nhận xe thứ hai ở km 50.000

#### Scenario: Xe cũ chưa chạy
- **GIVEN** ca của anh A nhận xe thứ nhất ở km 10.000 và chưa ghi km nào
- **WHEN** anh A bắt đầu chuyến trên xe thứ hai
- **THEN** xe thứ nhất được trả ở km 10.000

#### Scenario: Còn chuyến rỗng trên xe cũ
- **GIVEN** anh A đang chạy chuyến rỗng trên xe thứ nhất
- **WHEN** anh A bắt đầu chuyến có hàng trên xe thứ hai
- **THEN** hệ thống từ chối và báo phải kết thúc chuyến rỗng trước

### Requirement: Trả xe và nhận xe khác giữa ca
Lái xe SHALL trả được xe giữa ca bằng cách nhập số km, rồi nhận xe khác. Km trả MUST NOT nhỏ hơn số đồng hồ của xe và MUST NOT lớn hơn số đó quá 600 km. Còn chuyến chưa xong thì hệ thống MUST từ chối trả xe.

#### Scenario: Đổi xe giữa ca
- **GIVEN** ca nhận xe thứ nhất ở km 10.000, chuyến cuối kết thúc ở 10.050
- **WHEN** anh A trả xe thứ nhất ở km 10.070 rồi nhận xe thứ hai, đồng hồ 50.000
- **THEN** ca có hai lần nhận xe: 10.000 – 10.070, và từ 50.000

#### Scenario: Km về bãi sau chuyến cuối
- **GIVEN** ca nhận xe ở km 10.000, có một chuyến từ 10.000 đến 10.050
- **WHEN** anh A trả xe ở km 10.080
- **THEN** lần nhận xe ghi 10.000 – 10.080, còn chặng của chuyến vẫn là 50 km

#### Scenario: Km nhỏ hơn đồng hồ
- **GIVEN** đồng hồ xe đang là 10.050
- **WHEN** anh A trả xe ở km 10.049
- **THEN** hệ thống từ chối và xe vẫn thuộc ca

#### Scenario: Km lớn quá mức
- **GIVEN** đồng hồ xe đang là 10.050
- **WHEN** anh A trả xe ở km 10.651
- **THEN** hệ thống từ chối; ở km 10.650 thì nhận

#### Scenario: Còn chuyến chưa xong
- **GIVEN** anh A đang chạy một chuyến
- **WHEN** anh A trả xe
- **THEN** hệ thống từ chối, chuyến và xe không đổi

#### Scenario: Trả xe và bắt đầu chuyến cùng lúc
- **GIVEN** ca của anh A đang giữ xe 29C-12345 và có một chuyến chờ chạy trên xe đó
- **WHEN** việc bắt đầu chuyến được lưu trước việc trả xe
- **THEN** việc trả xe bị từ chối và chuyến đang chạy

### Requirement: Kết thúc ca khi mọi chuyến đã xong
Lái xe SHALL kết thúc được ca khi không còn chuyến nào đã bắt đầu mà chưa kết thúc hoặc bàn giao. Ca đã chạy chuyến mà chưa trả xe thì MUST nhập số km cuối. Chuyến còn chờ chạy không cản việc kết thúc ca.

#### Scenario: Kết thúc ca bình thường
- **GIVEN** ca nhận xe ở km 20.000, chuyến cuối kết thúc ở 20.090
- **WHEN** anh A kết thúc ca với km 20.090
- **THEN** ca kết thúc và xe được trả ở km 20.090

#### Scenario: Còn chuyến đang chạy
- **GIVEN** anh A đang chạy đơn ASG-100 bằng xe 29C-12345
- **WHEN** anh A kết thúc ca
- **THEN** hệ thống từ chối và nêu tên lái xe, xe 29C-12345, đơn ASG-100

#### Scenario: Đã giao xong nhưng chưa bấm Kết thúc
- **GIVEN** chuyến của anh A đã trả xong mọi điểm, chưa bấm Kết thúc
- **WHEN** anh A kết thúc ca
- **THEN** hệ thống từ chối và báo phải kết thúc chuyến trước

#### Scenario: Thiếu km cuối
- **GIVEN** ca đã chạy một chuyến và chưa trả xe
- **WHEN** anh A kết thúc ca mà không nhập km
- **THEN** hệ thống từ chối và báo thiếu km cuối

#### Scenario: Chỉ có chuyến chờ chạy
- **GIVEN** ca chưa chạy chuyến nào, có một chuyến đang chờ chạy
- **WHEN** anh A kết thúc ca mà không nhập km
- **THEN** ca kết thúc, xe được trả ở km lúc nhận, chuyến vẫn chờ chạy

#### Scenario: Bấm kết thúc lần nữa
- **GIVEN** ca của anh A đã kết thúc lúc 17:00
- **WHEN** anh A bấm kết thúc ca lúc 17:01
- **THEN** hệ thống trả về ca đã kết thúc lúc 17:00 và không đổi gì

#### Scenario: Chưa từng có ca
- **GIVEN** anh A chưa có ca nào
- **WHEN** anh A kết thúc ca
- **THEN** hệ thống báo không tìm thấy ca

#### Scenario: Kết thúc ca của người khác
- **WHEN** anh B kết thúc ca của anh A trên app
- **THEN** hệ thống từ chối và ca của anh A vẫn mở

#### Scenario: Kết thúc ca và nhận chuyến cùng lúc
- **GIVEN** ca của anh B đang mở, một chuyến đang chờ anh B nhận
- **WHEN** anh B kết thúc ca và nhận chuyến cùng lúc
- **THEN** đúng một việc được lưu: ca kết thúc và chuyến vẫn chờ, hoặc chuyến được nhận và ca vẫn mở

### Requirement: Điều hành kết thúc ca hộ
Điều hành SHALL kết thúc được ca của lái xe bằng cách nhập số km cuối. Chuyến chưa giao xong được bàn giao ở số km đó và chờ người nhận. Chuyến đã giao xong mà chưa bấm Kết thúc thì được kết thúc ở số km đó.

#### Scenario: Ca còn chuyến đang giao
- **GIVEN** chuyến của anh A bắt đầu ở km 1.000, đến điểm lấy ở 1.020, đang giao
- **WHEN** điều hành kết thúc ca của anh A với km 1.040
- **THEN** ca kết thúc, chuyến chờ đổi lái, anh A có 40 km gồm 20 có hàng

#### Scenario: Ca còn chuyến đã giao xong
- **GIVEN** chuyến của anh A trả xong ở km 1.090, chưa bấm Kết thúc
- **WHEN** điều hành kết thúc ca của anh A với km 1.100
- **THEN** chuyến hoàn thành ở km 1.100 và ca kết thúc

#### Scenario: Km không hợp lệ
- **GIVEN** chuyến đang giao có mốc gần nhất ở km 1.020
- **WHEN** điều hành kết thúc ca với km 1.010
- **THEN** hệ thống từ chối, ca vẫn mở và chuyến không đổi

#### Scenario: Hai người cùng kết thúc một ca
- **GIVEN** ca của anh A không còn chuyến nào
- **WHEN** anh A và điều hành cùng kết thúc ca với km 10.080 và 10.090
- **THEN** ca được kết thúc một lần với số km của người lưu trước

### Requirement: Hạn tự kết thúc ca
Hạn của ca X/2 SHALL là 20:00 của ngày làm việc; ca X và Y/2 là 08:00 hôm sau. Hạn phải muộn hơn giờ vào ca ít nhất 4 giờ với ca X và Y/2; chưa đủ thì lùi 24 giờ. Ca X/2 vào sau hạn thì lùi 12 giờ. Ngày của hạn tính từ ngày làm việc 08:00 – 08:00, được vào sớm 2 giờ.

#### Scenario: Ca X/2
- **WHEN** ca X/2 bắt đầu 08:30 ngày 21/10/2026
- **THEN** hạn là 20:00 ngày 21/10/2026

#### Scenario: Ca X
- **WHEN** ca X bắt đầu 08:15 ngày 21/10/2026
- **THEN** hạn là 08:00 ngày 22/10/2026

#### Scenario: Ca Y/2 bắt đầu buổi tối
- **WHEN** ca Y/2 bắt đầu 20:30 ngày 21/10/2026
- **THEN** hạn là 08:00 ngày 22/10/2026

#### Scenario: Ca Y/2 bắt đầu sau nửa đêm
- **WHEN** ca Y/2 bắt đầu 01:30 ngày 22/10/2026
- **THEN** hạn là 08:00 ngày 22/10/2026

#### Scenario: Vào sớm trong 2 giờ
- **WHEN** ca X bắt đầu 07:30 và ca X/2 bắt đầu 07:40 ngày 27/10/2026
- **THEN** hạn lần lượt là 08:00 ngày 28/10 và 20:00 ngày 27/10

#### Scenario: Ca Y/2 vào sát hạn
- **WHEN** ca Y/2 bắt đầu 05:00 ngày 22/10/2026
- **THEN** hạn là 08:00 ngày 23/10/2026, vì 08:00 ngày 22/10 chỉ cách 3 giờ

#### Scenario: Ca X/2 vào buổi tối
- **WHEN** ca X/2 bắt đầu 20:30 ngày 21/10/2026
- **THEN** hạn là 08:00 ngày 22/10/2026

### Requirement: Tự kết thúc ca đến hạn
Mỗi 30 phút, hệ thống SHALL kết thúc các ca đã đến hạn và không còn chuyến chưa xong. Giờ kết thúc là đúng giờ hạn, hoặc giờ của việc cuối cùng trong ca nếu muộn hơn. Ca còn chuyến chưa xong thì MUST để nguyên và xét lại ở lần sau.

#### Scenario: Đúng giờ hạn
- **GIVEN** ca X/2 bắt đầu 08:30 ngày 21/10/2026, không còn chuyến
- **WHEN** hệ thống chạy lúc 20:00
- **THEN** ca kết thúc lúc 20:00

#### Scenario: Chạy trễ sau nửa đêm
- **GIVEN** ca X/2 bắt đầu 08:30 ngày 21/10/2026, hệ thống bị tắt từ 19:00
- **WHEN** hệ thống chạy lại lúc 01:30 ngày 22/10/2026
- **THEN** ca kết thúc với giờ 20:00 ngày 21/10/2026

#### Scenario: Ca X chưa đến hạn lúc nửa đêm
- **GIVEN** ca X bắt đầu 08:15 ngày 21/10/2026
- **WHEN** hệ thống chạy lúc 00:30 ngày 22/10/2026
- **THEN** ca vẫn mở

#### Scenario: Việc cuối cùng sau giờ hạn
- **GIVEN** ca X/2 có chuyến kết thúc lúc 20:12
- **WHEN** hệ thống chạy lúc 20:30
- **THEN** ca kết thúc lúc 20:12

#### Scenario: Còn chuyến chưa xong
- **GIVEN** ca X/2 đã quá 20:00, chuyến của ca đang giao
- **WHEN** hệ thống chạy lúc 20:30
- **THEN** ca vẫn mở và chuyến không đổi

#### Scenario: Đã giao xong nhưng chưa bấm Kết thúc
- **GIVEN** ca X/2 đã quá 20:00, chuyến đã trả xong mọi điểm, chưa bấm Kết thúc
- **WHEN** hệ thống chạy lúc 20:30
- **THEN** ca vẫn mở

#### Scenario: Chuyến đã bàn giao
- **GIVEN** ca X/2 đã quá 20:00, chuyến của ca đã bàn giao và đang chờ người nhận
- **WHEN** hệ thống chạy lúc 20:30
- **THEN** ca kết thúc lúc 20:00

#### Scenario: Một ca bị lỗi
- **GIVEN** hai ca đã đến hạn, ca thứ nhất gặp lỗi khi lưu
- **WHEN** hệ thống chạy
- **THEN** ca thứ hai vẫn được kết thúc và lỗi của ca thứ nhất được ghi lại

#### Scenario: Tự kết thúc và lái xe kết thúc cùng lúc
- **GIVEN** ca X/2 của anh A đã đến hạn
- **WHEN** anh A bấm kết thúc ca lúc 20:00 với km 1.080, và được lưu trước hệ thống
- **THEN** ca giữ giờ và km của anh A

#### Scenario: Tự kết thúc và bắt đầu chuyến cùng lúc
- **GIVEN** ca X/2 của anh A đã đến hạn, có một chuyến chờ chạy
- **WHEN** việc bắt đầu chuyến được lưu trước việc tự kết thúc ca
- **THEN** ca vẫn mở và chuyến đang chạy

### Requirement: Km trả xe khi hệ thống tự kết thúc ca
Khi tự kết thúc ca còn giữ xe, hệ thống SHALL trả xe ở số km cuối cùng mà ca này đã ghi cho xe đó; chưa ghi km nào thì lấy km lúc nhận xe. Hệ thống MUST NOT đổi số đồng hồ của xe.

#### Scenario: Có chuyến đã hoàn thành
- **GIVEN** ca nhận xe ở km 1.000, chuyến cuối kết thúc ở 1.080
- **WHEN** hệ thống tự kết thúc ca
- **THEN** xe được trả ở km 1.080

#### Scenario: Chưa chạy chuyến nào
- **GIVEN** ca của anh A nhận xe ở km 1.000 và không ghi km nào, sau đó anh B chạy xe đó đến 1.200
- **WHEN** hệ thống tự kết thúc ca của anh A
- **THEN** xe được trả ở km 1.000, anh A không nhận 200 km của anh B

#### Scenario: Đã trả xe trước đó
- **GIVEN** ca đã trả xe thứ nhất ở km 10.050 và xe thứ hai ở km 60
- **WHEN** hệ thống tự kết thúc ca
- **THEN** hai lần nhận xe và số đồng hồ của hai xe không đổi
