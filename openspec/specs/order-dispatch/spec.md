# order-dispatch Specification

## Purpose

Giúp điều hành tạo đơn kèm lộ trình, gán xe, gửi lệnh, thu hồi và hủy, sao cho một đơn không bao giờ bị hai người xử lý chồng lên nhau và trạng thái đơn luôn khớp với chuyến.

## Requirements

### Requirement: Tạo đơn kèm lộ trình
Hệ thống SHALL lưu đơn cùng toàn bộ điểm lấy, điểm trả trong một lần. Điểm cùng loại được đánh số từ 1 theo thứ tự người dùng nhập. Đơn mới là đơn nháp, chưa có chuyến.

#### Scenario: Đơn có 2 điểm lấy và 2 điểm trả
- **WHEN** tạo đơn lấy hàng ở NCTS, ALSC và trả ở CLC, SDV
- **THEN** đơn ở trạng thái Nháp, điểm lấy số 1 là NCTS, số 2 là ALSC, điểm trả số 1 là CLC, số 2 là SDV

#### Scenario: Đơn chưa biết điểm trả
- **WHEN** tạo đơn có điểm lấy NCTS và không có điểm trả
- **THEN** đơn được lưu ở trạng thái Nháp

#### Scenario: Một điểm bị lỗi
- **WHEN** tạo đơn có điểm lấy hợp lệ và một điểm trả không có địa điểm lẫn địa chỉ
- **THEN** hệ thống từ chối và không lưu đơn cũng như điểm nào

### Requirement: Đơn phải có điểm lấy
Đơn mới MUST có ít nhất một điểm lấy. Mỗi điểm MUST có địa điểm hoặc địa chỉ.

#### Scenario: Thiếu điểm lấy
- **WHEN** tạo đơn chỉ có điểm trả CLC
- **THEN** hệ thống từ chối và báo thiếu điểm lấy

#### Scenario: Điểm lấy chỉ có địa chỉ
- **WHEN** tạo đơn có điểm lấy ghi "34 Lê Lợi", không chọn địa điểm
- **THEN** đơn được lưu

### Requirement: Điểm giữ địa chỉ lúc tạo đơn
Khi người dùng chọn địa điểm mà không nhập địa chỉ, hệ thống SHALL chép địa chỉ hiện tại của địa điểm vào điểm của đơn. Sửa địa điểm về sau MUST NOT làm đổi địa chỉ này.

#### Scenario: Địa điểm đổi địa chỉ sau khi tạo đơn
- **GIVEN** kho NCTS có địa chỉ "Nội Bài" và một đơn lấy hàng ở NCTS
- **WHEN** đổi địa chỉ kho NCTS thành "Sóc Sơn"
- **THEN** điểm lấy của đơn vẫn ghi "Nội Bài"

#### Scenario: Người dùng nhập địa chỉ riêng
- **WHEN** tạo đơn có điểm trả ở CLC và ghi địa chỉ "Cổng số 3"
- **THEN** điểm trả ghi "Cổng số 3"

### Requirement: Đơn hàng ngoài phải có trọng tải tính cước
Đơn hàng ngoài MUST có trọng tải tính cước. Trọng tải tính cước chỉ nhận 1,25 – 1,5 – 2,5 – 3,5 – 5 – 7 – 8 – 10 – 14 tấn. Đơn hàng hóa hàng không (HHHK) thì được để trống.

#### Scenario: Đơn hàng ngoài 3,5 tấn
- **WHEN** tạo đơn hàng ngoài với trọng tải tính cước 3,5 tấn
- **THEN** đơn được lưu

#### Scenario: Đơn hàng ngoài thiếu trọng tải
- **WHEN** tạo đơn hàng ngoài không có trọng tải tính cước
- **THEN** hệ thống từ chối

#### Scenario: Trọng tải ngoài danh sách
- **WHEN** tạo đơn hàng ngoài với trọng tải tính cước 9.194 tấn
- **THEN** hệ thống từ chối

#### Scenario: Đơn hàng không
- **WHEN** tạo đơn HHHK không có trọng tải tính cước
- **THEN** đơn được lưu

### Requirement: Gán xe tạo ra chuyến chờ chạy
Gán xe cho đơn nháp SHALL tạo một chuyến chờ chạy với xe và lái xe đã chọn, và đơn chuyển sang Đã gán. Gán xe MUST NOT tự ghi mốc nào. Đơn đã có chuyến hoặc đã hủy MUST bị từ chối.

