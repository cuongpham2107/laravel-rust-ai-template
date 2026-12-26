# Design

## Context

Xem `proposal.md`. Halogen đánh giá `.visible_with(|record| ...)` trên từng dòng bảng khi serialize action của bản ghi. Cần đảm bảo các quan hệ dùng trong `visible_with` (`Order::trip`, `Trip::km_reports`, `Trip::checkpoints` / ảnh) được eager-load trong `ResourceHooks::query` để predicate chạy đồng bộ không bị thiếu dữ liệu.

## Goals / Non-Goals

**Goals:**
- Toàn bộ record actions trên `OrderResource`, `TripResource`, `DriverShiftResource`, `VehicleMaintenanceJobResource` có `.visible_with(...)` khớp chính xác `tms-asgt`.
- Không tạo xung đột với các rule quyền trong `authorize(...)` (Halogen kiểm tra cả `visible_with` lẫn `authorize`).

**Non-Goals:**
- Không đổi logic nghiệp vụ xử lý bên trong `handle(...)` của các action.

## Rust interface

```rust
// Predicate hiển thị dùng trong ActionDefinition::visible_with của từng resource.
fn can_reassign_transport(trip: &Trip) -> bool;
fn can_reassign_driver(trip: &Trip) -> bool;
fn can_swap_driver(trip: &Trip) -> bool;
fn can_cancel_trip(trip: &Trip) -> bool;
fn can_create_return_order(order: &Order) -> bool;
```

## Risks / Trade-offs

- [Test cũ `creating_return_order_reverses_pickup_and_delivery_stops` có thể đang gọi `CreateReturnTripAction` trên đơn chưa `Completed`] → Kiểm tra và cập nhật fixture test (đặt chuyến sang `Completed` trước khi gọi action `CreateReturnTripAction`) để test phản ánh đúng nghiệp vụ thật.
