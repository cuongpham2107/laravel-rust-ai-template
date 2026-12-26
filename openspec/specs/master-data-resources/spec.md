# master-data-resources Specification

## Purpose

Quy định 7 Halogen Resources quản lý danh mục (khu vực, vùng, địa điểm, khách hàng, xe, giấy tờ, lái xe), đảm bảo kiểm tra phân quyền, chặn xóa dữ liệu đang dùng với thông báo rõ ràng và gắn nút nhập Excel giấy tờ xe.

## Requirements

### Requirement: Quản lý danh mục Khu vực, Vùng, Địa điểm và Khách hàng
Hệ thống SHALL cung cấp các Halogen Resource cho `Area`, `Zone`, `Location` và `Customer` trong nhóm `Quản lý`, với tìm kiếm, lọc và kiểm tra hợp lệ theo quy tắc DB (mã không trùng, địa điểm bắt buộc có vùng trừ `bdsc`, mỗi khách tối đa 1 địa điểm mặc định). Khi DB từ chối xóa bản ghi đang được dùng (vd vùng có bảng giá), giao diện MUST hiện thông báo tiếng Việt dễ hiểu thay vì lỗi 500.

#### Scenario: Tạo khu vực, vùng, địa điểm và khách hàng nối tiếp nhau
- **GIVEN** tài khoản có quyền quản lý danh mục
- **WHEN** tạo khu vực `NBA`, vùng `NỘI BÀI` thuộc `NBA`, kho `DBG` thuộc `NỘI BÀI`, rồi gắn `DBG` làm địa điểm mặc định của khách `ASG`
- **THEN** cả 4 bản ghi lưu thành công và hiện đúng quan hệ trên bảng danh sách

#### Scenario: Xóa vùng đang có bảng giá hiển thị thông báo lỗi thân thiện
- **GIVEN** vùng `NỘI BÀI` đang có 1 bảng giá cước
- **WHEN** người dùng bấm xóa vùng `NỘI BÀI` trên giao diện
- **THEN** hệ thống từ chối (422/flash lỗi), hiện thông báo vùng đang được sử dụng và không trả lỗi 500

#### Scenario: Nhân viên không có quyền xóa bị chặn ở danh mục
- **GIVEN** tài khoản mang vai trò mức `Y` ở nhóm Quản lý (không có quyền xóa)
- **WHEN** gửi yêu cầu xóa khách hàng hoặc xe
- **THEN** hệ thống từ chối với mã 403

### Requirement: Quản lý Xe, Chủ xe, Lái xe và Giấy tờ xe
Hệ thống SHALL cung cấp Halogen Resource cho `Vehicle` (gắn chủ xe `VehicleOwner`, xem lịch sử giấy tờ và phân công lái xe chẵn/lẻ), `Driver` (tạo/sửa hồ sơ lái xe kèm tài khoản đăng nhập) và `Document` (lọc giấy sắp hết hạn theo ngày `Asia/Ho_Chi_Minh`, kèm hành động Import Excel gọi `import_vehicle_documents`).

#### Scenario: Lọc giấy tờ sắp hết hạn lúc 01:00 sáng ngày đầu tháng giờ Việt Nam
- **GIVEN** thời điểm `2026-12-01T01:00:00+07:00`, xe 29C-12345 có đăng kiểm hết hạn ngày `2026-12-15`
- **WHEN** quản lý lọc giấy tờ sắp hết hạn trong 30 ngày trên `VehicleDocumentResource`
- **THEN** giấy đăng kiểm đó hiển thị với đúng 14 ngày còn lại theo ngày Việt Nam
