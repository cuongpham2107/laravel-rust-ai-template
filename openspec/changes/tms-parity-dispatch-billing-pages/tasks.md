# Tasks — `tms-parity-dispatch-billing-pages`

Mỗi nhóm viết test trước (xác nhận test hỏng), rồi mới cài đặt mã nguồn; kiểm tra đối chiếu 1-to-1 với `tms-asgt/app/Filament/Pages/{VehicleDispatchBoard,TripStatisticsReport}.php` và các partial Blade liên quan.

## 1. Nâng cấp `VehicleDispatchBoard` (2 bảng + bộ lọc + 7 modals)

- [ ] 1.1 Viết `tests/dispatch_board_parity.rs` kiểm thử: hiển thị song song bảng Danh sách xe và bảng Kế hoạch điều phối, lọc theo đơn vị xe/khu vực/trạng thái/loại xe, modal GPS gắn cờ tín hiệu cũ `> 15` phút, modal chuyến của xe, modal timeline, modal sửa chuyến/mốc, modal đảo lái, modal gán xe & lái cho kế hoạch, modal tạo/sửa/gán lái chuyến BDSC, phân quyền `403`, và test đồng thời hai người gán cùng một xe trên bảng Kiểm soát. Kiểm tra: `cargo test --test dispatch_board_parity` hỏng.
- [ ] 1.2 Hoàn thiện `src/admin/pages/dispatch_board.rs` và `resources/js/pages/Admin/DispatchBoard.tsx` với đủ 2 bảng, bộ lọc và 7 modal tương tác trực tiếp. Kiểm tra: `cargo test --test dispatch_board_parity` đạt.

## 2. Nâng cấp `TripStatisticsReport` (modals sửa cước/giờ mốc/KH/đơn/giá nhanh + import cân kiện & import chuyến có preview)

- [ ] 2.1 Viết `tests/trip_statistics_parity.rs` kiểm thử: thêm nhanh bảng giá cho chuyến thiếu giá rồi tự tính lại cước ngay, chỉnh giờ mốc (`saveTimestamps`), sửa nhanh khách hàng & đơn hàng, chặn mọi thao tác sửa với mã `409` trên chuyến đã chốt cước, import Excel cân kiện đơn hàng, bước xem trước `preview_completed_trips` có `1` dòng hợp lệ + `1` dòng lỗi không ghi DB trước khi xác nhận, kỳ mặc định tháng `12/2026` lúc `01:00` ngày đầu tháng giờ VN, phân quyền `403`, và test đồng thời sửa giờ mốc khi đang chốt cước. Kiểm tra: `cargo test --test trip_statistics_parity` hỏng.
- [ ] 2.2 Thêm `preview_completed_trips` vào `src/services/imports/completed_trips.rs`, nâng cấp `src/admin/pages/trip_statistics.rs` và `resources/js/pages/Admin/TripStatistics.tsx` với đủ các modal và quy trình import 2 bước. Kiểm tra: `cargo test --test trip_statistics_parity` đạt.

## 3. Kiểm thử trình duyệt E2E & kiểm tra toàn cục

- [ ] 3.1 Viết `tests/admin_dispatch_billing_parity.e2e.ts` (exact locators) kiểm thử trình duyệt: mở `/admin/vehicle-dispatch-board` bật modal GPS và modal tạo kế hoạch BDSC; mở `/admin/trip-statistics` mở modal thêm nhanh bảng giá và xem kết quả tính lại. Kiểm tra: `npm run test:e2e` đạt.
- [ ] 3.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test --test dispatch_board_parity --test trip_statistics_parity --test admin_dispatch_board --test admin_billing_page`, `npm run types:check`, `npm run check`, `npm run build`. Kiểm tra: tất cả đạt.
