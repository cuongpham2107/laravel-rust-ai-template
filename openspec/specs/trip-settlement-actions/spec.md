# trip-settlement-actions Specification

## Purpose

Quy định các thao tác nghiệp vụ chốt cước, cập nhật hóa đơn và hủy bản chốt, đảm bảo kiểm tra đủ điều kiện trước khi khóa, chép đủ snapshot và xử lý an toàn khi nhiều kế toán thao tác cùng lúc.

## Requirements

### Requirement: Chốt cước chuyến và chép snapshot trong một giao dịch
Chốt cước SHALL khóa dòng chuyến và dòng cước tạm tính trước khi đọc số tiền, từ chối nếu chuyến không còn cước tạm tính hoặc còn điểm chờ chưa chọn `waiting_mode` (với khách có bảng giá nổ máy/không nổ máy). Trong cùng một giao dịch, hệ thống MUST lưu `trip_settlements` (chép đủ tiền, tên khách, biển số, loại xe, tải trọng, tên vùng, địa chỉ các điểm, ngày chạy theo giờ Việt Nam) và toàn bộ dòng chi tiết `trip_settlement_items`.

#### Scenario: Chốt cước thành công và giữ nguyên số cũ khi đổi dữ liệu gốc
- **GIVEN** chuyến của khách "Công ty A" có cước tạm tính tổng 1.980.720 đ (cước 1.294.000, phí chờ 100.000, nâng hạ 200.000, bốc xếp 150.000, vé cao tốc 90.000, VAT 146.720)
- **WHEN** kế toán chốt cước chuyến đó, rồi đổi tên khách thành "Công ty B" và đổi bảng giá
- **THEN** bản chốt lưu đủ 5 dòng chi tiết với tổng 1.980.720 đ, giữ nguyên tên "Công ty A" và ngày chạy theo `Asia/Ho_Chi_Minh`

#### Scenario: Chuyến chạy lúc 01:00 sáng ngày đầu tháng giờ Việt Nam
- **GIVEN** chuyến có giờ bắt đầu `2026-12-01T01:00:00+07:00` (tức 18:00 UTC ngày 30/11)
- **WHEN** kế toán chốt cước
- **THEN** ngày chạy `run_on` trên bản chốt là `2026-12-01`, không phải `2026-11-30`

#### Scenario: Thiếu cước tạm tính hoặc chưa chọn kiểu chờ
- **GIVEN** chuyến chưa có cước tạm tính, hoặc có điểm chờ của khách dùng nổ máy/không nổ máy nhưng `waiting_mode` còn trống
- **WHEN** kế toán bấm chốt cước
- **THEN** hệ thống từ chối và không tạo bản chốt nào

#### Scenario: Hai kế toán cùng chốt một chuyến cùng lúc
- **GIVEN** chuyến có cước tạm tính chưa chốt
- **WHEN** hai kế toán bấm chốt cùng lúc
- **THEN** đúng một bản chốt được tạo, người còn lại nhận lỗi chuyến đã có bản chốt

#### Scenario: Chốt cước và xóa cước tạm tính diễn ra cùng lúc
- **GIVEN** chuyến có cước tạm tính chưa chốt
- **WHEN** một người xóa cước tạm tính ngay trước khi người kia chốt cước
- **THEN** việc chốt cước đợi khóa xong, thấy không còn dòng `trip_charges` và từ chối thay vì tạo bản chốt rỗng

### Requirement: Cập nhật thông tin hóa đơn cho bản chốt hiệu lực
Kế toán SHALL ghi hoặc cập nhật được `invoice_symbol`, `invoice_number` và `invoice_date` cho bản chốt còn hiệu lực mà không làm thay đổi số tiền hay chi tiết. Bản chốt đã hủy MUST từ chối cập nhật hóa đơn.

#### Scenario: Gắn số hóa đơn sau khi chốt
- **GIVEN** bản chốt hiệu lực có tổng 1.980.720 đ
- **WHEN** kế toán ghi ký hiệu "1C26TAA", số "00000123", ngày 25/12/2026
- **THEN** bản chốt lưu đủ 3 thông tin hóa đơn và tổng vẫn là 1.980.720 đ

#### Scenario: Gắn hóa đơn vào bản chốt đã hủy
- **GIVEN** bản chốt đã bị hủy
- **WHEN** kế toán cập nhật số hóa đơn
- **THEN** hệ thống từ chối

### Requirement: Hủy bản chốt kèm lý do bắt buộc
Kế toán SHALL hủy được bản chốt còn hiệu lực khi cung cấp lý do có ít nhất một ký tự không phải khoảng trắng. Sau khi hủy, bản chốt cũ giữ nguyên trong lịch sử, cước tạm tính mở khóa lại để sửa và chốt bản mới. Bản đã hủy MUST NOT bị hủy lại.

#### Scenario: Hủy bản chốt có lý do và chốt lại bản mới
- **GIVEN** bản chốt 1.980.720 đ còn hiệu lực
- **WHEN** kế toán hủy với lý do "Sai phí nâng hạ", sửa tạm tính thành 1.872.720 đ rồi chốt lại
- **THEN** chuyến có 2 bản chốt trong lịch sử: bản cũ đã hủy và bản mới hiệu lực 1.872.720 đ

#### Scenario: Hai kế toán cùng hủy một bản chốt cùng lúc
- **GIVEN** bản chốt đang hiệu lực
- **WHEN** hai kế toán cùng gửi lệnh hủy với hai lý do khác nhau
- **THEN** đúng một lần hủy thành công, người còn lại nhận lỗi bản chốt đã bị hủy
