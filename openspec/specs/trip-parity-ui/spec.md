# trip-parity-ui Specification

## Purpose

Đảm bảo màn hình quản trị Chuyến đi (`TripResource`) trên Halogen cung cấp đầy đủ 12 hành động modal, biểu mẫu & `TripInfolist`, trang/modal dòng thời gian (`ViewTripTimeline`), gallery ảnh & tải ZIP, widget thống kê và bộ lọc tương đương 1-to-1 với FilamentPHP trong `tms-asgt`.

## Requirements

### Requirement: Tạo chuyến rỗng, chuyến BDSC và xuất Excel từ đầu bảng chuyến đi
Hệ thống SHALL cung cấp các modal hành động đầu bảng trên `TripResource`: `Tạo chuyến không hàng` (xe, lái xe, điểm đi, điểm đến, ghi chú), `Tạo chuyến đi sửa chữa` (2 tab thông tin BDSC & phân xe/lái, hỗ trợ `Gán và gửi lệnh` hoặc `Lưu kế hoạch`) và `Xuất Excel` theo bộ lọc ngày/trạng thái/xe/tài xế/đơn vị xe.

#### Scenario: Tạo chuyến đi sửa chữa ở chế độ lưu kế hoạch chưa gán lái
- **WHEN** điều phối mở modal `Tạo chuyến đi sửa chữa`, chọn xưởng đích, xe `29H-30003`, để trống lái xe và bấm `Lưu kế hoạch`
- **THEN** hệ thống tạo chuyến loại `maintenance` gắn đúng xe mà không báo lỗi thiếu lái xe

#### Scenario: Nhân viên không có quyền tạo chuyến đặc biệt bị từ chối
- **WHEN** tài khoản chỉ có quyền xem chuyến gửi yêu cầu tạo chuyến không hàng hoặc chuyến BDSC
- **THEN** hệ thống trả về mã `403`

### Requirement: Đầy đủ 9 hành động dòng trên mỗi chuyến đi
Hệ thống SHALL cung cấp trên mỗi dòng `TripResource` các hành động: `Sửa chuyến` (modal 2 tab gồm thông tin chuyến và sửa/xóa mốc lịch sử), `Đảo lái`, `Gán lại tài xế` (có tùy chọn tạo kèm chuyến không hàng quay đầu), `Gán lại xe & lái`, `Huỷ chuyến` (nhập km & lý do), `Xử lý báo sai Km` (sửa mốc hiện tại/chuyến trước hoặc từ chối), `Ảnh chuyến đi` (modal gallery + nút tải `.zip`), `Copy link theo dõi` và `Copy thông tin xe+lái`.

#### Scenario: Gán lại tài xế kèm tạo chuyến không hàng quay đầu
- **WHEN** điều phối mở modal `Gán lại tài xế` trên chuyến đang chạy, chọn tài xế mới, nhập km bàn giao `105200` và bật `Tạo chuyến không hàng (quay đầu)` cho xe cũ
- **THEN** chuyến hiện tại được chuyển giao cho tài xế mới và một chuyến không hàng mới được tạo đồng thời cho xe quay đầu

#### Scenario: Xem gallery ảnh chuyến và tải toàn bộ ảnh dạng tệp nén ZIP
- **WHEN** điều phối bấm `Ảnh chuyến đi` trên chuyến có `2` ảnh mốc hành trình rồi bấm `Tải tất cả ảnh (.zip)`
- **THEN** modal hiển thị đủ `2` ảnh theo từng mốc và nút tải trả về tệp `.zip` hợp lệ chứa đủ `2` ảnh

#### Scenario: Người không có quyền điều vận không được đảo lái hoặc sửa mốc
- **WHEN** nhân viên chỉ có quyền xem chuyến gửi yêu cầu `Đảo lái`, `Sửa chuyến` hoặc `Huỷ chuyến`
- **THEN** hệ thống trả về mã `403` và giữ nguyên dữ liệu chuyến

### Requirement: Trang dòng thời gian chuyến, Infolist, widget thống kê và bộ lọc chuyến đi
Hệ thống SHALL cung cấp trang chi tiết dòng thời gian chuyến (`ViewTripTimeline`) cùng `TripInfolist` (thông tin chuyến, danh sách đơn hàng, timeline từng mốc kèm km/thời gian), `TripStatsOverviewWidget` ở đầu danh sách, huy hiệu số báo sai km chờ xử lý trên menu, và đầy đủ bộ lọc (trạng thái, loại chuyến, đơn vị xe, khu vực, xe, tài xế, báo sai km, khoảng ngày theo giờ Việt Nam, `Chỉ chuyến của tôi`).

#### Scenario: Xem dòng thời gian chuyến với đầy đủ mốc và đơn hàng
- **WHEN** điều phối mở trang chi tiết dòng thời gian của một chuyến đã chạy qua `4` mốc hành trình
- **THEN** trang hiển thị đầy đủ bảng thông tin chuyến, danh sách đơn thuộc chuyến và `4` mốc theo thứ tự thời gian kèm số km từng mốc

#### Scenario: Lọc chuyến đi theo khoảng ngày lúc 02:00 giờ Việt Nam
- **WHEN** người dùng lọc danh sách chuyến theo ngày `2026-12-26` vào lúc `2026-12-26 02:00+07:00`
- **THEN** danh sách và `TripStatsOverviewWidget` chỉ đếm các chuyến bắt đầu trong ngày `2026-12-26` giờ Việt Nam

### Requirement: Đầy đủ cột vận hành, tuyến đường, KM, đảo lái, báo sai km và GPS trên /admin/trips
Bảng `/admin/trips` SHALL hiển thị đầy đủ các cột vận hành tương đương `tms-asgt`: `Giờ gửi lệnh` (`sent_at`), `BSX` (biển số kèm loại/tải trọng), `Trạng thái` (badge có màu), `Điểm đi`, `Điểm đến`, `Đơn hàng` (mã đơn hoặc nhãn `BDSC`), `Lái xe`, `Đảo lái` (badge `Có` khi có từ `2` chặng trở lên), `KM` (tổng km từ `trip_legs`), `Báo sai Km` (badge cảnh báo khi có báo cáo `pending`), `Tốc độ` và `Vị trí GPS` (từ `vehicle_positions` cho chuyến chưa hoàn thành).

#### Scenario: Mở danh sách chuyến xe có chuyến chở hàng, chuyến đảo lái và chuyến báo sai km
- **WHEN** điều phối viên mở `/admin/trips` có chuyến chở hàng `2` chặng có báo sai km `pending` và xe đang có tọa độ GPS với tốc độ `35.5 km/h`
- **THEN** bảng hiển thị đầy đủ `Giờ gửi lệnh`, `BSX`, badge màu `Trạng thái`, `Điểm đi`, `Điểm đến`, badge `Đảo lái = Có`, tổng `KM`, badge `Báo sai Km` và `35.5 km/h`

#### Scenario: Chuyến đã hoàn thành không hiển thị tốc độ GPS thời gian thực
- **WHEN** điều phối viên xem dòng chuyến có trạng thái `completed`
- **THEN** cột `Tốc độ` và `Vị trí GPS` hiển thị `—` thay vì dữ liệu GPS thời gian thực hiện tại của xe