#### Scenario: Gán xe cho đơn nháp
- **GIVEN** đơn nháp ASG-100
- **WHEN** gán xe 29C-12345 và lái xe A
- **THEN** có một chuyến chờ chạy với xe 29C-12345 và lái xe A, chưa có giờ gửi, chưa có mốc, và đơn hiển thị Đã gán

#### Scenario: Gán xe cho đơn đã gán
- **GIVEN** đơn ASG-100 đã gán xe 29C-12345
- **WHEN** gán xe 29C-67890 cho đơn đó
- **THEN** hệ thống từ chối và đơn vẫn giữ xe 29C-12345

#### Scenario: Gán xe cho đơn đã hủy
- **GIVEN** đơn nháp ASG-100 đã hủy
- **WHEN** gán xe cho đơn đó
- **THEN** hệ thống từ chối

#### Scenario: Hai điều hành gán cùng một đơn cùng lúc
- **GIVEN** đơn nháp ASG-100
- **WHEN** hai điều hành cùng gán hai xe khác nhau
- **THEN** một người gán được, người kia nhận thông báo đơn đã được gán xe

#### Scenario: Gán xe và hủy đơn cùng lúc
- **GIVEN** đơn nháp ASG-100
- **WHEN** một người hủy đơn, người kia gán xe, và việc hủy được lưu trước
- **THEN** việc gán bị từ chối và đơn không có chuyến

#### Scenario: Tạo đơn kèm gán xe mà không gán được
- **WHEN** tạo đơn kèm gán một xe công ty trong cùng một lần, nhưng thiếu lái xe
- **THEN** hệ thống từ chối và đơn cũng không được lưu

### Requirement: Xe và lái xe được gán phải dùng được
Xe được gán MUST còn dùng, chưa bị ẩn và đang sẵn sàng, tức là không nghỉ và không bảo dưỡng. Tài khoản lái xe MUST còn hoạt động. Xe đang chạy chuyến khác vẫn gán trước được.

#### Scenario: Xe đang bảo dưỡng
- **GIVEN** xe 29C-12345 đang bảo dưỡng
- **WHEN** gán xe đó cho đơn ASG-100
- **THEN** hệ thống từ chối và đơn vẫn là Nháp

#### Scenario: Lái xe đã khóa tài khoản
- **GIVEN** tài khoản của lái xe A đã khóa
- **WHEN** gán lái xe A cho đơn ASG-100
- **THEN** hệ thống từ chối

#### Scenario: Xe đang chạy chuyến khác
- **GIVEN** xe 29C-12345 đang giao hàng cho đơn ASG-99
- **WHEN** gán xe đó cho đơn ASG-100
- **THEN** đơn ASG-100 có chuyến chờ chạy, chuyến của ASG-99 không đổi

### Requirement: Xe công ty phải có lái xe, xe thuê thì không bắt buộc
Gán xe công ty MUST kèm lái xe. Gán xe thuê không kèm lái xe thì chuyến SHALL chép tên lái xe thuê ngoài đang ghi ở xe. Đã chọn lái xe công ty thì không chép tên đó.

#### Scenario: Xe công ty thiếu lái xe
- **WHEN** gán xe công ty mà không chọn lái xe
- **THEN** hệ thống từ chối và báo phải chọn lái xe

#### Scenario: Xe thuê đổi lái xe sau khi gán
- **GIVEN** xe thuê 15H-08970 ghi lái xe "Nguyễn Văn Cũ" và đã gán cho đơn ASG-100
- **WHEN** đổi tên lái xe ở hồ sơ xe thành "Trần Văn Mới"
- **THEN** chuyến của đơn ASG-100 vẫn ghi "Nguyễn Văn Cũ"

#### Scenario: Xe thuê do lái xe công ty chạy
- **WHEN** gán xe thuê 15H-08970 và chọn lái xe A
- **THEN** chuyến ghi lái xe A và không ghi tên lái xe thuê ngoài

### Requirement: Bổ sung thông tin còn thiếu khi gán xe
Đơn thiếu điểm lấy, hoặc đơn hàng ngoài thiếu trọng tải tính cước, MUST được bổ sung mới gán được xe. Người gán SHALL nhập được hai thông tin này ngay trong lần gán.

#### Scenario: Bổ sung trọng tải lúc gán
- **GIVEN** đơn hàng ngoài chưa có trọng tải tính cước
- **WHEN** gán xe và nhập trọng tải 3,5 tấn
- **THEN** đơn có trọng tải 3,5 tấn và có chuyến

