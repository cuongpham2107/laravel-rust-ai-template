# Tasks

- [ ] 1. Đối chiếu công thức các commit `b2d89098`, `194d1a82`, `1e08457c`, `7e82838e`, `8997ea92`, `bc60cc76`, `f52ffe72`, `8c9858ee` trong `tms-asgt` (chỉ đọc).
- [ ] 2. Viết lại `OperationsKpiTrendChartWidget` (6 chuỗi KPI theo ca `08:00–08:00+`), `OrderTypeChartWidget` (xu hướng theo kỳ), `CargoVolumeChartWidget` (tấn HHHK) và `VehicleKmOverCostTrendChartWidget` (3/6/12 tháng, `(tạm tính)`, `null` vs `0`) trong `src/admin/widgets/mod.rs`.
- [ ] 3. Sửa lọc `(year, month)` trong `src/admin/pages/vehicle_km_cycle.rs` và đồng bộ `importForm` trong `resources/js/pages/Admin/VehicleKmCycleReport.tsx`.
- [ ] 4. Bổ sung tests kiểm chứng công thức 6-KPI (mốc `07:30` VN, `÷1000`, `÷100_000`), biểu đồ chi phí vượt KM và lọc tháng trên `VehicleKmCycleReport`; chạy `npm run build && npm run check && npm run types:check && cargo clippy --all-targets -- -D warnings && cargo test`.
