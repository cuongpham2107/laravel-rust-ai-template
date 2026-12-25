# Design

## Context

Lý do làm xem ở [proposal.md](proposal.md). Quy tắc nghiệp vụ nằm ở hai đặc tả `order-dispatch` và `trip-status`. **Tài liệu gốc** là [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md). App cũ là `tms-asgt`, commit `a0a1bd90`, chỉ đọc code.

Hiện trạng:

- Bảng và model `orders`, `trips`, `route_stops` đã có, kèm ràng buộc R4–R7. Mã đơn và mã chuyến do database cấp.
- Chưa có thư mục `src/actions/`, chưa có hàm nghiệp vụ nào.
- App cũ đổi trạng thái ở hơn 10 file, và `TripObserver` tự làm nhiều việc ngầm khi lưu chuyến.

## Goals / Non-Goals

**Goals:**

- Chỉ một hàm được ghi `trips.status` sau khi chuyến đã tạo.
- Mọi việc điều phối đều đúng khi hai người bấm cùng lúc, nhờ khóa dòng trong database.
- Giai đoạn 3 gọi được hàm đổi trạng thái mà không phải sửa nó.

**Non-Goals:**

- Phân quyền. Chưa có API và giao diện nên chưa có người dùng nào gọi được các hàm này. Thay đổi mở API phải kiểm tra quyền trước khi gọi.
- Lọc danh sách đơn theo trạng thái. Làm cùng màn hình danh sách.
- Kiểm tra khách, khu vực, địa điểm còn đang dùng. App cũ chỉ lọc ở ô chọn, nên để cho màn hình.
- Gợi ý xe. `VehicleSuggestionService` của app cũ không nơi nào gọi.

## Decisions

### D1. Hàm thường trong `src/actions/`, chia hai file

`orders.rs` có tạo, gán, gửi, thu hồi, hủy. `trips.rs` có hàm đổi trạng thái. Đây là chỗ framework dành cho việc nhiều bước dùng lại ở nhiều nơi.

- Không chép lớp `OrderDispatchService`, `TripCancellationService` hay observer. Ví dụ tên lái xe thuê ngoài trước đây do `TripObserver` tự điền, nay `assign` điền ngay lúc tạo chuyến.
- "Tạo đơn, gán và gửi" trong một lần: nơi gọi bọc ba hàm trong một `db::transaction`. Framework cho lồng giao dịch, nên một bước lỗi thì cả ba bị hủy. Không cần thêm hàm riêng.

### D2. Bảng bước đi của chuyến

| Từ | Chuyến có hàng sang được | Chuyến rỗng, bảo dưỡng sang được |
| --- | --- | --- |
| `pending` | `started`, `cancelled` | `started`, `cancelled` |
| `started` | `delivering`, `handover`, `cancelled`, `pending` (lùi) | `completed`, `handover`, `cancelled`, `pending` (lùi) |
| `delivering` | `delivered`, `handover`, `cancelled`, `started` (lùi) | – |
| `delivered` | `completed`, `cancelled`, `delivering` (thêm điểm trả) | – |
| `handover` | `started`, `delivering`, `cancelled` | `started`, `cancelled` |
| `completed`, `cancelled` | – | – |

Giờ được ghi: `started` ghi `started_at` nếu đang từ `pending`, và ghi `sent_at` nếu còn trống; `delivered` ghi `delivered_at`; `completed` ghi `completed_at`; `cancelled` ghi `cancelled_at`. Về `delivering` từ `delivered` thì xóa `delivered_at`. Về `pending` thì xóa `started_at`.

- **Vì sao nhận bước đích, không nhận mốc.** Hàm này không đọc `trip_checkpoints`. Tính bước từ mốc là việc của giai đoạn 3 (mục 7.2 của tài liệu gốc). Trộn vào đây thì hai thay đổi cùng sửa một chỗ.
- **Không cho đổi lái khi đã giao xong**, giống `TripStatus::canSwapDriver` của app cũ.
- **Hủy chuyến đang chạy** được phép ở hàm này, để giai đoạn 3 dùng. Hàm `orders::cancel` thì từ chối, vì chưa nhập được km.

