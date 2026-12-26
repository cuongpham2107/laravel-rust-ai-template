# Spec Delta

## ADDED Requirements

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
