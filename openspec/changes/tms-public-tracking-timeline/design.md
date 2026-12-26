# Design

## Reference Commit
- `tms-asgt`: `53273260` (`feat(tracking): show real-time order journey timeline and live waiting timer on public tracking link`).

## Architecture & Key Decisions
1. **Customer-safe Projection (`src/services/public_tracking.rs`)**:
   - Đọc `orders` gắn với chuyến (`order_trips`), `route_stops` và `trip_checkpoints` tương ứng.
   - Dựng danh sách `PublicOrderTimeline`:
     - Sắp xếp đơn theo `planned_loading_at` tăng dần (rồi `id`).
     - Các bước hiển thị: nhận hàng (`arrived_pickup`, `left_pickup`), từng điểm giao hàng (`arrived_delivery`, `completed`), hoặc `cancelled`.
     - Tuyệt đối không đưa `driver_swap`, `end`, `km`, `driver.phone`, `trip_charges` vào DTO.
   - `resolve_order_stage`: suy luận giai đoạn hiện tại (`Chờ bắt đầu`, `Đang tới lấy hàng`, `Đang chờ đóng hàng`, `Đang giao hàng`, `Đang chờ hạ hàng`, `Hoàn thành`, `Đã hủy`) kèm tone màu (`slate`/`blue`/`amber`/`emerald`/`rose`).
   - `active_wait`: trả `{ label, started_at, location_name }` nếu đơn đang nằm trong khoảng chờ lấy (`arrived_pickup` && `!left_pickup`) hoặc chờ giao (`arrived_delivery` && `!completed` tại một điểm giao).
2. **Polling Sync (`src/http/handlers/public_tracking.rs`)**:
   - Cả `show` (Inertia props) và `position` (`/theo-doi/{trip}/vi-tri` JSON) dùng chung hàm build `timeline` để trạng thái & `active_wait` tự cập nhật theo chu kỳ poll `15s` mà không cần reload trang.
3. **Live Client Timer (`resources/js/pages/Public/TripTracking.tsx`)**:
   - Dùng `useEffect` interval `1000ms` khi có ít nhất 1 `active_wait` để đếm `HH:MM:SS` từ `started_at` (theo đồng hồ server/client lệch an toàn, clamp `>= 0`).
   - Hiển thị timeline dọc gọn gàng cạnh/dưới bản đồ Leaflet, giữ nguyên chế độ ẩn thông tin nhạy cảm.
