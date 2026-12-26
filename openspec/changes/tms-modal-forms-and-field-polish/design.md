# Design

## Context

Xem `proposal.md`. Halogen `0.7.0` cung cấp sẵn cờ `simple` và `without_create_page` trên macro `#[halogen::resource(...)]`, tự động dựng modal Create & Edit ngay trong trang index của resource. Lưu ý: Halogen không cho phép khai báo `edit_header_actions` / `create_header_actions` trên resource `simple` (chỉ có `index_header_actions` và `record_actions`).

## Goals / Non-Goals

**Goals:**
- Bật `simple` + `model_label` / `plural_model_label` tiếng Việt cho toàn bộ 19 CRUD resources (và `without_create_page` cho `OrderResource`, `TripResource`).
- Chuyển mọi form sang lưới `2`–`3` cột sạch đẹp với `Section`/`Tabs`, tách gọn schema `CreateOrderHhhkAction` vs `CreateOrderHnAction`.
- Tinh chỉnh CSS trong `resources/css/halogen/theme.css` cho modal rộng (`max-w-3xl` mặc định cho simple form modal), input/select rõ viền, label đậm, tab active `#008fd5`.

**Non-Goals:**
- Không đổi cấu trúc database hay logic nghiệp vụ lưu bản ghi.

## Rust interface

```rust
// Mẫu khai báo chuẩn cho toàn bộ CRUD resource dùng modal.
// #[halogen::resource(model = ..., policy = ..., simple, model_label = "...", plural_model_label = "...")]
```

## Risks / Trade-offs

- [Một số test cũ có thể gọi `GET /admin/<slug>/create` hoặc `GET /admin/<slug>/{id}/edit` vốn trả 404 khi bật `simple`] → Kiểm tra và cập nhật các bài test tương ứng sang kiểm tra `index` modal / `POST /admin/<slug>` / `PUT /admin/<slug>/{id}` (các endpoint lưu của `simple` resource vẫn giữ nguyên chuẩn REST!).
- [Resource có `edit_header_actions` hoặc `view_header_actions` sẽ bị macro `simple` báo lỗi compile] → Chuyển các action cần thiết lên `record_actions` hoặc `index_header_actions`.
