# shift-kpi Specification

## Purpose

Cộng km các chặng theo ca và tính đầy đủ KPI của ca, gồm km ngoài chuyến, số chuyến, số điểm đã giao, giờ làm, công (X, X/2, Y/2), giờ chờ ở kho và số lần báo sai km, mà không km nào bị cộng hai lần.

## Requirements

### Requirement: Km ca là tổng các chặng của đúng ca đó
Km của ca SHALL là tổng các chặng gắn với ca đó. Hệ thống MUST NOT cộng chặng của ca khác, kể cả khi cùng một lái xe.

#### Scenario: Nhận lại chuyến ở ca sau
- **GIVEN** một chuyến 100 km có ba chặng: anh A ca 1 đi 40 km (có hàng 20), anh B đi 30 km (có hàng 30), anh A ca 3 đi 30 km (có hàng 20)
- **WHEN** tính km từng ca
- **THEN** ca 1 có 40 km gồm 20 có hàng, ca 3 có 30 km gồm 20 có hàng
- **AND** ba ca cộng lại đúng 100 km

#### Scenario: Ca mới không nhận km của ca cũ
- **GIVEN** anh A chạy một chuyến 100 km ở ca trước
- **WHEN** anh A mở ca mới và chưa chạy chuyến nào
- **THEN** ca mới có 0 km
- **AND** sau khi chạy một chuyến 50 km có hàng, ca mới có 50 km, có hàng 50, không hàng 0

#### Scenario: Xe thuê ngoài không tính vào ca
- **GIVEN** một chuyến dùng xe thuê ngoài (không có lái xe công ty hoặc do lái xe công ty lái)
- **WHEN** tính KPI của một ca bất kỳ
- **THEN** chuyến đó không được cộng km hay số chuyến vào ca

### Requirement: Km ngoài chuyến là km đồng hồ trừ km các chặng
Km ngoài chuyến SHALL bằng tổng km đồng hồ của các lần nhận xe trong ca trừ tổng km các chặng của ca, và được tính là không hàng.

#### Scenario: Về bãi sau khi trả hàng
- **GIVEN** ca nhận xe ở km 10.000 và trả xe ở 10.080
- **AND** ca có một chuyến 50 km từ 10.000 đến 10.050, có hàng 40
- **WHEN** tính KPI
- **THEN** km ngoài chuyến là 30
- **AND** cả ca là 80 km, có hàng 40, không hàng 40

#### Scenario: Đổi xe giữa ca
- **GIVEN** ca dùng xe thứ nhất từ km 10.000 đến 10.070, xe thứ hai từ 50.000 đến 50.100
- **AND** chuyến trên xe thứ nhất dài 50 km gồm 40 có hàng, chuyến trên xe thứ hai dài 80 km gồm 70 có hàng
- **WHEN** tính KPI
- **THEN** km ngoài chuyến là 40
- **AND** cả ca là 170 km, có hàng 110, không hàng 60

### Requirement: Chưa đủ số đồng hồ thì km ngoài chuyến là chưa biết
Khi một lần nhận xe thiếu km nhận hoặc km trả, hoặc ca có chặng mà không có lần nhận xe nào, km ngoài chuyến MUST là "chưa biết", không phải 0. Tổng km của ca lúc đó chỉ gồm km các chặng.

#### Scenario: Chưa trả xe
- **GIVEN** ca nhận xe ở km 10.000 và chưa trả xe
- **AND** ca có một chuyến 50 km
- **WHEN** tính KPI
- **THEN** km ngoài chuyến là chưa biết, tổng km của ca là 50

#### Scenario: Ca cũ không ghi lần nhận xe
- **GIVEN** ca có một chuyến 50 km nhưng không có lần nhận xe nào
- **WHEN** tính KPI
- **THEN** km ngoài chuyến là chưa biết

### Requirement: Km các chặng vượt km đồng hồ thì phải báo
Khi tổng km các chặng lớn hơn km đồng hồ, hệ thống SHALL lấy km ngoài chuyến là 0 và báo số km vượt để người quản lý kiểm tra. Hệ thống MUST NOT tự trừ km của chặng nào.

#### Scenario: Tổng các chặng vượt đồng hồ do số liệu lệch
- **GIVEN** ca nhận xe ở km 1.000 và trả xe ở 1.100 (đồng hồ tăng 100 km)
- **AND** dữ liệu các chặng của ca cộng lại là 140 km
- **WHEN** tính KPI
- **THEN** tổng km của ca là 140, km ngoài chuyến là 0
- **AND** hệ thống báo các chặng vượt đồng hồ 40 km

### Requirement: KPI gồm cả chuyến hủy và km ngoài chuyến
Tổng km của ca SHALL bằng km có hàng, cộng km không hàng trong chuyến, cộng km ngoài chuyến. Chuyến hủy, chuyến rỗng và chuyến bảo dưỡng đều được tính.

#### Scenario: Một ca đủ các loại km
- **GIVEN** ca có chuyến hoàn thành với 120 km có hàng và 80 km không hàng
- **AND** ca có chuyến hủy với 30 km có hàng và 10 km không hàng
- **AND** km đồng hồ của ca là 255
- **WHEN** tính KPI
- **THEN** km ngoài chuyến là 15
- **AND** cả ca là 255 km, có hàng 150, không hàng 105

### Requirement: Đếm số chuyến và số điểm đã giao của ca
Mỗi chuyến có ít nhất một chặng trong ca SHALL được đếm một lần, dù ca có nhiều chặng của chuyến đó và dù chuyến bị hủy. Mỗi điểm trả SHALL được đếm cho ca đã bấm hoàn thành điểm đó.

