# driver-notifications Specification

## Purpose

Quy định gửi thông báo (lưu trong database và đẩy FCM qua job nền) cho lái xe và điều hành ở các sự kiện vận hành, kiểm soát quyền đọc thông báo và tự động dọn token FCM hết hạn.

## Requirements

### Requirement: Gửi thông báo vận hành và đẩy FCM không lặp khi thử lại
Các sự kiện gán/gửi chuyến, thu hồi, hủy, giao xong, bàn giao và báo sai km SHALL lưu thông báo vào bảng `notifications` kèm khóa chống trùng (`dedupe_key`) rồi đẩy job gửi FCM sau khi commit. Nếu FCM phản hồi token không còn hợp lệ (`UNREGISTERED`), hệ thống MUST xóa `users.fcm_token` của tài khoản đó. Chạy lại job đẩy FCM sau lỗi DB MUST NOT gửi trùng thông báo đã ghi nhận đã gửi.

#### Scenario: Gửi lệnh chuyến tạo thông báo DB và đẩy 1 FCM cho lái xe
- **GIVEN** tài khoản anh A đang có `fcm_token` hợp lệ
- **WHEN** điều hành gửi lệnh đơn `ASG-100` cho anh A
- **THEN** có một dòng thông báo trong DB cho anh A và job FCM gửi đúng 1 tin nhắn chứa mã đơn `ASG-100`

#### Scenario: Xóa token khi FCM báo thiết bị đã gỡ app
- **GIVEN** FCM trả mã lỗi `UNREGISTERED` cho token của anh A
- **WHEN** job đẩy FCM xử lý phản hồi
- **THEN** `users.fcm_token` của anh A được xóa về trống và job kết thúc không lặp vô hạn

### Requirement: Chỉ chủ sở hữu mới được đánh dấu đã đọc thông báo của mình
Người dùng SHALL đánh dấu đã đọc được các thông báo thuộc `user_id` của chính mình. Đánh dấu đã đọc thông báo của người khác MUST bị từ chối.

#### Scenario: Người dùng khác đánh dấu đã đọc thông báo
- **GIVEN** thông báo thuộc về tài khoản anh A
- **WHEN** tài khoản anh B gửi yêu cầu đánh dấu đã đọc thông báo đó
- **THEN** hệ thống từ chối và thông báo của anh A vẫn ở trạng thái chưa đọc
