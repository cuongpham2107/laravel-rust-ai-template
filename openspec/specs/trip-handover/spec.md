# trip-handover Specification

## Purpose

Quy định một hàm bàn giao chuyến duy nhất dùng chung cho app, web và kết thúc ca hộ, cùng việc chọn người nhận và nhận chuyến, sao cho chặng cũ đóng và chặng mới mở đúng tại một số km.

## Requirements

### Requirement: Một hàm bàn giao chuyến duy nhất
Bàn giao từ app, web và kết thúc ca hộ MUST đi qua cùng một hàm, áp dụng cho bước `started` và `delivering` (kể cả khi đang tạm dừng báo sai km). Bàn giao MUST có km hợp lệ (không giảm, tối đa `+100 km`), đóng chặng cũ, ghi mốc `driver_swap` gắn người giao, trả xe của người giao, chuyển bước `handover` và tính lại chặng. Hàm MUST NOT tự động kết thúc ca của người giao.

#### Scenario: Bàn giao để chờ người nhận
- **GIVEN** chuyến hàng của anh A bắt đầu ở 1.000 km, đến điểm lấy ở 1.020 km
- **WHEN** anh A hoặc điều hành bàn giao chuyến ở km 1.040 mà chưa chọn người nhận
- **THEN** chặng của anh A đóng 1.000 – 1.040 (có hàng 20, không hàng 20), có một mốc `driver_swap` ở 1.040 gắn anh A, chuyến ở bước chờ đổi lái với người lái để trống, xe của ca anh A được trả ở 1.040 và ca anh A vẫn mở

#### Scenario: Bàn giao ngay cho người nhận đang có ca mở
- **GIVEN** chuyến hàng của anh A bắt đầu ở 10.000, đến điểm lấy ở 10.010, rời điểm lấy ở 10.015; anh B đang có ca mở và không chạy chuyến hàng nào khác
- **WHEN** điều hành bàn giao ở km 10.060 cho anh B
- **THEN** chặng 1 của anh A đóng 10.000 – 10.060 (tổng 60, có hàng 50, không hàng 10), chặng 2 của anh B mở ngay ở 10.060, ca anh B nhận xe của chuyến ở 10.060, chuyến quay lại bước đang giao, và ca anh A vẫn mở

#### Scenario: Bàn giao cho người nhận chưa mở ca
- **GIVEN** chuyến đang ở bước đang giao, anh B chưa mở ca
- **WHEN** điều hành bàn giao ở km 1.040 và chỉ định anh B làm người nhận
- **THEN** chặng của anh A đóng ở 1.040, chuyến ở bước chờ đổi lái với người nhận là anh B, chưa mở chặng 2

#### Scenario: Bàn giao vượt trần 100 km
- **GIVEN** chuyến có mốc gần nhất và đồng hồ xe ở 1.020 km
- **WHEN** bàn giao với km 1.121
- **THEN** hệ thống từ chối và chặng cũ không đổi; nhập 1.120 thì nhận

#### Scenario: Bàn giao chuyến đã giao xong hoặc chưa bắt đầu
- **GIVEN** chuyến đang ở bước chờ chạy hoặc đã giao xong
- **WHEN** yêu cầu bàn giao chuyến
- **THEN** hệ thống từ chối

#### Scenario: Bàn giao cho chính mình trong cùng ca
- **GIVEN** anh A đang lái chuyến trong ca 1
- **WHEN** yêu cầu bàn giao cho anh A khi ca 1 vẫn đang mở
- **THEN** hệ thống từ chối và báo người nhận đang là lái xe của chuyến

#### Scenario: Bàn giao chuyến bảo dưỡng
- **GIVEN** chuyến bảo dưỡng bắt đầu ở 10.000 km
- **WHEN** anh A bàn giao cho anh B ở 10.020 km và anh B kết thúc ở 10.045 km
- **THEN** anh A có 20 km không hàng, anh B có 25 km không hàng

#### Scenario: Hai người cùng bàn giao một chuyến cùng lúc
- **GIVEN** chuyến của anh A đang ở bước đang giao
- **WHEN** hai điều hành cùng bấm bàn giao ở km 1.040 và 1.045 cùng lúc
- **THEN** đúng một lần bàn giao thành công, yêu cầu còn lại bị từ chối vì chuyến đã ở bước chờ đổi lái hoặc đã sang người mới

