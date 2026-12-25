# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Dùng `client::fake()` cho test đẩy FCM và `on_own_database` + `race` cho test đồng thời. Thay đổi này chưa có giao diện nên chưa có test trình duyệt trong `tests/*.e2e.ts`.

## 1. Migration bảng phụ trợ (`notifications` và `activity_logs`)

- [ ] 1.1 Tạo migration và model cho `notifications` (có `dedupe_key` duy nhất, `fcm_sent_at`, `read_at`) và `activity_logs` (có index `(subject_type, subject_id)` và `created_at`). Kiểm tra: `cargo test` chạy migration mới thành công trên database sạch

## 2. Quy trình phiếu bảo dưỡng (`maintenance-workflow`)

- [ ] 2.1 Viết `tests/maintenance_workflow.rs` cho mọi scenario của `maintenance-workflow` (tạo phiếu kèm chuyến `pending`, chặn sửa khi đã chạy, đồng bộ sang `in_progress`, hoàn thành đưa xe về `available`, và test đồng thời hai người cùng hoàn thành phiếu). Kiểm tra: `cargo test --test maintenance_workflow` hỏng vì chưa có `actions::maintenance`
- [ ] 2.2 Cài đặt `src/actions/maintenance.rs`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Thông báo và đẩy FCM (`driver-notifications`)

- [ ] 3.1 Viết `tests/driver_notifications.rs` cho mọi scenario của `driver-notifications` (lưu DB + đẩy 1 FCM qua `client::fake()`, chống trùng `dedupe_key`, tự xóa `fcm_token` khi gặp `UNREGISTERED`, chặn người khác đánh dấu đã đọc, và test chạy lại job sau khi `fcm_sent_at` đã có không gửi lặp). Kiểm tra: `cargo test --test driver_notifications` hỏng vì chưa có `services::notifications` và `jobs::notifications`
- [ ] 3.2 Cài đặt `src/services/notifications.rs` và `src/jobs/notifications.rs`. Kiểm tra: toàn bộ test ở 3.1 đạt

## 4. Nhật ký hoạt động và ngữ cảnh xóa (`activity-logging`)

- [ ] 4.1 Viết `tests/activity_logging.rs` cho mọi scenario của `activity-logging` (ghi nhật ký hủy bản chốt, lưu ngữ cảnh xóa, định dạng nhãn tiếng Việt, tìm theo biển số `"29c12345"` và mã đơn `"ASG-100"`). Kiểm tra: `cargo test --test activity_logging` hỏng vì chưa có `services::activity_log`
- [ ] 4.2 Cài đặt `src/services/activity_log.rs`. Kiểm tra: toàn bộ test ở 4.1 đạt

## 5. Tra cứu công khai và bản đồ khách hàng (`public-tracking-and-lookup`)

- [ ] 5.1 Viết `tests/public_tracking.rs` cho mọi scenario của `public-tracking-and-lookup` (chuẩn hóa biển số `"29h19194"`, đánh dấu `is_stale = true` sau 15 phút, giới hạn 10 xe, không chứa trường nhạy cảm, ẩn vị trí xe khi chuyến đã hoàn thành, tâm mặc định Hà Nội khi chưa có GPS). Kiểm tra: `cargo test --test public_tracking` hỏng vì chưa có `services::public_tracking`
- [ ] 5.2 Cài đặt `src/services/public_tracking.rs`. Kiểm tra: toàn bộ test ở 5.1 đạt

## 6. Kiểm tra chung

- [ ] 6.1 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
