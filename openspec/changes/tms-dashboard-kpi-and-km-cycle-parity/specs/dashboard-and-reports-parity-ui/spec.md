# Spec Delta

## ADDED Requirements

### Requirement: Biểu đồ 6-KPI vận hành theo khung ca 08:00–08:00+ giờ Việt Nam
`OperationsKpiTrendChartWidget` SHALL tính đúng `6` chỉ số theo khung ca `08:00–08:00+` (`Asia/Ho_Chi_Minh`, neo theo mốc `Started`): giờ/chuyến HHHK, chuyến xe thuê/ngày, tấn/chuyến HHHK (`kg ÷ chuyến có cân ÷ 1.000`), đơn hàng ngoài/ngày, km/chuyến xe công ty (gồm km xe rỗng) và tổng sản lượng HHHK trăm tấn (`kg ÷ 100.000`).

#### Scenario: Chuyến HHHK bắt đầu lúc 07:30 sáng giờ Việt Nam thuộc ca ngày hôm trước
- **WHEN** có `1` chuyến HHHK nặng `10.000` kg bắt đầu lúc `07:30` ngày `15/12/2026` giờ Việt Nam
- **THEN** chuyến được gộp vào bucket ngày `14/12/2026`, tấn/chuyến bằng `10.0` và tổng sản lượng HHHK bằng `0.1` trăm tấn

### Requirement: Xu hướng loại đơn, sản lượng HHHK và chi phí vượt KM 3/6/12 tháng
Dashboard SHALL đổi `OrderTypeChartWidget` thành xu hướng theo kỳ (`HHHK` vs `Hàng ngoài`), tính `CargoVolumeChartWidget` theo tấn HHHK, và hiển thị `VehicleKmOverCostTrendChartWidget` theo cửa sổ `3`/`6`/`12` tháng (`T{m} (tạm tính)` cho kỳ mở, `null` khi chưa có chu kỳ).

#### Scenario: Tháng chưa có chu kỳ KM hiển thị giá trị rỗng thay vì 0
- **WHEN** mở biểu đồ chi phí vượt KM `6` tháng trong đó tháng đầu tiên chưa có bản ghi `VehicleKmCycle`
- **THEN** điểm dữ liệu tháng đó là `null` và tháng đang mở mang nhãn `(tạm tính)`
