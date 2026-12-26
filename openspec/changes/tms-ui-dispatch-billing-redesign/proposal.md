# Proposal

## Why

Đối chiếu trực quan cho thấy hai trang vận hành quan trọng nhất còn khác xa `tms-asgt`:
1. `/admin/vehicle-dispatch-board` hiện chỉ liệt kê bảng phẳng 935 xe (phần lớn xe thuê ngoài trống thông tin), thiếu 5 tab điều hành (`Kiểm soát tình trạng xe`, `Xe thuê`, `Tổng hợp ca trực lái xe`, `Kế hoạch`, `Kế hoạch BDSC`), thiếu gom nhóm theo địa điểm, thiếu ô trạng thái tô màu và thiếu thời gian chờ cảnh báo đỏ.
2. `/admin/trip-statistics` hiện tải toàn bộ 5.133 dòng không có **phân trang**, không tách 3 tab loại chuyến (`HHHK`, `Hàng ngoài`, `Xe không hàng`), thiếu thanh chọn nhanh kỳ & pill khu vực, thiếu bảng 2 tầng header kèm 4 mốc thời gian thực tế (`A/B/C/D`), và bị giãn dòng cao vì tên khách hàng dài.

## What Changes

- Nâng cấp `src/admin/pages/dispatch_board.rs` và `resources/js/pages/Admin/DispatchBoard.tsx` theo đúng bố cục **5 tab** của `tms-asgt` (`Kiểm soát tình trạng xe`, `Xe thuê`, `Tổng hợp ca trực lái xe`, `Kế hoạch`, `Kế hoạch BDSC` kèm badge đếm), gom nhóm xe công ty theo ga/địa điểm, tô màu nguyên ô trạng thái (`Đến giao hàng`, `Đi giao hàng`, `Đến lấy hàng`, `Đã bắt đầu`, `Sẵn sàng`), hiển thị tải trọng/số cửa/badge ga/trực `X`/tổng thời gian/xe chờ (chữ đỏ khi quá giờ)/điểm đi/điểm đến/khách hàng/loại đơn, nút tự làm mới 30s, đồng thời giữ nguyên đủ 7 modal thao tác điều phối.
- Nâng cấp `src/admin/pages/trip_statistics.rs` và `resources/js/pages/Admin/TripStatistics.tsx`:
  - Bổ sung **phân trang phía server** (`page`, `per_page` mặc định `50`, chọn `25 / 50 / 100 / 200`, trả về `pagination: { current_page, per_page, total, last_page, from, to }`), giữ nguyên tổng hợp KPI và số đếm theo toàn bộ tập lọc.
  - Bổ sung thanh chọn nhanh kỳ (`Hôm nay`, `Hôm qua`, `7 ngày qua`, `Tháng này`, `Tháng trước`, `Chọn ngày`), 3 tab loại chuyến có số đếm (`HHHK`, `Hàng ngoài`, `Xe không hàng`), pill khu vực có số đếm (`NBA`, `ASG`, `BN`, `TN`, `NBO`, `Điểm khác`), và bảng **2 tầng header** (`1. THÔNG TIN CHUYẾN & HÀNH TRÌNH`, `2. 4 MỐC THỜI GIAN THỰC TẾ (A/B/C/D)`, `3. CƯỚC & CHỐT BẢNG KÊ`) với dòng gọn 1 dòng (rút gọn tên khách hàng có tooltip).

## Capabilities

### New Capabilities

### Modified Capabilities
- `dispatch-board-parity-ui`: Bổ sung bố cục 5 tab điều hành, gom nhóm xe theo địa điểm, tô màu ô trạng thái, thời gian chờ và tự làm mới 30s tại `/admin/vehicle-dispatch-board`.
- `trip-statistics-parity-ui`: Bổ sung phân trang phía server (`page`/`per_page`), 3 tab loại chuyến kèm số đếm, pill khu vực, thanh chọn kỳ nhanh và bảng 2 tầng header kèm 4 mốc thời gian thực tế tại `/admin/trip-statistics`.

## Impact

- `src/admin/pages/dispatch_board.rs`, `resources/js/pages/Admin/DispatchBoard.tsx`, `src/admin/pages/trip_statistics.rs`, `resources/js/pages/Admin/TripStatistics.tsx`, `tests/dispatch_board_parity.rs`, `tests/trip_statistics_parity.rs`, `tests/admin_dispatch_billing_parity.e2e.ts`.
