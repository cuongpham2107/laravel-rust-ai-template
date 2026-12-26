# master-pricing-parity-ui Specification

## Purpose

Đảm bảo 14 Resource danh mục, nhân sự và bảng giá/định mức (`Areas`, `Zones`, `Locations`, `Customers`, `Vehicles`, `VehicleDocuments`, `Drivers`, `StaffAccounts`, `Roles`, `FreightRates`, `WaitingFeeRates`, `FeeTypes`, `FeeRates`, `RouteTravelTimes`) có đầy đủ biểu mẫu, modal, bộ lọc, `Infolist`, cấu hình geofence/bản đồ, tải file mẫu và xuất Excel như `tms-asgt`.

## Requirements

### Requirement: Biểu mẫu, Infolist, bộ lọc và hành động đầy đủ cho danh mục địa điểm, khách hàng, xe và giấy tờ xe
Hệ thống SHALL bổ sung đầy đủ form, modal, bộ lọc và `Infolist` theo `tms-asgt` cho 6 Resource danh mục: `Areas`/`Zones` (màu, thứ tự, đếm liên kết), `Locations` (geofence tròn/vuông/chữ nhật, bản đồ chọn tọa độ, tab khu vực), `Customers` (`CustomerInfolist`, `% điều chỉnh giá dầu`), `Vehicles` (tải trọng/số khối/lái chẵn-lẻ, xuất Excel, 3 bộ lọc) và `VehicleDocuments` (`Infolist`, tải file mẫu, Import Excel, lọc hết hạn).

#### Scenario: Tạo địa điểm có cấu hình geofence hình chữ nhật và lọc theo tab khu vực
- **WHEN** quản trị viên tạo địa điểm loại kho chọn hình dạng geofence `Chữ nhật` với chiều rộng `120` m, chiều dài `80` m, gắn khu vực `NBA` rồi lọc bảng theo tab `NBA`
- **THEN** địa điểm được lưu với đầy đủ kích thước geofence và xuất hiện đúng trong tab `NBA`

#### Scenario: Tải file mẫu giấy tờ xe và xuất Excel danh sách xe
- **WHEN** người dùng có quyền bấm `Tải file mẫu` trên `VehicleDocuments` và bấm `Xuất Excel` trên `Vehicles`
- **THEN** cả hai yêu cầu trả về tệp `.xlsx` hợp lệ có dòng tiêu đề khớp quy chuẩn nhập/xuất

#### Scenario: Nhân viên không có quyền quản lý danh mục không thể xóa hoặc xuất dữ liệu bị chặn
- **WHEN** nhân viên chỉ có quyền xem gửi yêu cầu xóa khách hàng hoặc xóa xe
- **THEN** hệ thống từ chối với mã `403`

### Requirement: Bộ lọc chứng chỉ nhân sự và bộ lọc đầy đủ cho 5 Resource bảng giá/định mức
Hệ thống SHALL bổ sung bộ lọc `ListFilterUsers` (vai trò, điểm trực, trạng thái, chứng chỉ sắp hết hạn) cùng hành động đổi mật khẩu và khóa/mở khóa nhanh trên `Drivers`/`StaffAccounts`, đồng thời bổ sung đầy đủ bộ lọc bảng, modal tạo/sửa và nút tải file mẫu Excel trên 5 Resource `FreightRates`, `WaitingFeeRates`, `FeeTypes`, `FeeRates`, `RouteTravelTimes`.

#### Scenario: Lọc lái xe theo chứng chỉ sắp hết hạn lúc 01:00 đầu tháng giờ Việt Nam
- **WHEN** quản lý đội xe mở `Drivers` lúc `2026-12-01 01:00+07:00` và chọn bộ lọc chứng chỉ `Sắp hết hạn` (trong `30` ngày)
- **THEN** danh sách chỉ hiển thị các lái xe có hạn GPLX, ANHK hoặc HNH nằm trong khoảng `30` ngày tính theo ngày `2026-12-01` giờ Việt Nam

#### Scenario: Lọc bảng giá cước theo khách hàng, phương thức và trạng thái đang áp dụng
- **WHEN** nhân viên cước mở `FreightRates`, chọn khách hàng `KH01` và phương thức `Theo chuyến`
- **THEN** bảng chỉ hiển thị các bảng giá khớp đồng thời khách hàng `KH01` và phương thức `Theo chuyến`
