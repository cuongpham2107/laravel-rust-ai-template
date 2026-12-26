# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Dùng `queue::fake()` và `storage::fake()` cho test job nền và xuất file. Thay đổi này chưa có giao diện nên chưa có test trình duyệt trong `tests/*.e2e.ts`.

## 1. Báo cáo km và rà lỗi km (`km-reports-and-audit`)

- [x] 1.1 Viết `tests/km_reports_audit.rs` cho mọi scenario của `km-reports-and-audit`: báo cáo lái xe lọc mốc `01:00` ngày đầu tháng giờ VN, chuyến đảo lái cộng đúng 100 km, báo cáo xe tính cả chuyến hủy (190 km), và công cụ rà lỗi khe hở `> 100 km` / nhảy km `<= 5 phút`. Kiểm tra: `cargo test --test km_reports_audit` hỏng vì chưa có `services::reports`
- [x] 1.2 Cài đặt `src/services/reports/{mod,driver_km,vehicle_km,km_audit}.rs`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Năm luồng xuất Excel và job lô nền (`excel-exports`)

- [x] 2.1 Viết `tests/excel_exports.rs` cho mọi scenario của `excel-exports` (xuất tổng hợp chuyến đảo lái qua đêm, xuất lô nền 250 chuyến chia 3 lô, xuất km tháng lái xe, xuất bảng công tháng có `X` và `!`, xuất bảng đơn giản — đọc lại file `.xlsx` kiểm tra ô thực tế). Kiểm tra: `cargo test --test excel_exports` hỏng vì chưa có `services::exports` và `jobs::exports`
- [x] 2.2 Cài đặt `src/services/exports/` và `src/jobs/exports.rs`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Sáu luồng nhập Excel (`excel-imports`)

- [x] 3.1 Thêm `calamine` vào `Cargo.toml` và viết `tests/excel_imports.rs` cho mọi scenario của `excel-imports`: nhập giấy tờ xe, cân kiện PCS/GW (1 thành công + 1 lỗi dòng 3), chuyến hoàn thành bổ sung, km đầu kỳ tháng 12 tự tính lại kỳ tháng 11 (`over_fee = 4.000.000` đ) kèm test đồng thời với `record_cycle_end`, nhập bảng giá chuẩn hóa `"Chuẩn" → ""` đẩy `RecalculateCustomerCharges`, nhập 20 định mức tuyến chỉ đẩy 1 `RecalculateWaitingAfterBenchmarkChange`. Kiểm tra: `cargo test --test excel_imports` hỏng vì chưa có `services::imports`
- [x] 3.2 Cài đặt 6 module trong `src/services/imports/`. Kiểm tra: toàn bộ test ở 3.1 đạt

## 4. Kiểm tra chung

- [x] 4.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
