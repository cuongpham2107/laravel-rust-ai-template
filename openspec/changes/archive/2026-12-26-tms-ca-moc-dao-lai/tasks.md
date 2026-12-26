# Tasks

Mỗi nhóm viết test trước, thấy test hỏng, rồi mới viết code. Mỗi `#### Scenario` trong bốn đặc tả có ít nhất một test, tên test là một câu mô tả hành vi. Test lỗi phải kiểm tra đúng biến thể lỗi và xác nhận dữ liệu không đổi. Test "cùng lúc" dùng hai kết nối thật qua `on_own_database` và `overlap` / `race` trong `src/testing.rs`. Test mốc giờ 00:00 – 07:00 giờ Việt Nam dùng `app.travel(...)`.

Thay đổi này chưa có API hay giao diện nên chưa có test trình duyệt mới trong `tests/*.e2e.ts`. Luồng mở/kết thúc ca, ghi mốc, bàn giao và báo sai km sẽ có test trình duyệt ở thay đổi làm giao diện.

## 1. Hàm dùng chung tính bước và đồng bộ chặng trong `src/actions/trips.rs`

- [x] 1.1 Viết test cho `trips::derive_status` (rời điểm lấy cuối → `delivering`, trả xong mọi điểm → `delivered`, thêm điểm trả → `delivering`, chuyến rỗng/bảo dưỡng) và `trips::sync_legs` (lưu lại các chặng từ kết quả `support::km::trip_legs`). Kiểm tra: `cargo test` hỏng vì chưa có hai hàm
- [x] 1.2 Cài đặt `derive_status` và `sync_legs` trong `src/actions/trips.rs`. Kiểm tra: toàn bộ test ở 1.1 đạt

## 2. Ca làm việc, nhận/trả xe và tự kết thúc ca (`driver-shifts`)

- [x] 2.1 Viết `tests/driver_shifts.rs` cho các scenario mở ca (gồm mở ca lúc 01:30 giờ Việt Nam, đã có ca mở), nhận xe khi mở ca, trả xe/nhận xe giữa ca (gồm km nhỏ hơn đồng hồ, vượt `+600 km`, còn chuyến chưa xong), kết thúc ca (đủ trường hợp và idempotent, người khác kết thúc ca) và điều hành kết thúc ca hộ. Kiểm tra: `cargo test --test driver_shifts` hỏng vì chưa có `actions::shifts`
- [x] 2.2 Cài đặt `OpenShift`, `ShiftError`, `shifts::open`, `shifts::leave_vehicle`, `shifts::take_vehicle`, `shifts::end` và `shifts::end_on_behalf` trong `src/actions/shifts.rs`. Kiểm tra: toàn bộ test ở 2.1 đạt
- [x] 2.3 Bổ sung vào `tests/driver_shifts.rs` các scenario hạn tự kết thúc ca (`deadline_for` với cả 7 bộ giờ gồm 01:30, 05:00, 07:30, 07:40, 20:30 giờ Việt Nam), tự kết thúc ca đến hạn (`auto_end_due` gồm chạy trễ lúc 01:30, ca X chưa đến hạn lúc 00:30, việc cuối sau giờ hạn 20:12, còn chuyến chưa xong, chuyến đã bàn giao, một ca lỗi không chặn ca kia) và km trả xe khi tự kết thúc (không lấy km do lái xe khác chạy). Kiểm tra: các test mới hỏng
- [x] 2.4 Cài đặt `AutoEndSummary`, `shifts::deadline_for`, `shifts::auto_end_due` trong `src/actions/shifts.rs` và đăng ký lịch mỗi 30 phút (`.without_overlapping_for(25.minutes()).on_one_runner()`) trong `src/console/mod.rs`. Kiểm tra: toàn bộ test ở 2.3 đạt
- [x] 2.5 Viết các test "cùng lúc" của `driver-shifts` (mở ca hai lần, trả xe vs bắt đầu chuyến, kết thúc ca vs nhận chuyến, lái xe vs điều hành kết thúc ca, tự kết thúc vs kết thúc/bắt đầu chuyến). Kiểm tra: `cargo test --test driver_shifts` đạt toàn bộ và tạm bỏ `lock_for_update` thấy test hỏng

## 3. Ghi mốc hành trình, thêm điểm trả, kết thúc và hủy chuyến đang chạy (`trip-checkpoints`)

