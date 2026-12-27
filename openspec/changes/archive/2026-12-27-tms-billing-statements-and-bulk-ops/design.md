# Design

## Reference Commits (`tms-asgt`)
- `bc1f1c92`, `5855ee57`, `6fb26ac6`, `4289c36a`, `d5ae1f43`, `4a8fa0d7`, `afca932c`, `04944634`, `1953aebd`, `c4f003c8`, `4fd8e608`, `033fde85`, `f1b686c2`, `444f0ab3`, `9597fe86`, `79492126`, `b0e2925b`, `9d3dfac3`.

## Architecture & Implementation Notes
1. **Pricing & Waiting Fees (`src/actions/charges.rs`)**:
   - Thêm helper `waiting_tonnage_from_billed_kg(kg)` cho đơn `ByWeightRange`: `<2.0T → 2.5`, `<3.0T → 3.5`, `<4.0T → 5.0`, `<=7.0T → 8.0`, lớn hơn giữ nguyên/bậc gần nhất theo `tms-asgt`.
   - Thêm `sanitize_chargeable_tonnage(val)` kiểm tra `0.0..=999.99` trước khi lưu/tính.
   - Trong `build_auto_fees`, thu tập hợp `manual_codes` từ các dòng `TripChargeFee` có `is_auto == false`, bỏ qua quy tắc tự động có `fee_type.code` đã tồn tại trong `manual_codes`.
   - Trong `RouteTravelTimeResource::delete_record`, gọi `RecalculateWaitingAfterBenchmarkChange::dispatch(...)` trước/sau khi xoá bản ghi giống luồng create/update.
2. **Billing Statements & Excel Exports (`src/services/billing_statement.rs`, `src/services/exports/trips.rs`)**:
   - Bổ sung `StatementTemplate::SdsHcm` (`SDS_HCM`) có cột `Chi phí bốc xếp` đọc từ mã phí `loading_unloading`.
   - Thêm cột `Mã đơn hàng` cho tất cả template hàng ngoài và hỗ trợ xuất mỗi điểm giao một dòng (per-drop) khi tuyến có nhiều điểm trả hàng.
   - Mở rộng `exports::trips` thêm sheet `DonHangNgoai` với ngày phát sinh theo ngày đóng hàng (`Asia/Ho_Chi_Minh`), cột thời gian di chuyển trung bình, thời gian vào kho, chuỗi giờ địa phương cho ASG, và đưa phần chờ di chuyển/vào kho vào tổng chờ lái xe.
3. **Bulk Actions & Route Rate Preload (`src/admin/pages/trip_statistics.rs`, `resources/js/pages/Admin/TripStatistics.tsx`)**:
   - Thêm endpoint POST `bulk-update-area`, `bulk-update-customer`, và GET `route-rate-preview` (trả về bậc giá hiện có của tuyến/khách/loại hàng/loại hình).
   - Lọc dropdown khách hàng trên `trip_statistics.rs` bằng tập `customer_id` xuất hiện trong các chuyến thỏa bộ lọc kỳ/tab hiện tại.
   - Frontend: hiển thị badge `GCR`/`DGR`, hỗ trợ click cả ô STT (`<td>`) để toggle checkbox mà không làm re-scroll container bảng, thêm 2 modal Đổi khu vực hàng loạt & Đổi khách hàng hàng loạt, và tự fetch `route-rate-preview` khi đổi tuyến trong modal giá.
