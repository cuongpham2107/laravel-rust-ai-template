# Spec Delta

## ADDED Requirements

### Requirement: Phân trang phía server tại /admin/trip-statistics
Trang `/admin/trip-statistics` SHALL hỗ trợ phân trang phía server qua tham số `page` (mặc định `1`) và `per_page` thuộc `{25, 50, 100, 200}` (mặc định `50`), chỉ trả về tối đa `per_page` dòng của trang hiện tại kèm metadata `pagination` (`current_page`, `per_page`, `total`, `last_page`, `from`, `to`), trong khi `summary` vẫn tính trên toàn bộ tập lọc.

#### Scenario: Phân trang 120 chuyến với per_page=50 và kiểm tra trang 2, trang 3
- **WHEN** kế toán mở `/admin/trip-statistics?period=this_month&per_page=50&page=2` khi có `120` chuyến trong kỳ
- **THEN** server trả về đúng `50` dòng (`from = 51`, `to = 100`, `total = 120`, `last_page = 3`, `current_page = 2`), trang `3` trả về `20` dòng, còn `summary.total_trips` vẫn giữ đủ `120`

#### Scenario: Giá trị biên của page và per_page không gây lỗi 500
- **WHEN** người dùng truyền `page=0`, `page=999999` hoặc `per_page=10000` tới `/admin/trip-statistics`
- **THEN** hệ thống tự chuẩn hóa `page` trong khoảng `[1, last_page]` và `per_page` trong `{25, 50, 100, 200}` và trả mã `200`

### Requirement: 3 tab loại chuyến, thanh chọn kỳ nhanh và bảng 2 tầng header kèm 4 mốc thời gian tại /admin/trip-statistics
Trang `/admin/trip-statistics` SHALL hiển thị thanh chọn nhanh kỳ (`Hôm nay`, `Hôm qua`, `7 ngày qua`, `Tháng này`, `Tháng trước`, `Chọn ngày`), `3` tab loại chuyến kèm số đếm (`HHHK`, `Hàng ngoài`, `Xe không hàng`), pill khu vực có số đếm, bảng `2` tầng header với `4` mốc thời gian thực tế (`A/B/C/D`) và hiển thị gọn `1` dòng (rút gọn tên khách hàng có tooltip).

#### Scenario: Lọc kỳ "Tháng này" lúc 01:00 giờ Việt Nam ngày mùng 1 đầu tháng
- **WHEN** kế toán chọn `Tháng này` trên `/admin/trip-statistics` vào lúc `01:00` ngày `01/12/2026` giờ Việt Nam
- **THEN** bộ lọc tính từ `01/12/2026 00:00+07` đến `01/01/2027 00:00+07`, không lấy nhầm chuyến thuộc ngày `30/11/2026`

#### Scenario: Tài khoản không có quyền xem thống kê cước bị từ chối
- **WHEN** tài khoản lái xe gửi yêu cầu tới `/admin/trip-statistics`
- **THEN** hệ thống từ chối truy cập với mã `403`
