# shift-km-records Specification

## Purpose

Lưu ca trực, xe nhận trong ca và từng chặng lái, sao cho mỗi km thuộc đúng một lái xe và một ca, làm nền để đánh giá KPI.

## Requirements

### Requirement: Mỗi lái xe có tối đa một ca đang mở
Mỗi lái xe MUST có tối đa một ca chưa kết thúc. Giờ kết thúc MUST NOT trước giờ bắt đầu.

#### Scenario: Mở ca thứ hai
- **GIVEN** anh A có ca đang mở từ 06:00 ngày 01/12/2026
- **WHEN** mở thêm một ca cho anh A
- **THEN** hệ thống từ chối

#### Scenario: Bấm mở ca hai lần cùng lúc
- **GIVEN** anh A không có ca đang mở
- **WHEN** hai yêu cầu mở ca cho anh A đến cùng lúc
- **THEN** chỉ một ca được lưu, yêu cầu còn lại bị từ chối

#### Scenario: Giờ kết thúc trước giờ bắt đầu
- **GIVEN** ca bắt đầu 06:00 ngày 01/12/2026
- **WHEN** ghi giờ kết thúc 05:00 ngày 01/12/2026
- **THEN** hệ thống từ chối

### Requirement: Ngày làm việc của ca đổi lúc 06:00
Hệ thống SHALL tự tính ngày làm việc từ giờ bắt đầu ca theo giờ Việt Nam. Ca bắt đầu trước 06:00 MUST tính vào ngày hôm trước.

#### Scenario: Bắt đầu lúc 05:59
- **WHEN** ca bắt đầu lúc 05:59 ngày 02/12/2026
- **THEN** ngày làm việc là 01/12/2026

#### Scenario: Bắt đầu lúc 06:00
- **WHEN** ca bắt đầu lúc 06:00 ngày 02/12/2026
- **THEN** ngày làm việc là 02/12/2026

#### Scenario: Bắt đầu lúc 01:00 ngày đầu tháng
- **WHEN** ca bắt đầu lúc 01:00 ngày 01/12/2026
- **THEN** ngày làm việc là 30/11/2026, thuộc tháng 11

### Requirement: Chưa xong chuyến thì không kết thúc được ca
Hệ thống MUST từ chối kết thúc ca khi ca còn chặng lái chưa kết thúc. Hệ thống cũng MUST từ chối thêm chặng đang chạy vào ca đã kết thúc.

#### Scenario: Kết thúc ca khi còn chuyến
- **GIVEN** ca của anh A có một chặng chưa kết thúc
- **WHEN** kết thúc ca
- **THEN** hệ thống từ chối và ca vẫn mở

#### Scenario: Kết thúc ca sau khi bàn giao
- **GIVEN** anh A đã bàn giao chuyến và chặng của anh A đã kết thúc ở km 1.040
- **WHEN** kết thúc ca
- **THEN** hệ thống lưu giờ kết thúc ca

#### Scenario: Nhận chuyến vào ca đã kết thúc
- **GIVEN** ca của anh A đã kết thúc
- **WHEN** thêm một chặng đang chạy vào ca đó
- **THEN** hệ thống từ chối

#### Scenario: Nhận chuyến và kết thúc ca cùng lúc
- **GIVEN** ca của anh A đang mở và không có chặng nào
- **WHEN** nhận chuyến và kết thúc ca xảy ra cùng lúc
- **THEN** chỉ một trong hai việc được lưu

### Requirement: Mỗi ca giữ một xe tại một thời điểm
Một ca SHALL nhận được nhiều xe lần lượt. Tại một thời điểm, ca MUST có tối đa một xe chưa trả. Km lúc trả xe MUST NOT nhỏ hơn km lúc nhận.

#### Scenario: Nhận xe thứ hai khi chưa trả xe đầu
- **GIVEN** ca của anh A đang giữ xe 29C-12345
- **WHEN** ghi nhận thêm xe 29C-67890 cho ca đó
- **THEN** hệ thống từ chối

#### Scenario: Km lúc trả xe nhỏ hơn lúc nhận
- **GIVEN** ca nhận xe ở km 1.000
- **WHEN** trả xe ở km 990
- **THEN** hệ thống từ chối

### Requirement: Chặng lái thuộc đúng lái xe và ca của người đó
Chặng lái gắn với ca MUST gắn với ca của chính người lái chặng đó. Mỗi chuyến MUST có tối đa một chặng chưa kết thúc và không có hai chặng trùng số thứ tự.

