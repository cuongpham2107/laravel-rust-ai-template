# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Thay đổi này chưa có giao diện nên chưa có test trình duyệt trong `tests/*.e2e.ts`.

## 1. Đọc số tiền bằng chữ tiếng Việt

- [x] 1.1 Viết `tests/money_words.rs` cho các mốc 0, 105, 1.005.021, 1.613.520, 25.000.000 và toàn bộ bộ số từ `VietnameseMoneyWordsTest`. Kiểm tra: `cargo test --test money_words` hỏng vì chưa có `support::money_words`
- [x] 1.2 Cài đặt `vnd_to_vietnamese_words` trong `src/support/money_words.rs`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Chốt cước, hóa đơn và hủy bản chốt (`trip-settlement-actions`)

- [x] 2.1 Viết `tests/settlement_actions.rs` cho mọi scenario của `trip-settlement-actions`: chốt thành công và giữ nguyên snapshot khi đổi tên khách/giá, ngày chạy `run_on` lúc `01:00` giờ Việt Nam ngày đầu tháng, từ chối khi thiếu cước hoặc thiếu `waiting_mode`, gắn hóa đơn, hủy có lý do rồi chốt lại, từ chối gắn hóa đơn/hủy lại bản đã hủy, và các test đồng thời (hai kế toán chốt cùng lúc, chốt vs xóa cước, hai người cùng hủy) qua `on_own_database` + `overlap`/`race`. Kiểm tra: `cargo test --test settlement_actions` hỏng vì chưa có `actions::settlements`
- [x] 2.2 Cài đặt `InvoiceDetails`, `SettlementError`, `settlements::settle`, `settlements::attach_invoice` và `settlements::void` trong `src/actions/settlements.rs`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Xuất Excel bảng kê theo mẫu khách (`billing-statement-export`)

- [x] 3.1 Thêm `rust_xlsxwriter` vào `Cargo.toml` và viết `tests/billing_statement_export.rs` cho mọi scenario của `billing-statement-export` (đọc lại file `.xlsx` tạo ra để xác nhận tên khách cũ, tổng tiền, phân cột `fee:*`/`fee_rest`, dòng chữ tiền và từ chối chuyến chưa chốt). Kiểm tra: `cargo test --test billing_statement_export` hỏng vì chưa có `services::billing_statement`
- [x] 3.2 Cài đặt `src/services/billing_statement.rs` với bộ mẫu khách và hàm `build_xlsx`. Kiểm tra: toàn bộ test ở 3.1 đạt

## 4. Kiểm tra chung

- [x] 4.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
