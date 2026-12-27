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

### Requirement: Sử dụng Repeater dạng bảng chuẩn Halogen tại mọi form có danh sách con như tms-asgt
Các form trong `FreightRateResource`, `WaitingFeeRateResource`, `TripResource` (`EditTripAction` và `ResolveKmReportAction`), `OrderResource` và `DriverShiftResource` SHALL dùng `Repeater::new` hoặc `Repeater::has_many` kết hợp `.table([...]).compact()` để hiển thị/chỉnh sửa danh sách bậc giá, bậc phí chờ, mốc hành trình và điểm giao hàng trực tiếp dạng bảng gọn trong modal.

#### Scenario: Mở modal sửa Đơn giá vận chuyển và Sửa chuyến thấy Repeater dạng bảng với dữ liệu hiện có
- **WHEN** quản trị viên mở modal sửa một `FreightRate` có `3` bậc tải trọng hoặc bấm `Sửa chuyến` trên một `Trip` có `5` mốc hành trình
- **THEN** modal hiển thị bảng Repeater đầy đủ các cột và đủ `3` bậc tải trọng / `5` mốc hành trình hiện tại để chỉnh sửa hoặc thêm/xoá trực tiếp

### Requirement: Điền sẵn dữ liệu cũ bằng fill_with trên mọi modal sửa và gán lại
`EditTripAction` và mọi record action modal chỉnh sửa/gán lại (`ReassignTransportAction`, `ReassignDriverAction`, `ResolveKmReportAction`, `AssignTransportAction`, `UpdateMaintenancePlanAction`) SHALL khai báo `.fill_with(...)` để tự điền toàn bộ giá trị hiện có của bản ghi khi mở modal; đồng thời tab `Phân xe` của form sửa `OrderResource` MUST hiển thị đầy đủ thông tin phân xe thay vì chỉ `Số vận đơn`.

#### Scenario: Bấm Sửa chuyến tự điền đầy đủ phương tiện, lái xe, km, thời gian và mốc hiện tại
- **WHEN** điều phối viên bấm `Sửa chuyến` trên một chuyến đã gán xe `99H01464`, lái xe `Linh Văn Phương`, `start_km = 179759` và `5` mốc hành trình
- **THEN** schema modal trả về dữ liệu điền sẵn khớp đúng `vehicle_id`, `driver_id`, `start_km`, `end_km`, `started_at`, `ended_at`, `note` và `5` dòng mốc hành trình
