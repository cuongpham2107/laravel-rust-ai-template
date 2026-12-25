# Proposal

## Why

Ba thay đổi trước mới bao phủ phần lõi ca, mốc, đảo lái và tính km thuần. Phần còn lại của **giai đoạn 1 và 3** trong mục 7.3 của [tài liệu thiết kế](../../../docs/thiet-ke-database.md) — gồm đồng bộ GPS EUP, kiểm tra bán kính kho (`geofence`), đối soát tuyến OSRM, kỳ km xe ngày 23, ca chẵn/lẻ, tăng ca, bảng công tổng hợp tháng, sửa/xóa mốc trên web và tạo chuyến rỗng/bảo dưỡng — cần được đặc tả đầy đủ trước khi triển khai.

## What Changes

- **GPS EUP, geofence và OSRM:** đồng bộ tọa độ xe từ EUP mỗi 30 giây vào `vehicle_positions` và `vehicle_gps_logs`; kiểm tra vị trí xe và địa điểm khi bấm mốc; gọi OSRM (có cache 30 phút, dự phòng Haversine) để đối soát độ dài thực tế giữa hai mốc.
- **Kỳ km xe (mốc 12:00 ngày 23):** đóng/mở kỳ km hàng tháng vào 12:00 ngày 23 giờ Việt Nam, tính km vượt định mức (`3.000 km`, `10.000 đ/km` theo cấu hình) cho chủ xe bật `tracks_km_over`, không ghi đè số đầu kỳ đã kế toán xác nhận.
- **Ca chẵn/lẻ, tăng ca và bảng công tháng:** xác định ca chẵn/lẻ theo mốc 01/10/2026 là ca lẻ; đăng ký và duyệt/từ chối tăng ca; tổng hợp bảng công tháng cho toàn bộ lái xe dùng lại `ShiftWork::classify` của `tms-tinh-km`.
- **Điều hành sửa/xóa mốc lịch sử và tạo chuyến rỗng/bảo dưỡng:** chỉnh `adjusted_at`, chỉnh km hoặc xóa mốc ghi nhầm (tự lùi bước chuyến qua `trips::change_status` và tính lại chặng qua `trips::sync_legs`), và tạo chuyến rỗng/bảo dưỡng kèm điểm đầu/cuối.

**Chưa làm trong thay đổi này:**

- Nhập Excel km đầu kỳ kế toán chốt (`tms-bao-cao-excel`).
- Xuất Excel bảng công tháng (`tms-bao-cao-excel`).
- Luồng phiếu bảo dưỡng gắn chuyến bảo dưỡng (`tms-phu-tro`).
- Giao diện web và API HTTP.

## Capabilities

### New Capabilities

- `gps-geofence`: đồng bộ GPS EUP vào bảng vị trí tách riêng, kiểm tra geofence lúc bấm mốc và đối soát quãng đường OSRM.
- `vehicle-km-cycles`: đóng/mở kỳ km xe theo mốc 12:00 ngày 23 giờ Việt Nam, tính tiền vượt km và khóa số kế toán xác nhận.
- `shift-schedule-timesheet`: tính ca chẵn/lẻ, quản lý đăng ký tăng ca và tổng hợp bảng công theo tháng.
- `checkpoint-admin-and-special-trips`: điều hành sửa/xóa mốc lịch sử có lùi bước chuyến, và tạo chuyến rỗng, chuyến bảo dưỡng.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** `src/config/tms.rs`, `src/services/gps.rs`, `src/services/osrm.rs`, `src/actions/km_cycles.rs`, `src/actions/overtime.rs`, `src/actions/timesheet.rs`, `src/actions/checkpoint_edits.rs`, `src/actions/special_trips.rs`, lịch chạy trong `src/console/mod.rs` và bốn file test.
- **Database:** không đổi bảng, cột hay ràng buộc nào.
- **Thư viện:** không thêm (dùng sẵn `laravel::client`, `laravel::cache`, `laravel::schedule`).
- **Phải làm trước:** `tms-tinh-km`, `tms-dieu-phoi` và `tms-ca-moc-dao-lai`.
