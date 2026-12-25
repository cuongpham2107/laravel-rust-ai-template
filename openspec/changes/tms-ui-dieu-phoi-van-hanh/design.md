# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Các quy tắc nằm ở `dispatch-board-ui` và `operations-resources-ui`. App cũ dồn 2.773 dòng điều phối vào `VehicleDispatchBoard.php`; bản mới tách sạch phần hiển thị React + Halogen và phần nghiệp vụ nằm gọn trong `src/actions/`.

## Goals / Non-Goals

**Goals:**

- Chuyển trọn vẹn màn hình `VehicleDispatchBoard` sang Halogen Custom Page + React (`resources/js/pages/Admin/DispatchBoard.tsx`), giữ đầy đủ thao tác nhanh trong ngày mà không viết lại logic nghiệp vụ ở frontend.
- Bổ sung 4 action còn lại của đơn (`update`, `delete_draft`, `replicate`, `reassign`) vào `src/actions/orders.rs` tuân thủ đúng thứ tự khóa `orders → trips` của `tms-dieu-phoi`.
- Bảo đảm bộ lọc SQL trạng thái đơn ở `OrderResource` và `VehicleDispatchBoard` luôn khớp 100% với `Order::status()` bằng test so hai bên (đúng lưu ý Risks ở `tms-dieu-phoi/design.md`).

**Non-Goals:**

- Màn hình chốt cước (`tms-ui-cuoc-chot-bang-ke`), báo cáo tháng và bản đồ GPS (`tms-ui-bao-cao-ban-do`).

## Decisions

### D1. Bốn action bổ sung trong `src/actions/orders.rs`

- `orders::update(order_id, input)`: khóa `orders → trips`, từ chối nếu chuyến đã `completed`/`cancelled`, cập nhật thông tin và lộ trình trong một giao dịch.
- `orders::delete_draft(order_id)`: khóa `orders`, chỉ xóa khi chưa có chuyến (`trip` trống) và chưa hủy; ngược lại trả `DispatchError::AlreadyAssigned`.
- `orders::replicate(order_id, creator)`: tạo đơn Nháp mới chép thông tin và lộ trình (không chép mã đơn cũ, chuyến, giờ hủy).
- `orders::reassign(order_id, assignment)`: khóa `orders → trips`, chỉ cho phép khi chuyến ở bước `pending`, cập nhật `vehicle_id`/`driver_id`/`external_driver_name` và giữ nguyên `trip_code`.

### D2. Bộ lọc trạng thái đơn dùng chung (`Order::filter_status`)

- Viết một hàm query builder dùng chung `Order::where_status(query, status: OrderStatus)` đặt ngay trong `src/models/order.rs` để cả `OrderResource`, `VehicleDispatchBoard` và API dùng chung đúng một điều kiện SQL, tránh lệch với `Order::status()`.

### D3. Đồng thời và dịch vụ ngoài

- Mọi modal action gọi xuống `src/actions/*` (đã có `lock_for_update` và `db::transaction_with_attempts`).
- Không gọi trực tiếp dịch vụ ngoài từ handler UI (thông báo và tính cước đi qua job nền sau commit).

## Rust interface

```rust
// src/models/order.rs (bổ sung bộ lọc SQL khớp Order::status)
impl Order {
    pub fn apply_status_filter(query: Query<Order>, status: OrderStatus) -> Query<Order>;
}
```
Áp dụng điều kiện SQL lọc đơn theo đúng 7 trạng thái hiển thị khớp 100% với `Order::status()`.

```rust
// src/actions/orders.rs (bổ sung 4 hàm cho màn hình giao diện)
pub async fn update(order_id: u64, input: NewOrder) -> laravel::Result<Order>;
pub async fn delete_draft(order_id: u64) -> laravel::Result<()>;
pub async fn replicate(order_id: u64, creator: &User) -> laravel::Result<Order>;
pub async fn reassign(order_id: u64, assignment: Assignment) -> laravel::Result<Trip>;
```
Sửa đơn, xóa đơn nháp, sao chép thành đơn nháp mới, và đổi xe/lái xe giữ nguyên mã chuyến khi còn `pending`.

```rust
// src/actions/shifts.rs (bổ sung tạo ca hàng loạt)
pub async fn bulk_open(inputs: Vec<OpenShift>) -> laravel::Result<Vec<DriverShift>>;
```
Tạo nhiều ca làm việc một lượt cho màn hình `DriverShiftResource` (dùng lại quy tắc của `shifts::open`).

```rust
// src/admin/pages/dispatch_board.rs & src/admin/resources/
pub fn register_operations(panel: &mut halogen::Panel);
```
Đăng ký Custom Page `VehicleDispatchBoard` và 5 Halogen Resources vận hành vào Panel `/admin`.

## Phân loại test cũ

### Giữ

| Test cũ | Nội dung được giữ |
| --- | --- |
| `VehicleDispatchBoardTest`, `VehicleDispatchGroupingTest`, `DispatchPlanTableTest` | Hiển thị bảng kế hoạch đơn, lọc theo ngày VN và trạng thái, phân nhóm thẻ xe |
| `ReassignTransportActionTest`, `OrderDeleteDraftOnlyTest`, `OrderReplicateTest`, `ListOrdersStatusFilterTest` | Đổi xe giữ mã chuyến, chỉ xóa đơn nháp, sao chép đơn, lọc 7 trạng thái khớp `Order::status()` |
| `DriverShiftBulkCreateTest`, `DriverSwapResourceTest` | Tạo ca hàng loạt, thao tác bàn giao trên Resource |

### Đổi có chủ ý

| Test cũ | Hành vi cũ | Hành vi mới | Quyết định |
| --- | --- | --- | --- |
| `VehicleDispatchGroupingTest`: nhóm xe theo cột `vehicles.status = running` | Đọc trạng thái `running` lưu trên xe | Suy ra xe đang chạy từ chuyến có `status IN (started, delivering, delivered)` | Mục 3.10 |

### Bỏ

| Test cũ | Lý do |
| --- | --- |
| Test Livewire component nội bộ PHP | Thay bằng test Halogen HTTP + browser E2E |

## Risks / Trade-offs

- [Bảng điều phối tải nhiều đơn và xe cùng lúc dễ chậm nếu truy vấn N+1] → Eager-load đầy đủ (`Order::stops`, `Order::trip`, `Trip::vehicle`, `Trip::driver`) và dùng `with_count` cho báo sai km đang chờ.

## Migration Plan

Không có migration database. Bổ sung 4 action đơn + `Order::apply_status_filter` → 5 Resource vận hành → Custom Page `VehicleDispatchBoard` (Rust + React) → test HTTP và `tests/admin_dispatch_operations.e2e.ts`.
