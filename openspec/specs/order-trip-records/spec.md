# order-trip-records Specification

## Purpose

Lưu đơn, chuyến, các điểm phải đi và các mốc đã xảy ra, sao cho một đơn không bao giờ có hai chuyến và một xe không bao giờ chạy hai chuyến hàng cùng lúc.

## Requirements

### Requirement: Một đơn có tối đa một chuyến
Mỗi đơn MUST có tối đa một chuyến. Đơn chưa gán xe thì chưa có chuyến.

#### Scenario: Tạo chuyến thứ hai cho một đơn
- **GIVEN** đơn ASG-100 đã có một chuyến
- **WHEN** tạo thêm chuyến cho đơn ASG-100
- **THEN** hệ thống từ chối

#### Scenario: Hai người gán xe cho cùng đơn cùng lúc
- **GIVEN** đơn ASG-100 chưa có chuyến
- **WHEN** hai người cùng tạo chuyến cho đơn đó trong một lúc
- **THEN** chỉ một chuyến được lưu, người còn lại bị từ chối

### Requirement: Chỉ chuyến có hàng mới gắn với đơn
Chuyến có hàng MUST có đơn. Chuyến rỗng và chuyến bảo dưỡng MUST NOT có đơn, và không có bước đang giao hoặc đã giao.

#### Scenario: Chuyến có hàng thiếu đơn
- **WHEN** tạo chuyến có hàng mà không chọn đơn
- **THEN** hệ thống từ chối

#### Scenario: Chuyến rỗng gắn đơn
- **WHEN** tạo chuyến rỗng gắn với đơn ASG-100
- **THEN** hệ thống từ chối

#### Scenario: Chuyến rỗng chuyển sang đang giao
- **GIVEN** một chuyến rỗng đã bắt đầu
- **WHEN** chuyển chuyến đó sang đang giao
- **THEN** hệ thống từ chối

### Requirement: Chuyến đã giao phải có giờ giao xong
Chuyến có hàng ở trạng thái đã giao hoặc hoàn thành MUST có thời điểm giao xong mọi điểm.

#### Scenario: Hoàn thành mà thiếu giờ giao
- **GIVEN** một chuyến có hàng đang giao, chưa có giờ giao xong
- **WHEN** chuyển chuyến sang hoàn thành
- **THEN** hệ thống từ chối

### Requirement: Mỗi lái xe và mỗi xe chỉ chạy một chuyến cùng lúc
Mỗi lái xe và mỗi xe MUST có tối đa một chuyến đang chạy, áp dụng cho mọi loại chuyến (có hàng, rỗng và bảo dưỡng). Đang chạy là đã bắt đầu, đang giao, hoặc đã giao mà chưa kết thúc. Chuyến chờ bắt đầu và chuyến chờ đổi lái không bị giới hạn.

#### Scenario: Lái xe bắt đầu chuyến thứ hai
- **GIVEN** anh A đang chạy một chuyến có hàng
- **WHEN** anh A bắt đầu thêm một chuyến có hàng bằng xe khác
- **THEN** hệ thống từ chối

#### Scenario: Xe bắt đầu chuyến thứ hai
- **GIVEN** xe 29C-12345 đang chạy một chuyến có hàng
- **WHEN** anh B bắt đầu chuyến khác cũng bằng xe đó
- **THEN** hệ thống từ chối

#### Scenario: Chuyến trước đang chờ đổi lái
- **GIVEN** chuyến trước của anh A đang chờ đổi lái
- **WHEN** anh A bắt đầu một chuyến khác bằng xe khác
- **THEN** hệ thống lưu bình thường

#### Scenario: Chuyến rỗng không được chạy song song
- **GIVEN** anh A đang chạy một chuyến có hàng
- **WHEN** anh A bắt đầu thêm một chuyến rỗng
- **THEN** hệ thống từ chối

### Requirement: Đơn có nhiều điểm lấy và nhiều điểm trả
Mỗi đơn SHALL có được nhiều điểm lấy và nhiều điểm trả theo thứ tự. Trong một đơn, hai điểm cùng loại MUST NOT trùng số thứ tự.

#### Scenario: Thêm điểm lấy thứ hai
- **GIVEN** đơn ASG-100 có 1 điểm lấy và 1 điểm trả
- **WHEN** thêm một điểm lấy với số thứ tự 2
- **THEN** đơn có 2 điểm lấy, 1 điểm trả và chuyến không đổi

