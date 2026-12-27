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

### Requirement: Đổi khu vực và đổi khách hàng hàng loạt kèm tính lại cước trên /admin/trip-statistics
Trang `/admin/trip-statistics` SHALL cung cấp thao tác đổi khu vực và đổi khách hàng hàng loạt cho các chuyến chưa chốt (bỏ qua chuyến đã chốt), tự tính lại cước hàng ngoài cho khách hàng mới, ghi lịch sử từng đơn và yêu cầu quyền `Update:Order` (kèm `Update:TripCharge` khi có đơn hàng ngoài).

#### Scenario: Đổi khách hàng hàng loạt bỏ qua chuyến đã chốt và tính lại cước hàng ngoài
- **WHEN** kế toán có đủ quyền chọn `1` chuyến hàng ngoài chưa chốt và `1` chuyến đã chốt để đổi sang khách hàng `KH-B`
- **THEN** chuyến chưa chốt đổi sang `KH-B` và được tính lại cước, còn chuyến đã chốt bị bỏ qua

#### Scenario: Tài khoản thiếu quyền bị từ chối đổi khách hàng hàng loạt
- **WHEN** nhân viên chỉ có quyền xem gửi yêu cầu đổi khách hàng hàng loạt
- **THEN** hệ thống từ chối với mã `403`

### Requirement: Lọc khách hàng có chuyến, tải sẵn bậc giá khi đổi tuyến và cải thiện UX chọn dòng
Trang `/admin/trip-statistics` SHALL chỉ liệt kê khách hàng có chuyến trong bộ lọc, tự tải trước bậc giá hiện có khi đổi tuyến trong modal bảng giá, hiển thị `Loại hàng` (`GCR`/`DGR`) trên bảng và cho phép click toàn bộ ô STT để chọn dòng không nhảy cuộn.

#### Scenario: Chọn dòng bằng cách click vào ô STT không làm cuộn lại bảng
- **WHEN** kế toán click vào vùng bất kỳ của ô STT ở cuối bảng kê
- **THEN** trạng thái chọn của dòng được đảo ngược và vị trí cuộn bảng giữ nguyên
