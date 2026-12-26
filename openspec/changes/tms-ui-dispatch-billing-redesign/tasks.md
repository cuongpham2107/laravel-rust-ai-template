## 1. Thiết kế lại Bảng kiểm soát tình trạng xe (5 tab)

- [x] 1.1 Cập nhật test trong `tests/dispatch_board_parity.rs` kiểm tra dữ liệu 5 tab (`Kiểm soát tình trạng xe`, `Xe thuê`, `Tổng hợp ca trực lái xe`, `Kế hoạch`, `Kế hoạch BDSC`), gom nhóm xe công ty theo ga/địa điểm và tách xe thuê ngoài
- [x] 1.2 Cập nhật `src/admin/pages/dispatch_board.rs` và `resources/js/pages/Admin/DispatchBoard.tsx` theo đúng bố cục 5 tab, tô màu nguyên ô trạng thái, hiển thị tải trọng/ga/trực X/thời gian chờ/tuyến đường/khách hàng và bộ đếm tự làm mới 30s

## 2. Phân trang server-side và bảng 2 tầng header tại /admin/trip-statistics

- [x] 2.1 Cập nhật test trong `tests/trip_statistics_parity.rs` kiểm tra phân trang (`page`, `per_page`, giá trị biên `page=0`/`per_page=10000`), 3 tab loại chuyến kèm số đếm, pill khu vực và 4 mốc thời gian thực tế A/B/C/D
- [x] 2.2 Cập nhật `src/admin/pages/trip_statistics.rs` và `resources/js/pages/Admin/TripStatistics.tsx` bổ sung phân trang server-side (`25/50/100/200`), 3 tab loại chuyến, thanh chọn kỳ nhanh, pill khu vực, bảng 2 tầng header kèm 4 mốc thời gian và dòng gọn 1 dòng
- [x] 2.3 Chạy `npm run build`, `npm run check`, `npm run types:check`, `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, và test `dispatch_board_parity`, `trip_statistics_parity`
