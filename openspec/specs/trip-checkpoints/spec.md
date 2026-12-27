# trip-checkpoints Specification

## Purpose

Quy định lái xe ghi các mốc trên hành trình, thêm điểm trả, kết thúc chuyến và hủy chuyến đang chạy, kèm kiểm tra thứ tự mốc, giới hạn số km và tính lại bước chuyến cùng các chặng lái.

## Requirements

### Requirement: Bắt đầu chuyến và tự bắt đầu khi ghi mốc đầu tiên
Lái xe được giao chuyến SHALL bắt đầu được chuyến đang chờ chạy khi đang có ca mở. Nếu lái xe ghi mốc lấy hàng trên chuyến đang chờ chạy, hệ thống SHALL tự ghi mốc bắt đầu sớm hơn 1 giây với số đồng hồ hiện tại của xe và ghi giờ gửi lệnh nếu còn trống. Lái xe khác MUST bị từ chối.

#### Scenario: Bắt đầu chuyến có nhập km
- **GIVEN** anh A đang có ca mở, được giao chuyến chờ chạy trên xe đồng hồ 10.000 km
- **WHEN** anh A bấm bắt đầu với km 10.005 lúc 08:30
- **THEN** hệ thống lưu mốc bắt đầu ở 10.005 km lúc 08:30, mở chặng đầu tiên cho ca của anh A, chuyến sang bước đang bắt đầu và đồng hồ xe cập nhật lên 10.005 km

#### Scenario: Tự bắt đầu khi bấm đến điểm lấy
- **GIVEN** anh A đang có ca mở, chuyến chờ chạy chưa ghi giờ gửi lệnh, đồng hồ xe là 10.000 km
- **WHEN** anh A bấm đến điểm lấy ở 10.020 km lúc 09:00:00
- **THEN** hệ thống tự lưu mốc bắt đầu ở 10.000 km lúc 08:59:59, ghi giờ gửi lệnh, lưu mốc đến điểm lấy ở 10.020 km và mở chặng 10.000 – 10.020

#### Scenario: Chưa mở ca
- **GIVEN** anh A chưa có ca đang mở
- **WHEN** anh A bấm bắt đầu chuyến
- **THEN** hệ thống từ chối và chuyến vẫn chờ chạy

#### Scenario: Không có km và xe chưa có đồng hồ
- **GIVEN** xe chưa từng có số đồng hồ
- **WHEN** anh A bấm bắt đầu mà không nhập km
- **THEN** hệ thống từ chối và báo thiếu km bắt đầu

#### Scenario: Lái xe khác bấm mốc
- **GIVEN** chuyến được giao cho anh A
- **WHEN** anh B bấm bắt đầu hoặc ghi mốc cho chuyến đó
- **THEN** hệ thống từ chối và không lưu mốc nào

### Requirement: Chặn chạy chồng chuyến
Tại một thời điểm, mỗi lái xe và mỗi xe chỉ được chạy tối đa một chuyến, áp dụng thống nhất cho cả chuyến có hàng, chuyến rỗng và chuyến bảo dưỡng (không chạy song song). Hệ thống MUST từ chối bắt đầu chuyến mới nếu lái xe hay xe đang chạy bất kỳ chuyến nào khác, hoặc xe đang có chuyến chưa xong ở bước chờ đổi lái.

#### Scenario: Xe đang có chuyến chở hàng khác
- **GIVEN** anh A đang chạy chuyến hàng thứ nhất trên xe 29C-12345
- **WHEN** anh A bấm bắt đầu chuyến hàng thứ hai
- **THEN** hệ thống từ chối và chuyến thứ hai vẫn chờ chạy

#### Scenario: Xe có chuyến đang chờ đổi lái
- **GIVEN** xe 29C-12345 có một chuyến hàng đang ở bước chờ đổi lái
- **WHEN** anh B bấm bắt đầu một chuyến mới trên xe 29C-12345
- **THEN** hệ thống từ chối và báo xe đang có chuyến chờ bàn giao

#### Scenario: Chuyến rỗng không được chạy cùng lúc với chuyến hàng
- **GIVEN** anh A đang chạy chuyến hàng trên xe 29C-12345
- **WHEN** anh A bấm bắt đầu một chuyến rỗng trên xe đó
- **THEN** hệ thống từ chối cho tới khi chuyến hàng hoàn thành hoặc bàn giao

