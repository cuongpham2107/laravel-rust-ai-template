# Proposal

## Why

Trong hệ thống gốc `tms-asgt`, toàn bộ các resource đều thao tác tạo mới và chỉnh sửa ngay trong **modal** trên trang danh sách (không chuyển sang trang `/create` hay `/edit` riêng), có nhãn nút tiếng Việt chuẩn (`Thêm xe`, `Thêm khách hàng`, …), chia lưới 2–3 cột gọn theo từng `Section`/`Tabs` và hiển thị trường nhập sắc nét. Hiện ứng dụng mới vẫn mở trang riêng cho hầu hết resource, còn xuất hiện nhãn tiếng Anh (`+ Thêm order`, `+ Thêm trip`, `+ Thêm vehicle`) và bố cục trường bên trong form/modal còn thưa, hẹp hoặc xếp 1 cột dài.

## What Changes

- Chuyển toàn bộ các CRUD resource trong `src/admin/resources/` sang chế độ modal `simple` của Halogen (`#[halogen::resource(..., simple)]`, kèm `without_create_page` cho `OrderResource` và `TripResource` vì đã có các modal tạo chuyên biệt), bổ sung đầy đủ `model_label` và `plural_model_label` bằng tiếng Việt cho tất cả resource.
- Chuẩn hóa bố cục `form(...)` thành lưới `2` hoặc `3` cột với `Section` / `Tabs` hợp lý (và `column_span_full()` cho `Textarea` / chọn nhiều điểm) cho toàn bộ 19 resource, đồng thời tinh gọn modal `Tạo đơn hàng không` (chỉ hiện trường thuộc HHHK như `tms-asgt`, không phải cuộn dài) vs `Tạo đơn hàng ngoài` (đủ trường hàng ngoài).
- Tinh chỉnh CSS giao diện form và modal trong `resources/css/halogen/theme.css` (tăng độ rộng modal cho simple resource lên thoáng `max-w-3xl`/`max-w-4xl`, làm nét viền input/select, nhãn đậm rõ, tab active nổi bật màu xanh ASGT `#008fd5`, khoảng cách giữa các trường và nút submit/hủy gọn đẹp như `tms-asgt`).
- Cập nhật các test tương ứng với chế độ modal (`simple`) và chụp ảnh đối chiếu form giữa `tms-asgt` (`:8001`) và bản mới (`:8000`).

## Capabilities

### New Capabilities
- `modal-forms-and-field-polish`: Quy định toàn bộ CRUD resource dùng modal tạo/sửa (`simple`), nhãn tiếng Việt đồng bộ, bố cục form nhiều cột gọn gàng và styling trường nhập/tab/modal đồng bộ với `tms-asgt`.

### Modified Capabilities

## Impact

- `src/admin/resources/*.rs` (tất cả 19 CRUD resources), `resources/css/halogen/theme.css`, `public/halogen-theme/theme.css`.
- Các test resource kiểm tra đường dẫn/modal (`tests/admin_master_resources.rs`, `tests/admin_pricing_resources.rs`, `tests/admin_operations_resources.rs`, `tests/ops_resources_parity.rs`, `tests/master_pricing_parity.rs`, `tests/order_parity_ui.rs`, `tests/trip_parity_ui.rs`, `tests/halogen_panel_shell.rs`).
