# Spec Delta

## ADDED Requirements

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
