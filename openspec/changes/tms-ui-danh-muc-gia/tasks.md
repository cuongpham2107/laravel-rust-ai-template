# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Mọi luồng chính đều có test trình duyệt trong `tests/admin_master_pricing.e2e.ts` dùng exact locators (không dùng agent steps).

## 1. Dịch lỗi DB và 7 Halogen Resources nhóm Danh mục (`master-data-resources`)

- [ ] 1.1 Viết `tests/admin_master_resources.rs` cho 7 Resource (`Area`, `Zone`, `Location`, `Customer`, `Vehicle`, `Document`, `Driver`): tạo nối tiếp khu vực → vùng → kho → khách mặc định, thông báo thân thiện khi xóa vùng đang có giá (không 500), 403 khi nhân viên không có quyền xóa, lọc giấy tờ sắp hết hạn lúc `01:00` ngày đầu tháng giờ VN, và action Import Excel giấy tờ xe. Kiểm tra: `cargo test --test admin_master_resources` hỏng
- [ ] 1.2 Cài đặt `src/admin/db_errors.rs` và 7 Resource danh mục trong `src/admin/resources/`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. 5 Halogen Resources nhóm Bảng giá & Định mức (`pricing-and-benchmark-resources`)

- [ ] 2.1 Viết `tests/admin_pricing_resources.rs` cho 5 Resource (`FreightRate`, `WaitingFeeRate`, `FeeType`, `FeeRate`, `RouteTravelTime`): lưu cha-con nguyên tử chọn 2 loại xe tách 2 dòng `tiers`, chuẩn hóa `"Chuẩn" → ""`, xếp `RecalculateCustomerCharges` và `RecalculateWaitingAfterBenchmarkChange` (`queue::fake()`), tạo phí 0 đ riêng vùng NBA, 403 với `Quản lý điều phối` chỉ xem, và test đồng thời hai người lưu bảng giá trùng ngày trả 422. Kiểm tra: `cargo test --test admin_pricing_resources` hỏng
- [ ] 2.2 Cài đặt `src/actions/pricing_admin.rs` và 5 Resource bảng giá/định mức trong `src/admin/resources/`. Kiểm tra: toàn bộ test ở 2.1 đạt

## 3. Test trình duyệt E2E và kiểm tra chung

- [ ] 3.1 Viết `tests/admin_master_pricing.e2e.ts` (exact locators) kiểm thử luồng tạo khu vực → vùng → địa điểm → bảng giá cước 2 loại xe và kiểm tra báo lỗi thân thiện khi xóa vùng đang có giá. Kiểm tra: `npm run test:e2e` đạt
- [ ] 3.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check`, `npm run test:e2e`. Kiểm tra: tất cả đạt
