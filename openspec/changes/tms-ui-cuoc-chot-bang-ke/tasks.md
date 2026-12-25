# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Luồng kế toán chính phải có test trình duyệt trong `tests/admin_billing_settlement.e2e.ts` dùng exact locators (không dùng agent steps).

## 1. Thao tác sửa cước tay và chốt hàng loạt

- [ ] 1.1 Viết `tests/charge_edits_and_batch_settle.rs` cho `charge_edits::save_manual_fee`, `delete_manual_fee`, `replace_notes` (ghi `manually_updated_at`, từ chối 409 khi đã chốt) và `settlements::settle_batch` (chốt được các chuyến hợp lệ và báo lỗi riêng chuyến thiếu `waiting_mode`). Kiểm tra: `cargo test --test charge_edits_and_batch_settle` hỏng
- [ ] 1.2 Cài đặt `src/actions/charge_edits.rs` và `settlements::settle_batch` trong `src/actions/settlements.rs`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Màn hình `TripStatisticsReport` (`billing-and-settlement-ui`)

- [ ] 2.1 Viết `tests/admin_billing_page.rs` cho mọi scenario của `billing-and-settlement-ui`: lọc "Tháng này" lúc `01:00` sáng ngày mùng 1 giờ VN, chọn `engine_off` cập nhật ngay phí chờ `50.000 đ`, từ chối 409 sửa phí tay trên chuyến đã chốt, chốt 2 chuyến rồi xuất bảng kê mẫu `ASGL`, từ chối 422 xuất bảng kê lẫn chuyến chưa chốt, và 403 với `Quản lý điều phối` chỉ xem. Kiểm tra: `cargo test --test admin_billing_page` hỏng
- [ ] 2.2 Cài đặt `src/admin/pages/trip_statistics.rs` và `resources/js/pages/Admin/TripStatistics.tsx`. Kiểm tra: toàn bộ test ở 2.1 đạt
- [ ] 2.3 Viết test trình duyệt `tests/admin_billing_settlement.e2e.ts` (exact locators: mở trang cước, thêm phí tay, chọn kiểu chờ, chốt cước, xác nhận nút sửa bị khóa, gắn hóa đơn và bấm tải bảng kê `.xlsx`). Kiểm tra: `npm run test:e2e` đạt

## 3. Kiểm tra chung

- [ ] 3.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