### Requirement: Chọn hoặc đổi người nhận khi chuyến đang chờ đổi lái
Khi chuyến đang ở bước `handover` và chưa mở chặng mới, điều hành SHALL chỉ định hoặc đổi người nhận mà không cần nhập lại km bàn giao. Khi người nhận đã bắt đầu chạy chặng mới rồi thì hệ thống MUST từ chối đổi người nhận (phải bàn giao lần mới).

#### Scenario: Gán người nhận cho chuyến đang chờ
- **GIVEN** chuyến đã bàn giao ở 1.040 km, chưa có người nhận
- **WHEN** điều hành chọn anh B làm người nhận
- **THEN** nếu anh B đang có ca mở và không bận chuyến khác thì mở ngay chặng 2 ở 1.040; nếu anh B chưa mở ca thì lưu người nhận là anh B và giữ bước chờ đổi lái

#### Scenario: Đổi người nhận trước khi người cũ nhận chuyến
- **GIVEN** chuyến đang chờ anh B nhận (anh B chưa mở ca)
- **WHEN** điều hành đổi người nhận sang anh C
- **THEN** người nhận đổi sang anh C, km bàn giao vẫn giữ 1.040

#### Scenario: Từ chối đổi người nhận sau khi đã nhận chuyến
- **GIVEN** anh B đã nhận chuyến và mở chặng 2
- **WHEN** điều hành gọi đổi người nhận thay vì bàn giao mới
- **THEN** hệ thống từ chối

### Requirement: Nhận chuyến đã bàn giao
Lái xe có ca mở và không bận chuyến nào khác (gồm cả chuyến rỗng) SHALL nhận được chuyến `handover`; nếu đã chỉ định người nhận thì lái xe khác MUST bị từ chối. Hệ thống SHALL mở chặng mới tại đúng km bàn giao, để ca nhận xe của chuyến và trả bước chuyến về bước trước khi bàn giao. Nếu người được chỉ định ghi mốc tiếp theo khi chuyến còn `handover`, hệ thống SHALL tự nhận chuyến trước.

#### Scenario: Nhận chuyến sau khi mở ca
- **GIVEN** chuyến đã bàn giao ở 1.040 km (đã qua mốc rời điểm lấy), chỉ định anh B
- **WHEN** anh B mở ca rồi bấm nhận chuyến
- **THEN** chặng 2 mở cho anh B ở 1.040 km, ca anh B nhận xe ở 1.040 km, chuyến quay về bước đang giao

#### Scenario: Nhận lại chính chuyến mình đã bàn giao ở ca sau
- **GIVEN** anh A bàn giao chuyến ở 1.040 km trong ca 1, rồi kết thúc ca 1 và mở ca 2
- **WHEN** anh A nhận lại chuyến trong ca 2
- **THEN** chặng mới mở gắn với ca 2 ở 1.040 km, không gộp vào ca 1

#### Scenario: Chưa mở ca khi nhận chuyến
- **GIVEN** chuyến đang chờ anh B nhận
- **WHEN** anh B bấm nhận chuyến mà chưa mở ca
- **THEN** hệ thống từ chối và chuyến vẫn ở bước chờ đổi lái

#### Scenario: Lái xe khác nhận chuyến đã chỉ định người
- **GIVEN** chuyến đang chờ đổi lái và đã chỉ định anh B
- **WHEN** anh C bấm nhận chuyến
- **THEN** hệ thống từ chối và chuyến vẫn chờ anh B

#### Scenario: Hai lái xe cùng nhận chuyến chưa chỉ định người cùng lúc
- **GIVEN** chuyến đang chờ đổi lái ở 1.040 km, chưa chỉ định người nhận; cả anh B và anh C đều có ca mở
- **WHEN** anh B và anh C bấm nhận chuyến cùng lúc
- **THEN** đúng một người mở được chặng 2, người còn lại bị từ chối

#### Scenario: Nhận chuyến và điều hành đổi người nhận cùng lúc
- **GIVEN** chuyến đang chờ anh B nhận, anh B đã mở ca
- **WHEN** anh B bấm nhận chuyến cùng lúc điều hành đổi người nhận sang anh C
- **THEN** nếu anh B lưu trước thì đổi người nhận bị từ chối; nếu đổi người nhận lưu trước thì anh B bị từ chối
