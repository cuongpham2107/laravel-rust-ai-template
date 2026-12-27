# Design

## Reference Commits (`tms-asgt`)
- `b2d89098`, `61bbcbd6`, `194d1a82`, `1e08457c`, `7e82838e`, `8997ea92`, `bc60cc76`, `f52ffe72`, `8c9858ee`, `48b319cd`.

## Implementation Notes
1. **6-KPI Operations Trend (`src/admin/widgets/mod.rs`)**:
   - Gom chuyến theo ngày ca `shift_day(started_at_vn)`: nếu giờ `< 08:00` thuộc ngày hôm trước (`Asia/Ho_Chi_Minh`).
   - Loại bỏ chuyến rỗng/BDSC khi tính giờ/chuyến HHHK, tấn/chuyến HHHK, đơn hàng ngoài, tổng sản lượng HHHK; vẫn cộng km chuyến rỗng vào tử số km xe công ty (theo `61bbcbd6`).
   - Công thức:
     - Tấn/chuyến HHHK = `sum_kg / weighed_trip_count / 1000.0` (không chia theo số ngày, theo `7e82838e`).
     - Tổng sản lượng HHHK (trăm tấn) = `sum_kg / 100_000.0` (theo `bc60cc76`).
2. **Order Type & Cargo Volume & Over-KM Cost Charts (`src/admin/widgets/mod.rs`)**:
   - `OrderTypeChartWidget`: trả 2 dataset theo bucket thời gian (`HHHK`, `Hàng ngoài`) thay vì 2 cột tổng tĩnh.
   - `CargoVolumeChartWidget`: quy đổi sang tấn HHHK theo ca.
   - `VehicleKmOverCostTrendChartWidget`: duyệt `N` tháng gần nhất (`3`/`6`/`12`), nhóm theo tháng của `cycle_start` (VN), gắn hậu tố `(tạm tính)` cho tháng có chu kỳ chưa chốt, trả `None`/`null` nếu tháng chưa có chu kỳ nào.
3. **VehicleKmCycleReport Filter Fix (`src/admin/pages/vehicle_km_cycle.rs`, `VehicleKmCycleReport.tsx`)**:
   - Lọc truy vấn `VehicleKmCycle` theo `cycle_start` nằm trong tháng `(year, month)` đã chọn thay vì lấy 200 bản ghi mới nhất toàn bảng.
   - Trong `VehicleKmCycleReport.tsx`, thêm `useEffect` đồng bộ `importForm.setData({ year, month })` khi prop kỳ thay đổi.
