## 1. Theme Tailwind và nhận diện TMS - ASGT

- [x] 1.1 Tạo `resources/css/halogen/theme.css` (import `@halogenhq/react/app.css`, khai báo `@source` cho `resources/js/pages/Admin` và `resources/js/components`, override token màu TMS - ASGT, sidebar navy và header bảng navy)
- [x] 1.2 Thêm `vite.halogen-theme.config.ts`, sao chép logo `public/images/ASG.png` và nối vào script `npm run build:halogen` trong `package.json`
- [x] 1.3 Cấu hình `brand_name`, `brand_logo`, `colors`, `theme`, `max_content_width(Width::Full)` và `density(Density::Compact)` trong `src/admin/mod.rs`

## 2. Bố cục modal nhiều cột và trang báo cáo toàn chiều rộng

- [x] 2.1 Mở rộng modal tạo đơn hàng không, tạo đơn hàng ngoài, tạo nhiều đơn và form `OrderResource` lên `Width::FiveExtraLarge` + lưới `2` cột (`columns(2)`) trong `src/admin/resources/orders.rs`
- [x] 2.2 Mở rộng modal `Tạo chuyến đi sửa chữa` và `Sửa chuyến` lên `Width::FourExtraLarge` + lưới `2` cột trong `src/admin/resources/trips.rs`
- [x] 2.3 Mở rộng toàn chiều rộng (`w-full`) cho 8 trang custom dưới `resources/js/pages/Admin/` và nâng cấp thẻ bộ lọc `resources/js/components/ReportFilters.tsx`

## 3. Kiểm thử và đồng bộ OpenSpec

- [x] 3.1 Chạy `npm run build`, `npm run check`, `npm run types:check`, `cargo fmt`, `cargo clippy --all-targets -- -D warnings` và các bộ test panel/UI parity
- [x] 3.2 Xác minh `openspec validate tms-halogen-theme-parity --strict`, đồng bộ delta vào `openspec/specs/halogen-panel-shell/spec.md` và archive change
