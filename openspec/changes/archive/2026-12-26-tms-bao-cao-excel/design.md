# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở ba đặc tả `km-reports-and-audit`, `excel-exports` và `excel-imports`. **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md) (mục 3.9, 6.3, 7.1, 7.3). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

## Goals / Non-Goals

**Goals:**

- Gom toàn bộ báo cáo đọc từ `trip_legs` và `shift_vehicles` (nguồn duy nhất), đảm bảo báo cáo xe và báo cáo lái xe khớp nhau (cả hai đều tính chuyến hủy).
- Đọc `.xlsx` bằng `calamine`, ghi `.xlsx` bằng `rust_xlsxwriter` (thuần Rust, nhanh, không cần PHP/PhpSpreadsheet).
- Chạy xuất file lớn bằng `laravel::queue` job batch và đảm bảo nhập file lớn chỉ đẩy job tính lại sau khi commit (`after_commit()`).

**Non-Goals:**

- Xuất bảng kê cước theo mẫu từng khách (`tms-chot-cuoc`).
- Màn hình tải lên/tải xuống và thông báo kết quả xuất (`tms-phu-tro`).

## Decisions

### D1. Bố trí module rõ ràng trong `src/services/` và `src/jobs/`

- `src/services/reports/{driver_km,vehicle_km,km_audit}.rs`: truy vấn tổng hợp chỉ đọc từ PostgreSQL và trả struct dữ liệu rõ ràng cho API/UI/Excel dùng chung.
- `src/services/exports/{trips,driver_km,timesheet,simple_table}.rs`: sinh bytes `.xlsx` từ dữ liệu báo cáo.
- `src/services/imports/{documents,order_packages,completed_trips,cycle_start_km,freight_rates,route_travel_times}.rs`: đọc workbook từ `&[u8]` bằng `calamine`, đối chiếu cột theo tên tiêu đề, xử lý giao dịch từng dòng (hoặc nhóm bảng giá) và gom `ImportReport { succeeded, failed_rows }`.
- `src/jobs/exports.rs`: `BuildTripExcelChunkJob`, `FinalizeTripExcelExportJob`, `ExportDriverMonthlyKmExcelJob` lưu file kết quả vào `laravel::storage` (disk cấu hình).

### D2. Đồng thời và chạy lại job xuất/nhập

- **Nhập km đầu kỳ (`CycleStartKmImporter`):** khóa dòng `vehicles` bằng `.lock_for_update()` trước khi sửa cặp kỳ `(tháng trước, tháng này)` trong một giao dịch để không đụng độ với lịch chốt kỳ tự động ngày 23.
- **Nhập bảng giá (`FreightRateExcelImporter`):** bọc `db::transaction_with_attempts(3, ...)` vì ràng buộc chống trùng khoảng `freight_rates_dates_exclude` có thể trả `40P01` khi hai người nhập cùng lúc (đúng lưu ý D6 của `tms-database`).
- **Job xuất file nền (`laravel::storage`):** mỗi chunk ghi ra đường dẫn tạm xác định theo `export_id` và `chunk_index` (ghi đè an toàn nếu job chạy lại sau lỗi); bước `FinalizeTripExcelExportJob` chỉ ghi đè file đích và xóa tạm sau khi hoàn tất. Không có gọi dịch vụ thanh toán hay gửi email ngoài.

## Rust interface

```rust
// src/services/reports/driver_km.rs & vehicle_km.rs & km_audit.rs
pub struct DriverKmRow {
    pub driver_id: u64,
    pub driver_name: String,
    pub loaded_km: Decimal,
    pub empty_km: Decimal,
    pub trip_count: usize,
    pub anomalous_trip_count: usize,
}
```
Một dòng tổng hợp km trong kỳ của một lái xe.

```rust
pub async fn driver_monthly_km(from: Date, to: Date) -> laravel::Result<Vec<DriverKmRow>>;
pub async fn vehicle_km_summary(vehicle_ids: &[u64], from: Date, to: Date) -> laravel::Result<Vec<VehicleKmRow>>;
pub async fn audit_trip_km(from: Date, to: Date, search: Option<&str>) -> laravel::Result<Vec<KmAuditFinding>>;
```
Ba hàm báo cáo đọc từ `trip_legs` và `trip_checkpoints` theo khoảng ngày giờ Việt Nam.

