# Proposal

## Why

Hai trang tương tác lớn nhất của `tms-asgt` là **Bảng kiểm soát điều phối (`VehicleDispatchBoard`)** và **Bảng kê thống kê cước (`TripStatisticsReport`)** không chỉ hiển thị danh sách mà tích hợp hàng loạt modal thao tác trực tiếp tại chỗ (xem chuyến đang chạy của xe, xem vị trí GPS xe, xem timeline chuyến, sửa chuyến/mốc, đảo lái, gán xe & lái, tạo/sửa/gán lái chuyến BDSC, sửa cước/phí/ghi chú/giờ mốc, sửa nhanh khách hàng/đơn hàng, thêm nhanh bảng giá khi thiếu giá, nhập Excel có bước xem trước `import-trips-preview` và nhập cân kiện đơn hàng).

Bản React/Halogen hiện tại mới có phần khung bảng và một số thao tác cơ bản, còn thiếu các modal, bảng kế hoạch song song và quy trình xem trước nhập liệu như ứng dụng cũ.

## What Changes

- Nâng cấp `VehicleDispatchBoard` (`/admin/vehicle-dispatch-board`) đủ 2 bảng (`VehicleDispatchTable` + `DispatchPlanTable`), đầy đủ bộ lọc (khu vực, trạng thái xe, loại xe, đơn vị xe, tìm kiếm) và 7 modal thao tác trực tiếp ngay tại màn hình kiểm soát.
- Nâng cấp `TripStatisticsReport` (`/admin/trip-statistics`) đầy đủ các modal nghiệp vụ tại chỗ: sửa cước/phí/giờ chờ, chỉnh giờ mốc, sửa nhanh khách hàng/đơn hàng, thêm nhanh bảng giá cước cho chuyến thiếu giá rồi tính lại tự động, nhập Excel cân kiện đơn hàng, nhập Excel chuyến hoàn thành có bảng xem trước dòng hợp lệ/lỗi trước khi lưu, xuất bảng kê & xuất Excel tổng hợp.

## Capabilities

### New Capabilities
- `dispatch-board-parity-ui`: Bảng kiểm soát điều phối gồm đủ 2 bảng (Danh sách xe & Kế hoạch điều phối), bộ lọc nhiều chiều và 7 modal thao tác trực tiếp (chuyến của xe, GPS xe, dòng thời gian, sửa chuyến, đảo lái, gán xe/lái, quản lý chuyến BDSC).
- `trip-statistics-parity-ui`: Bảng kê cước đầy đủ modal sửa cước/phí/giờ chờ/giờ mốc, sửa nhanh khách hàng & đơn hàng, thêm nhanh bảng giá cước kèm tính lại, nhập Excel cân kiện và nhập Excel chuyến hoàn thành có bước xem trước lỗi/hợp lệ.

### Modified Capabilities

## Impact

- `src/admin/pages/dispatch_board.rs`, `resources/js/pages/Admin/DispatchBoard.tsx`
- `src/admin/pages/trip_statistics.rs`, `resources/js/pages/Admin/TripStatistics.tsx`
- `src/services/imports/completed_trips.rs` (hàm xem trước không ghi DB `preview_completed_trips`)
- `tests/dispatch_board_parity.rs`, `tests/trip_statistics_parity.rs`, `tests/admin_dispatch_billing_parity.e2e.ts`