#### Scenario: Không bổ sung trọng tải
- **GIVEN** đơn hàng ngoài chưa có trọng tải tính cước
- **WHEN** gán xe mà không nhập trọng tải
- **THEN** hệ thống từ chối và đơn vẫn là Nháp

#### Scenario: Nhập trọng tải sai lúc gán
- **GIVEN** đơn hàng ngoài chưa có trọng tải tính cước
- **WHEN** gán xe và nhập trọng tải 9.194 tấn
- **THEN** hệ thống từ chối, trọng tải của đơn vẫn trống

#### Scenario: Bổ sung điểm lấy lúc gán
- **GIVEN** đơn chưa có điểm lấy
- **WHEN** gán xe và chọn điểm lấy NCTS
- **THEN** đơn có điểm lấy số 1 là NCTS và có chuyến

#### Scenario: Đơn không có điểm lấy
- **GIVEN** đơn chưa có điểm lấy
- **WHEN** gán xe mà không chọn điểm lấy
- **THEN** hệ thống từ chối và báo thiếu điểm lấy

### Requirement: Gửi lệnh cho lái xe
Gửi lệnh SHALL ghi giờ gửi vào chuyến chờ chạy và đơn chuyển sang Đã gửi. Mỗi chuyến chỉ gửi một lần. Đơn chưa gán xe, đã hủy hoặc đã chạy MUST bị từ chối.

#### Scenario: Gửi lệnh cho đơn đã gán
- **GIVEN** đơn ASG-100 đã gán xe
- **WHEN** gửi lệnh lúc 07:15
- **THEN** giờ gửi là 07:15 và đơn hiển thị Đã gửi

#### Scenario: Gửi lệnh cho đơn nháp
- **WHEN** gửi lệnh cho đơn chưa gán xe
- **THEN** hệ thống từ chối

#### Scenario: Gửi lệnh hai lần
- **GIVEN** đơn ASG-100 đã gửi lệnh lúc 07:15
- **WHEN** gửi lại lúc 07:30
- **THEN** hệ thống từ chối và giờ gửi vẫn là 07:15

#### Scenario: Hai điều hành cùng gửi lệnh
- **GIVEN** đơn ASG-100 đã gán xe
- **WHEN** hai điều hành cùng gửi lệnh
- **THEN** một lần gửi được lưu, lần kia bị từ chối

#### Scenario: Gửi lệnh và thu hồi cùng lúc
- **GIVEN** đơn ASG-100 đã gán xe
- **WHEN** việc thu hồi được lưu trước việc gửi lệnh
- **THEN** việc gửi lệnh bị từ chối và đơn là Nháp

### Requirement: Thu hồi đơn về Nháp
Khi lái xe chưa bắt đầu, đơn Đã gán hoặc Đã gửi SHALL thu hồi được: chuyến bị xóa, đơn về Nháp và giữ nguyên lộ trình. Lái xe đã bắt đầu, hoặc đơn đã hủy, thì hệ thống MUST từ chối.

#### Scenario: Thu hồi đơn đã gửi rồi gán xe khác
- **GIVEN** đơn ASG-100 có 1 điểm lấy, 2 điểm trả, đã gửi lệnh cho xe 29C-12345
- **WHEN** thu hồi đơn rồi gán xe 29C-67890
- **THEN** đơn vẫn có 3 điểm, và chỉ có một chuyến với xe 29C-67890

#### Scenario: Thu hồi đơn đã gán nhưng chưa gửi
- **GIVEN** đơn ASG-100 đã gán xe, chưa gửi lệnh
- **WHEN** thu hồi đơn
- **THEN** đơn về Nháp và không còn chuyến

#### Scenario: Thu hồi khi lái xe đã bắt đầu
- **GIVEN** lái xe đã bắt đầu chuyến của đơn ASG-100
- **WHEN** thu hồi đơn
- **THEN** hệ thống từ chối và chuyến giữ nguyên

#### Scenario: Thu hồi và bắt đầu cùng lúc
- **GIVEN** đơn ASG-100 đã gửi lệnh, chuyến chờ chạy
- **WHEN** điều hành thu hồi và lái xe bấm bắt đầu cùng lúc
- **THEN** đúng một việc được lưu: đơn về Nháp, hoặc chuyến đã bắt đầu

