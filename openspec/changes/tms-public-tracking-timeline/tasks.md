# Tasks

- [x] 1. Đối chiếu commit `53273260` trong `tms-asgt` (chỉ đọc) để khớp chính xác nhãn giai đoạn, quy tắc sắp xếp đơn/điểm và định dạng `active_wait`.
- [x] 2. Mở rộng `src/services/public_tracking.rs` với `build_timeline`, `resolve_order_stage`, `active_wait` và lọc tuyệt đối dữ liệu nội bộ (`driver_swap`, `end`, km, SĐT, giá cước).
- [x] 3. Cập nhật `src/http/handlers/public_tracking.rs` trả kèm `timeline` trong cả trang Inertia và JSON `/theo-doi/{trip}/vi-tri`.
- [x] 4. Cập nhật `resources/js/types/tracking.ts` và `resources/js/pages/Public/TripTracking.tsx` hiển thị timeline từng đơn hàng, badge giai đoạn và bộ đếm thời gian chờ chạy trực tiếp mỗi giây.
- [x] 5. Bổ sung feature tests xác minh timeline đơn 1 điểm, đơn nhiều điểm, `active_wait` đang đóng/hạ hàng và kiểm tra không rò rỉ dữ liệu nội bộ; chạy `npm run build && npm run check && npm run types:check && cargo clippy --all-targets -- -D warnings && cargo test`.
