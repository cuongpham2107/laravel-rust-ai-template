# trip-status Specification

## Purpose

Quy định chuyến được chuyển từ bước nào sang bước nào, giờ nào được ghi ở mỗi bước, và điều gì xảy ra khi hai người cùng thao tác trên một chuyến.

## Requirements

### Requirement: Chuyến có hàng đi đúng thứ tự các bước
Chuyến có hàng SHALL đi theo thứ tự: chờ chạy, đã bắt đầu, đang giao, đã giao, hoàn thành. Hệ thống MUST từ chối bước nhảy cóc hoặc lặp lại bước đang có, và giữ nguyên chuyến.

#### Scenario: Chuyến chạy trọn vẹn
- **GIVEN** chuyến của đơn ASG-100 đang chờ chạy
- **WHEN** chuyến lần lượt chuyển sang đã bắt đầu, đang giao, đã giao, hoàn thành
- **THEN** cả bốn bước đều được lưu

#### Scenario: Nhảy cóc từ bắt đầu sang đã giao
- **GIVEN** chuyến đã bắt đầu, chưa rời điểm lấy
- **WHEN** chuyển chuyến sang đã giao
- **THEN** hệ thống từ chối và chuyến vẫn ở bước đã bắt đầu

#### Scenario: Bấm bắt đầu hai lần
- **GIVEN** chuyến đã bắt đầu lúc 08:00
- **WHEN** chuyển chuyến sang đã bắt đầu lần nữa lúc 08:05
- **THEN** hệ thống từ chối và giờ bắt đầu vẫn là 08:00

### Requirement: Chuyến rỗng và chuyến bảo dưỡng không có bước giao hàng
Chuyến rỗng và chuyến bảo dưỡng SHALL chuyển thẳng từ đã bắt đầu sang hoàn thành. Hệ thống MUST từ chối chuyển chúng sang đang giao hoặc đã giao.

#### Scenario: Hoàn thành chuyến rỗng
- **GIVEN** một chuyến rỗng đã bắt đầu
- **WHEN** chuyển chuyến sang hoàn thành
- **THEN** hệ thống lưu, và chuyến không có giờ giao xong

#### Scenario: Chuyến bảo dưỡng chuyển sang đang giao
- **GIVEN** một chuyến bảo dưỡng đã bắt đầu
- **WHEN** chuyển chuyến sang đang giao
- **THEN** hệ thống từ chối

#### Scenario: Chuyến có hàng bỏ qua bước giao
- **GIVEN** một chuyến có hàng đã bắt đầu
- **WHEN** chuyển chuyến sang hoàn thành
- **THEN** hệ thống từ chối

### Requirement: Mỗi bước ghi giờ xảy ra của nó
Khi chuyển bước, hệ thống SHALL ghi giờ bắt đầu, giờ giao xong, giờ hoàn thành hoặc giờ hủy theo giờ việc đó xảy ra, không phải giờ lưu.

#### Scenario: Điện thoại mất mạng rồi gửi sau
- **GIVEN** lái xe bấm bắt đầu lúc 08:00 nhưng 08:20 điện thoại mới có mạng
- **WHEN** hệ thống nhận việc bắt đầu chuyến
- **THEN** giờ bắt đầu của chuyến là 08:00

#### Scenario: Giao xong rồi mới kết thúc
- **WHEN** chuyến giao xong lúc 10:00 và lái xe bấm Kết thúc lúc 11:30
- **THEN** giờ giao xong là 10:00 và giờ hoàn thành là 11:30

### Requirement: Bắt đầu chuyến chưa gửi lệnh thì coi như đã gửi
Khi chuyến bắt đầu mà chưa có giờ gửi lệnh, hệ thống SHALL lấy giờ bắt đầu làm giờ gửi lệnh. Giờ gửi đã có MUST giữ nguyên.

