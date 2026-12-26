# Design

## Context

Xem `proposal.md`. Kết quả chụp ảnh đối chiếu `tms-asgt` (`:8001`) vs `laravel-rust-demo` (`:8000`) chỉ ra các thiếu sót tập trung ở `src/admin/resources/orders.rs`, `src/admin/resources/trips.rs` và cấu hình mục dashboard trong `src/admin/mod.rs`.

## Goals / Non-Goals

**Goals:**
- Gom 4 KPI đơn hàng thành 1 `StatsOverviewWidget` (`OrderStatsOverviewWidget`) hiển thị 1 hàng ngang 4 thẻ.
- Eager-load đủ quan hệ (`trip.vehicle`, `trip.driver.user`, `stops.location`, `vehicle.position`, `legs`, `km_reports`, `order.stops.location`) để không phát sinh N+1 query.
- Bỏ mục `Tổng quan` trùng ở đầu sidebar bằng cách để `AdminDashboard` tự đăng ký navigation (`SHOULD_REGISTER_NAVIGATION = true`, `navigation_group = Overview`, `navigation_label = "Bảng điều hành Vận tải"`, `navigation_sort = 0`) và bỏ `panel.navigation_item("Bảng điều hành Vận tải")` trùng lặp.

**Non-Goals:**
- Không thay đổi schema DB hay logic service nghiệp vụ.

## Rust interface

```rust
// Widget ngang 4 thẻ KPI (Tổng đơn, Chờ điều phối, Đang vận chuyển, Hoàn thành) trên /admin/orders.
#[derive(Widget)]
pub struct OrderStatsOverviewWidget;

// Ánh xạ màu badge theo trạng thái đơn hàng và trạng thái chuyến xe.
fn order_status_color(status: OrderStatus) -> Color;
fn trip_status_color(status: TripStatus) -> Color;
```

## Risks / Trade-offs

- [Eager-load nhiều quan hệ trên bảng 7.900 dòng] → Halogen phân trang SQL theo trang (mặc định 10/25 dòng/trang) nên eager-load chỉ chạy trên các bản ghi của trang hiện tại, giữ tốc độ phản hồi dưới 100ms.
