# Proposal

## Why

Lịch sử phản hồi thực tế từ kế toán trên `tms-asgt` (`bc1f1c92`, `5855ee57`, `6fb26ac6`, `4289c36a`, `d5ae1f43`, `4a8fa0d7`, `afca932c`, `04944634`, `1953aebd`, `c4f003c8`, `4fd8e608`, `033fde85`, `f1b686c2`, `444f0ab3`, `9597fe86`, `79492126`, `b0e2925b`, `9d3dfac3`) chứa nhiều quy tắc tính phí chờ, phụ phí tự động, mẫu bảng kê Excel và thao tác hàng loạt trên Bảng kê cước chưa được chuyển đầy đủ sang bản Rust.

## What Changes

- **Tính cước & phí chờ (`src/actions/charges.rs`, `src/admin/resources/route_travel_times.rs`)**:
  - Quy đổi trọng lượng tính cước của đơn theo khoảng cân (`ByWeightRange`, kg → tấn) sang bậc tải trọng xe (`<2T → 2.5T`, `<3T → 3.5T`, `<4T → 5.0T`, `4..=7T → 8.0T`) khi tra `WaitingFeeRate`.
  - Chặn tràn `decimal(5,2)` bằng `sanitize_chargeable_tonnage` (`0..=999.99`).
  - Bỏ qua phụ phí tự động nếu kế toán đã nhập thủ công một khoản phí có cùng `FeeType.code` trên chuyến.
  - Dispatch `RecalculateWaitingAfterBenchmarkChange` cả khi xoá `RouteTravelTime` (`delete_record`).
- **Mẫu bảng kê & xuất Excel (`src/services/billing_statement.rs`, `src/services/exports/trips.rs`)**:
  - Thêm cột `Mã đơn hàng` (`OrderCode`) trên mọi mẫu bảng kê hàng ngoài.
  - Bổ sung mẫu bảng kê `SDS_HCM` (có cột chi phí bốc xếp `fee:loading_unloading`).
  - Hỗ trợ bố cục bảng kê nhiều dòng theo từng điểm giao (per-drop layout).
  - Bổ sung thời gian di chuyển/vào kho vào tổng chờ lái xe và hoàn thiện sheet Excel Đơn hàng ngoài (ngày phát sinh = ngày đóng hàng, cột TG di chuyển bình quân + TG vào kho, giờ ASG theo giờ địa phương).
- **Thao tác hàng loạt & UX Bảng kê (`/admin/trip-statistics`)**:
  - Thêm thao tác đổi khu vực hàng loạt và đổi khách hàng hàng loạt (cập nhật từng đơn để ghi activity log, tự tính lại cước hàng ngoài cho khách mới, đánh dấu đơn thiếu bảng giá, bỏ qua chuyến đã chốt, kiểm tra quyền `Update:Order` + `Update:TripCharge`).
  - Bộ lọc khách hàng chỉ liệt kê khách hàng có chuyến trong phạm vi lọc.
  - Trong modal thêm/sửa bảng giá cước trên Bảng kê, tự tải trước các bậc giá hiện có khi đổi tuyến/loại hàng/loại hình tính cước.
  - Hiển thị cột/badge `Loại hàng` (`GCR`/`DGR`) trên bảng chính và cho phép click bất kỳ vị trí nào trong ô STT để tick chọn dòng mà không làm nhảy vị trí cuộn bảng.

## Capabilities

### New Capabilities

### Modified Capabilities
- `waiting-fees`: Quy đổi bậc tải trọng xe khi tra phí chờ cho đơn theo khoảng cân, chặn tràn `chargeable_tonnage`, bỏ qua phụ phí tự động trùng mã phí thủ công và tính lại phí chờ khi xoá định mức thời gian di chuyển.
- `billing-statement-export`: Bổ sung cột `Mã đơn hàng`, mẫu `SDS_HCM` (kèm cột bốc xếp), bố cục theo từng điểm giao và sheet Excel Đơn hàng ngoài đầy đủ định mức di chuyển/vào kho.
- `trip-statistics-parity-ui`: Bổ sung đổi khu vực/khách hàng hàng loạt kèm tính lại cước, lọc khách hàng theo chuyến hiện có, tải sẵn bậc giá khi đổi tuyến trong modal giá, hiển thị `Loại hàng` và chọn dòng qua toàn ô STT.

## Impact

- Backend: `src/actions/charges.rs`, `src/admin/resources/route_travel_times.rs`, `src/services/billing_statement.rs`, `src/services/exports/trips.rs`, `src/admin/pages/trip_statistics.rs`.
- Frontend: `resources/js/pages/Admin/TripStatistics.tsx`.
- Tests: `tests/trip_pricing.rs`, `tests/billing_statement_export.rs`, `tests/trip_statistics_parity.rs`.
- Không thay đổi schema DB.
