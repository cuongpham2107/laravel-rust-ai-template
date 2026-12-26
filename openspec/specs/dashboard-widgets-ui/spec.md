# dashboard-widgets-ui Specification

## Purpose

Quy định bảng điều hành tổng quan (`Dashboard`) cùng các widget KPI và biểu đồ, đảm bảo số liệu khớp múi giờ Việt Nam, đọc từ nguồn duy nhất và ẩn các widget tài chính với người không có quyền xem Cước.

## Requirements

### Requirement: Dashboard hiển thị đúng số liệu theo múi giờ Việt Nam và phân quyền widget
Trang `Dashboard` SHALL nạp các nhóm widget: thống kê vận hành, cảnh báo giấy tờ sắp hết hạn, cảnh báo việc điều phối cần xử lý, biểu đồ xu hướng chuyến/km/giờ chạy/loại hàng/xe thuê ngoài/vượt km, và nhóm thống kê doanh thu/cước (`BillingOverviewStatsWidget`, `ExternalRevenueChartWidget`, `TopCustomerBillingWidget`). Mọi mốc "Hôm nay" và "Tháng này" MUST tính theo `Asia/Ho_Chi_Minh`. Nhóm widget tài chính MUST chỉ hiển thị cho vai trò có quyền xem nhóm `Cước vận chuyển`.

#### Scenario: Dashboard tính đúng "Tháng này" lúc 01:00 sáng ngày mùng 1 giờ Việt Nam
- **GIVEN** lúc `2026-12-01T01:00:00+07:00` có 1 chuyến hoàn thành lúc `00:30` ngày 01/12 dài 50 km và 10 chuyến tháng 11
- **WHEN** `super_admin` mở trang `/admin`
- **THEN** thẻ thống kê vận hành tháng 12 đếm đúng 1 chuyến và 50 km, không cộng 10 chuyến tháng 11

#### Scenario: Nhân viên không có quyền xem Cước không thấy widget doanh thu
- **GIVEN** tài khoản không có quyền xem nhóm `Cước vận chuyển`
- **WHEN** mở trang `/admin`
- **THEN** trang trả 200 kèm các widget vận hành nhưng không chứa dữ liệu doanh thu hay top khách hàng
