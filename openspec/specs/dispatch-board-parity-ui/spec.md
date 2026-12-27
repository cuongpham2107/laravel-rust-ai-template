# dispatch-board-parity-ui Specification

## Purpose

Đảm bảo trang Kiểm soát điều phối (`VehicleDispatchBoard`) trên Halogen/React có đầy đủ hai bảng (Danh sách xe và Kế hoạch điều phối), bộ lọc nhiều chiều và toàn bộ 7 modal thao tác trực tiếp như `VehicleDispatchBoard.php` của `tms-asgt`.

## Requirements

### Requirement: Hiển thị song song bảng Danh sách xe và bảng Kế hoạch điều phối kèm bộ lọc đầy đủ
Hệ thống SHALL hiển thị trên `/admin/vehicle-dispatch-board` hai khu vực tương tác song song giống `tms-asgt`: bảng `Danh sách xe` (biển số, loại xe, đơn vị xe, lái xe hiện tại, trạng thái xe, chuyến đang chạy/chờ, vị trí GPS/tốc độ) và bảng `Kế hoạch điều phối` (đơn hàng chưa gán, đơn chờ gửi lệnh, kế hoạch BDSC chưa gán lái), kèm bộ lọc theo khu vực, trạng thái xe, loại xe, đơn vị xe (công ty/thuê ngoài) và ô tìm kiếm.

#### Scenario: Lọc xe sẵn sàng theo khu vực và đơn vị xe công ty
- **WHEN** điều phối mở `/admin/vehicle-dispatch-board`, chọn đơn vị xe `Công ty` và trạng thái `Sẵn sàng`
- **THEN** bảng Danh sách xe chỉ liệt kê các xe công ty không có chuyến đang chạy và bảng Kế hoạch vẫn giữ nguyên danh sách đơn chờ gán

#### Scenario: Tài khoản không có quyền điều phối bị chặn mở bảng Kiểm soát
- **WHEN** nhân viên không có quyền truy cập trang Kiểm soát mở `/admin/vehicle-dispatch-board`
- **THEN** hệ thống trả về mã `403`

### Requirement: Đầy đủ 7 modal thao tác trực tiếp ngay trên bảng Kiểm soát
Hệ thống SHALL cung cấp 7 modal thao tác trực tiếp ngay trên `VehicleDispatchBoard` mà không rời trang: xem & cập nhật chuyến của xe (`openTripModal`), xem vị trí GPS xe (`openGpsModal`), xem dòng thời gian chuyến (`openTimelineModal`), sửa chuyến & mốc (`openEditTripModal`), đảo lái (`openDriverSwapModal`), gán xe & lái xe cho kế hoạch (`openAssignTransport`), và tạo/sửa/gán lái chuyến BDSC (`openCreateBdscTrip`, `openEditBdscTrip`, `openAssignBdscDriver`).

#### Scenario: Mở modal GPS xe hiển thị tọa độ và cảnh báo tín hiệu cũ
- **WHEN** điều phối bấm nút GPS của xe có bản ghi tọa độ cách hiện tại `20` phút
- **THEN** modal GPS hiển thị tọa độ gần nhất, tốc độ và gắn nhãn cảnh báo tín hiệu GPS cũ (`> 15` phút)

#### Scenario: Gán xe cho đơn chờ và tạo chuyến BDSC ngay trong modal trên bảng Kiểm soát
- **WHEN** điều phối mở modal `Gán xe & lái` từ bảng Kế hoạch để gán và gửi lệnh cho một đơn nháp, rồi mở modal `Tạo chuyến BDSC` để lập kế hoạch bảo dưỡng cho xe khác
- **THEN** cả hai thao tác đều lưu vào DB qua `src/actions/*`, đóng modal và tự làm mới dữ liệu cả hai bảng

