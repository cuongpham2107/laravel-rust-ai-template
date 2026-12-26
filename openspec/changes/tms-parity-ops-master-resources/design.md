# Design — `tms-parity-ops-master-resources`

## Context

18 Resource phụ trợ vận hành, theo dõi, danh mục, nhân sự và bảng giá trong `src/admin/resources/` hiện mới triển khai CRUD cơ bản và trống bộ lọc (`filters = []`). Thay đổi này bổ sung đầy đủ form phân nhóm, modal tạo/sửa, bộ lọc nhiều tiêu chí, `Infolist`, tải file mẫu Excel, xuất Excel danh sách xe và trang lịch ca trực `CalendarDriverShifts` khớp 1-to-1 với `tms-asgt`.

## Decisions

1. **Chuẩn hóa bộ lọc & Infolist trên toàn bộ 18 Resource bằng Halogen 0.7.0:**
   - Sử dụng `SelectFilter`, `DateFilter`, `TernaryFilter`, `QueryFilter` và `Tabs` của Halogen thay vì tự chế endpoint rời cho mọi bộ lọc chuẩn; tất cả điều kiện ngày/tháng (`start_date`, `end_date`, `created_from`, `created_until`, `cert_status` sắp hết hạn trong 30 ngày) chuyển qua múi giờ `Asia/Ho_Chi_Minh`.
   - Bổ sung `infolist()` (`Infolist` của Halogen) cho `DriverShiftResource`, `VehicleMaintenanceJobResource`, `CustomerResource`, `VehicleDocumentResource` và action modal `Chi tiết` cho `ActivityLogResource` (trả về bảng diff trường cũ/mới bằng nhãn tiếng Việt từ `services::activity_log::field_label` kèm danh sách các log khác của cùng `subject_type` + `subject_id`).
2. **Trang lịch ca trực (`CalendarDriverShifts`):**
   - Tạo trang Inertia `/admin/driver-shifts/calendar` (`src/admin/pages/driver_shift_calendar.rs` + `resources/js/pages/Admin/DriverShiftCalendar.tsx`, đăng ký trong `halogen-extensions.ts` và `AssetModule`) kèm nút chuyển qua lại `Xem dạng lịch` ↔ `Xem dạng bảng` trên `DriverShiftResource`.
3. **Geofence, file mẫu Excel và xuất Excel xe:**
   - `LocationResource` hiển thị đầy đủ các trường geofence (`geofence_type`, `geofence_radius_m`, `geofence_square_side_m`, `geofence_width_m`, `geofence_height_m`, `old_address`, `statement_address`, `lat`, `lng`) và `areaFilter` tabs.
   - Bổ sung endpoint/action tải tệp mẫu `.xlsx` (`services::exports::templates`) cho `VehicleDocuments`, `FreightRates`, `RouteTravelTimes` và xuất Excel danh sách xe cho `Vehicles` qua `rust_xlsxwriter`.
4. **Đồng thời & bảo mật:**
   - Mọi hành động duyệt/từ chối tăng ca, kết thúc ca, hoàn thành BDSC, khóa/đổi mật khẩu tài khoản đều giữ nguyên `lock_for_update()` ở `src/actions/*`; đổi mật khẩu/khóa tài khoản tự động thu hồi toàn bộ `personal_access_tokens` của tài khoản đó trong cùng transaction.

## Rust interface

```rust
// --- src/services/exports/templates.rs ---

/// Loại tệp mẫu Excel cho các màn hình nhập dữ liệu danh mục và bảng giá.
pub enum ImportTemplateKind {
    VehicleDocuments,
    FreightRates,
    RouteTravelTimes,
}

/// Sinh tệp `.xlsx` mẫu có sẵn dòng tiêu đề tiếng Việt và một dòng ví dụ hợp lệ.
pub fn build_import_template(kind: ImportTemplateKind) -> laravel::Result<Vec<u8>>;

/// Xuất danh sách xe đang lọc ra tệp `.xlsx`.
pub async fn export_vehicles_xlsx(filters: &VehicleExportFilter) -> laravel::Result<Vec<u8>>;

// --- src/admin/pages/driver_shift_calendar.rs ---

/// Trang lịch ca trực lái xe theo tháng giờ Việt Nam, cho phép lọc tài xế/loại ca và xem chi tiết ca.
pub async fn show(Authenticated(user): Authenticated<User>, Query(query): Query<ShiftCalendarQuery>) -> laravel::Result<Page>;

// --- src/actions/auth.rs ---

/// Đặt lại mật khẩu và thu hồi toàn bộ API token hiện có của tài khoản nhân viên/lái xe.
pub async fn reset_user_password(user_id: u64, new_password: &str, actor: &User) -> laravel::Result<()>;

/// Khóa hoặc mở khóa tài khoản; khi khóa thì thu hồi ngay mọi phiên API token đang hoạt động.
pub async fn set_user_active(user_id: u64, is_active: bool, actor: &User) -> laravel::Result<User>;
```
