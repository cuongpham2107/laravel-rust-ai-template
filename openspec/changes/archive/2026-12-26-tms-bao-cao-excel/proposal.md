# Proposal

## Why

Hệ thống TMS cần các báo cáo tổng hợp km theo lái xe, theo xe, công cụ rà lỗi nhập km, cùng 5 luồng xuất Excel và 6 luồng nhập Excel mà kế toán và điều hành đang dùng hàng ngày. Đây là phần báo cáo và nhập/xuất dữ liệu của **giai đoạn 6** (kèm các importer từ giai đoạn 1, 2, 4) trong mục 7.3 của [tài liệu thiết kế](../../../docs/thiet-ke-database.md).

## What Changes

- **Báo cáo km và rà lỗi km:** báo cáo km tháng theo lái xe (cộng từ `trip_legs`, không trùng khi đảo lái), báo cáo km theo xe (tính cả chuyến hủy để khớp báo cáo lái xe theo mục 3.9) và công cụ rà lỗi km (`> 600 km/chuyến`, khe hở `> 100 km`, tốc độ `> 110 km/h`).
- **Năm luồng xuất Excel:** tổng hợp chuyến (gồm chạy lô nền cho dữ liệu lớn), báo cáo km tháng lái xe, bảng công tháng, và bộ xuất bảng đơn giản dùng chung.
- **Sáu luồng nhập Excel:** giấy tờ xe, cân kiện đơn hàng (PCS/GW), chuyến đã hoàn thành bổ sung, km đầu kỳ kế toán chốt (tính lại kỳ trước), bảng giá cước và định mức tuyến (tự xếp job tính lại cước/giờ chờ sau commit).

**Chưa làm trong thay đổi này:**

- Xuất bảng kê cước theo mẫu từng khách (`tms-chot-cuoc`).
- Giao diện tải lên/tải xuống, thông báo hoàn tất xuất file (`tms-phu-tro`) và phân quyền HTTP.

## Capabilities

### New Capabilities

- `km-reports-and-audit`: báo cáo km tháng theo lái xe, theo xe và công cụ rà lỗi nhập km.
- `excel-exports`: năm luồng xuất file `.xlsx` (tổng hợp chuyến theo lô nền, km tháng lái xe, bảng công tháng, bảng đơn giản).
- `excel-imports`: sáu luồng nhập file `.xlsx` kèm kiểm tra hợp lệ từng dòng và kích hoạt tính lại sau commit.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** `src/services/reports/` (`driver_km.rs`, `vehicle_km.rs`, `km_audit.rs`), `src/services/exports/` (`trips.rs`, `driver_km.rs`, `timesheet.rs`, `simple_table.rs`), `src/services/imports/` (`documents.rs`, `order_packages.rs`, `completed_trips.rs`, `cycle_start_km.rs`, `freight_rates.rs`, `route_travel_times.rs`), `src/jobs/exports.rs`, và ba file test.
- **Database:** không đổi bảng, cột hay ràng buộc nào.
- **Thư viện:** thêm crate `calamine` vào `Cargo.toml` để đọc `.xlsx` (dùng lại `rust_xlsxwriter` từ `tms-chot-cuoc` để ghi `.xlsx`).
- **Phải làm trước:** `tms-tinh-km`, `tms-tinh-cuoc` và `tms-gps-ky-km`.
