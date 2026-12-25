# zone-locations Specification

## Purpose

Lưu khu vực, vùng, địa điểm và địa điểm của từng khách, để phân loại chuyến theo khu vực và tính giá theo vùng mà không phải tìm ở hai nơi.

## Requirements

### Requirement: Vùng thuộc một khu vực, địa điểm thuộc một vùng
Mỗi vùng MUST thuộc đúng một khu vực. Mỗi địa điểm MUST thuộc đúng một vùng, trừ xưởng sửa chữa và trạm đăng kiểm thì được để trống vùng vì không tính cước.

#### Scenario: Tạo vùng không có khu vực
- **WHEN** tạo vùng "NỘI BÀI" mà không chọn khu vực
- **THEN** hệ thống từ chối

#### Scenario: Tạo kho không có vùng
- **WHEN** tạo một kho mà không chọn vùng
- **THEN** hệ thống từ chối

#### Scenario: Tạo xưởng sửa chữa không có vùng
- **WHEN** tạo một xưởng sửa chữa mà không chọn vùng
- **THEN** hệ thống lưu xưởng bình thường

### Requirement: Mã và tên không trùng
Hệ thống MUST từ chối hai khu vực trùng mã, hai vùng trùng mã hoặc trùng tên, và hai địa điểm trùng mã. Mã địa điểm được để trống.

#### Scenario: Hai địa điểm trùng mã
- **GIVEN** đã có địa điểm mã DBG
- **WHEN** tạo thêm địa điểm mã DBG
- **THEN** hệ thống từ chối

#### Scenario: Hai vùng trùng tên
- **GIVEN** đã có vùng tên "NỘI BÀI"
- **WHEN** tạo vùng khác mã nhưng cũng tên "NỘI BÀI"
- **THEN** hệ thống từ chối

#### Scenario: Khu vực và vùng cùng tên NBA
- **WHEN** tạo khu vực NBA và một vùng cũng tên NBA
- **THEN** hệ thống lưu cả hai, vì đây là hai bản ghi độc lập

### Requirement: Khu vực của đơn độc lập với vùng tính cước
Hệ thống SHALL lưu khu vực phân loại ở đơn, tách khỏi vùng của các địa điểm. Đổi khu vực của đơn MUST NOT làm đổi vùng của điểm lấy, điểm trả.

#### Scenario: Đổi khu vực của đơn
- **GIVEN** đơn khu vực NBA, điểm lấy thuộc vùng "NỘI BÀI"
- **WHEN** đổi khu vực của đơn sang ASG (Hàng GOM)
- **THEN** điểm lấy vẫn thuộc vùng "NỘI BÀI"

### Requirement: Không xóa vùng, địa điểm đang được dùng
Hệ thống MUST từ chối xóa khu vực còn vùng, vùng còn địa điểm hoặc bảng giá, và địa điểm đã có trong lộ trình.

#### Scenario: Xóa vùng đang có bảng giá
- **GIVEN** vùng "NỘI BÀI" có một bảng giá cước
- **WHEN** xóa vùng đó
- **THEN** hệ thống từ chối và bảng giá vẫn còn

### Requirement: Địa điểm của khách không trùng và có tối đa một mặc định
Mỗi khách MUST gắn với một địa điểm tối đa một lần, và có tối đa một địa điểm mặc định.

#### Scenario: Gắn trùng địa điểm
- **GIVEN** khách ASG đã gắn với địa điểm DBG
- **WHEN** gắn khách ASG với địa điểm DBG lần nữa
- **THEN** hệ thống từ chối

#### Scenario: Hai địa điểm mặc định
- **GIVEN** khách ASG có địa điểm mặc định là DBG
- **WHEN** đặt thêm địa điểm RQ làm mặc định khi DBG vẫn là mặc định
- **THEN** hệ thống từ chối

### Requirement: Mỗi tuyến có một định mức thời gian di chuyển
Hệ thống MUST lưu tối đa một định mức cho mỗi cặp điểm đi và điểm đến, theo đúng chiều. Số phút MUST lớn hơn 0.

#### Scenario: Định mức 0 phút
- **WHEN** lưu định mức 0 phút cho tuyến DBG đến RQ
- **THEN** hệ thống từ chối

#### Scenario: Hai định mức cùng chiều
- **GIVEN** tuyến DBG đến RQ có định mức 60 phút
- **WHEN** thêm định mức 45 phút cho tuyến DBG đến RQ
- **THEN** hệ thống từ chối

#### Scenario: Chiều ngược lại
- **GIVEN** tuyến DBG đến RQ có định mức 60 phút
- **WHEN** thêm định mức 45 phút cho tuyến RQ đến DBG
- **THEN** hệ thống lưu cả hai
