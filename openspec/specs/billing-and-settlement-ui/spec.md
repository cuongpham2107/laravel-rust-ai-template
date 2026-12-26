# billing-and-settlement-ui Specification

## Purpose

Quy định màn hình kế toán cước và chốt cước (`TripStatisticsReport`), đảm bảo tách bạch lớp tạm tính còn sửa được với bản chốt bất biến, bắt buộc chốt trước khi xuất bảng kê chính thức và kiểm soát quyền theo Policy.

## Requirements

### Requirement: Lọc bảng tổng hợp cước theo giờ Việt Nam và sửa cước tạm tính
Màn hình `TripStatisticsReport` SHALL lọc chuyến theo khoảng ngày `Asia/Ho_Chi_Minh`, khách hàng, khu vực và trạng thái chốt. Với chuyến chưa chốt, kế toán SHALL chỉnh được phiếu giao hàng, thêm/sửa/xóa phí nhập tay (`is_auto = false`), chọn kiểu chờ nổ máy/không nổ máy cho từng điểm (cập nhật ngay phí chờ và tổng tiền) hoặc bấm tính lại. Với chuyến đã chốt, mọi nút sửa cước MUST bị khóa và backend MUST từ chối nếu gửi yêu cầu sửa trực tiếp.

#### Scenario: Lọc bảng cước tháng 12 lúc 01:00 sáng ngày mùng 1 giờ Việt Nam
- **GIVEN** lúc `2026-12-01T01:00:00+07:00` có chuyến hoàn thành lúc `00:30` ngày 01/12 và một chuyến ngày 30/11
- **WHEN** kế toán mở `TripStatisticsReport` lọc mặc định "Tháng này"
- **THEN** chỉ chuyến ngày 01/12 hiển thị trong danh sách tháng 12

#### Scenario: Chọn kiểu chờ không nổ máy cập nhật ngay phí chờ trên màn hình
- **GIVEN** chuyến chưa chốt có điểm trả chờ 90 phút của khách dùng mức nổ máy 100.000 đ (miễn 30') / không nổ máy 50.000 đ (miễn 60')
- **WHEN** kế toán chọn `engine_off` cho điểm trả đó trên modal chi tiết cước
- **THEN** phí chờ cập nhật ngay thành 50.000 đ và tổng tiền cước tạm tính được tính lại khớp

#### Scenario: Cố sửa phí tay trên chuyến đã chốt cước bị từ chối
- **GIVEN** chuyến đã có bản chốt hiệu lực
- **WHEN** gửi yêu cầu thêm phí tay 90.000 đ vào cước tạm tính của chuyến đó
- **THEN** hệ thống từ chối với mã 409 và không thêm dòng phí nào

### Requirement: Chốt cước, gắn hóa đơn, hủy bản chốt và xuất Excel bảng kê
Kế toán SHALL chốt cước từng chuyến hoặc nhiều chuyến một lượt (báo rõ từng chuyến bị từ chối nếu thiếu kiểu chờ hoặc thiếu cước), gắn thông tin hóa đơn, hủy bản chốt kèm lý do, và xuất Excel bảng kê theo mẫu khách hoàn toàn từ các bản chốt hiệu lực. Nhân viên chỉ có quyền xem Cước (`X`) MUST bị từ chối (403) khi sửa cước, chốt cước hoặc hủy bản chốt.

#### Scenario: Chốt cước rồi xuất Excel bảng kê theo mẫu khách
- **GIVEN** 2 chuyến của khách `ASG` đã có cước tạm tính hợp lệ và đủ kiểu chờ
- **WHEN** kế toán chọn 2 chuyến bấm Chốt cước, rồi bấm Xuất bảng kê mẫu `ASGL`
- **THEN** 2 bản chốt được tạo, trạng thái đổi sang Đã chốt và hệ thống trả file `.xlsx` đọc từ 2 bản chốt đó

#### Scenario: Xuất bảng kê khi chọn lẫn chuyến chưa chốt
- **GIVEN** kế toán chọn 1 chuyến đã chốt và 1 chuyến chưa chốt
- **WHEN** bấm Xuất bảng kê mẫu khách
- **THEN** hệ thống từ chối (422) và báo rõ chuyến chưa chốt phải chốt trước khi xuất

#### Scenario: Quản lý điều phối chỉ có quyền xem không được chốt cước
- **GIVEN** tài khoản mang vai trò `Quản lý điều phối` (nhóm Cước mức `X`)
- **WHEN** gửi yêu cầu chốt cước hoặc hủy bản chốt
- **THEN** hệ thống từ chối với mã 403
