# activity-logging Specification

## Purpose

Quy định ghi nhật ký thao tác và ngữ cảnh khi xóa bản ghi, định dạng nhãn trường tiếng Việt dễ đọc và hỗ trợ tra cứu lịch sử theo mã đơn hàng hoặc biển số xe.

## Requirements

### Requirement: Ghi nhật ký thao tác và ngữ cảnh xóa bản ghi
Mỗi thao tác quan trọng (sửa/hủy đơn, gán/thu hồi xe, sửa/xóa mốc, sửa/hủy cước, chốt/hủy bản chốt) SHALL ghi một dòng vào `activity_logs` gồm người thực hiện, đối tượng, hành động, giá trị trước/sau và ngữ cảnh yêu cầu (IP, trình duyệt rút gọn). Thao tác xóa bản ghi MUST lưu kèm ngữ cảnh xóa (tên hành động và mã bản ghi cha liên quan).

#### Scenario: Ghi nhận thay đổi khi hủy bản chốt cước
- **WHEN** kế toán A hủy bản chốt của đơn `ASG-100` với lý do "Sai phí nâng hạ"
- **THEN** có một dòng nhật ký ghi nhận người thực hiện là kế toán A, hành động hủy bản chốt và lý do "Sai phí nâng hạ"

### Requirement: Định dạng nhãn tiếng Việt và tra cứu theo mã đơn hoặc biển số
Hệ thống SHALL ánh xạ tên cột kỹ thuật sang nhãn tiếng Việt dễ đọc (vd `waiting_minutes` → `"Phút chờ tính tiền"`, `waiting_fee` → `"Phí giờ chờ"`) và cho phép tìm toàn bộ nhật ký liên quan khi nhập mã đơn (vd `ASG-100`) hoặc biển số xe (vd `29C-12345`, chuẩn hóa bỏ dấu gạch/chấm/khoảng trắng).

#### Scenario: Tìm nhật ký bằng biển số không dấu chấm gạch
- **GIVEN** xe `29C-123.45` có nhật ký sửa mốc và nhật ký bảo dưỡng
- **WHEN** người dùng tìm nhật ký với từ khóa `"29c12345"`
- **THEN** kết quả trả về đủ cả hai nhóm nhật ký liên quan đến xe đó