### D3. Hai thao tác cùng lúc

Mọi hàm chạy trong một giao dịch, khóa dòng bằng `lock_for_update()`, rồi mới đọc và kiểm tra. Người đến sau đợi, rồi thấy dữ liệu mới. **Thứ tự khóa luôn là đơn trước, chuyến sau**, để không khóa chéo nhau.

| Hai việc cùng lúc | Khóa ở | Người đến sau nhận |
| --- | --- | --- |
| Gán – gán | Dòng đơn; `UNIQUE (order_id)` chặn thêm một lớp | `AlreadyAssigned` |
| Gán – hủy đơn nháp | Dòng đơn | `OrderCancelled` hoặc, nếu gán trước, hủy luôn cả chuyến vừa tạo |
| Gửi – gửi | Dòng đơn | `AlreadySent` |
| Gửi – thu hồi | Dòng đơn | Thu hồi trước: `NotAssigned`. Gửi trước: thu hồi vẫn được |
| Thu hồi – thu hồi | Dòng đơn | `NotAssigned` |
| Hủy – hủy | Dòng đơn | `OrderCancelled` |
| Thu hồi – bắt đầu | Dòng chuyến | Thu hồi trước: không tìm thấy chuyến (404). Bắt đầu trước: `AlreadyStarted` |
| Hủy – bắt đầu | Dòng chuyến | Hủy trước: `NotAllowed`. Bắt đầu trước: `AlreadyStarted` |
| Hai việc đổi trạng thái một chuyến | Dòng chuyến | `NotAllowed` nếu bước đó không còn hợp lệ |
| Bắt đầu hai chuyến của một lái xe hoặc một xe | Hai unique có điều kiện của R5 | `AlreadyRunning` |

Hủy lúc chuyến đang giao xong vẫn có thể thành công cả hai, theo thứ tự: giao xong trước, hủy sau. Kết quả đúng như bảng 3.6: chuyến hủy, đơn vẫn Hoàn thành.

Xe hoặc tài khoản lái xe vừa bị khóa đúng lúc gán thì không khóa thêm dòng nào. Điều hành thu hồi rồi gán lại.

### D4. Trạng thái đơn là một phép tính

`Order::status()` đọc `trip` đã nạp sẵn. Xét `delivered_at` trước, rồi mới xét bước của chuyến. Nhờ vậy chuyến hủy sau khi giao xong vẫn cho đơn Hoàn thành. Hủy đơn có chuyến thì giờ và lý do nằm ở `trips`, còn `orders.cancelled_at` để trống, đúng mục 5.2 của tài liệu gốc.

### D5. Dữ liệu vào

- `NewOrder` bắt buộc có khu vực, khách và giờ dự kiến đóng hàng ngay ở kiểu dữ liệu, như form cũ. Không nhận mã đơn.
- Chín mức trọng tải tính cước lấy từ `OrderForm::CHARGEABLE_WEIGHT_OPTIONS` của app cũ.
- `Assignment` mang theo trọng tải và điểm lấy bổ sung. Điểm lấy chỉ được dùng khi đơn chưa có điểm lấy. Trọng tải chỉ được dùng cho đơn hàng ngoài. Giống màn hình "Gán lái, xe" cũ.
- Giấy tờ hết hạn hoặc xe thiếu tải không bị chặn, vì app cũ chỉ hiện cảnh báo.

### D6. Không gọi dịch vụ ngoài

Thay đổi này không gửi email, thông báo hay thanh toán, nên không có việc phải chạy lại. Báo cho lái xe sẽ thêm ở giai đoạn 6.

## Rust interface

```rust
// src/models/order.rs
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus { Draft, Assigned, Sent, InTransit, Handover, Completed, Cancelled }
```
Bảy trạng thái đơn hiển thị; không lưu trong database.

```rust
impl Order {
    pub fn status(&self) -> OrderStatus;
}
```
Tính trạng thái đơn từ chuyến; phải nạp `Order::trip` trước.

```rust
// src/models/trip.rs
impl TripStatus {
    pub fn can_become(self, next: Self, kind: TripKind) -> bool;
}
```
Cho biết bước chuyển có trong bảng D2 không.