#### Scenario: Một chuyến hai người chạy, mỗi người giao một điểm
- **GIVEN** chuyến có hai điểm trả, anh A giao điểm thứ nhất rồi bàn giao, anh B giao điểm thứ hai
- **WHEN** tính KPI từng ca
- **THEN** mỗi ca có 1 chuyến và 1 điểm đã giao

#### Scenario: Lái đi lái lại trong cùng ca
- **GIVEN** trong cùng một ca, anh A lái chặng 1 và chặng 3 của một chuyến
- **WHEN** tính KPI ca của anh A
- **THEN** ca có 1 chuyến

#### Scenario: Chuyến hủy và chuyến rỗng
- **GIVEN** ca có một chuyến hoàn thành, một chuyến hủy đã chạy 40 km và một chuyến rỗng 38 km
- **WHEN** tính KPI
- **THEN** ca có 3 chuyến

### Requirement: Tính giờ làm và công thực tế của ca
Ngày công SHALL tính từ 08:00 đến 08:00 hôm sau theo giờ Việt Nam (`Asia/Ho_Chi_Minh`), được vào sớm 2 giờ (mốc đổi ngày 06:00). Mỗi khung ngày (08:00 – 20:00) và đêm (20:00 – 08:00) cần từ 6 giờ để đạt nửa công (`X`, `X/2`, `Y/2`). Ca đã kết thúc không đủ 6 giờ ở cả hai khung MUST trả thiếu giờ; ca đang mở tạm tính nửa công theo khung nhiều giờ hơn (tính tối đa tới 08:00 hôm sau).

#### Scenario: Ca đủ cả khung ngày và khung đêm
- **GIVEN** ca bắt đầu lúc 08:00 ngày 21/10/2026 và kết thúc lúc 06:00 ngày 22/10/2026 (giờ Việt Nam)
- **WHEN** tính KPI ca
- **THEN** ngày công là 21/10/2026, giờ ngày là 12 giờ, giờ đêm là 10 giờ, công là X (1,0)

#### Scenario: Ca đêm vào sau nửa đêm
- **GIVEN** ca bắt đầu lúc 01:30 ngày 22/10/2026 và kết thúc lúc 08:00 ngày 22/10/2026 (giờ Việt Nam)
- **WHEN** tính KPI ca
- **THEN** ngày công là 21/10/2026, giờ ngày là 0 giờ, giờ đêm là 6,5 giờ, công là Y/2 (0,5)

#### Scenario: Ca sáng vào sớm lúc 06:30
- **GIVEN** ca bắt đầu lúc 06:30 ngày 21/10/2026 và kết thúc lúc 14:30 ngày 21/10/2026 (giờ Việt Nam)
- **WHEN** tính KPI ca
- **THEN** ngày công là 21/10/2026, giờ ngày (từ 08:00 đến 14:30) là 6,5 giờ, giờ đêm là 0 giờ, công là X/2 (0,5)

#### Scenario: Ca đã kết thúc nhưng không đủ 6 giờ ở cả hai khung
- **GIVEN** ca bắt đầu lúc 16:00 và kết thúc lúc 23:00 ngày 21/10/2026 (4 giờ ngày, 3 giờ đêm)
- **WHEN** tính KPI ca
- **THEN** hệ thống trả kết quả thiếu giờ (không tự gán công X, X/2 hay Y/2)

#### Scenario: Ca đang mở chưa đủ 6 giờ
- **GIVEN** ca bắt đầu lúc 08:00 ngày 21/10/2026 và chưa kết thúc, thời điểm tính là 11:00 cùng ngày
- **WHEN** tính KPI ca
- **THEN** giờ ngày là 3 giờ, ca tạm tính công X/2 (0,5)

### Requirement: Tính giờ chờ ở kho của ca
Giờ chờ ở kho của ca SHALL là tổng số phút chờ đóng hàng (`arrived_pickup` → `left_pickup`) và chờ hạ hàng (`arrived_delivery` → `completed`) nằm trong khoảng thời gian cầm lái của các chặng thuộc ca đó. Khoảng thời gian xe chờ đổi lái khi chưa có ai cầm chặng MUST NOT cộng cho bất kỳ ca nào.

#### Scenario: Chuyến một lái xe không đảo lái
- **GIVEN** anh A chạy một chuyến: đóng hàng 08:00 – 08:40 (40 phút), di chuyển 08:40 – 09:20, hạ hàng 09:20 – 10:10 (50 phút)
- **WHEN** tính KPI ca của anh A
- **THEN** thời gian chờ ở kho của ca là 90 phút

#### Scenario: Đảo lái lúc đang chờ hạ hàng qua đêm
- **GIVEN** anh Thảo cầm chặng 1 từ 21:29 ngày 28/11 đến lúc bàn giao 05:31 ngày 29/11 (đóng hàng 21:29 – 22:49 mất 80 phút, đến điểm trả lúc 23:54)
- **AND** xe nằm chờ người nhận từ 05:31 đến 08:26 (175 phút không có chặng nào mở)
- **AND** anh Nam nhận chặng 2 từ 08:26 đến lúc hạ xong 14:10 ngày 29/11
- **WHEN** tính KPI hai ca
- **THEN** ca anh Thảo có 417 phút chờ ở kho (80 + 337), ca anh Nam có 344 phút chờ ở kho, và 175 phút khoảng trống không cộng cho ai

### Requirement: Đếm số lần báo sai km của ca
KPI của ca SHALL đếm số lần báo sai km phát sinh trong ca đó, bao gồm mọi trạng thái báo cáo (chờ xử lý, đã xử lý, đã từ chối).

#### Scenario: Ca có nhiều báo sai km ở các trạng thái khác nhau
- **GIVEN** trong ca anh A gửi 1 báo sai km đã được xử lý và 1 báo sai km bị từ chối
- **WHEN** tính KPI ca
- **THEN** số lần báo sai km của ca là 2
