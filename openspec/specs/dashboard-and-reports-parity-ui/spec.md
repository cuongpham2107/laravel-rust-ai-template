# dashboard-and-reports-parity-ui Specification

## Purpose

Đảm bảo Trang tổng quan (`AdminDashboard`) có đầy đủ bộ lọc kỳ và các widget KPI/biểu đồ vận hành & cước theo `tms-asgt`, đồng thời 5 trang báo cáo và trang `GoogleMapTracking` có đủ các modal hành động và thẻ tổng quan như bản FilamentPHP cũ.

## Requirements

### Requirement: Trang tổng quan có bộ lọc kỳ và đầy đủ widget vận hành cùng cước phân quyền chặt
Hệ thống SHALL bổ sung bộ lọc kỳ theo giờ Việt Nam (`tháng này`, `tháng trước`, `quý này`, `năm nay`, `tùy chọn`) trên `AdminDashboard` và hiển thị đủ 13 widget vận hành cùng 4 widget cước (`BillingOverviewStatsWidget`, `ExternalRevenueChartWidget`, `VehicleKmOverCostTrendChartWidget`, `TopCustomerBillingWidget`) theo `Dashboard.php` của `tms-asgt`.

#### Scenario: Đổi bộ lọc kỳ lúc 01:00 đầu tháng giờ Việt Nam cập nhật số liệu đồng bộ
- **WHEN** quản trị viên mở `/admin` lúc `2026-12-01 01:00+07:00` rồi chuyển kỳ lọc giữa `Tháng này` (`12/2026`) và `Tháng trước` (`11/2026`)
- **THEN** các widget KPI và biểu đồ tính đúng ranh giới tháng theo `Asia/Ho_Chi_Minh` và đổi số liệu tương ứng với kỳ đã chọn

#### Scenario: Vai trò không có quyền Cước vận chuyển không thấy 4 widget doanh thu/cước
- **WHEN** điều phối viên không có quyền `Cước vận chuyển` tải `/admin`
- **THEN** toàn bộ `4` widget cước (`BillingOverviewStatsWidget`, `ExternalRevenueChartWidget`, `VehicleKmOverCostTrendChartWidget`, `TopCustomerBillingWidget`) đều bị ẩn khỏi phản hồi

### Requirement: Đầy đủ modal và thẻ tổng quan trên 5 trang báo cáo và GoogleMapTracking
Hệ thống SHALL bổ sung các tương tác còn thiếu theo `tms-asgt`: modal xem dòng thời gian chuyến (`openTripTimeline`) trên `DriverMonthlyKmReport`, modal sửa định mức (`editKmLimitAction`) và nhập km đầu kỳ (`importStartKmAction`) trên `VehicleKmCycleReport`, hàng thẻ tổng hợp `DriverDutySummaryWidget` trên `DriverDutyReport`, cùng hàng thẻ `GoogleMapStatsOverview` và bộ lọc danh sách xe trên `GoogleMapTracking`.

#### Scenario: Sửa định mức km kỳ và xem timeline chuyến ngay trong modal báo cáo
- **WHEN** quản lý mở `/admin/vehicle-km-cycle-reports`, bấm `Sửa định mức` đổi giới hạn từ `4000` km sang `4500` km, và mở `/admin/driver-monthly-km-reports` bấm vào một chuyến để mở modal dòng thời gian
- **THEN** định mức kỳ được cập nhật và tính lại tiền vượt định mức ngay lập tức, đồng thời modal timeline hiển thị đủ các mốc và số km của chuyến

#### Scenario: GoogleMapTracking hiển thị thẻ tổng quan chính xác trạng thái đội xe
- **WHEN** hệ thống có `1` xe đang chạy GPS mới và `1` xe có tín hiệu GPS cũ `25` phút, điều phối mở `/admin/google-map-tracking`
- **THEN** `GoogleMapStatsOverview` hiển thị đúng `1` xe đang chạy và `1` xe mất tín hiệu GPS (`> 15` phút)

#### Scenario: Người không có quyền không được sửa định mức km kỳ hoặc mở bản đồ trực tiếp
- **WHEN** tài khoản không có quyền tương ứng gửi yêu cầu `editKmLimitAction` hoặc mở `/admin/google-map-tracking`
- **THEN** hệ thống trả về mã `403`

### Requirement: Dashboard hiển thị đúng tổng cước từ trip_charges và chỉ số đội xe công ty, tài xế trong ca
Các widget trên `/admin` SHALL tính tổng doanh thu cước trong kỳ từ `trip_charges.total` (không chỉ `trip_settlements`), hiển thị số đơn thiếu giá/tải trọng, số đơn chưa khoá và đã khoá bảng kê, biểu đồ so sánh cước hàng ngoài theo tháng, cùng chỉ số `Xe công ty sẵn sàng` (`X / Y`) và `Tài xế trong ca` (`X / Y`).

