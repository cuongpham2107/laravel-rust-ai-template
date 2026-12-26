# Spec Delta

## ADDED Requirements

### Requirement: Theme Tailwind tích hợp, nhận diện TMS - ASGT và khung toàn chiều rộng cho Panel /admin
Panel `/admin` SHALL biên dịch stylesheet theme riêng từ `@halogenhq/react/app.css` kèm toàn bộ mã nguồn trang custom React vào `/halogen-theme/theme.css`, cấu hình nhận diện `TMS - ASGT` (logo `/images/ASG.png`, màu chủ đạo `#008fd5`, sidebar xanh navy `#0f1623`, header bảng `#1e3a5f`), chiều rộng nội dung tối đa `Width::Full` và mật độ hiển thị `Density::Compact`.

#### Scenario: Mở trang thống kê cước và các trang báo cáo trên màn hình rộng
- **WHEN** quản trị viên đăng nhập vào `/admin/trip-statistics`, `/admin/driver-duty-reports`, `/admin/driver-monthly-km-reports` hoặc `/admin/vehicle-km-cycle-reports`
- **THEN** trang tải `/halogen-theme/theme.css`, thanh lọc và bảng chiếm toàn bộ chiều rộng vùng nội dung, các nút hành động hiển thị đầy đủ nền/viền và header bảng có nền xanh navy chữ trắng

#### Scenario: Hiển thị sidebar và thương hiệu TMS - ASGT
- **WHEN** nhân viên có quyền truy cập mở bất kỳ trang nào trong `/admin`
- **THEN** sidebar hiển thị logo ASG (`/images/ASG.png`) trên nền navy tối và mục đang chọn nổi bật bằng màu chủ đạo `#008fd5`

#### Scenario: Người không có quyền truy cập Panel vẫn bị chặn ở trang báo cáo
- **WHEN** tài khoản lái xe không có quyền truy cập Panel gửi yêu cầu tới `/admin/driver-duty-reports`
- **THEN** hệ thống từ chối truy cập với mã `403`

### Requirement: Bố cục modal rộng nhiều cột cho tạo và sửa đơn hàng, chuyến xe
Các modal tạo đơn hàng không, tạo đơn hàng ngoài, tạo nhiều đơn hàng, tạo chuyến BDSC và sửa chuyến xe SHALL dùng độ rộng modal lớn (`Width::FourExtraLarge` hoặc `Width::FiveExtraLarge`) kết hợp bố cục lưới `2` cột bên trong tab và mở rộng toàn hàng cho trường chọn nhiều điểm giao hàng hoặc ghi chú.

#### Scenario: Mở modal tạo đơn hàng không hoặc tạo đơn hàng ngoài
- **WHEN** điều phối viên bấm nút `Tạo đơn hàng không` hoặc `Tạo đơn hàng ngoài` trên `/admin/orders`
- **THEN** modal mở rộng ngang với lưới `2` cột trong tab `Thông tin đơn hàng` và `Phân xe và lái xe` thay vì xếp dọc 1 cột đơn
