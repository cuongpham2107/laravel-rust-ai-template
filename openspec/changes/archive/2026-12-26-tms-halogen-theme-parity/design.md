# Design

## Context

Xem `proposal.md` để biết động cơ thay đổi. Halogen `0.7.0` cung cấp `Panel::theme("/halogen-theme/theme.css")` để thay thế `/vendor/halogen-react/app.css` bằng một file CSS duy nhất biên dịch từ `@halogenhq/react/app.css` cộng với các `@source` ứng dụng, giúp mọi utility class của trang custom React nằm chung trong một pass Tailwind v4 và đúng thứ tự cascade layer của `@ui-sdk/core`.

## Goals / Non-Goals

**Goals:**
- Biên dịch thống nhất CSS của Halogen và toàn bộ trang custom React trong 1 lệnh `npm run build:halogen` (gọi tự động bởi `npm run build`).
- Áp dụng đồng bộ màu thương hiệu TMS - ASGT (`#008fd5`, sidebar `#0f1623`, nền `#f5f6fa`, header bảng `#1e3a5f`), hỗ trợ cả light/dark mode.
- Nâng cấp bố cục modal/form đơn hàng & chuyến xe sang lưới 2 cột rộng, và mở rộng toàn chiều rộng (`w-full`) cho 8 trang báo cáo/lịch ca/bản đồ/dòng thời gian.

**Non-Goals:**
- Không đổi cấu trúc database, route, quyền hay logic nghiệp vụ backend.
- Không sửa bất kỳ file nào trong repo tham chiếu `tms-asgt`.

## Decisions

1. **Xuất `theme.css` vào thư mục tách biệt `public/halogen-theme/`**: Tránh xung đột với `emptyOutDir: true` của `vite.config.ts` (`public/build`) và `vite.halogen.config.ts` (`public/halogen-extensions`).
2. **Dùng `@tailwindcss/vite` sẵn có thay vì cài thêm `@tailwindcss/cli`**: `vite.halogen-theme.config.ts` tận dụng trực tiếp plugin đã cài trong `package.json`, giữ `package-lock` gọn và build trong ~0.5 giây.
3. **Đặt `@import '@halogenhq/react/app.css'` ở dòng đầu tiên của `resources/css/halogen/theme.css`**: Đảm bảo `@ui-sdk/core/layer.css` luôn đứng trước các cascade layer khác theo hợp đồng của Halogen.

## Rust interface

```rust
// Cấu hình nhận diện, theme CSS biên dịch, chiều rộng tối đa và mật độ gọn cho Panel /admin.
pub fn panel() -> Panel<User, Admin>;

// Modal tạo đơn hàng dùng độ rộng FiveExtraLarge và lưới 2 cột trên các tab.
fn create_order_definition(definition: ActionDefinition<(), CreateOrderInput>) -> ActionDefinition<(), CreateOrderInput>;
```

## Risks / Trade-offs

- [Thay đổi class mới trong trang custom React chưa tự cập nhật `theme.css` khi chỉ chạy `vp dev`] → Chạy `npm run build:halogen` sau khi thêm class Tailwind mới cho trang Admin; `npm run build` luôn chạy bước này tự động.
- [Độ tương phản chữ trên header bảng navy] → Áp dụng màu chữ trắng `#ffffff` cho cả text, nút sort và icon SVG bên trong `thead`.
