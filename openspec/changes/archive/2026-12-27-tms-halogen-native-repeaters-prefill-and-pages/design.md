# Design

## Nguyên tắc kiến trúc (Halogen 0.7.0)
Bám sát `.agents/skills/halogen/SKILL.md`, tài liệu Halogen 0.7 (`forms/repeater.md`, `panels/custom-pages.md`, `tables/custom-data.md`, `actions.md`) và MCP server `halogen:mcp`.

1. **Repeater dạng bảng (`Repeater::table`)**:
   - Dùng `halogen::form::{Repeater, TableColumn}` cho mọi danh sách con:
     - `FreightRateResource`: `Repeater::new`/`has_many` với `TableColumn::new("Tải trọng xe (tấn)")`, `TableColumn::new("Đơn giá (đ/chuyến)")` (`.compact()`, `.add_action_label("Thêm bậc tải")`), lưu đồng bộ vào `freight_rate_tiers` trong `create_record`/`save_record` (hoặc `Repeater::has_many` khi `FreightRateTier` được đăng ký chuẩn).
     - `WaitingFeeRateResource`: `Repeater::table` cho `waiting_fee_tiers` (`Tải trọng`, `Miễn phí (phút)`, `Đơn giá nổ máy`, `Đơn giá tắt máy`), đồng bộ khi tạo/sửa.
     - `EditTripAction` (`src/admin/resources/trips.rs`) & `ResolveKmReportAction`: thêm `checkpoints: Vec<TripCheckpointRowInput>` trong struct `Input` (derive `halogen::Input`, `Serialize`, `Deserialize`), dùng `Repeater::new(EditTripInput::CHECKPOINTS).schema(...).table([Loại, Đơn hàng, Tài xế, Km, Giờ, Điểm]).compact()` để sửa/thêm/xoá hàng loạt mốc trong một giao dịch.
     - `OrderResource`: bổ sung `Repeater::table` điểm giao hàng và đầy đủ trường tab `Phân xe` (`vehicle_id`, `driver_id`, `chargeable_weight`, `extra_pickup_location_id`, `bill_of_lading_no`).
     - `DriverShiftResource`: hiển thị các chuyến thuộc ca bằng bảng chuẩn (`Repeater::table` / `RepeatableEntry::table`).
2. **Pre-fill modal (`ActionDefinition::fill_with`)**:
   - Trên `EditTripAction`: dùng `.fill_with(|trip, _| EditTripInput { ... })` nạp từ `trip` (đã eager-load `Trip::checkpoints`, `Trip::vehicle`, `Trip::driver`, `Trip::order`) toàn bộ giá trị hiện có.
   - Rà soát mọi `halogen::Action` nhận bản ghi (`ReassignTransportAction`, `ReassignDriverAction`, `ResolveKmReportAction`, `AssignTransportAction`, `UpdateMaintenancePlanAction`, `EditTripCheckpoint`) và gắn `.fill_with(...)` để không có modal sửa nào mở ra bị trống dữ liệu cũ.
3. **Trang báo cáo dùng Halogen `Page::table()` + `TableSource` + `PageAction`**:
   - Với `VehicleKmReport`, `VehicleKmCycleReport`, `DriverMonthlyKmReport`, `DriverDutyReport`, `TripTimeline`:
     - Khai báo `#[derive(halogen::Row, Serialize, Clone)]` cho mỗi dòng báo cáo.
     - Triển khai `TableSource<User>` hỗ trợ `SEARCHABLE`, `SORTABLE`, `FILTERABLE` (lọc `year`/`month`, biển số, lái xe theo múi giờ `Asia/Ho_Chi_Minh`) và phân trang server-side chuẩn `SourcePage { rows, total }`.
     - Chuyển các thao tác (chốt chu kỳ, đổi hạn mức km, import Excel km đầu kỳ, xuất Excel) sang `PageAction<Self>` (header actions) và row/table actions chuẩn Halogen — gỡ bỏ các file `.tsx` tự vẽ lại bảng/form/modal cũ khi không còn cần.
   - Giữ các trang có layout đồ họa/ma trận đặc thù (`GoogleMapTracking` bản đồ Leaflet, `DispatchBoard` bảng gom nhóm trạng thái 5 tab, `TripStatistics` bảng 2 tầng + chốt hàng loạt, `DriverTimesheetReport` ma trận 31 ngày, `DriverShiftCalendar` lịch tháng) nhưng đảm bảo modal/button/filter dùng chuẩn UI Halogen (`sm:max-w-*`, không vỡ khung, không viền kép).
   - Chạy `halogen::testing::assert_panel_boots` để đảm bảo 100% cấu hình `Repeater::table`, `TableSource` và `fill_with` hợp lệ lúc khởi động panel.