```rust
// src/actions/trips.rs
pub async fn change_status(trip_id: u64, to: TripStatus, at: Timestamp) -> laravel::Result<Trip>;
```
Hàm duy nhất đổi `trips.status`: khóa chuyến, kiểm tra bước, ghi giờ `at`, trả về chuyến đã lưu.

```rust
#[derive(Debug, thiserror::Error, Status)]
pub enum TripStatusError {
    #[status(409)] NotAllowed { from: TripStatus, to: TripStatus },
    #[status(409)] AlreadyRunning,
}
```
Bước không hợp lệ; lái xe hoặc xe đang chạy chuyến khác. Mỗi lỗi có thông báo tiếng Việt thành câu.

```rust
// src/actions/orders.rs
pub struct NewStop {
    pub location_id: Option<u64>,
    pub address: Option<String>,
}
```
Một điểm người dùng nhập; phải có ít nhất một trong hai.

```rust
pub struct NewOrder {
    pub order_type: OrderType,
    pub area_id: u64,
    pub customer_id: u64,
    pub planned_loading_at: Timestamp,
    pub cargo_name: Option<String>,
    pub cargo_type: CargoType,
    pub total_packages: Option<i32>,
    pub total_weight: Option<Decimal>,
    pub chargeable_weight: Option<Decimal>,
    pub is_return_load: bool,
    pub rate_type: Option<String>,
    pub pallet_count: Option<i32>,
    pub notes: Option<String>,
    pub pickups: Vec<NewStop>,
    pub deliveries: Vec<NewStop>,
}
```
Thông tin một đơn mới, điểm lấy và điểm trả theo đúng thứ tự đi.

```rust
pub struct Assignment {
    pub vehicle_id: u64,
    pub driver_id: Option<u64>,
    pub chargeable_weight: Option<Decimal>,
    pub pickup: Option<NewStop>,
}
```
Xe, lái xe, và thông tin bổ sung nếu đơn còn thiếu.

```rust
pub async fn create(order: NewOrder, creator: &User) -> laravel::Result<Order>;
```
Lưu đơn nháp cùng lộ trình.

```rust
pub async fn assign(order_id: u64, assignment: Assignment, dispatcher: &User) -> laravel::Result<Trip>;
```
Tạo chuyến chờ chạy, chưa gửi lệnh.

```rust
pub async fn send(order_id: u64) -> laravel::Result<Trip>;
```
Ghi giờ gửi lệnh.

```rust
pub async fn recall(order_id: u64) -> laravel::Result<()>;
```
Xóa chuyến chờ chạy để đơn về Nháp.

```rust
pub async fn cancel(order_id: u64, reason: Option<String>) -> laravel::Result<()>;
```
Hủy đơn nháp, hoặc hủy chuyến chờ chạy qua `change_status` rồi ghi lý do.

```rust
#[derive(Debug, thiserror::Error, Status)]
pub enum DispatchError {
    #[status(409)] OrderCancelled,
    #[status(409)] AlreadyAssigned,
    #[status(409)] NotAssigned,
    #[status(409)] AlreadySent,
    #[status(409)] AlreadyStarted,
    #[status(422)] MissingPickup,
    #[status(422)] StopWithoutPlace,
    #[status(422)] MissingChargeableWeight,
    #[status(422)] InvalidChargeableWeight,
    #[status(422)] VehicleUnavailable,
    #[status(422)] DriverRequired,
    #[status(422)] DriverInactive,
    #[status(422)] InvalidReference,
    #[status(422)] FieldTooLong,
    #[status(422)] InvalidTotalWeight,
}
```
Lý do từ chối: 409 là đơn đã đổi trạng thái, 422 là thông tin nhập chưa đúng. Đơn hoặc chuyến không tồn tại thì framework trả 404.