#### Scenario: Chuyến hàng không được bắt đầu khi đang chạy chuyến rỗng
- **GIVEN** anh A đang chạy chuyến rỗng trên xe 29C-12345
- **WHEN** anh A bấm bắt đầu chuyến hàng mới trên cùng xe 29C-12345
- **THEN** hệ thống từ chối và báo phải kết thúc hoặc bàn giao chuyến rỗng trước

### Requirement: Thứ tự mốc, điểm dừng hợp lệ và tính lại bước chuyến
Mốc gắn điểm dừng (`arrived_pickup`, `left_pickup`, `arrived_delivery`, `completed`) MUST trỏ tới đúng điểm thuộc đơn của chuyến; mốc `started`, `end`, `cancelled` MUST NOT gắn điểm dừng. Lái xe MUST NOT bấm đến điểm trả mới khi một điểm trả khác đã đến mà chưa hoàn thành. Sau mỗi mốc, hệ thống SHALL tính lại bước chuyến từ toàn bộ mốc rồi đổi qua hàm duy nhất của `tms-dieu-phoi`, đồng thời tính lại các chặng qua `tms-tinh-km`.

#### Scenario: Rời điểm lấy cuối chuyển sang đang giao
- **GIVEN** chuyến có hai điểm lấy và một điểm trả, anh A đã rời điểm lấy thứ nhất ở 10.020 km
- **WHEN** anh A bấm rời điểm lấy thứ hai ở 10.035 km
- **THEN** bước chuyến chuyển từ đã bắt đầu sang đang giao

#### Scenario: Trả xong mọi điểm chuyển sang đã giao
- **GIVEN** chuyến có hai điểm trả, đã hoàn thành điểm thứ nhất ở 10.060 km
- **WHEN** anh A bấm hoàn thành điểm thứ hai ở 10.090 km
- **THEN** bước chuyến chuyển sang đã giao và ghi giờ giao xong

#### Scenario: Đến điểm trả mới khi điểm trước chưa xong
- **GIVEN** chuyến có hai điểm trả, anh A đã bấm đến điểm trả thứ nhất ở 10.060 km nhưng chưa bấm hoàn thành
- **WHEN** anh A bấm đến điểm trả thứ hai ở 10.070 km
- **THEN** hệ thống từ chối và không lưu mốc mới

#### Scenario: Điểm dừng không thuộc đơn của chuyến
- **WHEN** anh A gửi mốc đến điểm lấy kèm mã điểm dừng của đơn khác
- **THEN** hệ thống từ chối và không lưu mốc

#### Scenario: Bấm trùng cùng một mốc hai lần cùng lúc
- **GIVEN** anh A đang ở bước đang giao tại điểm trả thứ nhất
- **WHEN** điện thoại gửi hai yêu cầu hoàn thành điểm trả thứ nhất ở 10.090 km cùng lúc
- **THEN** đúng một mốc được lưu, yêu cầu còn lại không tạo mốc trùng và trả về trạng thái đã lưu

### Requirement: Kiểm tra số km và thời gian khi ghi mốc
Mốc đến điểm lấy và mốc hoàn thành điểm trả MUST có số km. Số km nhập MUST NOT nhỏ hơn km của mốc gần nhất hay số đồng hồ xe, MUST NOT vượt quá giới hạn tăng 100 km (tại điểm lấy/trả) hoặc 600 km (chặng di chuyển) tính từ số lớn hơn giữa mốc gần nhất và đồng hồ xe. Mốc đến hoặc hoàn thành điểm trả MUST có km lớn hơn hẳn km mốc rời điểm lấy gần nhất. Thời gian mốc MUST NOT nằm ở tương lai và MUST NOT sớm hơn mốc trước. Ghi mốc chỉ nâng đồng hồ xe lên, không bao giờ hạ xuống.

#### Scenario: Vượt trần 100 km tại điểm lấy hàng
- **GIVEN** anh A đã bấm đến điểm lấy ở km 10.020, đồng hồ xe là 10.020
- **WHEN** anh A bấm rời điểm lấy với km 10.121
- **THEN** hệ thống từ chối; nhập 10.120 thì nhận