#### Scenario: Dashboard hiển thị tổng cước hàng ngoài khi có bản ghi trip_charges chưa chốt bảng kê
- **WHEN** kỳ báo cáo tháng hiện tại có `2` chuyến hàng ngoài trong `trip_charges` với tổng tiền `3.500.000` và `0` phiếu `trip_settlements`
- **THEN** widget `BillingOverviewStatsWidget` hiển thị tổng cước `3.500.000 đ` và `2` chuyến chưa khoá bảng kê, không hiển thị `0`

#### Scenario: Lọc kỳ tháng hiện tại vào 01:00 giờ Việt Nam ngày mùng 1 đầu tháng
- **WHEN** người dùng mở `/admin` lúc `01:00` ngày `01/12/2026` giờ Việt Nam (`18:00` UTC ngày `30/11/2026`)
- **THEN** hệ thống tính mốc đầu tháng theo `Asia/Ho_Chi_Minh` (`01/12/2026 00:00+07`) và chỉ cộng các bản ghi từ thời điểm đó

### Requirement: Bản đồ giám sát phương tiện dùng Leaflet hiển thị ngay và lọc mặc định đội xe công ty
Trang `/admin/google-map-tracking` SHALL hiển thị bản đồ tương tác bằng **Leaflet** (tile Google Maps / OpenStreetMap không cần API key, được phép qua CSP `img-src`), lọc mặc định theo xe công ty (`ownership = 'company'`) với tùy chọn chuyển xem xe thuê ngoài, hiển thị `5` thẻ thống kê (`Tổng phương tiện`, `Đang chạy`, `Sẵn sàng`, `Bảo dưỡng / SC`, `Tắt máy / Tạm dừng`), danh sách xe có checkbox, badge trạng thái màu, SĐT lái xe, mã chuyến và chú giải lộ trình.

#### Scenario: Mở bản đồ theo dõi khi không cấu hình GOOGLE_MAPS_API_KEY
- **WHEN** điều phối viên mở `/admin/google-map-tracking` với `GOOGLE_MAPS_API_KEY` rỗng khi hệ thống có `74` xe công ty (`39` đang chạy, `35` sẵn sàng) và `861` xe thuê ngoài
- **THEN** trang hiển thị khung bản đồ Leaflet tương tác kèm marker xe theo màu trạng thái và `5` thẻ thống kê tổng `74` xe công ty (`39` đang chạy, `35` sẵn sàng), không hiển thị lỗi thiếu khóa Google Maps

#### Scenario: Tài khoản không có quyền xem bản đồ bị từ chối
- **WHEN** tài khoản `Nhân viên thanh toán` không có quyền `View:GoogleMapTracking` truy cập `/admin/google-map-tracking`
- **THEN** hệ thống từ chối truy cập với mã `403`

### Requirement: Biểu đồ 6-KPI vận hành theo khung ca 08:00–08:00+ giờ Việt Nam
`OperationsKpiTrendChartWidget` SHALL tính đúng `6` chỉ số theo khung ca `08:00–08:00+` (`Asia/Ho_Chi_Minh`, neo theo mốc `Started`): giờ/chuyến HHHK, chuyến xe thuê/ngày, tấn/chuyến HHHK (`kg ÷ chuyến có cân ÷ 1.000`), đơn hàng ngoài/ngày, km/chuyến xe công ty (gồm km xe rỗng) và tổng sản lượng HHHK trăm tấn (`kg ÷ 100.000`).

#### Scenario: Chuyến HHHK bắt đầu lúc 07:30 sáng giờ Việt Nam thuộc ca ngày hôm trước
- **WHEN** có `1` chuyến HHHK nặng `10.000` kg bắt đầu lúc `07:30` ngày `15/12/2026` giờ Việt Nam
- **THEN** chuyến được gộp vào bucket ngày `14/12/2026`, tấn/chuyến bằng `10.0` và tổng sản lượng HHHK bằng `0.1` trăm tấn

### Requirement: Xu hướng loại đơn, sản lượng HHHK và chi phí vượt KM 3/6/12 tháng
Dashboard SHALL đổi `OrderTypeChartWidget` thành xu hướng theo kỳ (`HHHK` vs `Hàng ngoài`), tính `CargoVolumeChartWidget` theo tấn HHHK, và hiển thị `VehicleKmOverCostTrendChartWidget` theo cửa sổ `3`/`6`/`12` tháng (`T{m} (tạm tính)` cho kỳ mở, `null` khi chưa có chu kỳ).

#### Scenario: Tháng chưa có chu kỳ KM hiển thị giá trị rỗng thay vì 0
- **WHEN** mở biểu đồ chi phí vượt KM `6` tháng trong đó tháng đầu tiên chưa có bản ghi `VehicleKmCycle`
- **THEN** điểm dữ liệu tháng đó là `null` và tháng đang mở mang nhãn `(tạm tính)`
