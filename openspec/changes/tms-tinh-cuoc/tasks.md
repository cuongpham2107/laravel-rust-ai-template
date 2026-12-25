# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Thay đổi này chưa có giao diện nên chưa có test trình duyệt trong `tests/*.e2e.ts`.

## 1. Hàm tính thuần (`trip-pricing` và `waiting-fees`)

- [ ] 1.1 Viết `tests/trip_pricing.rs` cho các scenario làm tròn (`1.250.000` → `1.294.000` → `1.613.520`; `1.250.001 × 50% = 625.001`), công thức di chuyển định mức (`86'/60'`, `40'/60'`, khu vực `excess_travel_as_loading` `30'/90'/60'`) và chia khối phí chờ (`70'` → 1 khối `100.000`, `90'` → 2 khối `200.000`). Kiểm tra: `cargo test --test trip_pricing` hỏng vì chưa có `support::pricing`
- [ ] 1.2 Cài đặt `src/support/pricing.rs` khớp mục "Rust interface" trong `design.md`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Tra bảng giá, phí chờ và lưu cước tạm tính (`charge-management`)

- [ ] 2.1 Viết `tests/trip_charges.rs` cho mọi scenario DB: tra chiều ngược, dự phòng `DGR → GCR`, đổi bảng giá lúc `01:00` giờ Việt Nam ngày đầu tháng, ưu tiên `vehicle_type`, mốc biên khoảng tấn cộng theo phiếu giao hàng, miễn phí chờ vùng NBA, chọn kiểu chờ nổ máy/không nổ máy, phí tự cộng 0 đồng ghi đè phí chung, giữ nguyên phí nhập tay, từ chối khi đã chốt, và test đồng thời tính lại vs chốt cước qua `on_own_database` + `overlap`. Kiểm tra: `cargo test --test trip_charges` hỏng vì chưa có `actions::charges`
- [ ] 2.2 Cài đặt `ChargeError`, `charges::calculate`, `charges::refresh_waiting` và `charges::set_waiting_mode` trong `src/actions/charges.rs`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Ba job nền tính lại cước

- [ ] 3.1 Viết `tests/charge_jobs.rs` cho `CalculateTripCharge`, `RecalculateCustomerCharges` và `RecalculateWaitingAfterBenchmarkChange` (bỏ qua chuyến đã chốt và chuyến có `manually_updated_at`, kiểm tra `unique_id` chống xếp trùng). Kiểm tra: `cargo test --test charge_jobs` hỏng vì chưa có `jobs::charges`
- [ ] 3.2 Cài đặt ba job trong `src/jobs/charges.rs`. Kiểm tra: toàn bộ test ở 3.1 đạt

## 4. Kiểm tra chung

- [ ] 4.1 Đối chiếu bảng "Phân loại test cũ" trong `design.md` và chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
