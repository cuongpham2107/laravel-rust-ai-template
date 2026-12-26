# Proposal

## Why

Sau khi có khung Panel Halogen và phân quyền (`tms-auth-rbac`), người quản lý và kế toán cần giao diện để khai báo toàn bộ danh mục vận tải và bảng giá (khu vực, vùng, địa điểm, khách hàng, xe, lái xe, giấy tờ, bảng giá cước, phí chờ, phí khác và định mức tuyến) thay cho các Filament Resource cũ.

## What Changes

- **7 Halogen Resources nhóm Danh mục (`Quản lý`):** Khu vực (`Area`), Vùng (`Zone`, thay `BillingZone`), Địa điểm (`Location`, gồm cấu hình geofence và địa chỉ bảng kê), Khách hàng (`Customer` + địa điểm mặc định), Xe (`Vehicle` + chủ xe `VehicleOwner`), Giấy tờ xe/lái xe (`Document` + nút Import Excel), Hồ sơ lái xe (`Driver`/`User` + phân công ca chẵn/lẻ).
- **5 Halogen Resources nhóm Bảng giá (`Cước vận chuyển`):** Bảng giá cước (`FreightRate` + các dòng bậc `tiers` trong một giao dịch + Import Excel), Bảng phí chờ (`WaitingFeeRate` + `tiers`), Danh mục loại phí (`FeeType`), Đơn giá phí khác (`FeeRate` + nhiều nơi áp dụng `places` tách riêng theo mục 3.5), Định mức thời gian di chuyển (`RouteTravelTime` + Import Excel).
- **Tự động xếp job tính lại sau khi sửa giá/định mức** (bỏ hoàn toàn observer cũ) và hiện thông báo lỗi tiếng Việt rõ ràng khi DB từ chối trùng ngày hiệu lực, trùng khoảng tấn hay xóa bản ghi đang được dùng.

**Chưa làm trong thay đổi này:**

- Màn hình điều phối đơn, chuyến, ca, tăng ca và bảo dưỡng (`tms-ui-dieu-phoi-van-hanh`).
- Màn hình chốt cước và bảng kê (`tms-ui-cuoc-chot-bang-ke`).

## Capabilities

### New Capabilities

- `master-data-resources`: 7 Halogen Resources quản lý danh mục vận tải, phân quyền theo Policy và nhập Excel giấy tờ xe.
- `pricing-and-benchmark-resources`: 5 Halogen Resources quản lý bảng giá cước, phí chờ, phí khác và định mức tuyến kèm lưu cha-con nguyên tử và xếp job tính lại.

### Modified Capabilities

Không có. Các đặc tả chính trong `openspec/specs/` giữ nguyên.

## Impact

- **Code mới:** 12 Halogen Resource trong `src/admin/resources/`, hai file test HTTP/Feature Rust và test trình duyệt `tests/admin_master_pricing.e2e.ts`.
- **Database:** không đổi.
- **Thư viện:** không thêm.
- **Phải làm trước:** `tms-auth-rbac`, `tms-tinh-cuoc` và `tms-bao-cao-excel`.
