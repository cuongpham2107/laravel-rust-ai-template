# Proposal

## Why

Trên `tms-asgt` (`b2d89098`, `61bbcbd6`, `194d1a82`, `1e08457c`, `7e82838e`, `8997ea92`, `bc60cc76`, `f52ffe72`, `8c9858ee`, `48b319cd`), Dashboard đã có biểu đồ xu hướng 6 chỉ số vận hành theo ca `08:00–08:00+` (kèm tổng sản lượng HHHK tính theo trăm tấn), biểu đồ xu hướng loại đơn & sản lượng HHHK, biểu đồ chi phí vượt KM theo chu kỳ 3/6/12 tháng và bộ lọc tháng/năm đúng kỳ trên trang Chốt KM Over — trong khi bản Rust hiện đang dùng dữ liệu placeholder cho `OperationsKpiTrendChartWidget` và trang `VehicleKmCycleReport` chưa lọc truy vấn theo `(year, month)`.

## What Changes

- **Dashboard Operations KPI & Charts (`src/admin/widgets/mod.rs`)**:
  - Thay thế dữ liệu placeholder trong `OperationsKpiTrendChartWidget` bằng 6 chuỗi KPI vận hành thực theo khung ca `08:00–08:00+` giờ Việt Nam (lọc theo kỳ tuần/tháng/quý/năm, khách hàng, loại đơn, điểm đi, điểm đến; neo theo mốc `Started`, loại trừ chuyến rỗng/BDSC khi tính sản lượng nhưng vẫn tính km xe rỗng):
    1. Giờ/chuyến HHHK
    2. Chuyến xe thuê/ngày (`Normal`/`AviationSecurity`)
    3. Tấn/chuyến HHHK (`kg ÷ số chuyến có cân ÷ 1.000`, không chia theo ngày)
    4. Đơn hàng ngoài/ngày
    5. Km/chuyến xe công ty (không scale)
    6. Tổng sản lượng HHHK (trăm tấn: `kg ÷ 100.000`)
  - Chuyển `OrderTypeChartWidget` sang biểu đồ xu hướng theo thời gian (`HHHK` vs `Hàng ngoài`) và chuẩn hoá `CargoVolumeChartWidget` tính sản lượng HHHK theo tấn theo ca.
  - Cập nhật `VehicleKmOverCostTrendChartWidget` dùng cửa sổ chu kỳ `3/6/12` tháng (`monthOf(cycle_start)`, nhãn `T{m} (tạm tính)` cho kỳ mở, phân biệt `null` khi chưa có dữ liệu với `0`).
- **Chốt KM Over (`src/admin/pages/vehicle_km_cycle.rs`, `resources/js/pages/Admin/VehicleKmCycleReport.tsx`)**:
  - Sửa truy vấn `VehicleKmCycle` để lọc đúng theo cặp `(year, month)` mà người dùng chọn (thay vì lấy cứng 200 bản ghi gần nhất của mọi tháng).
  - Đồng bộ trạng thái `year`/`month` của `importForm` trong `VehicleKmCycleReport.tsx` khi người dùng đổi kỳ lọc.

## Capabilities

### New Capabilities

### Modified Capabilities
- `dashboard-and-reports-parity-ui`: Thay biểu đồ 6-KPI vận hành, xu hướng loại đơn, sản lượng HHHK và chi phí vượt KM 3/6/12 tháng bằng công thức chính xác theo ca `08:00–08:00+` giờ Việt Nam.
- `vehicle-km-cycles`: Lọc chính xác trang Chốt KM Over theo `(year, month)` được chọn và đồng bộ kỳ vào modal import KM đầu kỳ.

## Impact

- Backend: `src/admin/widgets/mod.rs`, `src/admin/pages/vehicle_km_cycle.rs`.
- Frontend: `resources/js/pages/Admin/VehicleKmCycleReport.tsx`.
- Tests: `tests/dashboard_reports_parity.rs`, `tests/vehicle_km_cycles.rs`.
- Không thay đổi schema DB.
