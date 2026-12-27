# Proposal

## Why

Qua kiểm tra giao diện thực tế trên bản Rust Halogen mới, người dùng chỉ ra 4 vấn đề kiến trúc quan trọng so với bản `tms-asgt`:
1. Các form dùng **Repeater dạng bảng** (`Repeater::table`) ở ứng dụng cũ (bậc giá cước, bậc phí chờ, danh sách mốc hành trình trên Sửa chuyến/Xử lý báo sai Km, điểm giao hàng trên Đơn hàng, chuyến trên Ca trực) chưa được dựng bằng `Repeater::table` chuẩn của Halogen 0.7.
2. Khi bấm **Sửa chuyến** (`EditTripAction`) hoặc mở các modal sửa/gán lại, dữ liệu cũ của bản ghi (phương tiện, lái xe, km, thời gian, ghi chú, danh sách mốc hành trình...) chưa được tự điền sẵn (`fill_with`) vào form; đồng thời tab `Phân xe` của form sửa Đơn hàng đang thiếu trường (chỉ có `Số vận đơn`).
3. Nhiều trang báo cáo/vận hành (`VehicleKmReport`, `VehicleKmCycleReport`, `DriverMonthlyKmReport`, `TripTimeline`...) đang tự viết lại bảng/form/modal bằng HTML/JSX rời rạc thay vì tận dụng trực tiếp `PageTable::source`/`PageTable::resource`, `Page::header_actions`, `Page::header_widgets` và `Form` có sẵn của Halogen 0.7 — khiến giao diện không đồng nhất, hẹp/vỡ modal và khó bảo trì.
4. Một số màn hình đặc thù cần giữ layout riêng (`DispatchBoard`, `TripStatistics`, `DriverTimesheetReport`, `DriverShiftCalendar`, `GoogleMapTracking`) cần dùng thống nhất UI component chuẩn và modal rộng chuẩn không bị vỡ bố cục.

## What Changes

- **Repeater dạng bảng chuẩn Halogen (`Repeater::new/has_many(...).table([...]).compact()`)**:
  - `FreightRateResource`: thay/bổ sung bảng bậc tải trọng (`Tải trọng xe (tấn)` | `Đơn giá (đ/chuyến)`) ngay trong form tạo/sửa modal giống `tms-asgt`.
  - `WaitingFeeRateResource`: bổ sung bảng bậc phí giờ chờ (`Tải trọng` | `Miễn phí (phút)` | `Đơn giá nổ máy` | `Đơn giá tắt máy`) dạng `Repeater::table` ngay trong modal tạo/sửa.
  - `TripResource` (`EditTripAction` và `ResolveKmReportAction`): dùng `Repeater::new(...).table([...]).compact()` cho danh sách mốc hành trình (`Loại`, `Đơn hàng`, `Tài xế`, `Km`, `Giờ`, `Điểm`) thay vì nhập lẻ từng trường.
  - `OrderResource`: hoàn thiện form sửa (`Sửa đơn hàng`) có `Repeater::table` điểm giao hàng (`delivery_stops`) và đầy đủ thông tin tab `Phân xe` (phương tiện, lái xe, tải trọng tính cước, điểm nhận bổ sung, số vận đơn).
  - `DriverShiftResource`: hiển thị bảng chuyến trong ca bằng `Repeater::table` / `RepeatableEntry::table`.
- **Điền sẵn dữ liệu cũ (`ActionDefinition::fill_with`) trên mọi modal sửa/cập nhật**:
  - `EditTripAction`: thêm `.fill_with(|trip, _| ...)` tự đổ đầy đủ `vehicle_id`, `driver_id`, `start_km`, `end_km`, `started_at`, `ended_at`, `note` và danh sách `checkpoints` hiện có của chuyến khi mở modal.
  - Rà soát và bổ sung `.fill_with(...)` cho mọi record action modal khác (`ReassignTransportAction`, `ReassignDriverAction`, `ResolveKmReportAction`, `AssignTransportAction`, `UpdateMaintenancePlanAction`, v.v.).
- **Tận dụng Table, Form và Action modal có sẵn của Halogen 0.7 cho các Custom Page**:
  - Chuyển các trang báo cáo dạng bảng thuần (`VehicleKmReport`, `VehicleKmCycleReport`, `DriverMonthlyKmReport`, `DriverDutyReport`, `TripTimeline`) sang dùng trực tiếp **`#[halogen::page]` + `Page::table()` (`PageTable::source` / `PageTable::resource`) + `Page::header_actions()` (modal Halogen chuẩn) + `Page::header_widgets()`** để tự động thừa hưởng bảng, tìm kiếm, sắp xếp, bộ lọc, phân trang và modal đồng nhất toàn hệ thống (bỏ mã JSX tự vẽ lại bảng/form/modal).
  - Rà soát chuẩn hoá các modal/form trên `TripStatistics.tsx`, `DispatchBoard.tsx`, `DriverTimesheetReport.tsx`, `DriverShiftCalendar.tsx` để không vỡ chiều rộng, không tạo viền kép và đồng bộ theme Halogen.

## Capabilities

### New Capabilities

### Modified Capabilities
- `modal-forms-and-field-polish`: Bắt buộc dùng `Repeater::table` chuẩn Halogen tại mọi form có danh sách con giống `tms-asgt`, điền sẵn dữ liệu cũ qua `fill_with` trên mọi modal sửa/gán lại, và hoàn thiện tab `Phân xe` của Đơn hàng.
- `reports-and-activity-ui`: Chuyển các trang báo cáo dạng bảng sang dùng trực tiếp `PageTable::source`/`Page::header_actions`/`Page::header_widgets` của Halogen 0.7 thay vì tự viết lại giao diện bảng/form/modal thủ công.

## Impact

- Backend: `src/admin/resources/{freight_rates,waiting_fee_rates,trips,orders,driver_shifts,vehicle_maintenance_jobs}.rs`, `src/admin/pages/{vehicle_km,vehicle_km_cycle,driver_monthly_km,driver_duty,trip_timeline}.rs`.
- Frontend: xoá/tối giản các component JSX bảng tự vẽ không còn cần thiết khi trang đã chuyển sang `PageTable::source`, chuẩn hoá modal/form còn lại trên `TripStatistics.tsx` và `DispatchBoard.tsx`.
- Skill & MCP: sử dụng `.agents/skills/halogen/SKILL.md` và `halogen:mcp` để bám sát API Halogen 0.7.0.
- Không thay đổi cấu trúc cơ sở dữ liệu.
