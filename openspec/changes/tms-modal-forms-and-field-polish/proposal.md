# Proposal

## Why

Trong hệ thống gốc `tms-asgt`, toàn bộ các resource đều thao tác tạo mới và chỉnh sửa ngay trong **modal** trên trang danh sách (không chuyển sang trang `/create` hay `/edit` riêng), dùng `ToggleButtons` dạng pill cho `Loại đơn hàng` / `Khu vực` / `Loại hàng`, dùng bảng `Repeater` gọn cho `Đơn giá theo tải trọng xe` / `Phí giờ chờ` / `Các mốc hành trình` trong `Sửa chuyến`, dùng **Card Picker 2 cột** (chọn thẻ Phương tiện bên trái + thẻ Lái xe bên phải) trong tab `Phân xe và lái xe`, có nhãn tiếng Việt chuẩn và giao diện field sắc nét. Hiện ứng dụng mới vẫn mở trang riêng cho hầu hết resource, còn nhãn tiếng Anh và giao diện field chưa tương xứng bản PHP.

## What Changes

- Chuyển toàn bộ 19 CRUD resource trong `src/admin/resources/` sang chế độ modal `simple` của Halogen (`#[halogen::resource(..., simple)]`, kèm `without_create_page` cho `OrderResource` và `TripResource`), bổ sung đầy đủ `model_label` và `plural_model_label` tiếng Việt.
- Chuẩn hóa bố cục `form(...)` thành lưới `2`–`4` cột với `Section` / `Tabs` hợp lý khớp ảnh chụp `tms-asgt`:
  - `Tạo đơn hàng không` & `Tạo đơn hàng ngoài` & `Tạo nhiều đơn hàng`: `ToggleButtons` (hoặc radio pill) cho `Loại đơn hàng` (`HHHK`/`HN`), `Khu vực` (`NBA`/`ASG`/`BN`/`TN`/`NBO`/`PROVINCE`), `Loại hàng` (`GCR` xanh / `DGR` đỏ), tách riêng nhóm trường HHHK gọn không thừa trường hàng ngoài, và hàng 3–4 cột gọn.
  - `FreightRateResource` (`Tuyến & khách hàng` + `Giá` + bảng `Repeater` bậc tải), `WaitingFeeRateResource` (3 cột trên + 2 cột block/miễn phí + bảng `Repeater` trọng tải), `EditTripAction` (`Thông tin chuyến` 4 cột + `Km & Thời gian` 4 cột + bảng `Các mốc hành trình`), và các resource còn lại (`Vehicle`, `Customer`, `Location`, `Driver`, `StaffAccount`, `Area`, `Zone`, `FeeType`, `FeeRate`, `RouteTravelTime`, `DriverShift`, `OvertimeRegistration`, `VehicleMaintenanceJob`, `Document`).
  - Nâng cấp tab `Phân xe và lái xe` bổ sung chọn thẻ trực quan (hiển thị tải trọng, vị trí, tài xế, ODO, trạng thái `ĐANG CHẠY` / `SẴN SÀNG`, bộ lọc `Xe công ty` / `Xe ngoài` / `Tất cả`).
- Tinh chỉnh CSS giao diện modal, tab, input/select/repeater/toggle trong `resources/css/halogen/theme.css` để sắc nét như `tms-asgt` và biên dịch lại `public/halogen-theme/theme.css`.

## Capabilities

### New Capabilities
- `modal-forms-and-field-polish`: Quy định toàn bộ CRUD resource dùng modal tạo/sửa (`simple`), nhãn tiếng Việt đồng bộ, bố cục form nhiều cột/Repeater/ToggleButtons/Card Picker và styling trường nhập đồng bộ với `tms-asgt`.

### Modified Capabilities

## Impact

- `src/admin/resources/*.rs` (tất cả 19 CRUD resources), `resources/css/halogen/theme.css`, `resources/js/` (nếu bổ sung custom Halogen component cho Card Picker), `public/halogen-theme/theme.css`, `public/halogen-extensions/`.
- Cập nhật các test resource tương thích chế độ modal `simple`.