#### Scenario: Chưa gửi lệnh mà chuyến đã chạy
- **GIVEN** đơn ASG-100 đã gán xe, chưa gửi lệnh
- **WHEN** chuyến bắt đầu lúc 08:00
- **THEN** giờ gửi lệnh là 08:00 và đơn hiển thị Đã gửi

#### Scenario: Đã gửi lệnh từ trước
- **GIVEN** lệnh được gửi lúc 07:15
- **WHEN** chuyến bắt đầu lúc 08:00
- **THEN** giờ gửi lệnh vẫn là 07:15

### Requirement: Thêm điểm trả thì chuyến đã giao quay lại đang giao
Chuyến đã giao mà chưa hoàn thành SHALL quay lại được đang giao, và giờ giao xong MUST bị xóa. Chuyến đã hoàn thành MUST NOT quay lại.

#### Scenario: Lái xe thêm một điểm trả
- **GIVEN** chuyến giao xong lúc 10:00, chưa bấm Kết thúc
- **WHEN** chuyến quay lại đang giao vì có thêm điểm trả
- **THEN** giờ giao xong trống và đơn hiển thị Đang vận chuyển

#### Scenario: Thêm điểm trả sau khi đã kết thúc
- **GIVEN** chuyến đã hoàn thành
- **WHEN** chuyển chuyến về đang giao
- **THEN** hệ thống từ chối

### Requirement: Chờ đổi lái rồi chạy tiếp
Chuyến đã bắt đầu hoặc đang giao SHALL chuyển được sang chờ đổi lái, rồi từ đó trở lại đã bắt đầu hoặc đang giao. Chuyến chờ chạy, đã giao, hoàn thành hoặc đã hủy MUST NOT chuyển sang chờ đổi lái.

#### Scenario: Đổi lái giữa đường
- **GIVEN** chuyến bắt đầu lúc 08:00 và đang giao
- **WHEN** chuyến chuyển sang chờ đổi lái, rồi lái xe mới nhận và chuyến trở lại đang giao
- **THEN** chuyến ở bước đang giao và giờ bắt đầu vẫn là 08:00

#### Scenario: Đổi lái khi đã giao xong
- **GIVEN** chuyến đã giao xong, chưa bấm Kết thúc
- **WHEN** chuyển chuyến sang chờ đổi lái
- **THEN** hệ thống từ chối

#### Scenario: Chuyến rỗng nhận bàn giao rồi chuyển sang đang giao
- **GIVEN** một chuyến rỗng đang chờ đổi lái
- **WHEN** chuyển chuyến sang đang giao
- **THEN** hệ thống từ chối, chuyến rỗng chỉ trở lại đã bắt đầu

### Requirement: Lùi bước khi điều hành xóa mốc ghi nhầm
Chuyến SHALL lùi được từng bước một: từ đang giao về đã bắt đầu, từ đã bắt đầu về chờ chạy. Về chờ chạy thì giờ bắt đầu MUST bị xóa, còn giờ gửi lệnh giữ nguyên.

#### Scenario: Xóa mốc rời điểm lấy ghi nhầm
- **GIVEN** chuyến đang giao
- **WHEN** chuyến lùi về đã bắt đầu
- **THEN** đơn hiển thị Đã gửi

#### Scenario: Xóa mốc bắt đầu ghi nhầm
- **GIVEN** lệnh gửi lúc 07:15, chuyến bắt đầu lúc 08:00
- **WHEN** chuyến lùi về chờ chạy
- **THEN** giờ bắt đầu trống, giờ gửi lệnh vẫn là 07:15 và đơn hiển thị Đã gửi

### Requirement: Hủy và hoàn thành là bước cuối
Chuyến chưa hoàn thành SHALL chuyển được sang đã hủy. Chuyến đã hủy hoặc đã hoàn thành MUST NOT chuyển sang bước nào khác. Hủy chuyến đã giao xong thì giờ giao xong giữ nguyên.

