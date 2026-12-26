# Proposal

## Why

Điều hành vận tải làm việc hàng ngày trên bảng điều phối xe (`VehicleDispatchBoard`) và 5 màn hình vận hành (Đơn hàng, Chuyến đi, Ca trực, Đăng ký tăng ca, Phiếu bảo dưỡng). Thay đổi này chuyển toàn bộ nhóm giao diện vận hành từ FilamentPHP sang **Halogen** và React, gọi trực tiếp xuống các hàm nghiệp vụ ở `tms-dieu-phoi`, `tms-ca-moc-dao-lai`, `tms-gps-ky-km` và `tms-phu-tro`, đồng thời bổ sung 4 thao tác giao diện đã chốt ở `tms-dieu-phoi` (sửa đơn, xóa đơn nháp, sao chép đơn, đổi xe giữ mã chuyến).

## What Changes

- **Trang điều phối trung tâm (`VehicleDispatchBoard` — Halogen Custom Page + React):** tích hợp bảng kế hoạch đơn, bảng thẻ xe phân nhóm theo trạng thái thực tế (suy ra từ chuyến đang chạy, không dùng `vehicles.status = running`) và khối việc cần xử lý ngay (chuyến chờ đổi lái, báo sai km đang chờ); hỗ trợ tạo đơn, gán/gửi, thu hồi, hủy, sửa đơn, xóa đơn nháp, sao chép đơn, đổi xe giữ mã chuyến và tạo chuyến rỗng.
- **5 Halogen Resources vận hành:**
  - `OrderResource`: lọc đúng theo trạng thái đơn tính từ chuyến, sửa/xóa nháp/sao chép đơn, nhập Excel cân kiện PCS/GW.
  - `TripResource`: xem chặng lái, mốc, ảnh (kèm tải ZIP), bàn giao / đổi người nhận, sửa/xóa mốc lịch sử, hủy chuyến đang chạy có km, xử lý báo sai km và tạo link theo dõi công khai có chữ ký.
  - `DriverShiftResource`: xem KPI từng ca, tạo ca hàng loạt và điều hành kết thúc ca hộ.
  - `OvertimeRegistrationResource`: duyệt / từ chối đơn tăng ca.
  - `VehicleMaintenanceJobResource`: tạo phiếu bảo dưỡng kèm chuyến, sửa kế hoạch và hoàn thành phiếu.

**Chưa làm trong thay đổi này:**

- Màn hình kế toán chốt cước và xuất bảng kê (`tms-ui-cuoc-chot-bang-ke`).
- Dashboard biểu đồ, các trang báo cáo tháng và bản đồ theo dõi (`tms-ui-bao-cao-ban-do`).

## Capabilities

### New Capabilities

- `dispatch-board-ui`: màn hình bảng điều phối trung tâm kèm sửa/xóa nháp/sao chép đơn và đổi xe giữ nguyên mã chuyến.
- `operations-resources-ui`: 5 Halogen Resources vận hành (`Order`, `Trip`, `DriverShift`, `OvertimeRegistration`, `VehicleMaintenanceJob`) nối trực tiếp các action backend.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** bổ sung `orders::update`, `orders::delete_draft`, `orders::replicate`, `orders::reassign` vào `src/actions/orders.rs`, 5 Resource trong `src/admin/resources/`, Custom Page `src/admin/pages/dispatch_board.rs`, React page `resources/js/pages/Admin/DispatchBoard.tsx`, test HTTP Rust và test trình duyệt `tests/admin_dispatch_operations.e2e.ts`.
- **Database:** không đổi.
- **Thư viện:** không thêm.
- **Phải làm trước:** `tms-auth-rbac`, `tms-dieu-phoi`, `tms-ca-moc-dao-lai`, `tms-gps-ky-km`, `tms-bao-cao-excel` và `tms-phu-tro`.
