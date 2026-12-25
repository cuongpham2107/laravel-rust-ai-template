# Tasks

Mỗi nhóm bảng làm theo thứ tự: viết test, thấy test hỏng, rồi mới viết code. Test viết trước khi có model nên lần chạy đầu sẽ hỏng ở bước biên dịch; đó là kết quả đúng. Mỗi `#### Scenario` có một test, và test dữ liệu bị từ chối phải kiểm tra cả tên ràng buộc.

## 1. Chuyển sang PostgreSQL 16

- [x] 1.1 Thêm `compose.yaml` với một dịch vụ `postgres:16`, rồi bật lên. Kiểm tra: `psql` kết nối được và `SELECT version()` trả về 16. Không bật được thì dừng và báo người dùng
- [x] 1.2 Đổi `database-sqlite` thành `database-postgres` trong `Cargo.toml`, rút gọn `src/config/database.rs`, sửa `DB_CONNECTION` và `DATABASE_URL` trong `.env.example`. Kiểm tra: `cargo run -- migrate` chạy xong với hai biến này đặt trên dòng lệnh, và `cargo test` đạt như trước
- [x] 1.3 Cho `e2e.config.ts` dùng database `laravel_e2e`, tạo lại bằng `migrate:fresh --force`. Kiểm tra: `npm run test:e2e` đạt, database phát triển không đổi
- [x] 1.4 Thêm PostgreSQL 16 vào phần `rust` và `e2e` trong file CI, bỏ `DB_CONNECTION: sqlite`. Kiểm tra: tên biến và địa chỉ khớp `.env.example`; hai phần này đạt trên CI sau khi người dùng đẩy code lên
- [x] 1.5 Sửa mục "Bắt đầu" trong `README.md`: cách bật PostgreSQL và hai dòng cần sửa trong `.env`. Kiểm tra: làm đúng từng lệnh từ đầu thì mở được app

## 2. Khu vực, vùng, địa điểm và khách hàng

- [x] 2.1 Thêm `violated_constraint` vào `src/testing.rs` kèm test với email trùng của `users`. Kiểm tra: test trả về đúng tên ràng buộc unique
- [x] 2.2 Viết `tests/zone_locations.rs` cho mọi scenario của `zone-locations`, trừ "Đổi khu vực của đơn" (việc 4.1) và "Xóa vùng đang có bảng giá" (việc 6.1). Kiểm tra: `cargo test --test zone_locations` hỏng vì chưa có model
- [x] 2.3 Viết migration, model, enum, quan hệ và factory cho `areas`, `zones`, `locations`, `customers`, `customer_location`, `route_travel_times`. Kiểm tra: test ở 2.2 đạt

## 3. Tài khoản, lái xe, xe và giấy tờ

- [x] 3.1 Viết `tests/driver_vehicle_records.rs` cho mọi scenario của `driver-vehicle-records`, trừ hai scenario xóa lái xe và xóa xe đã chạy chuyến (việc 4.1). Kiểm tra: test hỏng vì chưa có model
- [x] 3.2 Sửa migration và model `users`, viết migration, model, enum, quan hệ và factory cho `drivers`, `vehicle_owners`, `vehicles`, `documents`. Kiểm tra: các test về tài khoản, lái xe và giấy tờ đạt; `api.rs` và `welcome.rs` vẫn đạt
- [x] 3.3 Viết phần tương tự cho `vehicle_positions`, `vehicle_gps_logs`, `vehicle_maintenance_jobs`, `vehicle_km_cycles`. Kiểm tra: toàn bộ test ở 3.1 đạt

## 4. Đơn, chuyến và lộ trình

- [x] 4.1 Viết `tests/order_trip_records.rs` cho các scenario về một đơn một chuyến, loại chuyến, giờ giao, một chuyến đang chạy, điểm lộ trình, mã tự cấp và "Xóa chuyến chưa chạy". Test "Hai người gán xe cho cùng đơn cùng lúc" dùng hai kết nối thật. Thêm test xóa lái xe, xóa xe đã chạy chuyến và "Đổi khu vực của đơn". Kiểm tra: test hỏng vì chưa có model
- [x] 4.2 Viết migration, model, enum, quan hệ và factory cho `orders`, `trips`, `route_stops`, gồm sequence, trigger cấp mã và các unique có điều kiện. Kiểm tra: test ở 4.1 đạt, gồm test tạo chuyến lúc 01:00 ngày 01/12/2026
- [x] 4.3 Chứng minh test "cùng lúc" có tác dụng: tạm bỏ unique trên `trips.order_id`, chạy test, rồi trả lại. Kiểm tra: test hỏng khi bỏ và đạt khi trả lại

## 5. Ca trực, chặng lái và mốc