- [x] 3.1 Viết `tests/trip_checkpoints.rs` cho mọi scenario của `trip-checkpoints` trừ phần "cùng lúc": bắt đầu có km, tự bắt đầu chuyến `pending` sớm 1 giây + ghi `sent_at`, chưa mở ca, thiếu km/đồng hồ, lái xe khác bị từ chối, chặn chồng mọi loại chuyến (gồm cả chuyến rỗng hai chiều và xe đang chờ bàn giao), thứ tự mốc và `stop_id` hợp lệ, trần `+100`/`+600 km`, km giao > rời điểm lấy, chặn giờ mốc tương lai/lùi giờ, chặn khi chuyến tạm dừng, thêm điểm trả (mở lại `delivered → delivering`, xóa `delivered_at`), kết thúc chuyến (chặn khi chưa giao xong), hủy chuyến đang chạy (đủ km và thiếu km) và tự nhận xe của chuyến khi đổi xe. Kiểm tra: `cargo test --test trip_checkpoints` hỏng vì chưa có `actions::checkpoints`
- [x] 3.2 Cài đặt `RecordCheckpoint`, `DriverDeliveryStop`, `CheckpointError`, `checkpoints::record`, `checkpoints::add_delivery_stop`, `checkpoints::complete` và `checkpoints::cancel_running` trong `src/actions/checkpoints.rs`. Kiểm tra: toàn bộ test ở 3.1 đạt
- [x] 3.3 Bổ sung các test "cùng lúc" vào `tests/trip_checkpoints.rs`: bấm trùng một mốc hai lần, ghi mốc vs báo sai km, kết thúc vs bàn giao, hủy đang chạy vs kết thúc (cả hai thứ tự). Kiểm tra: `cargo test --test trip_checkpoints` đạt toàn bộ

## 4. Bàn giao chuyến và nhận chuyến (`trip-handover`)

- [x] 4.1 Viết `tests/trip_handover.rs` cho mọi scenario của `trip-handover` trừ phần "cùng lúc": bàn giao chờ người nhận, bàn giao ngay cho người có ca mở (10.000/10.010/10.015/10.060), bàn giao cho người chưa mở ca, vượt trần `+100 km`, sai bước chuyến, bàn giao cho chính mình cùng ca, bàn giao chuyến bảo dưỡng (10.000/10.020/10.045), chọn và đổi người nhận trước khi mở chặng, từ chối đổi sau khi đã nhận, nhận chuyến sau khi mở ca, nhận lại chính chuyến ở ca sau, chưa mở ca, sai người được chỉ định, tự nhận chuyến khi người được chỉ định bấm mốc tiếp theo, và xác nhận bàn giao không tự đóng ca người giao. Kiểm tra: `cargo test --test trip_handover` hỏng vì chưa có `actions::handovers`
- [x] 4.2 Cài đặt `HandOver`, `HandoverError`, `handovers::hand_over`, `handovers::assign_receiver` và `handovers::receive` trong `src/actions/handovers.rs`, và nối `shifts::end_on_behalf` + `checkpoints::record` gọi đúng các hàm này. Kiểm tra: toàn bộ test ở 4.1 đạt
- [x] 4.3 Bổ sung các test "cùng lúc" vào `tests/trip_handover.rs`: hai người cùng bàn giao, hai lái xe cùng nhận chuyến chưa chỉ định người, nhận chuyến vs điều hành đổi người nhận. Kiểm tra: `cargo test --test trip_handover` đạt toàn bộ

## 5. Báo sai km và xử lý sửa km (`km-reports`)

- [x] 5.1 Viết `tests/km_reports.rs` cho mọi scenario của `km-reports` trừ phần "cùng lúc": lái xe hiện tại và lái xe đã bàn giao gửi báo cáo, trùng `system_km` (108.000), km âm / ghi chú 501 ký tự, người không liên quan bị từ chối, sửa mốc ở giữa chuyến (bộ 6 mốc 108.000…108.090 với 5 ca sửa), sửa mốc đầu kéo theo hạ mốc cuối chuyến liền trước (108.100→107.950), sửa chuyến chờ chạy chưa có mốc (108.000→108.150), hạ đồng hồ khi là chuyến mới nhất và giữ nguyên khi đã có chuyến mới hơn, sửa làm ngược thứ tự bị từ chối, từ chối có lý do và thiếu lý do. Kiểm tra: `cargo test --test km_reports` hỏng vì chưa có `actions::km_reports`
- [x] 5.2 Cài đặt `NewKmReport`, `CheckpointCorrection`, `ResolveKmReport`, `KmReportError`, `km_reports::report`, `km_reports::resolve` và `km_reports::reject` trong `src/actions/km_reports.rs`. Kiểm tra: toàn bộ test ở 5.1 đạt
- [x] 5.3 Bổ sung các test "cùng lúc" vào `tests/km_reports.rs`: gửi hai báo sai km cùng lúc, hai điều hành cùng xử lý / từ chối một báo cáo. Kiểm tra: `cargo test --test km_reports` đạt toàn bộ

## 6. Đối chiếu và kiểm tra chung

- [x] 6.1 Đối chiếu bảng "Phân loại test cũ" trong `design.md` với bốn file test mới; kiểm tra mọi chỗ ghi `trips.status` trong `src/` vẫn chỉ đi qua `trips::change_status` và chỉ duy nhất `km_reports::resolve` có thể hạ `vehicles.odometer_km`. Kiểm tra: mỗi dòng ở mục "Giữ" và "Đổi có chủ ý" đều có test đạt
- [x] 6.2 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run types:check`, `npm run check` và `npm run test:e2e`. Kiểm tra: tất cả đạt không có lỗi hay cảnh báo