#### Scenario: Vượt trần 600 km trên chặng di chuyển
- **GIVEN** anh A đã bấm rời điểm lấy ở km 10.020, đồng hồ xe là 10.020
- **WHEN** anh A bấm đến điểm trả với km 10.621
- **THEN** hệ thống từ chối; nhập 10.620 thì nhận

#### Scenario: Km nhỏ hơn mốc trước hoặc đồng hồ xe
- **GIVEN** đồng hồ xe đang là 10.050 km
- **WHEN** anh A bấm đến điểm trả với km 10.049
- **THEN** hệ thống từ chối và không đổi đồng hồ xe

#### Scenario: Km giao hàng không lớn hơn km rời điểm lấy
- **GIVEN** anh A đã rời điểm lấy ở km 10.020
- **WHEN** anh A bấm đến điểm trả hoặc hoàn thành điểm trả với km 10.020
- **THEN** hệ thống từ chối và báo km giao phải lớn hơn km rời điểm lấy

#### Scenario: Chuyến đang tạm dừng do báo sai km
- **GIVEN** chuyến đang có một báo sai km ở trạng thái chờ xử lý
- **WHEN** anh A bấm ghi mốc mới hoặc bấm kết thúc chuyến
- **THEN** hệ thống từ chối và báo chuyến đang tạm dừng chờ xử lý báo sai km

#### Scenario: Ghi mốc và báo sai km cùng lúc
- **GIVEN** chuyến của anh A đang chạy bình thường
- **WHEN** yêu cầu báo sai km được lưu trước yêu cầu ghi mốc
- **THEN** yêu cầu ghi mốc bị từ chối vì chuyến đã tạm dừng

### Requirement: Lái xe chọn thêm điểm trả
Lái xe đang chạy chuyến hàng SHALL thêm được điểm trả khi đơn không có điểm trả định sẵn, mọi điểm do lái xe thêm trước đó đã hoàn thành, và chuyến chưa kết thúc, chưa hủy, chưa chờ đổi lái. Nếu chuyến đang ở bước đã giao, thêm điểm trả MUST đưa chuyến về lại đang giao và xóa giờ giao xong.

#### Scenario: Thêm điểm trả cho đơn chưa có điểm trả định sẵn
- **GIVEN** đơn không có điểm trả định sẵn, anh A đã giao xong điểm tự thêm thứ nhất ở 10.015 km nên chuyến ở bước đã giao
- **WHEN** anh A thêm điểm trả thứ hai và giao xong điểm đó ở 10.030 km, kết thúc ở 10.035 km
- **THEN** ngay khi thêm điểm thứ hai chuyến quay về đang giao và xóa giờ giao xong; sau khi kết thúc, km có hàng tính lại từ 10.005 đến 10.030 là 25 km

#### Scenario: Đơn đã có điểm trả định sẵn
- **GIVEN** đơn đã được điều hành tạo sẵn một điểm trả
- **WHEN** anh A yêu cầu thêm điểm trả
- **THEN** hệ thống từ chối và lộ trình không đổi

#### Scenario: Điểm tự thêm trước đó chưa hoàn thành
- **GIVEN** anh A đã thêm một điểm trả nhưng chưa bấm hoàn thành
- **WHEN** anh A yêu cầu thêm điểm trả tiếp theo
- **THEN** hệ thống từ chối

### Requirement: Kết thúc chuyến
Lái xe SHALL kết thúc được chuyến với số km cuối hợp lệ (không nhỏ hơn mốc cao nhất, đồng hồ xe và không vượt trần 600 km). Chuyến có hàng MUST đã hoàn thành mọi điểm trả; chưa xong thì từ chối để dùng bàn giao. Hệ thống SHALL đóng chặng, ghi mốc `end`, chuyển bước sang `completed` và nâng đồng hồ xe nếu km cuối cao hơn.

#### Scenario: Kết thúc chuyến hàng đã giao xong
- **GIVEN** chuyến hàng bắt đầu ở 10.000, đến lấy ở 10.010, trả xong mọi điểm ở 10.090
- **WHEN** anh A kết thúc chuyến ở km 10.100
- **THEN** chuyến sang bước hoàn thành, chặng đóng 10.000 – 10.100 (có hàng 80, không hàng 20), đồng hồ xe lên 10.100