`InvalidReference` là mã tham chiếu (`area_id`, `customer_id`, `location_id`, `vehicle_id`, `driver_id`) vượt `i64::MAX`, nên không thể đưa vào truy vấn hay ghi xuống Postgres. `FieldTooLong` là `cargo_name` hoặc `rate_type` quá 255 ký tự (giới hạn `varchar`). `InvalidTotalWeight` là `total_weight` không dương hoặc vượt phạm vi `decimal(10,2)`. Cả ba đều được kiểm tra trước khi chạm database, để tránh lỗi 500 từ driver. Vì lý do tương tự, `order_id`/`trip_id` vượt `i64::MAX` trả về `ModelNotFound` (404) y hệt một bản ghi không tồn tại, không cần biến thể riêng.

## Giả định về thay đổi khác

Đã đối chiếu với `tms-tinh-km` và `tms-ca-moc-dao-lai` sau khi cả ba hoàn thiện đề xuất:

| Thay đổi | Khớp nối |
| --- | --- |
| `tms-ca-moc-dao-lai` | Tính bước đích qua `trips::derive_status` rồi gọi `trips::change_status` trong cùng giao dịch ghi mốc và chặng |
| `tms-ca-moc-dao-lai` | Khóa `driver_shifts → trips → trip_km_reports → vehicles`, không bao giờ khóa `orders` sau `trips` |
| `tms-ca-moc-dao-lai` | Hủy chuyến đã chạy đi qua `checkpoints::cancel_running` (nhập km, đóng chặng, gọi `trips::change_status(..., Cancelled, at)`); `orders::cancel` giữ nguyên từ chối khi chuyến đã chạy |
| `tms-database` | R5 đã cập nhật chặn chạy song song cho mọi loại chuyến gồm cả chuyến rỗng (`empty`) |
| `tms-tinh-km` | Chỉ chứa hàm thuần tính km và KPI ca, không đổi trạng thái chuyến |

## Phân loại test cũ

Chỉ xét test chạm vào phần việc của thay đổi này. Test chỉ kiểm tra Filament (ô ẩn hiện, bộ lọc, thông báo) không chuyển.

**Giữ kết quả cũ**

| Test cũ | Điều được giữ |
| --- | --- |
| `OrderDispatchServiceTest`: assigning creates…, assigning without sending…, recalling… | Chuyến chờ chạy; chưa gửi thì đơn Đã gán, không có giờ gửi; thu hồi thì về Nháp, chuyến bị xóa |
| `OrderRecallAndShiftReleaseTest`: can be recalled only while waiting | Chờ chạy: được. Đã bắt đầu: không |
| `AssignTransportActionTest`: can assign vehicle and driver | Chuyến đúng xe, đúng lái xe |
| `CreateOrderHHHKAndBulkReturnTripTest`: xe công ty thiếu lái, xe thuê không cần lái, xe công ty có lái; cờ quay đầu | Như cũ |
| `CreateOrderHNTest`: cờ quay đầu | Như cũ |
| `ExternalOrderChargeableWeightTest`: cả 3 test, trừ phần sửa đơn | 3,5 tấn được nhận; 9.194 tấn bị từ chối; bổ sung được lúc gán |
| `DynamicMultiDeliveryPointsTest`: external order creation allows empty delivery points | Đơn không có điểm trả vẫn lưu và gán được |
| `ExternalVehicleDriverAssignmentTest`: hai test `createSingleOrder` | Gán xe không tự tạo mốc |
| `TripExternalDriverSnapshotTest`: trip snapshots… | Chuyến cũ giữ tên lái xe thuê cũ |
| `OrderCancelTest`: cancels the trip when the last order is cancelled | Hủy đơn thì chuyến hủy, có giờ hủy |
| `TripEditSyncTest`: left pickup, deleting the pickup checkpoints, deleting every checkpoint | Chỉ phần trạng thái: sang đang giao, lùi về đã bắt đầu, lùi về chờ chạy và xóa giờ bắt đầu |
| `DynamicMultiDeliveryPointsTest`: adding a delivery point… reopens | Chỉ phần trạng thái: đã giao về đang giao |
| `DriverSwapServiceTest`: a completed order is not parked, resume puts parked orders back | Đơn đã giao vẫn Hoàn thành; nhận bàn giao thì trở lại bước trước |

**Đổi có chủ ý**

