## 1. Bỏ mục Tổng quan trùng ở sidebar và nâng cấp /admin/orders

- [x] 1.1 Cập nhật test trong `tests/admin_navigation_parity.rs` và `tests/order_parity_ui.rs` cho sidebar không trùng `Tổng quan`, 1 widget ngang 4 KPI và các cột hành trình/biển số/tên lái xe/trọng tải tính cước
- [x] 1.2 Sửa `src/admin/mod.rs` để không lặp mục `Tổng quan` ở đầu sidebar và nâng cấp `src/admin/resources/orders.rs` (gộp `OrderStatsOverviewWidget`, eager-load `trip.vehicle`/`trip.driver.user`/`stops.location`, bổ sung đủ 12 cột và badge màu trạng thái)

## 2. Nâng cấp đầy đủ cột vận hành trên /admin/trips

- [x] 2.1 Cập nhật test trong `tests/trip_parity_ui.rs` xác minh đủ cột `Giờ gửi lệnh`, `Điểm đi`, `Điểm đến`, `Đảo lái`, `KM`, `Báo sai Km`, `Tốc độ`, `Vị trí GPS` và quy tắc ẩn GPS realtime cho chuyến `completed`
- [x] 2.2 Nâng cấp `src/admin/resources/trips.rs` (eager-load `vehicle.position`, `order.stops.location`, `legs`, `km_reports`, thêm đủ cột vận hành và badge màu trạng thái)
- [x] 2.3 Chạy `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, và các test liên quan (`admin_navigation_parity`, `order_parity_ui`, `trip_parity_ui`)
