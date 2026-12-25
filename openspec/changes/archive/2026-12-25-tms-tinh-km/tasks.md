# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Mỗi `#### Scenario` trong đặc tả có ít nhất một test, tên test là một câu tiếng Việt hoặc tiếng Anh mô tả đúng hành vi. Test lỗi phải kiểm tra đúng biến thể `KmError` kèm giá trị bên trong.

Thay đổi này chỉ gồm hàm tính thuần, chưa có giao diện hay API, nên chưa có test trình duyệt trong `tests/*.e2e.ts`.

## 1. Khai báo module và khung kiểu dữ liệu

- [x] 1.1 Tạo `src/support/mod.rs`, `src/support/km.rs` (chỉ gồm khai báo kiểu, `KmError` và chữ ký hàm với `todo!()` khớp mục "Rust interface" trong `design.md`) và khai báo `pub mod support;` trong `src/lib.rs`. Kiểm tra: `cargo check --all-targets` biên dịch thành công

## 2. Chia chặng và tính km chuyến (`trip-km`)

- [x] 2.1 Viết `tests/trip_km.rs` cho các scenario cơ bản: không đảo lái, đảo lái 1 lần, đảo lái 5 lần (kèm sửa mốc B→C thành 1.105), km lẻ 0,1, bàn giao cho chính mình cùng ca, nhận lại chuyến ở ca sau, nhiều điểm lấy, nhiều điểm trả (đủ và chưa đủ điểm), lái xe thêm điểm trả, thiếu mốc lấy hàng, mốc lấy hàng không có km, không có cả hai mốc. Kiểm tra: `cargo test --test trip_km` chạy và hỏng ở các hàm `todo!()`
- [x] 2.2 Cài đặt lõi chia chặng, khoảng có hàng và các hàm `trip_legs`, `Leg::km`, `total_km`, `Km::total` trong `src/support/km.rs`. Kiểm tra: toàn bộ test ở 2.1 đạt
- [x] 2.3 Bổ sung vào `tests/trip_km.rs` các scenario đặc biệt và báo lỗi: km kết thúc nhỏ hơn mốc cuối, chuyến đang chạy từng bước, vừa bắt đầu, hủy trước lấy hàng, hủy sau lấy hàng, hủy sau khi đã trả xong, hủy khi chưa bắt đầu, chuyến rỗng (có và không có mốc hoàn thành), chuyến bảo dưỡng có đảo lái, xe thuê ngoài (không có km, mốc có km, và lái xe công ty lái xe thuê đều để trống km), thiếu km bắt đầu, km bắt đầu bằng 0, bàn giao thiếu km, kết thúc/hủy thiếu km, km chạy ngược, hai mốc cùng một phút, chờ người nhận (đúng và có km phát sinh thêm). Kiểm tra: các test mới hỏng ở trường hợp chưa xử lý
- [x] 2.4 Hoàn thiện xử lý chuyến thuê ngoài, chuyến hủy, chuyến rỗng/bảo dưỡng, chuyến chờ người nhận và đầy đủ các kiểm tra `KmError` trong `src/support/km.rs`. Kiểm tra: `cargo test --test trip_km` đạt toàn bộ

## 3. Cộng km theo ca và KPI ca (`shift-kpi`)

- [x] 3.1 Viết `tests/shift_kpi.rs` cho mọi scenario của `shift-kpi`: nhận lại chuyến ở ca sau (cả bộ số 1.000/1.040/1.070/1.100 và A→B→A 2.000/2.020/2.045/2.050), ca mới không nhận km ca cũ, xe thuê ngoài (gồm cả lái xe công ty lái xe thuê) không tính vào ca, về bãi sau chuyến cuối, đổi xe giữa ca, chưa trả xe (`Unknown`), ca cũ không có lần nhận xe (`Unknown`), tổng chặng vượt đồng hồ (`LegsExceedOdometer`), ca đủ các loại km (hoàn thành + hủy + ngoài chuyến = 255), đếm số chuyến và số điểm đã giao (chia 2 ca, lái đi lái lại trong cùng ca, chuyến hủy và chuyến rỗng), giờ làm và công thực tế (`ShiftWork::classify` gồm 01:30 sau nửa đêm, 06:30 vào sớm, ca đủ X, ca thiếu giờ, ca đang mở), giờ chờ ở kho (chuyến đơn 90' và đảo lái qua đêm 417'/344' bỏ khoảng trống 175'), và đếm số lần báo sai km của ca. Kiểm tra: `cargo test --test shift_kpi` chạy và hỏng ở `todo!()`
- [x] 3.2 Cài đặt `ShiftWork::classify`, `ShiftWork::credit_value`, `ShiftKpi::new` và `ShiftKpi::km` trong `src/support/km.rs`. Kiểm tra: `cargo test --test shift_kpi` đạt toàn bộ

## 4. Đối chiếu và kiểm tra chung

- [x] 4.1 Đối chiếu bảng "Phân loại test cũ" trong `design.md` với `tests/trip_km.rs` và `tests/shift_kpi.rs`, bổ sung các bộ số còn thiếu (như `TripKmReportTest:1080`, `TripStatisticsReportTest`, `FullWorkflowTest`, `OrderFlowHHHKTest`, `TripStatsTest`). Kiểm tra: mọi dòng ở mục "Giữ" và "Đổi có chủ ý" đều có test tương ứng và đạt
- [x] 4.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check` và `npm run test:e2e`. Kiểm tra: tất cả đạt không có cảnh báo
