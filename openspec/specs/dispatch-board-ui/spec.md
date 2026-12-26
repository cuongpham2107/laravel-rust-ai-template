# dispatch-board-ui Specification

## Purpose

Quy định trang điều phối trung tâm (`VehicleDispatchBoard`) cùng 4 thao tác bổ sung trên đơn (sửa đơn, xóa đơn nháp, sao chép đơn, đổi xe giữ nguyên mã chuyến) và cách lọc trạng thái/ngày theo giờ Việt Nam.

## Requirements

### Requirement: Bảng điều phối trung tâm và phân nhóm thẻ xe không dùng trạng thái `running`
Trang `VehicleDispatchBoard` SHALL hiển thị đồng thời: (1) kế hoạch đơn lọc theo ngày `Asia/Ho_Chi_Minh` và trạng thái đơn, (2) bảng thẻ xe phân nhóm theo trạng thái thực tế suy ra từ chuyến đang mở (đang chạy, đang rảnh, bảo dưỡng/nghỉ), và (3) danh sách chuyến cần xử lý ngay (chờ đổi lái, tạm dừng báo sai km). Người dùng không có quyền xem điều phối MUST bị từ chối (403).

#### Scenario: Xem kế hoạch đơn ngày hôm nay lúc 01:00 sáng giờ Việt Nam
- **GIVEN** lúc `2026-12-01T01:00:00+07:00` có đơn dự kiến đóng hàng lúc `06:00` ngày 01/12 và một đơn ngày 30/11
- **WHEN** điều hành mở `VehicleDispatchBoard` với bộ lọc mặc định "Hôm nay"
- **THEN** bảng hiển thị đơn ngày 01/12, không hiển thị đơn ngày 30/11

#### Scenario: Kế toán không có quyền điều phối bị chặn thao tác gán xe
- **GIVEN** tài khoản không có quyền `Update:Order`
- **WHEN** gửi yêu cầu gán xe từ màn hình điều phối
- **THEN** hệ thống từ chối (403)

### Requirement: Sửa đơn, xóa đơn nháp, sao chép đơn và đổi xe giữ nguyên mã chuyến
Điều hành SHALL sửa được thông tin đơn và lộ trình khi chuyến chưa hoàn thành, xóa được đơn ở trạng thái Nháp (đơn đã có chuyến MUST từ chối xóa), sao chép đơn tạo bản Nháp mới không mang theo chuyến/mã cũ, và đổi xe/lái xe trên chuyến còn ở bước `pending` mà vẫn giữ nguyên `trip_code`. Hai điều hành cùng đổi xe hoặc xóa một đơn cùng lúc MUST được khóa dòng đơn để xử lý lần lượt.

#### Scenario: Đổi xe trên chuyến chờ chạy giữ nguyên mã chuyến
- **GIVEN** đơn `ASG-100` đã gán xe 29C-12345 tạo chuyến `CD-2026-12-01-5` ở bước `pending`
- **WHEN** điều hành đổi sang xe 29C-67890 và lái xe B
- **THEN** chuyến vẫn giữ mã `CD-2026-12-01-5` nhưng cập nhật xe 29C-67890 và lái xe B

#### Scenario: Xóa đơn đã có chuyến bị từ chối
- **GIVEN** đơn `ASG-100` đã gán xe
- **WHEN** điều hành bấm xóa đơn
- **THEN** hệ thống từ chối và báo phải thu hồi chuyến về Nháp trước

#### Scenario: Hai điều hành cùng đổi xe và hủy một đơn cùng lúc
- **GIVEN** đơn `ASG-100` có chuyến `pending`
- **WHEN** một người đổi xe và một người hủy đơn cùng lúc
- **THEN** giao dịch khóa dòng đơn chạy lần lượt; nếu hủy trước thì đổi xe bị từ chối
