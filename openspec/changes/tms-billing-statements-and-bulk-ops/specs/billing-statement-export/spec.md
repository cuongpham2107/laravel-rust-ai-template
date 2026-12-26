# Spec Delta

## ADDED Requirements

### Requirement: Cột mã đơn hàng, mẫu bảng kê SDS_HCM, bố cục từng điểm giao và sheet đơn hàng ngoài
Dịch vụ xuất bảng kê và xuất chuyến SHALL:
1. Hiển thị cột `Mã đơn hàng` trên mọi mẫu bảng kê hàng ngoài.
2. Cung cấp mẫu bảng kê `SDS_HCM` kèm cột chi phí bốc xếp (`loading_unloading`).
3. Hỗ trợ xuất bố cục theo từng điểm giao (per-drop) cho chuyến đa điểm.
4. Xuất sheet Excel Đơn hàng ngoài với ngày phát sinh lấy theo ngày đóng hàng (`Asia/Ho_Chi_Minh`), bổ sung cột thời gian di chuyển bình quân và thời gian vào kho, đồng thời tính thời gian di chuyển/vào kho vào chi tiết chờ lái xe.

#### Scenario: Xuất bảng kê mẫu SDS_HCM có phí bốc xếp và mã đơn hàng
- **WHEN** kế toán xuất bảng kê khách hàng theo mẫu `SDS_HCM` cho chuyến có mã đơn `HN-1001` và phụ phí `loading_unloading = 300.000` VND
- **THEN** tệp Excel trả về có cột `Mã đơn hàng` chứa `HN-1001` và cột `Chi phí bốc xếp` chứa `300.000`
