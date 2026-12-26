# km-reports Specification

## Purpose

Quy định lái xe báo sai số km để tạm dừng chuyến, và điều hành sửa lại số km hoặc từ chối báo cáo để chuyến tiếp tục và tự tính lại các chặng lái.

## Requirements

### Requirement: Lái xe báo sai số km và tạm dừng chuyến
Lái xe hiện tại của chuyến hoặc lái xe đã từng bàn giao chuyến đó SHALL gửi được báo sai km; lái xe khác MUST bị từ chối. Số km báo cáo MUST lớn hơn hoặc bằng 0, khác số km hệ thống đang ghi nhận, và ghi chú (nếu có) dài tối đa 500 ký tự. Mỗi chuyến chỉ có tối đa một báo cáo đang chờ xử lý. Khi có báo cáo đang chờ xử lý, chuyến ở trạng thái tạm dừng (không lưu cột riêng).

#### Scenario: Gửi báo sai km thành công
- **GIVEN** anh A đang chạy chuyến có mốc gần nhất ghi 108.000 km
- **WHEN** anh A báo đồng hồ thực tế là 108.150 km kèm ghi chú "Đọc nhầm số 0"
- **THEN** hệ thống lưu báo cáo chờ xử lý với km hệ thống 108.000, km báo cáo 108.150, và chuyến ở trạng thái tạm dừng

#### Scenario: Lái xe đã bàn giao vẫn báo sai được
- **GIVEN** anh A đã bàn giao chuyến cho anh B ở km 108.050
- **WHEN** anh A báo sai km ở mốc bàn giao 108.050 thành 108.040
- **THEN** hệ thống lưu báo cáo chờ xử lý gắn đúng mốc đó

#### Scenario: Số km báo cáo trùng số hệ thống
- **GIVEN** mốc được chọn đang ghi 108.000 km
- **WHEN** anh A báo sai với số 108.000 km
- **THEN** hệ thống từ chối và báo số km trùng với số hệ thống đang ghi nhận (108.000 km)

#### Scenario: Số km âm hoặc ghi chú quá 500 ký tự
- **WHEN** anh A gửi báo cáo với km -1 hoặc ghi chú dài 501 ký tự
- **THEN** hệ thống từ chối và không lưu báo cáo

#### Scenario: Người không liên quan gửi báo sai km
- **GIVEN** chuyến chỉ có anh A và anh B từng lái
- **WHEN** anh C gửi báo sai km cho chuyến đó
- **THEN** hệ thống từ chối

#### Scenario: Gửi hai báo sai km cùng lúc cho một chuyến
- **GIVEN** chuyến chưa có báo cáo chờ xử lý nào
- **WHEN** anh A gửi hai yêu cầu báo sai km cùng lúc
- **THEN** đúng một báo cáo chờ xử lý được lưu, yêu cầu còn lại bị từ chối

### Requirement: Điều hành xử lý sửa km và tính lại chặng
Điều hành SHALL sửa được km cho một hoặc nhiều mốc của chuyến (hoặc đồng hồ khi chuyến chờ chạy chưa có mốc), và sửa kèm mốc cuối chuyến liền trước khi báo sai ở mốc đầu. Mọi mốc sau khi sửa MUST không giảm theo thứ tự thời gian. Hệ thống SHALL tính lại `trip_legs` qua `tms-tinh-km`, mở lại chuyến, và chỉ cập nhật (kể cả hạ) đồng hồ xe nếu đây là chuyến mới nhất của xe.

#### Scenario: Sửa một mốc ở giữa chuyến
- **GIVEN** chuyến có sáu mốc 108.000 / 108.020 / 108.020 / 108.080 / 108.080 / 108.090 và có báo sai ở mốc đến điểm lấy
- **WHEN** điều hành sửa mốc đến điểm lấy và rời điểm lấy từ 108.020 thành 108.030
- **THEN** các mốc cập nhật đúng 108.000 / 108.030 / 108.030 / 108.080 / 108.080 / 108.090, chặng lái tính lại có hàng 50 km và tổng 90 km, báo cáo sang đã xử lý và chuyến chạy tiếp

#### Scenario: Sửa mốc đầu chuyến kéo theo hạ mốc cuối chuyến liền trước
- **GIVEN** chuyến trước của xe kết thúc ở 108.100 km, chuyến hiện tại bắt đầu ở 108.000 km và báo sai ở mốc bắt đầu
- **WHEN** điều hành sửa mốc cuối chuyến trước xuống 107.950 km và giữ mốc đầu chuyến này ở 108.000 km
- **THEN** cả hai chuyến đều được lưu và tính lại chặng lái

#### Scenario: Sửa km cho chuyến chờ chạy chưa có mốc
- **GIVEN** chuyến ở bước chờ chạy chưa có mốc, đồng hồ xe ghi 108.000 km
- **WHEN** điều hành xử lý báo sai với km mới 108.150
- **THEN** đồng hồ xe cập nhật lên 108.150 km và báo cáo sang đã xử lý

#### Scenario: Hạ đồng hồ xe khi sửa chuyến mới nhất
- **GIVEN** chuyến mới nhất của xe có mốc cuối 108.200 (đồng hồ xe đang là 108.200)
- **WHEN** điều hành sửa mốc cuối xuống 108.090
- **THEN** đồng hồ xe được hạ xuống 108.090; nếu xe đã có chuyến khác mới hơn thì đồng hồ xe không đổi

#### Scenario: Sửa km làm ngược thứ tự mốc
- **GIVEN** chuyến có mốc 108.000 / 108.020 / 108.080
- **WHEN** điều hành sửa mốc giữa thành 108.090 mà không sửa mốc sau
- **THEN** hệ thống từ chối, báo cáo vẫn chờ xử lý và các mốc không đổi

### Requirement: Điều hành từ chối báo sai km
Điều hành SHALL từ chối được báo cáo chờ xử lý khi nhập lý do không rỗng (không chấp nhận chuỗi chỉ có khoảng trắng). Báo cáo chuyển sang đã từ chối, số km giữ nguyên và chuyến tiếp tục chạy bình thường.

#### Scenario: Từ chối có lý do
- **GIVEN** chuyến đang tạm dừng vì một báo sai km chờ xử lý
- **WHEN** điều hành từ chối với lý do "Ảnh mờ, đồng hồ vẫn là 108.000"
- **THEN** báo cáo sang đã từ chối, km không đổi và lái xe ghi mốc tiếp được

#### Scenario: Từ chối thiếu lý do
- **WHEN** điều hành từ chối với lý do rỗng hoặc chỉ có khoảng trắng
- **THEN** hệ thống từ chối và báo cáo vẫn chờ xử lý

#### Scenario: Hai điều hành cùng xử lý một báo cáo cùng lúc
- **GIVEN** báo cáo đang ở trạng thái chờ xử lý
- **WHEN** điều hành A bấm sửa km cùng lúc điều hành B bấm từ chối
- **THEN** đúng một người thành công, người còn lại bị từ chối với thông báo báo cáo đã được người kia xử lý
