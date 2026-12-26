# modal-forms-and-field-polish Specification

## Purpose

Quy định mọi CRUD resource trong bảng quản trị `/admin` đều mở form tạo và sửa dưới dạng modal ngay trên trang danh sách (`simple`), dùng nhãn tiếng Việt đầy đủ, chia lưới nhiều cột theo từng nhóm trường và hiển thị trường nhập sắc nét giống `tms-asgt`.

## Requirements

### Requirement: Toàn bộ CRUD resource mở form tạo và sửa dạng modal với nhãn tiếng Việt
Tất cả CRUD resource trong `src/admin/resources/` (trừ `ActivityLogResource` chỉ đọc) SHALL bật chế độ modal `simple` trên `#[halogen::resource]` và khai báo `model_label`, `plural_model_label` bằng tiếng Việt; riêng `OrderResource` và `TripResource` MUST tắt nút tạo mặc định (`without_create_page`) để chỉ hiển thị các nút modal tạo nghiệp vụ chuyên biệt.

#### Scenario: Mở danh sách Phương tiện, Khách hàng, Địa điểm và Đơn giá vận chuyển
- **WHEN** quản trị viên mở `/admin/vehicles`, `/admin/customers`, `/admin/locations` và `/admin/freight-rates`
- **THEN** các trang này có chế độ modal (`is_simple = true`), nút tạo mang nhãn tiếng Việt (không có chữ tiếng Anh như `vehicle`/`customer`/`order`/`trip`), bấm tạo hoặc sửa đều mở modal ngay trên trang danh sách và không mở trang `/create` riêng

#### Scenario: Tài khoản không có quyền tạo không thấy nút mở modal tạo mới
- **WHEN** tài khoản `Nhân viên thanh toán` mở `/admin/vehicles`
- **THEN** nút mở modal tạo phương tiện bị ẩn và yêu cầu POST tạo mới trả `403`

### Requirement: Bố cục form nhiều cột, phân tách HHHK/Hàng ngoài và hiển thị trường nhập sắc nét như tms-asgt
Mọi form trong modal resource SHALL chia lưới `2`–`3` cột bằng `Section`/`Tabs` (trường ghi chú/chọn nhiều chiếm toàn hàng), modal `Tạo đơn hàng không` chỉ hiển thị đúng nhóm trường HHHK gọn không thừa trường hàng ngoài, và `resources/css/halogen/theme.css` MUST định dạng modal rộng thoáng, tab active màu thương hiệu `#008fd5`, nhãn rõ ràng và viền input/select sắc nét trên cả light/dark mode.

#### Scenario: Mở modal Tạo đơn hàng không so với Tạo đơn hàng ngoài trên /admin/orders
- **WHEN** điều phối viên bấm `Tạo đơn hàng không` và sau đó bấm `Tạo đơn hàng ngoài` trên `/admin/orders`
- **THEN** modal `Tạo đơn hàng không` chỉ hiện các trường cốt lõi của HHHK (`Khu vực`, `Khách hàng`, `Điểm nhận hàng`, `Thời gian dự kiến đóng hàng`, `Chuyến quay đầu`, `Điểm giao hàng`, `Số kiện`, `Trọng lượng`, `Ghi chú`) trong lưới gọn không cần cuộn dài, còn `Tạo đơn hàng ngoài` bổ sung các trường `Loại hàng`, `Tên hàng hoá`, `Tải trọng tính cước`, `Loại hình tính cước`, `Số pallet`
