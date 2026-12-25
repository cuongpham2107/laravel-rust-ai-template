# Proposal

## Why

Hoàn thiện phần phụ trợ cuối cùng của **giai đoạn 6** trong mục 7.3 của [tài liệu thiết kế](../../../docs/thiet-ke-database.md): quy trình phiếu bảo dưỡng gắn với chuyến bảo dưỡng, thông báo (lưu DB + đẩy FCM) cho lái xe và điều hành, nhật ký thao tác/ngữ cảnh xóa, bản đồ theo dõi chuyến công khai cho khách hàng và API tra cứu xe cho Kakao bot.

## What Changes

- **Quy trình phiếu bảo dưỡng:** tạo phiếu bảo dưỡng kèm chuyến bảo dưỡng, sửa kế hoạch khi chuyến chưa chạy, hoàn thành phiếu (ghi chi phí thực tế, ngày bảo dưỡng kế tiếp, trả xe về sẵn sàng) và đồng bộ trạng thái phiếu khi chuyến bảo dưỡng đổi bước bằng lời gọi rõ ràng (bỏ `TripObserver`).
- **Thông báo cho lái xe và điều hành:** lưu thông báo trong database và đẩy FCM qua job nền sau khi commit cho các sự kiện gán/gửi chuyến, thu hồi, hủy, giao xong, bàn giao và báo sai km; tự dọn `fcm_token` hết hạn.
- **Nhật ký hoạt động và ngữ cảnh xóa:** ghi nhận người thao tác, thay đổi dữ liệu và ngữ cảnh khi xóa, định dạng tên trường tiếng Việt và tra cứu theo mã đơn hoặc biển số xe.
- **Theo dõi chuyến công khai và tra cứu xe (Kakao bot):** tra cứu tối đa 10 xe theo biển số chuẩn hóa kèm trạng thái GPS (cảnh báo cũ sau 15 phút) và dựng dữ liệu bản đồ theo dõi chuyến công khai cho khách hàng mà không lộ thông tin nội bộ.

**Về database (đã duyệt 25/12/2026):**

- Các bảng nghiệp vụ TMS (34 bảng từ `tms-database`) không sửa gì.
- Bổ sung 2 bảng phụ trợ mới (`notifications` và `activity_logs`) ở bước triển khai thay đổi này.

**Chưa làm trong thay đổi này:**

- Giao diện hiển thị danh sách thông báo, bảng nhật ký và trang web bản đồ khách hàng.
- Trợ lý AI nội bộ.

## Capabilities

### New Capabilities

- `maintenance-workflow`: tạo phiếu bảo dưỡng kèm chuyến, sửa kế hoạch, đồng bộ bước chuyến và hoàn thành phiếu bảo dưỡng.
- `driver-notifications`: gửi thông báo lưu DB + đẩy FCM cho lái xe và điều hành, quản lý trạng thái đã đọc và dọn token hết hạn.
- `activity-logging`: ghi nhật ký thao tác, ngữ cảnh xóa, định dạng nhãn tiếng Việt và tìm kiếm theo mã đơn/biển số.
- `public-tracking-and-lookup`: tra cứu xe công khai cho Kakao bot và dựng dữ liệu bản đồ theo dõi chuyến cho khách hàng.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** `src/actions/maintenance.rs`, `src/services/notifications.rs`, `src/jobs/notifications.rs`, `src/services/activity_log.rs`, `src/services/public_tracking.rs`, và bốn file test.
- **Database:** thêm 2 migration mới cho `notifications` và `activity_logs` (không sửa 34 bảng đã có; đã duyệt 25/12/2026).
- **Thư viện:** không thêm (dùng sẵn `laravel::client`, `laravel::queue`, `laravel::notification`).
- **Phải làm trước:** `tms-dieu-phoi`, `tms-ca-moc-dao-lai` và `tms-gps-ky-km`.