### Requirement: Bố cục 5 tab kiểm soát tình trạng xe, gom nhóm địa điểm và màu trạng thái tại /admin/vehicle-dispatch-board
Trang `/admin/vehicle-dispatch-board` SHALL hiển thị `5` tab (`Kiểm soát tình trạng xe`, `Xe thuê`, `Tổng hợp ca trực lái xe`, `Kế hoạch`, `Kế hoạch BDSC` kèm badge đếm), lọc mặc định xe công ty ở tab đầu tiên và gom nhóm theo ga/địa điểm, tô màu nguyên ô cột `TRẠNG THÁI`, hiển thị `BSX` (kèm tải trọng/số cửa), `LÁI XE` (kèm badge ga), `TRỰC (X)`, `TỔNG THỜI GIAN`, `XE CHỜ`, `ĐIỂM ĐI`, `ĐIỂM ĐẾN`, `KHÁCH HÀNG`, `LOẠI ĐƠN` và bộ đếm tự làm mới `30` giây.

#### Scenario: Mở tab Kiểm soát tình trạng xe với xe công ty đang chạy và xe thuê ngoài
- **WHEN** điều phối viên mở `/admin/vehicle-dispatch-board` khi có `2` xe công ty tại ga `Nội Bài (NB)` (1 xe đang `Đi giao hàng`, 1 xe `Đến giao hàng`) và `5` xe thuê ngoài
- **THEN** tab `Kiểm soát tình trạng xe` gom nhóm `2` xe công ty dưới `Nội Bài (NB)` với ô trạng thái tô màu tương ứng, không trộn `5` xe thuê ngoài vào tab này; `5` xe thuê ngoài hiển thị tại tab `Xe thuê`

#### Scenario: Tài khoản không có quyền điều phối bị từ chối
- **WHEN** tài khoản lái xe gửi yêu cầu tới `/admin/vehicle-dispatch-board`
- **THEN** hệ thống từ chối truy cập với mã `403`

### Requirement: Đồng bộ lái xe theo ca trực đang mở và giữ đơn Pending trên tab Kế hoạch
Trang `/admin/vehicle-dispatch-board` SHALL giữ các đơn có chuyến `Pending` (kể cả đã có `sent_at`) trên tab `Kế hoạch` cho đến khi bắt đầu chuyến, đồng thời xác định lái xe trên xe từ `DriverShift`/`ShiftVehicle` đang mở (gỡ lái xe và trả trạng thái xe về `Chờ chạy` khi ca kết thúc không còn chuyến, 1 lái xe trên 1 xe).

#### Scenario: Ca trực kết thúc khi xe không còn chuyến đang chạy
- **WHEN** ca trực của lái xe đã kết thúc (`ended_at IS NOT NULL`) và xe không có chuyến nào đang chạy
- **THEN** dòng xe trên tab kiểm soát không còn tên lái xe và trạng thái chuyển về `Chờ chạy`

#### Scenario: Đơn đã gửi lệnh nhưng lái xe chưa bắt đầu vẫn ở tab Kế hoạch
- **WHEN** đơn hàng đã gán xe và gửi lệnh (`TripStatus::Pending`, có `sent_at`)
- **THEN** đơn vẫn hiển thị trên tab `Kế hoạch` cho đến khi chuyến chuyển sang `Started`

### Requirement: Hoàn thiện sheet Xe thuê, ghim cột BSX và cột thời gian chờ trên bảng Điều phối
Trang `/admin/vehicle-dispatch-board` SHALL hiển thị tab `Xe thuê` mỗi chuyến một dòng (bỏ chuyến con, có ghi chú bàn giao, gom theo điểm đến/đi, hoàn thành cuối bảng, xếp theo `planned_loading_at`), ghim cột BSX, đặt badge ga cố định trước tên lái xe, thêm cột tổng thời gian từ `arrived_pickup`, cột chờ lái xe và ô tìm kiếm tab Ca trực.

#### Scenario: Sheet Xe thuê loại bỏ chuyến con và đẩy chuyến hoàn thành xuống cuối
- **WHEN** mở tab `Xe thuê` khi có chuyến hoàn thành và chuyến đang chạy kèm chuyến con
- **THEN** chuyến con không xuất hiện và các chuyến hoàn thành nằm ở cuối nhóm