| Test cũ | Số cũ | Số mới | Quyết định |
| --- | --- | --- | --- |
| `OrderDispatchServiceTest`, `AssignTransportActionTest`: xe sau khi gán | `running` | `available`, không đổi | Bỏ trạng thái xe `running`, mục 3.10 |
| `OrderRecallAndShiftReleaseTest`: xe sau khi thu hồi | `running` → `on` | `available`, không đổi | Như trên |
| `TripCancellationServiceTest`: hủy đơn đang vận chuyển | Hủy được, đơn và chuyến đều Đã hủy, không có km | Bị từ chối, vẫn Đang vận chuyển | Người dùng trả lời 25/12/2026 |
| `TripCancellationServiceTest`: hủy đơn không ghi giờ hủy cho chuyến | `trips.cancelled_at` trống | Có giờ hủy | Người dùng trả lời 25/12/2026 |
| `OrderCancelTest`: sets trip_id to null when cancelling | Đơn hủy không còn gắn chuyến | Đơn vẫn gắn chuyến đã hủy | Mục 3.3 và bảng 3.6: chuyến hủy vẫn thuộc đơn |
| `CancelTripAction` (code, chuyến chờ chạy) | Bắt nhập km lớn hơn 0 | Không hỏi km | Mục 3.9: km chỉ nằm ở chặng, chuyến chưa chạy không có chặng |
| `UnsendOrderAction` (code, đơn Đã gán) | Không thu hồi được | Thu hồi được | Người dùng trả lời 25/12/2026 |

**Bỏ**

| Test cũ | Lý do |
| --- | --- |
| `OrderPickupSyncToTripTest`: cả 2 test | Chuyến có hàng không còn điểm đầu, mục 3.8 |
| `OrderHardDeleteTest`: xóa chuyến thì xóa đơn | Đã đổi ở `tms-database`: xóa chuyến thì đơn vẫn còn |
| `DriverSwapServiceTest`: only the trip complete api also parks assigned orders | Mỗi chuyến chỉ có một đơn, mục 3.3 |
| `TransportCardsStatusSyncTest` | Không còn trạng thái xe `running` và bộ nhớ đệm thẻ xe |

**Để cho thay đổi khác**

| Test cũ | Nơi nhận |
| --- | --- |
| `TripCancellationServiceTest`: hủy có km (1.000 → 1.030); `CancelTripActionTest`; phần đơn đi hết vòng của `OrderFullFlowTest`, `OrderFlowHHHKTest`, `FullWorkflowTest`; `TripOrderSequenceTest`; phần còn lại của `DriverSwapServiceTest`, `TripEditSyncTest`; tự kết thúc ca ở `OrderRecallAndShiftReleaseTest` | Giai đoạn 3 |
| `AssignTransportNotificationTest` | Giai đoạn 6 |
| `ReassignTransportActionTest`, `OrderDeleteDraftOnlyTest`, `OrderReplicateTest`, phần sửa đơn của `ExternalOrderChargeableWeightTest`, đổi xe trong `TripExternalDriverSnapshotTest` | Chờ người dùng trả lời, đề xuất để cho thay đổi làm giao diện |
| `ListOrdersStatusFilterTest`, `DispatchPlanTableTest`, `DriverTripFifoOrderTest` | Giao diện và API |

## Risks / Trade-offs

- [Ai đó ghi thẳng `trips.status` ở chỗ khác] → Database không chặn được. Việc 5.1 tìm trong toàn bộ `src/`, và người review phải để ý.
- [Chuyến bảo dưỡng đổi bước nhưng việc bảo dưỡng gắn với nó chưa đổi theo] → App cũ làm việc này trong `TripObserver`. Chưa có chỗ nào tạo chuyến bảo dưỡng, nên để cho giai đoạn 6 gọi rõ ràng.
- [Gán được đơn chưa có điểm trả] → Giai đoạn 3 phải cho lái xe chọn điểm trả. Hàm đổi trạng thái không tự kiểm tra điểm trả.
- [Đơn tạo sai chưa sửa được] → Hủy rồi tạo lại, cho đến khi có màn hình sửa đơn.
- [Trạng thái đơn chỉ tính trong Rust] → Khi làm bộ lọc danh sách, điều kiện lọc phải khớp với `Order::status()` và có test so hai bên.