#### Scenario: Kết thúc chuyến hàng khi chưa giao xong
- **GIVEN** chuyến hàng có hai điểm trả, anh A mới hoàn thành một điểm
- **WHEN** anh A bấm kết thúc chuyến
- **THEN** hệ thống từ chối và báo phải hoàn thành mọi điểm trả hoặc bàn giao chuyến

#### Scenario: Kết thúc chuyến và bàn giao cùng lúc
- **GIVEN** chuyến đang ở bước đang giao đã xong hết điểm trả hay chưa xong điểm trả
- **WHEN** lái xe bấm kết thúc và điều hành bấm bàn giao cùng lúc
- **THEN** đúng một thao tác thành công, thao tác còn lại bị từ chối

### Requirement: Hủy chuyến đang chạy
Điều hành SHALL hủy được chuyến đang ở bước `started`, `delivering`, `delivered` hoặc `handover` khi nhập số km lúc hủy hợp lệ (không nhỏ hơn mốc trước và đồng hồ xe). Hệ thống SHALL ghi mốc `cancelled` kèm km, đóng chặng đang mở nếu có, tính lại km qua `tms-tinh-km`, và đổi bước chuyến sang `cancelled` qua hàm của `tms-dieu-phoi`.

#### Scenario: Hủy chuyến sau khi lấy hàng
- **GIVEN** chuyến hàng bắt đầu ở 1.000 km, đã đến điểm lấy ở 1.010 km, chưa giao hàng
- **WHEN** điều hành hủy chuyến ở km 1.040 với lý do khách hủy
- **THEN** chuyến sang bước đã hủy kèm lý do, chặng đóng 1.000 – 1.040 (có hàng 30, không hàng 10), đồng hồ xe lên 1.040

#### Scenario: Hủy chuyến đang chạy mà thiếu km
- **GIVEN** chuyến hàng đã bắt đầu ở 1.000 km
- **WHEN** điều hành hủy chuyến mà không nhập km
- **THEN** hệ thống từ chối và chuyến giữ nguyên bước cũ

#### Scenario: Hủy chuyến đang chạy và kết thúc chuyến cùng lúc
- **GIVEN** chuyến đang ở bước đã giao xong
- **WHEN** lái xe bấm kết thúc ở 1.060 và điều hành hủy ở 1.060 cùng lúc
- **THEN** nếu kết thúc lưu trước thì hủy bị từ chối; nếu hủy lưu trước thì kết thúc bị từ chối và đơn vẫn hiển thị Hoàn thành nhờ đã có giờ giao xong

### Requirement: Kiểm tra toàn diện trình tự, điều kiện tiên quyết và thời gian mốc trên admin
Khi quản trị viên thêm hoặc sửa mốc chuyến, hệ thống SHALL từ chối thời gian ở tương lai (`occurred_at > now`), ép `Started <= mọi mốc` và `End >= mọi mốc chưa hủy`, kiểm tra chuỗi tiên quyết (`ArrivedPickup -> LeftPickup -> ArrivedDelivery -> Completed` cùng điểm) và chặn trùng mốc.

#### Scenario: Chặn nhập mốc tương lai hoặc thiếu mốc tiên quyết
- **WHEN** điều phối thêm mốc `Completed` khi chưa có `ArrivedDelivery` tại cùng điểm giao, hoặc nhập mốc ở tương lai
- **THEN** hệ thống từ chối với mã `422` kèm lý do vi phạm trình tự/thời gian

### Requirement: Giới hạn lựa chọn mốc cho chuyến xe rỗng và BDSC
Thao tác thêm mốc trên `TripResource` SHALL giới hạn lựa chọn mốc của chuyến `Empty` và `Maintenance` trong `[Started, End, DriverSwap, Cancelled]` và tự đề xuất bước tiếp theo là `End` sau khi chuyến đã `Started`.

#### Scenario: Thêm mốc cho chuyến BDSC đang chạy
- **WHEN** điều phối mở modal thêm mốc cho chuyến BDSC đang ở trạng thái `Started`
- **THEN** danh sách chỉ hiển thị `Started`, `End`, `DriverSwap`, `Cancelled` và mặc định chọn `End`