#### Scenario: Hủy sau khi đã giao xong
- **GIVEN** chuyến giao xong lúc 10:00, chưa bấm Kết thúc
- **WHEN** chuyến chuyển sang đã hủy lúc 10:30
- **THEN** giờ hủy là 10:30, giờ giao xong vẫn là 10:00 và đơn vẫn hiển thị Hoàn thành

#### Scenario: Mở lại chuyến đã hủy
- **GIVEN** chuyến đã hủy
- **WHEN** chuyển chuyến sang đã bắt đầu
- **THEN** hệ thống từ chối

#### Scenario: Hủy chuyến đã hoàn thành
- **GIVEN** chuyến đã hoàn thành
- **WHEN** chuyển chuyến sang đã hủy
- **THEN** hệ thống từ chối

### Requirement: Không bắt đầu chuyến khi lái xe hoặc xe đang bận
Khi lái xe hoặc xe đang chạy bất kỳ chuyến nào khác (có hàng, rỗng hoặc bảo dưỡng), hệ thống MUST từ chối bắt đầu hoặc chạy tiếp chuyến mới, và nói rõ lý do.

#### Scenario: Xe chưa kết thúc chuyến trước
- **GIVEN** xe 29C-12345 có một chuyến đã giao, chưa bấm Kết thúc
- **WHEN** bắt đầu chuyến khác của xe 29C-12345
- **THEN** hệ thống từ chối với thông báo lái xe hoặc xe đang chạy chuyến khác

#### Scenario: Bắt đầu hai chuyến của một lái xe cùng lúc
- **GIVEN** anh A có hai chuyến chờ chạy trên hai xe
- **WHEN** hai chuyến được bắt đầu cùng một lúc
- **THEN** một chuyến bắt đầu, chuyến kia bị từ chối và vẫn chờ chạy

### Requirement: Hai thao tác cùng lúc trên một chuyến được xử lý lần lượt
Khi hai người đổi trạng thái một chuyến cùng lúc, hệ thống SHALL xử lý lần lượt. Thao tác sau MUST được xét theo trạng thái mà thao tác trước vừa lưu.

#### Scenario: Hai lần bắt đầu cùng lúc
- **GIVEN** chuyến đang chờ chạy
- **WHEN** lái xe và điều hành cùng bắt đầu chuyến
- **THEN** một thao tác được lưu, thao tác kia bị từ chối

#### Scenario: Rời điểm lấy và hủy cùng lúc
- **GIVEN** chuyến đã bắt đầu
- **WHEN** việc hủy được lưu trước việc rời điểm lấy
- **THEN** việc rời điểm lấy bị từ chối và chuyến đã hủy

#### Scenario: Giao xong và đổi lái cùng lúc
- **GIVEN** chuyến đang giao
- **WHEN** lái xe bấm giao xong và điều hành chuyển sang chờ đổi lái cùng lúc
- **THEN** đúng một thao tác được lưu

#### Scenario: Kết thúc và thêm điểm trả cùng lúc
- **GIVEN** chuyến đã giao, chưa hoàn thành
- **WHEN** lái xe bấm Kết thúc và chuyến được quay lại đang giao cùng lúc
- **THEN** đúng một thao tác được lưu

#### Scenario: Hai lái xe cùng nhận một chuyến
- **GIVEN** chuyến đang chờ đổi lái
- **WHEN** hai lái xe cùng nhận để chạy tiếp
- **THEN** đúng một người nhận được

#### Scenario: Lùi bước và giao xong cùng lúc
- **GIVEN** chuyến đang giao
- **WHEN** điều hành lùi chuyến về đã bắt đầu và lái xe bấm giao xong cùng lúc
- **THEN** đúng một thao tác được lưu

#### Scenario: Lùi về chờ chạy và rời điểm lấy cùng lúc
- **GIVEN** chuyến đã bắt đầu
- **WHEN** điều hành lùi chuyến về chờ chạy và lái xe rời điểm lấy cùng lúc
- **THEN** đúng một thao tác được lưu