- [x] 5.1 Viết `tests/shift_km_records.rs` cho mọi scenario của `shift-km-records`, và thêm vào `tests/order_trip_records.rs` các scenario về mốc và "Xóa chuyến đã chạy". Hai test "cùng lúc" dùng hai kết nối thật; test nhận chuyến và kết thúc ca thử cả hai thứ tự. Kiểm tra: test hỏng vì chưa có model
- [x] 5.2 Viết migration, model, enum, quan hệ và factory cho `driver_shifts`, `shift_vehicles`, `trip_legs`, `overtime_registrations`, gồm các cột tự tính và hai trigger khóa ca. Kiểm tra: các test về ca và chặng đạt, gồm ca bắt đầu lúc 01:00, 05:59 và 06:00
- [x] 5.3 Viết phần tương tự cho `trip_checkpoints`, `trip_photos`, `trip_km_reports`. Kiểm tra: toàn bộ test ở 5.1 đạt
- [x] 5.4 Tạm bỏ lần lượt unique ca đang mở và trigger khóa ca, chạy hai test "cùng lúc", rồi trả lại. Kiểm tra: test hỏng khi bỏ và đạt khi trả lại

## 6. Bảng giá

- [x] 6.1 Viết `tests/pricing_tables.rs` cho mọi scenario của `pricing-tables`, trong đó "Hai người cùng lưu giá trùng ngày" dùng hai kết nối thật, và thêm "Xóa vùng đang có bảng giá" vào `tests/zone_locations.rs`. Kiểm tra: test hỏng vì chưa có model
- [x] 6.2 Viết migration (bật `btree_gist`), model, enum, quan hệ và factory cho `freight_rates`, `freight_rate_tiers`, `waiting_fee_rates`, `waiting_fee_tiers`. Kiểm tra: các test về giá cước và phí chờ đạt
- [x] 6.3 Viết phần tương tự cho `fee_types`, `fee_rates`, `fee_rate_places`. Kiểm tra: toàn bộ test ở 6.1 đạt
- [x] 6.4 Tạm bỏ ràng buộc chống trùng ngày, chạy test "cùng lúc", rồi trả lại. Kiểm tra: test hỏng khi bỏ và đạt khi trả lại

## 7. Cước tạm tính và chốt cước

- [x] 7.1 Viết `tests/trip_settlement.rs` cho mọi scenario của `trip-settlement`. Hai test "cùng lúc" dùng hai kết nối thật. Kiểm tra: test hỏng vì chưa có model
- [x] 7.2 Viết migration, model, enum, quan hệ và factory cho `trip_charges`, `trip_charge_notes`, `trip_charge_waits`, `trip_charge_fees`. Kiểm tra: các test về tổng tiền và phí theo điểm đạt
- [x] 7.3 Viết phần tương tự cho `trip_settlements`, `trip_settlement_items`, gồm các trigger chống sửa, chống xóa và khóa cước tạm tính. Kiểm tra: toàn bộ test ở 7.1 đạt
- [x] 7.4 Tạm bỏ lần lượt unique bản chốt còn hiệu lực và trigger khóa cước, chạy hai test "cùng lúc", rồi trả lại. Kiểm tra: test hỏng khi bỏ và đạt khi trả lại

## 8. Kiểm tra chung

- [x] 8.1 Viết `tests/model_factories.rs`: tạo một dòng bằng factory cho cả 38 bảng, đọc lại, tải thử mọi quan hệ và lưu thử mọi giá trị của từng enum. Kiểm tra: test đạt và không thiếu bảng nào
- [x] 8.2 So database vừa tạo với danh sách ràng buộc R1–R22 và index ở mục 5.5, 5.6 của `docs/thiet-ke-database.md`. Kiểm tra: mọi mục đều có trong database; chỗ nào khác thì sửa code, hoặc sửa `design.md` kèm lý do
- [x] 8.3 Chạy `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, `npm run test:e2e`. Kiểm tra: tất cả đạt
- [x] 8.4 Review code bằng rust-reviewer và phần SQL bằng security-reviewer. Kiểm tra: không còn lỗi mức CRITICAL hoặc HIGH

## 9. Hai quy tắc thêm sau khi review

- [x] 9.1 Viết test cho "Số tiền của bản chốt phải cộng đúng" và "Có km cuối mà thiếu km đầu", rồi thêm hai ràng buộc. Kiểm tra: test hỏng trước khi thêm, đạt sau khi thêm, và mọi bước ở 8.3 vẫn đạt

## 10. Sửa sau khi đối chiếu code với đặc tả

- [x] 10.1 Viết test cho các scenario mới: ngày cuối trước ngày đầu (giá cước và phí chờ), giá một ngày, kết thúc chặng thiếu km cuối, xe thuê ngoài không có số km, chốt và xóa cước cùng lúc. Thêm test xóa cước không khóa dòng chuyến. Kiểm tra: test cho quy tắc chưa có thì hỏng
- [x] 10.2 Thêm hai ràng buộc ngày, ràng buộc km cuối, và bỏ khóa dòng chuyến khi xóa cước. Kiểm tra: test ở 10.1 đạt và mọi bước ở 8.3 vẫn đạt
