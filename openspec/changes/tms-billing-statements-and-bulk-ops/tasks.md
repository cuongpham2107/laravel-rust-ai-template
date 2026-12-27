# Tasks

- [x] 1. Đối chiếu các commit nguồn trong `tms-asgt` (`bc1f1c92`, `5855ee57`, `6fb26ac6`, `4289c36a`, `d5ae1f43`, `4a8fa0d7`, `afca932c`, `04944634`, `1953aebd`, `c4f003c8`, `9597fe86`, `79492126`, `b0e2925b`) để bám sát quy tắc tính và định dạng Excel.
- [x] 2. Cập nhật `src/actions/charges.rs` (quy đổi bậc tải trọng chờ cho đơn `ByWeightRange`, `sanitize_chargeable_tonnage`, bỏ qua phụ phí tự động trùng mã phí thủ công) và `src/admin/resources/route_travel_times.rs` (dispatch tính lại phí chờ khi xoá).
- [x] 3. Cập nhật `src/services/billing_statement.rs` (thêm cột `Mã đơn hàng`, mẫu `SDS_HCM`, bố cục từng điểm giao) và `src/services/exports/trips.rs` (sheet Đơn hàng ngoài + thời gian di chuyển/vào kho + chờ lái xe).
- [x] 4. Bổ sung endpoint `bulk-update-area`, `bulk-update-customer`, `route-rate-preview` và lọc dropdown khách hàng theo tập chuyến trong `src/admin/pages/trip_statistics.rs`.
- [x] 5. Cập nhật `resources/js/pages/Admin/TripStatistics.tsx` (2 modal đổi hàng loạt, preload bậc giá, badge `GCR`/`DGR`, click toàn ô STT giữ nguyên cuộn).
- [x] 6. Viết/cập nhật tests trong `tests/trip_pricing.rs`, `tests/billing_statement_export.rs`, `tests/trip_statistics_parity.rs` và kiểm tra `npm run build && npm run check && npm run types:check && cargo clippy --all-targets -- -D warnings && cargo test`.