#### Scenario: Hai điều hành cùng thu hồi
- **GIVEN** đơn ASG-100 đã gửi lệnh
- **WHEN** hai điều hành cùng thu hồi
- **THEN** một người thu hồi được, người kia bị từ chối và đơn là Nháp

### Requirement: Hủy đơn khi lái xe chưa bắt đầu
Đơn nháp và đơn có chuyến chờ chạy SHALL hủy được. Hệ thống MUST luôn ghi giờ hủy; lý do được để trống. Đơn có chuyến thì chuyến chuyển sang đã hủy và vẫn giữ xe, lái xe.

#### Scenario: Hủy đơn nháp
- **WHEN** hủy đơn nháp ASG-100 lúc 09:00 với lý do "Khách hủy"
- **THEN** đơn hiển thị Đã hủy, giờ hủy 09:00, lý do "Khách hủy"

#### Scenario: Hủy đơn đã gửi lệnh
- **GIVEN** đơn ASG-100 đã gửi lệnh cho xe 29C-12345, lái xe chưa bắt đầu
- **WHEN** hủy đơn lúc 09:00 với lý do "Khách hủy"
- **THEN** chuyến đã hủy lúc 09:00 với lý do "Khách hủy", vẫn ghi xe 29C-12345, và đơn hiển thị Đã hủy

#### Scenario: Hủy không ghi lý do
- **WHEN** hủy đơn nháp ASG-100 mà không nhập lý do
- **THEN** đơn hiển thị Đã hủy và có giờ hủy

#### Scenario: Hủy đơn đã hủy
- **GIVEN** đơn ASG-100 đã hủy lúc 09:00
- **WHEN** hủy lại lúc 09:30
- **THEN** hệ thống từ chối và giờ hủy vẫn là 09:00

#### Scenario: Hai điều hành cùng hủy
- **GIVEN** đơn ASG-100 đã gửi lệnh
- **WHEN** hai điều hành cùng hủy với hai lý do khác nhau
- **THEN** một lần hủy được lưu cùng lý do của nó, lần kia bị từ chối

#### Scenario: Hủy và bắt đầu cùng lúc
- **GIVEN** đơn ASG-100 đã gửi lệnh, chuyến chờ chạy
- **WHEN** điều hành hủy đơn và lái xe bấm bắt đầu cùng lúc
- **THEN** đúng một việc được lưu: đơn đã hủy, hoặc chuyến đã bắt đầu

### Requirement: Chưa hủy được đơn khi chuyến đã chạy
Khi chuyến đã qua bước chờ chạy, hệ thống MUST từ chối hủy đơn, vì chưa có chỗ nhập số km lúc hủy.

#### Scenario: Hủy đơn đang vận chuyển
- **GIVEN** đơn ASG-100 đang vận chuyển
- **WHEN** hủy đơn
- **THEN** hệ thống từ chối, đơn vẫn Đang vận chuyển

#### Scenario: Hủy đơn đã hoàn thành
- **GIVEN** đơn ASG-100 đã hoàn thành
- **WHEN** hủy đơn
- **THEN** hệ thống từ chối, đơn vẫn Hoàn thành

### Requirement: Trạng thái đơn tính từ chuyến
Hệ thống SHALL tính trạng thái đơn từ chuyến của nó: Nháp, Đã gán, Đã gửi, Đang vận chuyển, Chờ đổi lái, Hoàn thành hoặc Đã hủy. Chuyến đã có giờ giao xong thì đơn MUST là Hoàn thành, dù chuyến đang ở bước nào.

#### Scenario: Đơn chưa có chuyến
- **WHEN** xem một đơn nháp và một đơn nháp đã hủy
- **THEN** hai đơn hiển thị Nháp và Đã hủy

#### Scenario: Đơn theo từng bước của chuyến
- **WHEN** chuyến lần lượt là chờ chạy chưa gửi, chờ chạy đã gửi, đã bắt đầu, đang giao, chờ đổi lái, đã giao, hoàn thành
- **THEN** đơn lần lượt hiển thị Đã gán, Đã gửi, Đã gửi, Đang vận chuyển, Chờ đổi lái, Hoàn thành, Hoàn thành

#### Scenario: Chuyến hủy trước và sau khi giao xong
- **WHEN** một chuyến hủy khi chưa giao xong và một chuyến hủy sau khi đã giao xong
- **THEN** đơn thứ nhất hiển thị Đã hủy, đơn thứ hai hiển thị Hoàn thành
