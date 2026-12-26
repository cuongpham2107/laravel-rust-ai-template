# pricing-and-benchmark-resources Specification

## Purpose

Quy định 5 Halogen Resources quản lý bảng giá cước, phí chờ, loại phí, đơn giá phí khác và định mức thời gian di chuyển, lưu bảng cha cùng dòng con trong một giao dịch và tự xếp job tính lại sau khi lưu.

## Requirements

### Requirement: Quản lý Bảng giá cước và Bảng phí chờ theo mô hình cha-con nguyên tử
`FreightRateResource` và `WaitingFeeRateResource` SHALL lưu bảng cha cùng toàn bộ `tiers` trong một giao dịch (tách nhiều loại xe chọn cùng giá thành từng dòng `tiers`, chuẩn hóa `rate_type = "Chuẩn"` → `""`). Sau khi lưu, hệ thống SHALL xếp `RecalculateCustomerCharges` sau commit. Trùng ngày hoặc trùng khoảng tấn MUST trả lỗi 422 rõ ràng trên form thay vì lỗi 500.

#### Scenario: Tạo bảng giá cước 10 tấn chọn 2 loại xe cùng giá và tự xếp job tính lại
- **GIVEN** tài khoản kế toán có quyền tạo bảng giá
- **WHEN** lưu bảng giá khách `ASG` (01/07/2026 – 31/12/2026) với mức 10 tấn = 2.645.000 đ chọn hai loại xe Cánh dơi và Xe lạnh
- **THEN** database lưu 1 dòng `freight_rates` và 2 dòng `freight_rate_tiers` tương ứng, đồng thời xếp 1 job `RecalculateCustomerCharges`

#### Scenario: Hai người lưu hai bảng giá trùng ngày hiệu lực cùng lúc
- **GIVEN** tuyến `NỘI BÀI → Núi Pháo` chưa có giá từ 01/07/2026
- **WHEN** hai kế toán bấm lưu hai bảng giá trùng ngày cùng lúc trên form
- **THEN** một bảng giá được lưu, người còn lại nhận lỗi validation trùng ngày hiệu lực (422) chứ không bị 500

#### Scenario: Nhân viên điều phối chỉ xem bảng giá không được sửa
- **GIVEN** tài khoản mang vai trò `Quản lý điều phối` (nhóm Cước mức `X` chỉ xem)
- **WHEN** mở danh sách bảng giá rồi gửi yêu cầu tạo hoặc sửa bảng giá
- **THEN** xem danh sách thành công (200) nhưng tạo/sửa bị từ chối (403)

### Requirement: Quản lý Loại phí, Đơn giá phí khác và Định mức tuyến
`FeeTypeResource` quản lý danh mục loại phí; `FeeRateResource` quản lý đơn giá (khách riêng hoặc dùng chung, cách tính, `auto_apply`, số tiền kể cả `0 đ` và danh sách nơi áp dụng `fee_rate_places`). `RouteTravelTimeResource` quản lý định mức di chuyển đi → đến, sau khi lưu hoặc Import Excel SHALL xếp 1 job `RecalculateWaitingAfterBenchmarkChange` sau commit.

#### Scenario: Tạo đơn giá phí bốc xếp 0 đồng riêng cho vùng NBA
- **WHEN** kế toán tạo dòng `FeeRate` cho phí bốc xếp số tiền `0 đ`, bật `auto_apply`, gắn nơi áp dụng vùng `NBA`
- **THEN** bản ghi `fee_rates` và `fee_rate_places` lưu thành công trong một giao dịch
