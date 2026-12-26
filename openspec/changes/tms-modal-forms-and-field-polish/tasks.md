## 1. Bật chế độ modal (`simple`) và nhãn tiếng Việt cho 19 CRUD resources

- [ ] 1.1 Bật `simple`, `model_label`, `plural_model_label` tiếng Việt (và `without_create_page` cho `OrderResource`, `TripResource`) trên toàn bộ 19 CRUD resource trong `src/admin/resources/`, xử lý bỏ `edit_header_actions` nếu có
- [ ] 1.2 Chuẩn hóa bố cục lưới `2`–`3` cột (`Section` / `Tabs` / `column_span_full`) cho toàn bộ form trong `src/admin/resources/` và tách gọn schema `CreateOrderHhhkAction` (chỉ trường HHHK) vs `CreateOrderHnAction` (đủ trường hàng ngoài)

## 2. Tinh chỉnh giao diện field & modal trong Halogen theme

- [ ] 2.1 Cập nhật `resources/css/halogen/theme.css` để modal form rộng thoáng, input/select/textarea rõ viền sắc nét, nhãn đậm rõ và tab active nổi bật màu `#008fd5`, sau đó chạy `npm run build:halogen`

## 3. Cập nhật test và kiểm chứng

- [ ] 3.1 Cập nhật các test bị ảnh hưởng bởi `simple` (nếu gọi `/create` hay `/edit`), bổ sung test xác minh `is_simple`, nhãn tiếng Việt và tách trường HHHK vs Hàng ngoài
- [ ] 3.2 Chạy `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, toàn bộ `cargo test` và `npm run build && npm run check`
