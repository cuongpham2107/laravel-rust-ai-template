# driver-vehicle-records Specification

## Purpose

Lưu hồ sơ lái xe, xe, giấy tờ và kỳ km sao cho mỗi thông tin chỉ có một nơi đúng, không bị lệch giữa tài khoản, lái xe và xe.

## Requirements

### Requirement: Mỗi tài khoản có tối đa một hồ sơ lái xe
Hệ thống SHALL lưu thông tin đăng nhập ở tài khoản và hồ sơ lái xe ở nơi riêng. Mỗi tài khoản MUST có tối đa một hồ sơ lái xe, và mỗi hồ sơ MUST thuộc một tài khoản.

#### Scenario: Tạo hồ sơ lái xe thứ hai cho cùng tài khoản
- **GIVEN** tài khoản của anh A đã có hồ sơ lái xe
- **WHEN** tạo thêm một hồ sơ lái xe cho tài khoản đó
- **THEN** hệ thống từ chối và vẫn chỉ có một hồ sơ

#### Scenario: Nhân viên văn phòng không có hồ sơ lái xe
- **WHEN** tạo tài khoản cho kế toán mà không tạo hồ sơ lái xe
- **THEN** hệ thống lưu tài khoản bình thường

### Requirement: Thông tin đăng nhập không trùng
Hệ thống MUST từ chối hai tài khoản trùng email, trùng số điện thoại hoặc trùng mã nhân viên, vì cả ba đều dùng để đăng nhập. Số điện thoại và mã nhân viên được để trống.

#### Scenario: Trùng số điện thoại
- **GIVEN** đã có tài khoản với số 0912345678
- **WHEN** tạo tài khoản khác cũng dùng số 0912345678
- **THEN** hệ thống từ chối

#### Scenario: Trùng mã nhân viên
- **GIVEN** đã có tài khoản với mã nhân viên NV001
- **WHEN** tạo tài khoản khác cũng dùng mã NV001
- **THEN** hệ thống từ chối

#### Scenario: Nhiều tài khoản để trống số điện thoại
- **WHEN** tạo 2 tài khoản đều để trống số điện thoại và mã nhân viên
- **THEN** hệ thống lưu cả 2 tài khoản

### Requirement: Mỗi xe có một lái xe ca chẵn và một lái xe ca lẻ
Hệ thống MUST từ chối phân công lái xe thứ hai vào cùng một ca (chẵn hoặc lẻ) của cùng một xe.

#### Scenario: Hai lái xe cùng ca chẵn
- **GIVEN** anh A được phân công xe 29C-12345 ca chẵn
- **WHEN** phân công anh B vào xe 29C-12345 ca chẵn
- **THEN** hệ thống từ chối

#### Scenario: Một người ca chẵn, một người ca lẻ
- **GIVEN** anh A được phân công xe 29C-12345 ca chẵn
- **WHEN** phân công anh B vào xe 29C-12345 ca lẻ
- **THEN** hệ thống lưu cả hai phân công

### Requirement: Giấy tờ thuộc đúng một chủ
Mỗi giấy tờ MUST thuộc một lái xe hoặc một xe, không được thuộc cả hai và không được để trống. Loại giấy MUST khớp với chủ: bằng lái, CCCD, chứng chỉ an ninh hàng không, chứng chỉ hàng nguy hiểm là của lái xe; đăng ký xe, đăng kiểm, giấy phép hàng nguy hiểm là của xe.

#### Scenario: Giấy tờ không có chủ
- **WHEN** lưu một giấy đăng kiểm mà không chọn xe
- **THEN** hệ thống từ chối

#### Scenario: Giấy tờ thuộc cả lái xe và xe
- **WHEN** lưu một giấy đăng kiểm gắn với cả anh A và xe 29C-12345
- **THEN** hệ thống từ chối

#### Scenario: Bằng lái gắn nhầm cho xe
- **WHEN** lưu một bằng lái gắn với xe 29C-12345
- **THEN** hệ thống từ chối

#### Scenario: Lưu lịch sử gia hạn
- **GIVEN** xe 29C-12345 có đăng kiểm hết hạn ngày 31/12/2026
- **WHEN** lưu thêm đăng kiểm mới của xe đó, hết hạn ngày 30/06/2027
- **THEN** hệ thống giữ cả hai giấy

### Requirement: Kỳ km của xe không trùng
Mỗi xe MUST có tối đa một kỳ km cho cùng thời điểm bắt đầu và tối đa một kỳ đang mở. Kỳ đang mở là kỳ chưa có km cuối.

#### Scenario: Hai kỳ cùng thời điểm bắt đầu
- **GIVEN** xe 29C-12345 có kỳ bắt đầu 12:00 ngày 23/11/2026
- **WHEN** tạo thêm kỳ của xe đó cũng bắt đầu 12:00 ngày 23/11/2026
- **THEN** hệ thống từ chối

#### Scenario: Hai kỳ đang mở
- **GIVEN** xe 29C-12345 có kỳ đang mở từ 12:00 ngày 23/11/2026
- **WHEN** mở thêm kỳ từ 12:00 ngày 23/12/2026 khi kỳ trước chưa có km cuối
- **THEN** hệ thống từ chối

### Requirement: Không xóa lái xe và xe đã có dữ liệu
Hệ thống MUST từ chối xóa hẳn lái xe đã có ca hoặc chuyến, và xe đã có chuyến.

#### Scenario: Xóa lái xe đã chạy chuyến
- **GIVEN** anh A đã chạy một chuyến
- **WHEN** xóa hồ sơ lái xe của anh A
- **THEN** hệ thống từ chối và chuyến vẫn còn tên anh A

#### Scenario: Xóa xe đã chạy chuyến
- **GIVEN** xe 29C-12345 đã chạy một chuyến
- **WHEN** xóa xe đó
- **THEN** hệ thống từ chối
