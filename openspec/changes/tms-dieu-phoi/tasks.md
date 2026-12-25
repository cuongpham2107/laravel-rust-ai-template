# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Mỗi `#### Scenario` có một test, tên test mô tả đúng tình huống đó. Test bị từ chối phải kiểm tra đúng loại lỗi, và kiểm tra dữ liệu không đổi. Test "cùng lúc" dùng hai kết nối thật qua `on_own_database` và `overlap` trong `src/testing.rs`.

Thay đổi này chưa có giao diện nên không có test trình duyệt mới. Luồng tạo đơn, gán, gửi, thu hồi, hủy phải có test trình duyệt ở thay đổi làm màn hình.

## 1. Đổi trạng thái chuyến

- [ ] 1.1 Viết `tests/trip_status.rs` cho mọi scenario của `trip-status`, trừ phần đơn hiển thị gì (việc 2.1) và yêu cầu về hai thao tác cùng lúc (việc 1.3). Thêm một test duyệt đủ 7 × 7 cặp bước của cả ba loại chuyến theo bảng D2. Kiểm tra: `cargo test --test trip_status` hỏng vì chưa có hàm
- [ ] 1.2 Viết `TripStatus::can_become`, `TripStatusError` và `trips::change_status` trong `src/actions/trips.rs`. Kiểm tra: test ở 1.1 đạt
- [ ] 1.3 Viết test cho các scenario "cùng lúc" của `trip-status`, gồm "Bắt đầu hai chuyến của một lái xe cùng lúc". Chứng minh test có tác dụng: tạm bỏ `lock_for_update`, chạy test, rồi trả lại. Kiểm tra: test hỏng khi bỏ và đạt khi trả lại

## 2. Trạng thái đơn

- [ ] 2.1 Viết test cho yêu cầu "Trạng thái đơn tính từ chuyến" và các dòng "đơn hiển thị…" của `trip-status`. Kiểm tra: test hỏng vì chưa có `Order::status`
- [ ] 2.2 Viết `OrderStatus` và `Order::status` trong `src/models/order.rs`. Kiểm tra: test ở 2.1 đạt

## 3. Tạo đơn và gán xe

- [ ] 3.1 Viết `tests/order_dispatch.rs` cho các yêu cầu về tạo đơn, điểm lấy, địa chỉ của điểm và trọng tải tính cước. Kiểm tra: test hỏng vì chưa có hàm
- [ ] 3.2 Viết `NewStop`, `NewOrder`, `DispatchError` và `orders::create`. Kiểm tra: test ở 3.1 đạt
- [ ] 3.3 Viết test cho các yêu cầu về gán xe: tạo chuyến, xe và lái xe dùng được, xe công ty và xe thuê, bổ sung thông tin thiếu, gồm hai scenario "cùng lúc". Kiểm tra: test hỏng vì chưa có hàm
- [ ] 3.4 Viết `Assignment` và `orders::assign`. Kiểm tra: test ở 3.3 đạt

## 4. Gửi lệnh, thu hồi, hủy

- [ ] 4.1 Viết test cho yêu cầu gửi lệnh và thu hồi, gồm các scenario "cùng lúc". "Thu hồi và bắt đầu cùng lúc" thử cả hai thứ tự. Kiểm tra: test hỏng vì chưa có hàm
- [ ] 4.2 Viết `orders::send` và `orders::recall`. Kiểm tra: test ở 4.1 đạt
- [ ] 4.3 Viết test cho hai yêu cầu về hủy đơn, gồm các scenario "cùng lúc". "Hủy và bắt đầu cùng lúc" thử cả hai thứ tự. Kiểm tra: test hỏng vì chưa có hàm
- [ ] 4.4 Viết `orders::cancel`. Kiểm tra: test ở 4.3 đạt
- [ ] 4.5 Tạm bỏ khóa dòng đơn, chạy các test "cùng lúc" của `tests/order_dispatch.rs`, rồi trả lại. Kiểm tra: ít nhất test gửi, thu hồi và hủy hỏng khi bỏ, và mọi test đạt khi trả lại

## 5. Kiểm tra chung

- [ ] 5.1 Tìm mọi chỗ ghi trạng thái chuyến trong `src/`. Kiểm tra: ngoài factory và lúc `orders::assign` tạo chuyến, chỉ `trips::change_status` ghi `trips.status`
- [ ] 5.2 Đối chiếu bảng "Phân loại test cũ" trong `design.md` với test mới. Kiểm tra: mỗi dòng ở phần giữ và phần đổi có chủ ý có ít nhất một test mới
- [ ] 5.3 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
- [ ] 5.4 Review code bằng rust-reviewer. Kiểm tra: không còn lỗi mức CRITICAL hoặc HIGH
