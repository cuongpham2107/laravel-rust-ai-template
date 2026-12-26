# trip-statistics-parity-ui Specification

## Purpose

Đảm bảo trang Bảng kê thống kê cước (`TripStatisticsReport`) trên Halogen/React cung cấp đầy đủ các modal sửa cước/phí/giờ mốc, sửa nhanh khách hàng/đơn hàng, thêm nhanh bảng giá cho chuyến thiếu giá, nhập Excel cân kiện và nhập Excel chuyến hoàn thành có bước xem trước lỗi trước khi ghi DB như `tms-asgt`.

## Requirements

### Requirement: Sửa cước, giờ mốc, khách hàng/đơn hàng và thêm nhanh bảng giá ngay trong modal Bảng kê
Hệ thống SHALL cung cấp trên `/admin/trip-statistics` các modal tương tác tại chỗ cho chuyến chưa chốt: sửa cước/phí/chế độ chờ (`editChargeAction`), chỉnh giờ mốc hành trình (`saveTimestamps`), sửa nhanh khách hàng (`editCustomerAction`) và đơn hàng (`editOrderAction`), cùng modal `Thêm nhanh bảng giá cước` (`addFreightRateAction`) khi chuyến đang thiếu bảng giá để lưu bảng giá và tự tính lại cước ngay.

#### Scenario: Thêm nhanh bảng giá cho chuyến thiếu giá và tính lại cước tự động
- **WHEN** kế toán bấm `Thêm bảng giá` trên một chuyến chưa chốt đang báo thiếu giá, nhập đơn giá `1500000` VND cho tuyến tương ứng và xác nhận
- **THEN** hệ thống lưu bảng giá mới, chạy tính lại cước cho chuyến đó và cập nhật cột tiền cước ngay trên bảng kê

#### Scenario: Sửa giờ mốc và sửa đơn hàng bị chặn trên chuyến đã chốt cước
- **WHEN** kế toán gửi yêu cầu `saveTimestamps`, `editCustomerAction` hoặc `editOrderAction` lên một chuyến đã có `trip_settlements` đang hiệu lực
- **THEN** hệ thống từ chối với mã `409` và không thay đổi dữ liệu chốt cước

#### Scenario: Nhân viên không có quyền sửa cước bị từ chối các modal chỉnh sửa
- **WHEN** quản lý điều phối chỉ có quyền xem Bảng kê gửi yêu cầu sửa giờ mốc, thêm bảng giá hoặc nhập Excel
- **THEN** hệ thống từ chối với mã `403`

### Requirement: Nhập Excel cân kiện và nhập Excel chuyến hoàn thành có bước xem trước
Hệ thống SHALL cung cấp trên `/admin/trip-statistics` modal `Import cân/kiện đơn hàng` (`importPackagesAction`) và quy trình 2 bước cho `Import chuyến hoàn thành` (`importTripsAction`): bước 1 phân tích tệp Excel trả về bảng xem trước gồm số dòng hợp lệ và danh sách lỗi chi tiết từng dòng mà chưa ghi DB; bước 2 xác nhận nhập chính thức các dòng hợp lệ.

#### Scenario: Xem trước tệp Excel chuyến hoàn thành có 1 dòng hợp lệ và 1 dòng sai biển số
- **WHEN** kế toán tải tệp `.xlsx` có `2` dòng (`1` hợp lệ, `1` biển số không tồn tại) lên bước xem trước `import-trips-preview`
- **THEN** hệ thống trả về báo cáo xem trước gồm `1` dòng hợp lệ, `1` dòng lỗi nêu rõ số dòng và không ghi bất kỳ bản ghi nào vào DB cho đến khi bấm xác nhận

#### Scenario: Bộ lọc tháng mặc định trên Bảng kê lúc 01:00 ngày đầu tháng giờ Việt Nam
- **WHEN** kế toán mở `/admin/trip-statistics` lúc `2026-12-01 01:00+07:00` (`2026-11-30 18:00 UTC`) mà không truyền tham số ngày
- **THEN** trang tự chọn kỳ mặc định là tháng `12/2026` theo giờ Việt Nam