#### Scenario: Trùng số thứ tự
- **GIVEN** đơn ASG-100 có điểm lấy số 1
- **WHEN** thêm một điểm lấy khác cũng mang số 1
- **THEN** hệ thống từ chối

#### Scenario: Đổi chỗ hai điểm
- **GIVEN** đơn ASG-100 có điểm trả số 1 và số 2
- **WHEN** đổi số thứ tự của hai điểm cho nhau trong một lần lưu
- **THEN** hệ thống lưu thứ tự mới

### Requirement: Điểm trong lộ trình thuộc đúng một chủ
Điểm lấy và điểm trả MUST thuộc một đơn. Điểm đầu và điểm cuối của chuyến rỗng, chuyến bảo dưỡng MUST thuộc một chuyến. Một điểm không được thuộc cả hai.

#### Scenario: Điểm lấy gắn vào chuyến
- **WHEN** lưu một điểm lấy gắn với chuyến thay vì đơn
- **THEN** hệ thống từ chối

#### Scenario: Điểm thuộc cả đơn và chuyến
- **WHEN** lưu một điểm trả gắn với cả đơn và chuyến
- **THEN** hệ thống từ chối

### Requirement: Mỗi mốc chỉ ghi một lần tại mỗi điểm
Mỗi mốc MUST thuộc một chuyến. Mốc đến/rời điểm lấy và đến/hoàn thành điểm trả MUST gắn với một điểm dừng; mốc bắt đầu, đổi lái, kết thúc và hủy MUST NOT gắn điểm dừng. Cùng một loại mốc tại cùng một điểm của chuyến MUST được ghi tối đa một lần, trừ mốc đổi lái thì ghi được nhiều lần.

#### Scenario: Bấm "Đã đến điểm lấy" hai lần
- **GIVEN** chuyến đã có mốc đến điểm lấy số 1
- **WHEN** ghi thêm mốc đến điểm lấy số 1
- **THEN** hệ thống từ chối và mốc đầu tiên giữ nguyên

#### Scenario: Bắt đầu chuyến hai lần
- **GIVEN** chuyến đã có mốc bắt đầu, mốc này không gắn với điểm nào
- **WHEN** ghi thêm mốc bắt đầu
- **THEN** hệ thống từ chối

#### Scenario: Đến hai điểm lấy khác nhau
- **GIVEN** chuyến đã có mốc đến điểm lấy số 1
- **WHEN** ghi mốc đến điểm lấy số 2
- **THEN** hệ thống lưu cả hai mốc

#### Scenario: Đổi lái hai lần
- **GIVEN** chuyến đã có một mốc đổi lái
- **WHEN** ghi thêm một mốc đổi lái
- **THEN** hệ thống lưu cả hai mốc

### Requirement: Hệ thống tự cấp mã đơn và mã chuyến
Hệ thống SHALL tự cấp mã đơn dạng ASG-số và mã chuyến dạng CD-năm-tháng-ngày-số. Mã có sẵn chỉ dùng khi chuyển dữ liệu từ app cũ, người tạo đơn không tự nhập mã. Ngày trong mã chuyến MUST theo giờ Việt Nam. Mã MUST NOT trùng; số có thể nhảy cách.

#### Scenario: Tạo chuyến lúc 01:00 sáng
- **WHEN** tạo chuyến lúc 01:00 ngày 01/12/2026 giờ Việt Nam
- **THEN** mã chuyến bắt đầu bằng CD-2026-12-01, không phải CD-2026-11-30

#### Scenario: Tạo hai đơn liên tiếp
- **WHEN** tạo 2 đơn
- **THEN** 2 đơn có mã dạng ASG-số và khác nhau

#### Scenario: Giữ mã của app cũ
- **WHEN** chuyển từ app cũ sang một chuyến có mã CD-2026-11-05-812
- **THEN** hệ thống lưu đúng mã đó

### Requirement: Không xóa dữ liệu gốc của chuyến
Hệ thống MUST từ chối xóa chuyến đã có mốc, chặng lái hoặc cước, đơn đang có chuyến, và khách đã có đơn.

#### Scenario: Xóa chuyến đã chạy
- **GIVEN** một chuyến đã có mốc bắt đầu
- **WHEN** xóa chuyến đó
- **THEN** hệ thống từ chối

#### Scenario: Xóa chuyến chưa chạy
- **GIVEN** một chuyến chưa có mốc, chặng và cước
- **WHEN** xóa chuyến đó để thu hồi đơn
- **THEN** chuyến bị xóa và đơn vẫn còn
