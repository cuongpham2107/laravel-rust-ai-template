# Spec Delta

## ADDED Requirements

### Requirement: Bố cục 5 tab kiểm soát tình trạng xe, gom nhóm địa điểm và màu trạng thái tại /admin/vehicle-dispatch-board
Trang `/admin/vehicle-dispatch-board` SHALL hiển thị `5` tab (`Kiểm soát tình trạng xe`, `Xe thuê`, `Tổng hợp ca trực lái xe`, `Kế hoạch`, `Kế hoạch BDSC` kèm badge đếm), lọc mặc định xe công ty ở tab đầu tiên và gom nhóm theo ga/địa điểm, tô màu nguyên ô cột `TRẠNG THÁI`, hiển thị `BSX` (kèm tải trọng/số cửa), `LÁI XE` (kèm badge ga), `TRỰC (X)`, `TỔNG THỜI GIAN`, `XE CHỜ`, `ĐIỂM ĐI`, `ĐIỂM ĐẾN`, `KHÁCH HÀNG`, `LOẠI ĐƠN` và bộ đếm tự làm mới `30` giây.

#### Scenario: Mở tab Kiểm soát tình trạng xe với xe công ty đang chạy và xe thuê ngoài
- **WHEN** điều phối viên mở `/admin/vehicle-dispatch-board` khi có `2` xe công ty tại ga `Nội Bài (NB)` (1 xe đang `Đi giao hàng`, 1 xe `Đến giao hàng`) và `5` xe thuê ngoài
- **THEN** tab `Kiểm soát tình trạng xe` gom nhóm `2` xe công ty dưới `Nội Bài (NB)` với ô trạng thái tô màu tương ứng, không trộn `5` xe thuê ngoài vào tab này; `5` xe thuê ngoài hiển thị tại tab `Xe thuê`

#### Scenario: Tài khoản không có quyền điều phối bị từ chối
- **WHEN** tài khoản lái xe gửi yêu cầu tới `/admin/vehicle-dispatch-board`
- **THEN** hệ thống từ chối truy cập với mã `403`
