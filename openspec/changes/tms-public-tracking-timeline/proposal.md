# Proposal

## Why

Trong bản cập nhật mới nhất của `tms-asgt` (`53273260`), khách hàng nhận link theo dõi công khai cần xem được tiến trình hành trình thực tế của từng đơn hàng và đồng hồ đếm thời gian xe đang chờ đóng/hạ hàng theo thời gian thực — thay vì chỉ xem bản đồ tĩnh và danh sách điểm giao như bản Rust hiện tại.

## What Changes

- Mở rộng dịch vụ theo dõi công khai (`src/services/public_tracking.rs` và `src/http/handlers/public_tracking.rs`) để dựng timeline hành trình an toàn cho khách hàng cho từng đơn hàng thuộc chuyến đi (sắp xếp theo `planned_loading_at`, gồm các mốc `arrived_pickup`, `left_pickup`, từng điểm `arrived_delivery`/`completed`, `cancelled`; loại bỏ hoàn toàn mốc nội bộ `driver_swap`/`end`, số km, SĐT lái xe và thông tin cước).
- Tính nhãn giai đoạn hiện tại của đơn (`resolve_order_stage`) và trạng thái bộ đếm chờ trực tiếp (`active_wait`: `Đang chờ đóng hàng` / `Đang chờ hạ hàng` kèm mốc bắt đầu & số giây đã chờ).
- Trả kèm dữ liệu `timeline` trong cả trang Inertia `Public/TripTracking` và JSON endpoint `/theo-doi/{trip}/vi-tri` để đồng bộ mỗi chu kỳ làm mới `15` giây.
- Cập nhật giao diện `resources/js/pages/Public/TripTracking.tsx` hiển thị thẻ timeline từng đơn hàng, badge trạng thái giai đoạn và đồng hồ chờ chạy trực tiếp trên trình duyệt.

## Capabilities

### New Capabilities

### Modified Capabilities
- `public-tracking-and-lookup`: Bổ sung timeline hành trình từng đơn hàng an toàn cho khách hàng và đồng hồ đếm thời gian chờ trực tiếp trên trang theo dõi công khai.

## Impact

- Backend: `src/services/public_tracking.rs`, `src/http/handlers/public_tracking.rs`.
- Frontend: `resources/js/pages/Public/TripTracking.tsx`, `resources/js/types/tracking.ts`.
- Tests: `tests/public_tracking.rs` (hoặc bổ sung feature test tương ứng).
- Không thay đổi cấu trúc cơ sở dữ liệu.
