# Design — `tms-parity-orders-trips`

## Context

`OrderResource` và `TripResource` đã có nền tảng CRUD cơ bản trong `src/admin/resources/orders.rs` và `src/admin/resources/trips.rs`, cùng toàn bộ hàm nghiệp vụ cốt lõi trong `src/actions/{orders,trips,checkpoints,handovers,km_reports,checkpoint_edits,special_trips}.rs` và xuất Excel trong `src/services/exports/`. Thay đổi này nâng cấp giao diện Halogen của hai Resource lên ngang bằng 100% với FilamentPHP trong `tms-asgt`.

## Decisions

1. **Dùng tối đa thành phần dựng sẵn của Halogen 0.7.0:**
   - Modal tạo nhanh ở đầu bảng dùng `ResourceAction` / `ActionDefinition` kèm `Form` nhiều tab (`Tabs`) và `Repeater` cho `delivery_stops`.
   - Hành động hàng loạt `Gửi lệnh hàng loạt` dùng `BulkActions` của Halogen, gọi lặp qua `actions::orders::send` từng đơn và trả về báo cáo tổng hợp thành công/thất bại.
   - Bộ lọc bảng dùng `SelectFilter`, `DateFilter`, `TernaryFilter`, `QueryFilter` và `Tabs` trạng thái; mọi khoảng ngày tính ranh giới `00:00:00` → `23:59:59` theo múi giờ `Asia/Ho_Chi_Minh`.
2. **Xem ảnh chuyến và trang dòng thời gian (`ViewTripTimeline`):**
   - `TripResource` bổ sung `Infolist` (`TripInfolist`) và route chi tiết `/admin/trips/{trip}/timeline` (Inertia React component `Admin/TripTimeline` đăng ký chung trong `halogen-extensions.ts` và `AssetModule`) hiển thị thông tin chuyến, danh sách đơn hàng, timeline từng mốc kèm số km/thời gian/geofence và gallery ảnh + nút tải ZIP qua `/trips/{trip}/photos/download`.
   - Hành động `Copy thông tin xe+lái` và `Copy link theo dõi` trả về chuỗi đã định dạng chuẩn để client copy vào clipboard (kèm thông báo thành công).
3. **Đồng thời & toàn vẹn dữ liệu:**
   - Khi hai điều phối bấm `Gán lái, xe`, `Gửi lệnh`, `Đảo lái`, `Gán lại tài xế`, `Huỷ chuyến` hoặc `Xử lý báo sai Km` cùng lúc trên cùng đơn/chuyến, tất cả đều đi qua transaction có `lock_for_update()` và unique index `trips_one_running_driver_unique` / `trips_one_running_vehicle_unique` ở DB; chỉ một yêu cầu thành công, yêu cầu còn lại nhận lỗi `409` rõ ràng mà không ghi đè dữ liệu.
   - `Tạo nhiều đơn hàng` (`create_bulk`) chạy trong một transaction nguyên tử duy nhất (lỗi 1 đơn rollback toàn bộ, không sinh nửa vời); `Gán lại tài xế kèm tạo chuyến rỗng quay đầu` chạy trong cùng transaction.
4. **Tính idempotent cho thông báo & xuất Excel:**
   - Xuất Excel đơn hàng / chuyến chạy trực tiếp qua `services::exports::*` hoặc xếp job nền có dedupe key; nếu bước gửi thông báo FCM thất bại sau khi ghi DB, job thử lại an toàn nhờ `dedupe_key` trên bảng `notifications`.

## Rust interface

```rust
// --- src/actions/orders.rs ---

/// Đầu vào tạo nhanh nhiều đơn hàng cùng tuyến trong một giao dịch nguyên tử.
pub struct CreateBulkOrders {
    pub count: u8,
    pub base: NewOrder,
}

/// Tạo nguyên tử `count` (1..=50) đơn hàng liên tiếp cùng thông tin tuyến đường và trả về danh sách đơn mới.
pub async fn create_bulk(input: CreateBulkOrders, actor: &User) -> laravel::Result<Vec<Order>>;

/// Tạo đơn hàng quay đầu đảo ngược điểm lấy/điểm giao từ một đơn hàng hiện có.
pub async fn create_return_from(source_order_id: u64, actor: &User) -> laravel::Result<Order>;

/// Gửi lệnh hàng loạt cho nhiều đơn đã gán xe và trả về tổng kết số đơn thành công kèm lỗi từng đơn.
pub async fn bulk_send(order_ids: &[u64], actor: &User) -> laravel::Result<BulkActionReport>;

/// Định dạng chuỗi thông tin xe, lái xe và hành trình để điều phối copy nhanh.
pub async fn format_transport_info(order_id: u64) -> laravel::Result<String>;

// --- src/actions/trips.rs ---

/// Đầu vào gán lại lái xe trên chuyến, kèm tùy chọn tạo chuyến không hàng quay đầu cho xe cũ.
pub struct ReassignDriverInput {
    pub trip_id: u64,
    pub new_driver_id: u64,
    pub handover_km: Option<Decimal>,
    pub reason: String,
    pub create_return_trip: bool,
    pub return_vehicle_id: Option<u64>,
    pub start_location_id: Option<u64>,
    pub end_location_id: Option<u64>,
}

/// Đổi lái xe phụ trách chuyến (có khóa chuyến) và tùy chọn tạo đồng thời chuyến rỗng quay đầu.
pub async fn reassign_driver(input: ReassignDriverInput, actor: &User) -> laravel::Result<Trip>;

/// Đổi cả xe và lái xe cho chuyến chưa kết thúc khi phương tiện mới đang rảnh.
pub async fn reassign_transport(
    trip_id: u64,
    vehicle_id: u64,
    driver_id: Option<u64>,
    actor: &User,
) -> laravel::Result<Trip>;

/// Báo cáo kết quả xử lý hàng loạt trên nhiều bản ghi.
pub struct BulkActionReport {
    pub succeeded: Vec<u64>,
    pub failed: Vec<(u64, String)>,
}

// --- src/admin/pages/trip_timeline.rs ---

/// Trang hiển thị chi tiết dòng thời gian mốc, đơn hàng và gallery ảnh của một chuyến.
pub async fn show(Authenticated(user): Authenticated<User>, trip: Trip) -> laravel::Result<Page>;
```