#### Scenario: Gắn chặng vào ca của người khác
- **GIVEN** anh A và anh B mỗi người có một ca đang mở
- **WHEN** lưu chặng do anh A lái nhưng gắn vào ca của anh B
- **THEN** hệ thống từ chối

#### Scenario: Hai chặng đang chạy trong một chuyến
- **GIVEN** chuyến có chặng 1 của anh A chưa kết thúc
- **WHEN** thêm chặng 2 của anh B cho chuyến đó
- **THEN** hệ thống từ chối

### Requirement: Km của chặng luôn khớp số đồng hồ
Hệ thống SHALL tự tính km tổng bằng km cuối trừ km đầu, và km không hàng bằng km tổng trừ km có hàng. Km cuối MUST NOT nhỏ hơn km đầu. Chặng có km cuối MUST có km đầu. Chặng đã kết thúc của lái xe công ty MUST có km cuối; chặng của xe thuê ngoài được để trống vì không tính KPI. Km có hàng MUST NOT âm hoặc lớn hơn km tổng.

#### Scenario: Hai người chạy một chuyến
- **GIVEN** chặng 1 của anh A từ km 1.000 đến 1.040, có hàng 20 km
- **AND** chặng 2 của anh B từ km 1.040 đến 1.100, có hàng 50 km
- **WHEN** đọc km của hai chặng
- **THEN** anh A có 40 km, gồm 20 km không hàng
- **AND** anh B có 60 km, gồm 10 km không hàng

#### Scenario: Km ngược
- **WHEN** lưu chặng từ km 1.100 đến km 1.040
- **THEN** hệ thống từ chối

#### Scenario: Có km cuối mà thiếu km đầu
- **WHEN** lưu chặng có km cuối 5.000 nhưng không có km đầu
- **THEN** hệ thống từ chối, không tính chặng đó là 0 km

#### Scenario: Kết thúc chặng mà thiếu km cuối
- **GIVEN** anh A đang chạy một chặng bắt đầu ở km 1.000
- **WHEN** kết thúc chặng mà không nhập km cuối
- **THEN** hệ thống từ chối, không tính chặng đó là 0 km

#### Scenario: Xe thuê ngoài không có số km
- **GIVEN** một chặng của xe thuê ngoài, không gắn với lái xe nào của công ty
- **WHEN** kết thúc chặng mà không nhập km cuối
- **THEN** hệ thống lưu bình thường

#### Scenario: Km có hàng lớn hơn km tổng
- **WHEN** lưu chặng từ km 1.000 đến 1.040 với 50 km có hàng
- **THEN** hệ thống từ chối

#### Scenario: Chặng chưa kết thúc
- **WHEN** lưu chặng bắt đầu ở km 1.000 và chưa có km cuối
- **THEN** km tổng và km không hàng là 0

### Requirement: Mỗi chuyến có tối đa một báo cáo sai km chờ xử lý
Mỗi chuyến MUST có tối đa một báo cáo sai km đang chờ xử lý. Báo cáo đã xử lý hoặc đã từ chối không bị giới hạn.

#### Scenario: Báo sai km hai lần
- **GIVEN** chuyến có một báo cáo sai km đang chờ
- **WHEN** gửi thêm một báo cáo sai km cho chuyến đó
- **THEN** hệ thống từ chối

#### Scenario: Báo lại sau khi đã xử lý
- **GIVEN** báo cáo trước của chuyến đã được xử lý
- **WHEN** gửi báo cáo mới
- **THEN** hệ thống lưu báo cáo mới

### Requirement: Không đăng ký tăng ca trùng
Mỗi lái xe MUST có tối đa một đăng ký tăng ca cho cùng ngày và cùng loại ca.

#### Scenario: Đăng ký hai lần
- **GIVEN** anh A đã đăng ký tăng ca cả ngày cho 05/12/2026
- **WHEN** anh A đăng ký tăng ca cả ngày cho 05/12/2026 lần nữa
- **THEN** hệ thống từ chối

### Requirement: Không xóa ca đã có chặng
Hệ thống MUST từ chối xóa ca đã có chặng lái, để không mất km của lái xe.

#### Scenario: Xóa ca có 40 km
- **GIVEN** ca của anh A có một chặng 40 km
- **WHEN** xóa ca đó
- **THEN** hệ thống từ chối và chặng vẫn còn