```rust
// src/services/exports/
pub async fn export_trips_xlsx(trip_ids: &[u64]) -> laravel::Result<Vec<u8>>;
pub async fn export_driver_monthly_km_xlsx(from: Date, to: Date) -> laravel::Result<Vec<u8>>;
pub fn export_timesheet_xlsx(sheet: &MonthlyTimesheet) -> laravel::Result<Vec<u8>>;
pub fn export_simple_table_xlsx(headers: &[&str], rows: &[Vec<String>]) -> laravel::Result<Vec<u8>>;
```
Bốn hàm sinh file `.xlsx` trực tiếp cho các báo cáo và bảng đơn giản.

```rust
// src/jobs/exports.rs
#[job]
pub struct BuildTripExcelChunkJob {
    pub export_id: String,
    pub chunk_index: usize,
    pub trip_ids: Vec<u64>,
}

#[job]
pub struct FinalizeTripExcelExportJob {
    pub export_id: String,
    pub total_chunks: usize,
    pub output_path: String,
}

#[job]
pub struct ExportDriverMonthlyKmExcelJob {
    pub from: Date,
    pub to: Date,
    pub output_path: String,
}
```
Ba job nền phục vụ xuất Excel dữ liệu lớn và ghi file vào `laravel::storage`.

```rust
// src/services/imports/
pub struct ImportRowError {
    pub row_number: usize,
    pub message: String,
}

pub struct ImportReport {
    pub succeeded: usize,
    pub errors: Vec<ImportRowError>,
}
```
Kết quả chuẩn của mọi luồng nhập Excel: số dòng thành công và danh sách lỗi kèm số dòng.

```rust
pub async fn import_vehicle_documents(xlsx: &[u8], actor: &User) -> laravel::Result<ImportReport>;
pub async fn import_order_packages(xlsx: &[u8]) -> laravel::Result<ImportReport>;
pub async fn import_completed_trips(xlsx: &[u8], actor: &User) -> laravel::Result<ImportReport>;
pub async fn import_cycle_start_km(xlsx: &[u8], year: i32, month: u8) -> laravel::Result<ImportReport>;
pub async fn import_freight_rates(xlsx: &[u8]) -> laravel::Result<ImportReport>;
pub async fn import_route_travel_times(xlsx: &[u8]) -> laravel::Result<ImportReport>;
```
Sáu hàm nhập Excel theo tiêu đề cột, trả báo cáo từng dòng và đẩy job tính lại sau commit khi cần.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `DriverMonthlyKmReportTest`, `DriverMonthlyKmExportAndSearchTest` | Tổng km theo lái xe, lọc theo ngày VN, xuất Excel |
| `AuditTripKmCommandTest` | Ngưỡng 600 km, 200 km, khe hở 100 km, 110 km/h, 30 km / 5 phút, phân biệt `staff`/`driver` |
| `TripExcelExportTest`, `TripExcelBatchExportTest` | Cấu trúc cột tổng hợp chuyến, phút chờ chia theo chặng, chạy lô nền |
| `VehicleDocumentImportTest`, `ImportOrderPackagesTest`, `ImportCompletedTripsTest`, `ImportCycleStartKmTest`, `RouteTravelTimeImportTest` | Đọc theo tiêu đề, báo lỗi từng dòng, tính lại kỳ trước khi nhập km đầu kỳ, xếp job `RecalculateWaitingAfterBenchmarkChange` |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `VehicleKmReportTest`: bỏ qua chuyến hủy | Chuyến hủy không tính vào báo cáo xe | Tính cả chuyến hủy vào báo cáo xe để khớp báo cáo lái xe | Mục 3.9 tài liệu thiết kế (`VehicleKmReportService.php:144`) |
| `FreightRateExcelImporter`: nhập `rate_type = "Chuẩn"` | Lưu lẫn `""` và `"Chuẩn"` gây trùng giá | Tự chuẩn hóa `"Chuẩn"` thành `""` trước khi lưu | Mục 6.3 tài liệu thiết kế |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Phần nút tải xuống / bảng Filament trong `TripStatisticsReportTest` | Thuộc thay đổi làm giao diện |

## Risks / Trade-offs

- [File Excel đầu vào từ người dùng có cột thừa, khoảng trắng hoặc ô ngày dạng số serial của Excel] → Khớp cột sau khi trim/lowercase tiêu đề và dùng bộ chuyển đổi ngày chuẩn của `calamine` theo múi giờ Việt Nam.
- [Xuất hàng nghìn chuyến trong một lần làm tốn RAM] → Chạy lô nền theo chunk 100 chuyến và dùng `storage::fake()` trong test.

## Migration Plan

Không có migration database. Thêm crate `calamine` vào `Cargo.toml`, triển khai lần lượt báo cáo → xuất Excel + job nền → 6 luồng nhập Excel.
