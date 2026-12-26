# Proposal

## Why

Trong `tms-asgt`, các Resource vận hành phụ trợ và danh mục/bảng giá (`DriverShifts`, `OvertimeRegistrations`, `VehicleMaintenanceJobs`, `ActivityLogs`, `Areas`, `Zones`, `Locations`, `Customers`, `Vehicles`, `VehicleDocuments`, `Drivers`, `StaffAccounts`, `Roles`, `FreightRates`, `WaitingFeeRates`, `FeeTypes`, `FeeRates`, `RouteTravelTimes`) đều có đầy đủ form theo đúng bố cục phân nhóm, modal tạo/sửa nhanh, bộ lọc nhiều tiêu chí, trang/modal chi tiết `Infolist`, tải file mẫu Excel và trang lịch ca trực (`CalendarDriverShifts`).

Hiện tại trong bản Halogen Rust, hầu hết các Resource này đều đang trống bộ lọc (`filters = []`), thiếu `Infolist`, thiếu các trường form/cột quan trọng (hình dạng geofence, thông số tải/khối/cửa/km đầu kỳ của xe, chứng chỉ/bằng lái tài xế, chi tiết diff nhật ký hoạt động), thiếu trang lịch ca trực và thiếu nút tải file mẫu/xuất Excel xe.

## What Changes

- Hoàn thiện 4 Resource vận hành & theo dõi (`DriverShifts` + trang lịch `CalendarDriverShifts` & `DriverShiftInfolist` + `ListFilterDriverShifts`, `OvertimeRegistrations` + bộ lọc & nút duyệt/từ chối modal, `VehicleMaintenanceJobs` + đủ 12 trường form/`Infolist`/bộ lọc/modal hoàn thành 6 trường, `ActivityLogs` + 6 bộ lọc & modal xem chi tiết diff/timeline đối tượng).
- Hoàn thiện 14 Resource danh mục, nhân sự & bảng giá (`Areas`, `Zones`, `Locations` có đủ cấu hình geofence & map picker + tab khu vực, `Customers` có `CustomerInfolist` & `% điều chỉnh dầu`, `Vehicles` có đủ trường kỹ thuật/lái chẵn-lẻ + xuất Excel + bộ lọc trạng thái/loại/trạm, `VehicleDocuments` có `Infolist` + tải file mẫu + bộ lọc, `Drivers` & `StaffAccounts` có `ListFilterUsers` gồm lọc chứng chỉ sắp hết hạn + đổi mật khẩu/khóa nhanh, và đầy đủ bộ lọc + modal form cho 5 Resource bảng giá/định mức).

## Capabilities

### New Capabilities
- `ops-resources-parity-ui`: Hoàn thiện 1-to-1 các biểu mẫu, modal, bộ lọc, `Infolist` và trang lịch ca trực (`CalendarDriverShifts`) cho `DriverShifts`, `OvertimeRegistrations`, `VehicleMaintenanceJobs` và `ActivityLogs`.
- `master-pricing-parity-ui`: Hoàn thiện 1-to-1 các biểu mẫu, modal, bộ lọc, `Infolist`, cấu hình geofence/bản đồ, xuất Excel và tải file mẫu cho 14 Resource danh mục, nhân sự và bảng giá/định mức.

### Modified Capabilities

## Impact

- `src/admin/resources/*.rs` (18 file Resource)
- `src/admin/pages/` (`driver_shift_calendar.rs`) và `resources/js/pages/Admin/DriverShiftCalendar.tsx`
- `resources/js/components/LocationMapPicker.tsx`
- `tests/ops_resources_parity.rs`, `tests/master_pricing_parity.rs`, `tests/admin_ops_master_parity.e2e.ts`
