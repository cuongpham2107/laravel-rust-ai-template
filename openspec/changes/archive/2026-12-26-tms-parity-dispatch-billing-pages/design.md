# Design — `tms-parity-dispatch-billing-pages`

## Context

`VehicleDispatchBoard` (`src/admin/pages/dispatch_board.rs`, `resources/js/pages/Admin/DispatchBoard.tsx`) và `TripStatisticsReport` (`src/admin/pages/trip_statistics.rs`, `resources/js/pages/Admin/TripStatistics.tsx`) đã được dựng thành Halogen Custom Pages. Thay đổi này đưa toàn bộ 7 modal của bảng Kiểm soát và toàn bộ modal chỉnh sửa/xem trước nhập Excel của Bảng kê lên ngang bằng 1-to-1 với `tms-asgt`.

## Decisions

1. **Kiến trúc `VehicleDispatchBoard` (2 bảng + 7 modal):**
   - Backend trả về đồng thời `vehicles` (bảng Danh sách xe kèm trạng thái rảnh/đang chạy/bảo dưỡng, tài xế hiện tại, chuyến hiện tại, tọa độ GPS mới nhất + cờ `is_gps_stale`) và `plans` (bảng Kế hoạch điều phối gồm đơn chưa gán, đơn chờ gửi và kế hoạch BDSC chưa gán lái).
   - Bổ sung các Halogen Custom Page handlers cho 7 modal: `VehicleTripModalHandler`, `VehicleGpsModalHandler`, `TripTimelineModalHandler`, `EditTripModalHandler`, `DriverSwapModalHandler`, `AssignTransportModalHandler`, `BdscTripModalHandler` (tạo/sửa/gán lái BDSC). Mọi thao tác ghi đều gọi thẳng `src/actions/*` và kiểm tra quyền qua `#[policy]` / `User::has_permission`.
2. **Kiến trúc `TripStatisticsReport` (modal nghiệp vụ + xem trước import 2 bước):**
   - Bổ sung các handlers cho chuyến chưa chốt: `SaveTimestampsHandler` (chỉnh `adjusted_at` qua `actions::checkpoint_edits::apply`), `EditCustomerHandler`, `EditOrderHandler`, `AddFreightRateHandler` (tạo bảng giá qua `actions::pricing_admin` rồi chạy `actions::charges::calculate_trip_charge` ngay lập tức), `ImportOrderPackagesHandler` (gọi `services::imports::import_order_packages`), và `PreviewCompletedTripsHandler` (phân tích tệp `.xlsx` chỉ đọc, trả danh sách dòng hợp lệ & lỗi từng dòng, không ghi DB) trước khi gọi `import_completed_trips`.
3. **Đồng thời & bảo vệ dữ liệu đã chốt:**
   - Mọi handler sửa trên `TripStatisticsReport` (`SaveTimestampsHandler`, `EditCustomerHandler`, `EditOrderHandler`, `SaveManualFeeHandler`, `OverrideAmountsHandler`) đều khóa dòng `trips` và kiểm tra chưa có `trip_settlements` đang hiệu lực (`voided_at IS NULL`); nếu đã chốt (kể cả khi chốt song song) trả về `409 Conflict`.
   - Mọi thao tác gán xe/đảo lái/tạo BDSC từ `VehicleDispatchBoard` dùng chung khóa `lock_for_update()` và ràng buộc duy nhất `trips_one_running_*_unique`.
4. **Retry & công việc nền:**
   - Khi thêm nhanh bảng giá từ Bảng kê, việc tính lại cước cho chuyến hiện tại chạy đồng bộ trong cùng luồng phản hồi và các chuyến liên quan khác xếp qua `RecalculateCustomerCharges` (idempotent khi chạy lại).

## Rust interface

```rust
// --- src/services/imports/completed_trips.rs ---

/// Kết quả xem trước một dòng trong tệp Excel chuyến hoàn thành trước khi nhập thật.
pub struct CompletedTripPreviewRow {
    pub row_number: usize,
    pub plate_number: String,
    pub customer_code: String,
    pub valid: bool,
    pub error: Option<String>,
}

/// Tổng kết bước xem trước tệp Excel chuyến hoàn thành mà không ghi dữ liệu vào DB.
pub struct CompletedTripPreview {
    pub total_rows: usize,
    pub valid_count: usize,
    pub error_count: usize,
    pub rows: Vec<CompletedTripPreviewRow>,
}

/// Phân tích tệp `.xlsx` chuyến hoàn thành và trả về kết quả xem trước từng dòng mà không ghi DB.
pub async fn preview_completed_trips(bytes: &[u8]) -> laravel::Result<CompletedTripPreview>;

// --- src/admin/pages/dispatch_board.rs ---

/// Dữ liệu hiển thị trong modal GPS của một phương tiện trên bảng Kiểm soát.
pub struct VehicleGpsPayload {
    pub vehicle_id: u64,
    pub plate_number: String,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub speed_kmh: Option<f64>,
    pub recorded_at: Option<String>,
    pub is_stale: bool,
}

// --- src/admin/pages/trip_statistics.rs ---

/// Đầu vào thêm nhanh bảng giá cước ngay từ Bảng kê cho một chuyến đang thiếu giá.
pub struct QuickFreightRateInput {
    pub trip_id: u64,
    pub customer_id: u64,
    pub origin_zone_id: u64,
    pub destination_zone_id: u64,
    pub vehicle_type: String,
    pub unit_price: Decimal,
    pub effective_from: String,
}
```
