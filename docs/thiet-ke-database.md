# Thiết kế database TMS cho bản Laravel Rust

| | |
| --- | --- |
| Nguồn phân tích | `tms-asgt`, commit `4f22c37be06f096efcab633d9e7b7058b909658e` (25/12/2026) |
| Cách làm | Chỉ đọc code. Không mở `.env`, không kết nối database thật, không chạy app |
| Đích | PostgreSQL 16, laravel-rust 0.5.0 |
| Trạng thái | Bản 3, sửa theo 9 yêu cầu và 5 câu trả lời ngày 25/12/2026. Chưa có code. Các quyết định nằm ở mục 9 |

**Cách đọc bằng chứng.** `Trip.php:317` là tên file và số dòng trong `app/`. `mig 000032:28` là dòng 28 của file `database/migrations/2026_01_01_000032_*`. Migration mới hơn được ghi bằng ngày giờ, ví dụ `mig 2026_12_10_090000:12`.

**Đã thử và chưa thử.** Mọi ràng buộc ở mục 5.5 đã chạy trên một PostgreSQL 16 tạm trong bộ nhớ, với dữ liệu tự đặt: 93 phép thử, 65 trường hợp sai đều bị chặn, 28 trường hợp hợp lệ đều được nhận. Cách chọn giá chờ theo nơi, số tấn và kiểu chờ cũng đã thử 31 tình huống, trong đó có đủ 12 trường hợp kiểm thử của commit `bc1f1c92`. Chưa thử trên dữ liệu thật. Số lượng địa điểm, khu vực, giá trong tài liệu đếm từ **dữ liệu mẫu trong repo** (`database/seeders/data`), có thể khác hệ thống thật.

---

## 1. Kết luận chính

1. Cả 9 yêu cầu đều làm được mà vẫn giữ logic hiện tại. Từ 28 bảng nghiệp vụ thành 38.
2. Ba ý xuyên suốt bản này:
   - **Mỗi sự thật lưu một chỗ.** Trạng thái đơn suy ra từ chuyến. Km chỉ lưu ở chặng lái. Giờ đến/rời chỉ lưu ở mốc.
   - **Tiền có hai tầng.** `trip_charges` là tạm tính, còn đổi được. `trip_settlements` là giá cuối, database chặn sửa.
   - **Lộ trình tách khỏi chuyến.** Thêm nhiều điểm lấy, nhiều điểm trả không phải sửa bảng `trips`.
3. Hai chỗ cần bạn xem kỹ, vì dữ liệu cũ không khớp hẳn với yêu cầu:
   - Khu vực chỉ để **phân loại chuyến khi tạo đơn**, giá tính theo **vùng**. NBA có mặt ở cả hai bảng (mục 3.4).
   - Hiện không ghi km lúc vào ca, nên chưa biết lái xe chạy bao nhiêu km ngoài chuyến (mục 3.9).
4. **Project Rust phải chuyển sang PostgreSQL trước khi viết bảng nào.** Hiện nó dùng SQLite (`Cargo.toml:13`, `src/config/database.rs:10`). App cũ test bằng SQLite (`phpunit.xml:27`) nhưng chạy thật bằng PostgreSQL, nên test không phát hiện được lỗi chọn giá ở mục 3.5.

---

## 2. Chín yêu cầu và cách đáp ứng

| # | Yêu cầu | Bảng mới | Mục |
| --- | --- | --- | --- |
| 1 | Bảng lái xe riêng, `users` chỉ để đăng nhập | `users`, `drivers` | 3.1 |
| 2 | Một bảng giấy tờ cho xe và lái xe | `documents` | 3.2 |
| 3 | Đơn và chuyến 1–1 | `trips.order_id` duy nhất | 3.3 |
| 4 | Khu vực → vùng → địa điểm | `areas`, `zones`, `locations` | 3.4 |
| 5 | Thiết kế lại chi phí chuyến | `fee_types`, `fee_rates`, `trip_charges` và 3 bảng chi tiết | 3.5 |
| 6 | Trạng thái đơn và chuyến đồng bộ | Một trạng thái duy nhất ở `trips` | 3.6 |
| 7 | Đổi tên bảng kê, thành giá cuối không ai sửa được | `trip_settlements` | 3.7 |
| 8 | Chuyến không chứa lộ trình | `route_stops` | 3.8 |
| 9 | Thiết kế lại ca, tính được km từng ca | `driver_shifts`, `shift_vehicles`, `trip_legs` | 3.9 |

---

## 3. Thiết kế chi tiết

### 3.1. `users` và `drivers`

- **Vấn đề.** `users` chứa cả đăng nhập, hồ sơ, giấy tờ và phân công xe. Phân công xe nằm ở 4 cột, đồng bộ bằng code nên lệch được: gán lái xe A vào ca chẵn của xe 2 thì hồ sơ A đổi sang xe 2, nhưng xe 1 vẫn ghi A.
- **Bằng chứng.** mig 000000:21-45; `Vehicle.php:58-61` cập nhật thẳng bảng `users`; `current_driver_id` chỉ ghi tay nhưng được đọc ở nhiều nơi, ví dụ `DriverDutyReport.php:277`.

| Bảng | Cột |
| --- | --- |
| `users` | `name, email, phone, employee_code, password, is_active, email_verified_at, remember_token, fcm_token, fcm_token_updated_at` |
| `drivers` | `user_id, date_of_birth, address, avatar, station, vehicle_id, work_shift` |

- **Vì sao `phone` và `employee_code` ở lại `users`.** App điện thoại cho đăng nhập bằng email, số điện thoại **hoặc** mã nhân viên (`AuthController.php:52-63`). Nhân viên văn phòng cũng dùng hai cột này.
- **Phân công xe.** Chỉ còn ở `drivers.vehicle_id` và `drivers.work_shift`, có `UNIQUE (vehicle_id, work_shift)`. Bỏ `even_driver_id`, `odd_driver_id`, `current_driver_id`. "Ai đang lái" lấy từ ca đang mở, không có thì theo ngày chẵn/lẻ.
- **Lái xe thuê ngoài** không có tài khoản, vẫn ghi tên ở `trips.external_driver_name` như hiện nay.
- **Lợi ích.** Quyền xem tài khoản tách khỏi hồ sơ lái xe. Hết lệch phân công.
- **Cái giá.** Muốn lấy tên lái xe phải nối `drivers` với `users`. Khi chuyển dữ liệu, `drivers.id` lấy bằng `users.id` cũ để mọi `driver_id` còn đúng. Người tạo mới về sau sẽ có hai số khác nhau, nên code không được dùng lẫn hai mã.

### 3.2. `documents`: một bảng giấy tờ

- **Vấn đề.** Giấy tờ lái xe chiếm 15 cột trong `users`. Giấy phép hàng nguy hiểm của xe nằm ngoài `vehicle_documents` (mig 000020:42-45). Trạng thái "sắp hết hạn" được lưu cứng dù đổi theo ngày, và không có job nào cập nhật (`VehicleDocumentForm.php:62`, `VehicleDocumentImporter.php:206`).

| Cột | Ghi chú |
| --- | --- |
| `driver_id`, `vehicle_id` | Đúng một trong hai có giá trị |
| `doc_type` | Lái xe: `driving_license`, `national_id`, `aviation_security`, `dangerous_goods_cert`. Xe: `registration`, `inspection`, `dangerous_goods_permit` |
| `number, issued_by, issued_on, expires_on, license_class` | `license_class` chỉ dùng cho bằng lái |
| `renewal_cost, last_renewed_on, images, notes, created_by, deleted_at` | |

- **Trạng thái tính khi đọc:** hạn trước hôm nay là quá hạn; còn 30 ngày trở xuống là sắp hết hạn. "Hôm nay" theo giờ Việt Nam.
- **Lợi ích.** Một truy vấn cho mọi cảnh báo. Lưu được lịch sử gia hạn. Thêm loại giấy mới không cần thêm cột.
- **Cái giá.** CCCD nằm chung bảng với đăng kiểm xe, nên phân quyền phải xét theo `doc_type`: người quản lý xe không được thấy CCCD.

### 3.3. Đơn và chuyến 1–1

- **Hiện nay.** `orders.trip_id` đã là duy nhất (mig 000032:28). Phần "nhiều đơn một chuyến" chỉ là code còn sót; `trip_sequence` không nơi nào ghi.
- **Đề xuất.** Chuyển khóa sang `trips.order_id UNIQUE`. Chuyến có hàng bắt buộc có đơn; chuyến rỗng và chuyến bảo dưỡng bắt buộc không có đơn.

| Tình huống | Đơn | Chuyến |
| --- | --- | --- |
| Đơn nháp | Có | Chưa có |
| Đã gán xe trở đi | Có | Đúng 1 |
| Thu hồi đơn | Về nháp | Xóa chuyến, như hiện nay (`OrderDispatchService.php:73-90`) |
| Xe chạy rỗng, đi bảo dưỡng | Không có | Có |

- **Lợi ích.** Database không cho một đơn có hai chuyến, cũng không cho chuyến có hàng thiếu đơn.
- **Cái giá.** Code cũ viết theo "chuyến có nhiều đơn" (`$trip->orders()`) phải viết lại thành một đơn.

### 3.4. `areas` → `zones` → `locations`

- **Vấn đề.** Khu vực của địa điểm nằm ở cả `locations.area_id` và bảng `area_location`, nên phải tìm ở hai nơi (`OrderForm.php:248-249`). Vùng tính cước `billing_zones` không thuộc khu vực nào.
- **Đã xác nhận ngày 25/12/2026.** Khu vực chỉ để phân loại chuyến khi tạo đơn. Mọi loại giá tính theo vùng, hoặc theo địa điểm khi cần riêng hơn.

| Bảng | Dùng để | Dữ liệu |
| --- | --- | --- |
| `areas` | Phân loại chuyến khi tạo đơn (`orders.area_id`), lọc và thống kê | Giữ nguyên 6 khu vực cũ: NBA, TN, BN, NBO, PROVINCE, ASG (Hàng GOM) |
| `zones` | **Tính giá**, có `area_id` | 243 vùng cũ |
| `locations` | Địa điểm, có `zone_id`, không còn `area_id` | 252 địa điểm |

- **NBA có hai bản ghi**, một ở `areas` và một ở `zones`. Hai bản ghi độc lập: đổi khu vực của đơn không làm đổi giá.
- **Khu vực ASG còn ảnh hưởng thời gian, không ảnh hưởng tiền.** Đơn HHHK khu vực ASG, một điểm trả: phần đi lâu hơn định mức được tính là chờ lấy hàng thay vì chờ vào kho (`TripExcelExportService.php:1137-1152`). Ví dụ đóng hàng 30 phút, đi 90 phút, định mức 60 phút: bảng tổng hợp ghi đóng hàng 60, di chuyển 60, vào kho 0. Bản mới giữ quy tắc này, đánh dấu bằng `areas.excess_travel_as_loading` thay vì so chữ "ASG".
- **Xưởng, trạm đăng kiểm** (`loc_type = bdsc`) không có vùng, vì form cũ ẩn ô này (`LocationForm.php:81`). Mọi loại địa điểm khác bắt buộc có vùng.
- **Vùng NBA chính là vùng "NỘI BÀI" hiện nay**, chỉ khác cách đặt tên (đã xác nhận 25/12/2026). Giữ một bản ghi, nên giá cũ vẫn dùng được. "KCN NBA" và "KCN NỘI BÀI" là hai vùng khác, giữ nguyên.
- **Khu vực NBA rộng hơn vùng NBA.** Trong dữ liệu mẫu, khu vực NBA có 20 địa điểm nhưng chỉ 7 thuộc vùng "NỘI BÀI"; số còn lại ở Quang Minh, Thăng Long, Đông Anh… Giá đặt cho vùng NBA không áp dụng cho các nơi đó.
- **Khi chuyển dữ liệu.** Một địa điểm cũ có thể thuộc hai khu vực, ví dụ NBA và Hàng GOM. Khi suy ra khu vực của vùng thì coi ASG là NBA và NBO là TN. Còn phải xử lý bằng tay:
  - 2 vùng nằm ở hai khu vực: KCN Quang Minh và KCN Thăng Long. Người dùng tự chọn, chọn lại lúc nào cũng được.
  - 24 địa điểm chưa có vùng. Tạm xếp vào vùng "Chưa xếp" của từng khu vực. Vùng này không có giá nên đơn không ra cước, giống hiện nay.
  - 172 vùng chưa có địa điểm nào, nên người dùng cũng phải chọn khu vực.
  - 2 mã địa điểm bị trùng trong dữ liệu mẫu: DBG (id 1170, 1224) và RQ (id 1171, 1221), cùng ở KCN Yên Bình. Mã mới không được trùng, nên gộp lại (quyết định 15 ở mục 9).

**Các cột:**

| Bảng | Cột |
| --- | --- |
| `areas` | `code` (không trùng), `name`, `type`, `color`, `sort_order`, `is_active`, `excess_travel_as_loading` |
| `zones` | `area_id`, `code` (không trùng), `name` (không trùng), `notes`, `is_active` |
| `locations` | `zone_id`, `code` (không trùng), `name`, `address`, `statement_address`, `old_address`, `loc_type`, `lat`, `lng`, `geofence_type`, `geofence_radius_m`, 4 cột biên hình chữ nhật, `is_active` |

- **Tính tiền.** Vẫn tra giá theo vùng đi → vùng đến như bạn muốn. Hiện code đã làm vậy (`OrderChargeCalculator.php:297-298`), nên kết quả không đổi.
- **Lợi ích.** Mỗi địa điểm có một đường duy nhất lên khu vực. Đổi vùng của địa điểm thì khu vực tự đúng.
- **Cái giá.** Khu vực ASG (Hàng GOM) và NBO không có vùng riêng, nên khi tạo đơn hai loại này, ô chọn địa điểm hiện tất cả địa điểm thay vì danh sách ngắn như hiện nay.

### 3.5. Chi phí của một chuyến

Chia làm ba lớp. Lớp sau lấy số từ lớp trước, không có chiều ngược lại.

```text
+------------------+      +------------------+      +-------------------+
| 1. BANG GIA      | ---> | 2. TAM TINH      | ---> | 3. CHOT           |
| freight_rates    |      | trip_charges     |      | trip_settlements  |
| waiting_fee_rates|      | + phieu giao     |      | + dong chi tiet   |
| fee_rates        |      | + gio cho        |      |                   |
|                  |      | + phi khac       |      |                   |
| sua luc nao cung |      | tinh lai duoc    |      | khong sua duoc    |
| duoc             |      |                  |      |                   |
+------------------+      +------------------+      +-------------------+
```

**Vấn đề của bản cũ**

- Giá, bậc phí, danh sách địa điểm nằm trong JSON (`FreightRate.php:135-177`, `WaitingFeeRate.php:57-84`, `FeeType.php:88-107`). Database không chặn được bậc trùng hay địa điểm đã xóa.
- Phí khác chỉ gắn với cả đơn, không biết của điểm nào. Người dùng phải viết địa điểm vào tên: một khách có 4 dòng "rớt điểm" khác nhau (trong khu Nội Bài 50.000, ngoài khu 100.000, ALSE 400.000, SUPERPORT 500.000).
- `fee_types` vừa là danh mục vừa là đơn giá riêng của từng khách.
- Phút chờ chỉ lưu tổng, không biết chờ ở điểm nào.
- **Phí chờ không theo nơi chờ được.** Bảng phí chờ chỉ có khách và loại phụ phí. Muốn miễn phí ở NBA, người dùng phải tạo loại phụ phí tên "CLC/SDV NBA" (`SurchargeType.php:17`) rồi nhập 9.999 phút miễn phí. Khi nhập từ Excel, dòng miễn phí phụ thuộc nơi chờ bị lấy mức thấp nhất (`FreightRateExcelImporter.php:504-506`), nên khách có thể bị tính thừa.

**Lớp 1 – bảng giá**

| Bảng | Nội dung |
| --- | --- |
| `freight_rates` + `freight_rate_tiers` | Bảng giá vùng → vùng theo khách, loại hàng, ngày hiệu lực. Mỗi dòng giá gồm **số tấn hoặc khoảng tấn – loại xe – giá** |
| `waiting_fee_rates` + `waiting_fee_tiers` | Phí chờ theo khách, **nơi chờ** (địa điểm hoặc vùng), **lấy hàng hay trả hàng**, và **kiểu chờ** (nổ máy, không nổ máy, không phân biệt); mỗi số tấn hoặc khoảng tấn có đơn giá và phút miễn phí |
| `fee_types` | Danh mục: mã, tên. Ví dụ: nâng hạ, bốc xếp, vé cao tốc |
| `fee_rates` + `fee_rate_places` | Đơn giá phí khác: khách (trống = dùng chung), cách tính, số tiền, tự cộng hay không, và nơi áp dụng (địa điểm hoặc vùng) |

**Giá theo tấn và loại xe.** Loại xe chuyển từ bảng giá xuống từng dòng giá. Một tuyến chỉ còn một bảng giá:

| Số tấn | Loại xe | Giá |
| --- | --- | --- |
| 10 | Mọi loại xe | 2.125.000 |
| 10 | Cánh dơi | 2.645.000 |

- Xe cánh dơi 10 tấn lấy 2.645.000. Xe khác 10 tấn lấy 2.125.000. Có dòng đúng loại xe thì luôn lấy dòng đó trước.
- Màn hình nhập được chọn nhiều loại xe cùng giá một lúc; hệ thống lưu mỗi loại một dòng.
- Database không cho hai giá cùng số tấn và cùng loại xe trong một bảng giá.
- **Khác bản cũ.** Ghi chú trong code cũ cũng nói ưu tiên giá đúng loại xe (`OrderChargeCalculator.php:293`), nhưng câu sắp xếp (`OrderChargeCalculator.php:331`) trên PostgreSQL lại đưa giá chung lên trước. Cước tính mới của 6 tuyến có giá xe cánh dơi sẽ cao hơn. Cước cũ được chép nguyên, không tính lại.

**Số tấn cố định hoặc khoảng tấn.** Cả giá cước và phí chờ đều nhập được hai kiểu:

| Kiểu | Ví dụ | So với |
| --- | --- | --- |
| Cố định | 5 tấn | Tải trọng xe tính cước |
| Khoảng | Từ 4 đến 7 tấn; từ 7 tấn trở lên | Số kg hàng tính cước, đổi ra tấn |
| Mọi số tấn (chỉ phí chờ) | Để trống | Dùng khi không có dòng nào khớp hơn |

- **Mốc giữa hai khoảng** thuộc khoảng sau: đúng 4 tấn thì vào khoảng 4–7, không vào 3–4. Mốc cuối cùng vẫn được tính: đúng 7 tấn vẫn thuộc khoảng 4–7 nếu không có khoảng nào tiếp theo. Giống cách hiện nay (`FreightRate.php:145-153`).
- **Giá cước:** mỗi bảng giá chọn một kiểu ở `pricing_method`, như hiện nay. Theo khoảng thì cộng giá của từng phiếu giao hàng.
- **Phí chờ:** một bảng phí chờ được có cả hai kiểu. Thứ tự chọn dòng:

| Chuyến | Tìm lần lượt |
| --- | --- |
| Tính cước theo khoảng, đã nhập kg | Dòng khoảng theo **tổng kg các phiếu** → dòng cố định theo số tấn tính cước → dòng mọi số tấn |
| Tính cước theo khoảng, chưa nhập kg | Dòng cố định → dòng khoảng, đều theo số tấn tính cước → dòng mọi số tấn |
| Tính cước theo xe | Dòng cố định → dòng mọi số tấn. Chỉ dùng dòng khoảng khi bảng phí không có dòng cố định nào |

- **Không còn phải đổi khoảng tấn về tấn.** Bảng phí chờ cũ chỉ nhập được số tấn cố định, trong khi cước đã tính theo khoảng. Vì vậy commit `bc1f1c92` phải viết cứng cách quy đổi trong code (`OrderChargeCalculator.php:32-42`). Bản mới nhập thẳng khoảng tấn vào bảng phí chờ, nên bỏ hẳn bước quy đổi. Kế toán tự sửa mốc và tự thêm mức trên 7 tấn.

Khi chuyển dữ liệu, quy đổi cũ thành các dòng sau, kết quả không đổi:

| Hàng nặng | Commit đang quy về xe | Dòng khoảng mới |
| --- | --- | --- |
| Dưới 2 tấn | 2,5 tấn | 0 – 2 |
| Từ 2 đến dưới 3 tấn | 3,5 tấn | 2 – 3 |
| Từ 3 đến dưới 4 tấn | 5 tấn | 3 – 4 |
| Từ 4 đến 7 tấn | 8 tấn | 4 – 7 |

**Phí chờ theo nơi: miễn phí hoặc giá riêng.** Mỗi điểm lấy, điểm trả tự tìm dòng giá của nó. Người dùng chỉ khai báo một lần:

| Khách | Nơi chờ | Áp dụng cho | Số tấn | Miễn phí | Giá mỗi khối |
| --- | --- | --- | --- | --- | --- |
| ASG | Mọi nơi | Lấy và trả hàng | 10 | 60 phút | 100.000 |
| ASG | Vùng NBA | Lấy hàng | Mọi số tấn | – | **0** (miễn phí hết) |

- Đã xác nhận ngày 25/12/2026: **khách ASG lấy hàng ở NBA thì miễn phí chờ**. Trả hàng ở NBA vẫn tính. Dòng miễn phí đặt ở vùng NBA, hoặc ở từng địa điểm. Không đặt giá theo khu vực.
- "Miễn phí" là một dòng có giá 0 cho mọi số tấn. Không cần nhập 9.999 phút.
- Khách để trống nghĩa là mọi khách. Dòng để trống khách thì bắt buộc có nơi chờ.
- Cũng đặt được mức khác, ví dụ ở Kho ASG miễn phí 120 phút rồi mới tính tiền.

**Khi nhiều dòng cùng khớp, dòng cụ thể hơn thắng:**

1. Nơi chờ: địa điểm → vùng → mọi nơi.
2. Cùng nơi thì dòng riêng của khách thắng dòng mọi khách.
3. Sau đó: đúng loại phụ phí thắng mọi loại; "chỉ lấy hàng" hoặc "chỉ trả hàng" thắng "cả hai"; đúng kiểu chờ thắng "không phân biệt".

Ví dụ chuyến 10 tấn của ASG: chờ lấy hàng ở NBA 150 phút, chờ trả hàng ở Núi Pháo 130 phút. Khối 60 phút, cho qua 29 phút lẻ.

| | Lấy hàng | Trả hàng | Phí chờ |
| --- | --- | --- | --- |
| Chưa khai báo miễn phí | 150 − 60 = 90 phút | 130 − 60 = 70 phút | 160 phút → 3 khối → 300.000 |
| Miễn phí lấy hàng ở NBA | 0 đ | 130 − 60 = 70 phút | 70 phút → 1 khối → **100.000** |

**Kiểu chờ: nổ máy và không nổ máy.** Hàng lạnh của ASGS (VFC) có hai kiểu chờ, mỗi kiểu một giá. Kiểu chờ độc lập với lấy hàng hay trả hàng. Ví dụ xe 1,25 tấn, khối 60 phút:

| Khách | Kiểu chờ | Miễn phí | Giá mỗi khối |
| --- | --- | --- | --- |
| ASGS (VFC), hàng lạnh | Nổ máy | 30 phút | 100.000 |
| ASGS (VFC), hàng lạnh | Không nổ máy | 60 phút | 50.000 |

Ví dụ chờ lấy hàng 120 phút không nổ máy, chờ trả hàng 90 phút có nổ máy:

| | Phút tính tiền | Phí |
| --- | --- | --- |
| Lấy hàng, không nổ máy | 120 − 60 = 60 | 1 × 50.000 |
| Trả hàng, nổ máy | 90 − 30 = 60 | 1 × 100.000 |
| **Bản mới** | | **150.000** |
| App cũ: mọi phút đều nhân giá nổ máy | 120 | 2 × 100.000 = 200.000 |

- **Khác bản cũ, đã xác nhận.** Code cũ chỉ lấy phút miễn phí riêng, còn giá luôn lấy của dòng có `id` nhỏ nhất (`OrderChargeCalculator.php:433`). Cước cũ được chép nguyên, không tính lại.
- **Phải biết điểm đó nổ máy hay không.** App cũ không lưu điều này. Bản mới lưu ở `trip_charge_waits.waiting_mode`, mỗi điểm một kiểu.
- **Kế toán chọn kiểu chờ ở màn hình bảng kê**, cho từng điểm, trước khi chốt. Chọn xong thì phí chờ tính lại ngay. Khi chốt, kiểu chờ được chép sang `trip_settlement_items` cùng số tiền. Không cần gợi ý từ GPS.
- Chỉ khách có giá theo kiểu chờ mới phải chọn. Chưa chọn thì hiện "chưa chọn kiểu chờ" và chưa cho chốt cước.

**Phí khác cũng dùng cách này.** Ví dụ phí bốc xếp tự cộng 200.000 đ cho mọi nơi, thêm dòng 0 đ ở vùng NBA thì vùng NBA được miễn. App cũ không làm được: phí 0 đ bị bỏ qua và quay về lấy phí chung (`OrderChargeCalculator.php:159`).

**Lớp 2 – tạm tính**

| Bảng | Nội dung |
| --- | --- |
| `trip_charges` | Một dòng mỗi chuyến: giá gốc, các hệ số %, phụ phí nhiên liệu, phí chờ, phí khác, VAT, tổng |
| `trip_charge_notes` | Từng phiếu giao hàng: số phiếu, kg thực, kg tính cước (`OrderChargeCalculator.php:255-269`) |
| `trip_charge_waits` | Giờ chờ **từng điểm**: phút đóng/hạ hàng, phút xếp hàng vào kho, kiểu chờ, phút miễn phí, phút tính tiền, đơn giá và dòng giá đã dùng. Nhìn vào là biết vì sao điểm đó miễn phí |
| `trip_charge_fees` | Phí khác: loại phí, số lượng, đơn giá, số tiền, ghi chú, `is_auto` (tự cộng hay nhập tay), và `stop_id` |

`trip_charge_fees.stop_id` trống nghĩa là phí của cả chuyến. Có giá trị nghĩa là phí của riêng điểm lấy hoặc điểm trả đó.

Ví dụ một chuyến 1 điểm lấy, 2 điểm trả:

| Dòng | Điểm | Số tiền |
| --- | --- | --- |
| Cước vùng Nội Bài → Núi Pháo | | 1.294.000 |
| Phí chờ: 70 phút tính tiền | 3 điểm cộng lại | 100.000 |
| Nâng hạ, nhập tay | Điểm lấy | 200.000 |
| Bốc xếp, nhập tay | Điểm trả 2 | 150.000 |
| Vé cao tốc, nhập tay | Cả chuyến | 90.000 |
| **Cộng trước VAT** | | **1.834.000** |

**Phí chờ vẫn chia khối trên tổng phút, không chia theo từng điểm.** Ví dụ khối 60 phút, cho qua 29 phút lẻ, 100.000 đ/khối. Điểm lấy vượt 30 phút, điểm trả 1 vượt 40 phút, điểm trả 2 không vượt:
- Cách hiện nay: 30 + 40 = 70 phút → 1 khối → **100.000 đ**.
- Nếu chia theo điểm: 1 khối + 1 khối → 200.000 đ. Sẽ sai so với bản cũ, nên không làm.
- Các điểm có **đơn giá khác nhau** thì cộng phút theo từng mức giá rồi mới chia khối. Mọi điểm cùng giá thì kết quả y như hiện nay.

- **Lợi ích.** Biết rõ từng đồng thuộc điểm nào. Bảng giá được database chặn trùng. Thêm loại phí mới không cần sửa code.
- **Cái giá.** Màn hình sửa giá phải lưu bảng cha và bảng con trong một giao dịch. 4 dòng "rớt điểm" cũ phải gắn lại điều kiện bằng tay nếu muốn hệ thống tự cộng.

### 3.6. Trạng thái: chỉ lưu ở chuyến

- **Vấn đề.** `orders.status` có 7 giá trị, `trips.status` có 10, và hơn 10 file trong code ghi trạng thái đơn. Có hẳn một service 693 dòng để sửa lại khi lệch (`DeliveryProgressSyncService.php:182-203`). Hủy từ màn hình đơn và từ màn hình chuyến cho kết quả khác nhau (`TripCancellationService.php:30-87`).
- **Đề xuất.** Bỏ `orders.status`. Trạng thái đơn được tính từ chuyến, nên không thể lệch.

**Trạng thái chuyến mới:** `pending`, `started`, `delivering`, `delivered`, `handover`, `completed`, `cancelled`. Bước "đã đến điểm lấy", "đã đến điểm trả" bỏ khỏi trạng thái vì mốc của từng điểm đã ghi. Khi có 3 điểm trả thì một chữ "đã đến" cũng không nói được là đến điểm nào.

| Chuyến cũ | Chuyến mới | Đơn hiển thị | Ghi chú |
| --- | --- | --- | --- |
| (chưa có) | (chưa có) | Nháp | Có `orders.cancelled_at` thì là Đã hủy |
| `pending`, chưa gửi | `pending`, `sent_at` trống | Đã gán | Thu hồi được về Nháp khi chưa bắt đầu (chốt 25/12/2026) |
| `pending`, đã gửi | `pending`, có `sent_at` | Đã gửi | Thu hồi được về Nháp khi chưa bắt đầu |
| `started`, `arrived_pickup` | `started` | Đã gửi | Giống hiện nay: chưa rời điểm lấy thì đơn vẫn là Đã gửi |
| `delivering`, `arrived_delivery` | `delivering` | Đang vận chuyển | Bắt đầu khi rời điểm lấy **cuối cùng** |
| `delivered` | `delivered` | Hoàn thành | Trả xong mọi điểm, chưa bấm Kết thúc. Lúc này tính cước |
| `completed` | `completed` | Hoàn thành | |
| `driver_swap` | `handover` | Chờ đổi lái | Nhận xong thì trở lại bước trước, dựa vào mốc |
| `cancelled` | `cancelled` | Đã hủy | Nếu đã giao xong rồi mới hủy chuyến thì đơn vẫn Hoàn thành, như hiện nay |
| `return_trip` | `started`, `kind = empty` | – | Chuyến rỗng, không có đơn |

- **Quy tắc ngắn gọn.** Đơn hoàn thành khi `trips.delivered_at` có giá trị. Lái xe thêm điểm trả thì xóa `delivered_at`, đơn tự quay về Đang vận chuyển.
- **Tạm dừng** không phải trạng thái: chuyến tạm dừng khi còn báo cáo sai km chưa xử lý. Bỏ `is_paused`.
- **Một hàm duy nhất** được đổi `trips.status`. App, web và tác vụ tự động đều gọi hàm này.
- **Lợi ích.** Không còn việc đồng bộ. **Cái giá.** Lọc đơn theo trạng thái phải nối với `trips`; khóa duy nhất trên `order_id` giúp việc nối nhanh. App điện thoại đang đọc tên cũ, nên API phải trả tên cũ cho đến khi app cập nhật.

### 3.7. `trip_settlements`: giá cuối của chuyến

- **Tên mới.** "Bảng kê" đổi thành **chốt cước chuyến**: `trip_settlements` và `trip_settlement_items`. Mỗi chuyến một dòng. Tờ bảng kê gửi khách là danh sách các dòng này, lọc theo khách và kỳ hoặc theo số hóa đơn.
- **Vấn đề của bản cũ.** Khóa sau khi xuất là tùy chọn, mặc định tắt (`TripStatisticsReport.php:500-504`). Dù đã khóa, xuất lại vẫn đọc địa chỉ, tên phí và tính lại phút chờ theo dữ liệu mới (`BillingStatementExporter.php:195-214`).

| Nhóm cột | Cột | Sửa sau khi chốt? |
| --- | --- | --- |
| Số tiền | giá gốc, giá sau phụ phí, phí chờ, phí khác, VAT, tổng | Không |
| Chữ được chép lại | tên khách, biển số, loại xe, tải trọng, vùng đi, vùng đến, địa chỉ các điểm, ngày chạy | Không |
| Dòng chi tiết | cước, giờ chờ từng điểm, từng loại phí: tên, số lượng, đơn giá, số tiền | Không |
| Hóa đơn | ký hiệu, số, ngày | Được, vì hóa đơn thường có sau |
| Hủy | ngày hủy, người hủy, lý do | Một lần |

- **Database tự chặn.** Đã chạy thử: sửa tổng tiền, sửa dòng chi tiết, xóa bản chốt, xóa chuyến và tính lại cước tạm tính đều bị từ chối. Đổi tên khách thì bản chốt vẫn giữ tên cũ.
- **Muốn sửa giá đã chốt:** hủy bản cũ (ghi lý do), sửa tạm tính, chốt bản mới. Cả hai bản đều còn trong lịch sử.
- **Lợi ích.** Tải lại bảng kê tháng trước luôn ra đúng số cũ. **Cái giá.** Dữ liệu chép lại nên tốn chỗ hơn. Kế toán phải thêm bước "chốt", và sửa sai mất thêm vài bước.

### 3.8. `trips` gọn lại, lộ trình sang `route_stops`

- **Vấn đề.** `trips` có điểm đầu/cuối không khóa ngoại (mig 000031:29-30). Điểm lấy nằm ở `orders`, điểm trả nằm ở `order_delivery_points`, nên chỉ có được một điểm lấy. Màn hình kế toán sửa giờ rời điểm lấy còn ghi đè luôn giờ bắt đầu chuyến (`TripStatisticsReport.php:2639-2641`).
- **Đề xuất.** Kế hoạch đi đâu và việc đã xảy ra tách riêng:

| Bảng | Trả lời câu hỏi | Cột chính |
| --- | --- | --- |
| `route_stops` | Phải đi những điểm nào? | `order_id` hoặc `trip_id`, `kind`, `sequence`, `location_id`, `address`, `is_driver_added` |
| `trip_checkpoints` | Đã đến, đã rời lúc nào, km bao nhiêu? | Như cũ, thêm `stop_id` |
| `trips` | Ai chạy, xe nào, tới bước nào? | `trip_code, kind, status, order_id, vehicle_id, driver_id, external_driver_name, sent_at, started_at, delivered_at, completed_at, cancelled_at, cancel_reason`, thông tin bảo dưỡng |

- Đơn hàng có các điểm `pickup` và `delivery`, số lượng tùy ý. Chuyến rỗng và bảo dưỡng không có đơn, nên điểm `start` và `end` gắn vào chuyến. Đây là nơi duy nhất ghi xe rỗng định đi đâu (`CreateEmptyRunAction.php:143`, `CreateBdscTripAction.php:234`).
- `route_stops` không lưu giờ đến, giờ trả. Hai giờ này lấy từ mốc.
- **Kiểm chứng ý của bạn.** Thêm một điểm lấy nữa chỉ là thêm một dòng `route_stops`. `trips` không đổi cột nào.
- **Khi có nhiều điểm lấy, ba quy tắc cần thống nhất.** Với một điểm lấy, cả ba cho kết quả y như hiện nay:
  - Km có hàng tính từ lúc đến điểm lấy **đầu tiên** đến lúc trả xong điểm **cuối**.
  - Đơn chuyển sang Đang vận chuyển khi rời điểm lấy cuối cùng.
  - Vùng tính cước: điểm lấy đầu tiên → điểm trả đầu tiên, như hiện nay. Các điểm lấy thường cùng một vùng, điểm trả cũng vậy, nên không thêm quy tắc riêng. Có phát sinh thì nhập tay phí cho điểm đó.
- **Lợi ích.** Sẵn sàng cho nhiều điểm lấy. **Cái giá.** Danh sách chuyến muốn hiện điểm đi/đến phải nối thêm bảng.

### 3.9. Ca trực và km từng ca

**Vấn đề của bản cũ**

- Km ca được tính bằng cách đoán xem chuyến nào thuộc ca nào qua 4 điều kiện (`ShiftKmCalculatorService.php:105-139`). Nếu lái xe bàn giao chuyến rồi nhận lại chính chuyến đó ở ca sau, mỗi ca nhận cả hai phần (`ShiftKmCalculatorService.php:188-194`).
- Km ca được lưu lại, và chỉ xem ca thôi cũng ghi đè (`DriverShiftController.php:279`).
- App điện thoại và web ghi đảo lái theo hai cách; app không gắn mốc (`DriverSwapController.php:79-100`), nên code phải đoán bằng cách so km (`TripKmSplitService.php:132-156`).
- Ca chỉ nhớ một xe. Rời xe ngoài chuyến phải ghi một mốc "không thuộc chuyến nào" (`LeaveVehicleService.php:56-63`).

**Ba bảng mới**

| Bảng | Mỗi dòng là | Cột chính |
| --- | --- | --- |
| `driver_shifts` | Một ca của một lái xe | `driver_id, shift_type, started_at, ended_at, work_date` (tự tính), GPS |
| `shift_vehicles` | Một lần nhận xe trong ca | `shift_id, vehicle_id, start_km, end_km, started_at, ended_at` |
| `trip_legs` | Một đoạn đường do một người lái trong một ca | `trip_id, sequence, driver_id, shift_id, start_km, end_km, loaded_km, started_at, ended_at, handover_reason, note` |

**Km ca = tổng các chặng của ca đó.** Km chuyến cũng là tổng các chặng của chuyến đó. `trips` và `driver_shifts` không lưu km, nên không có số thứ hai để lệch.

**Chuyến chưa xong thì không kết thúc được ca.** Muốn kết thúc ca phải làm một trong hai việc: bấm Kết thúc chuyến, hoặc đảo lái và bàn giao chuyến. Vì vậy mỗi chặng luôn nằm gọn trong một ca. Database cũng chặn việc này.

Màn hình web hiện nay tự chuyển chuyến dở sang Đảo lái khi điều hành kết thúc ca hộ (`EndShiftAction.php:54-92`). Bản mới giữ cách này, nhưng đi qua cùng một hàm bàn giao với app.

**Có hàng và không hàng**

```text
bat dau        den diem lay        tra xong moi diem      ket thuc
chuyen         dau tien                                   chuyen
   |--- khong hang ---|------- co hang -------|--- khong hang ---|
 1.000              1.020                   1.090              1.100
        20 km                  70 km                 10 km
```

Nếu A bàn giao cho B ở km 1.040:

| Chặng | Người lái | Từ – đến | Tổng km | Có hàng | Không hàng |
| --- | --- | --- | --- | --- | --- |
| 1 | A | 1.000 – 1.040 | 40 | 20 | 20 |
| 2 | B | 1.040 – 1.100 | 60 | 50 | 10 |
| | | **Cộng** | **100** | **70** | **30** |

**Số liệu KPI lấy được cho mỗi ca**

| Chỉ số | Lấy từ |
| --- | --- |
| Km có hàng | `trip_legs` |
| Km không hàng trong chuyến, gồm cả chuyến rỗng và bảo dưỡng | `trip_legs` |
| Km ngoài chuyến, tính là không hàng | Km đồng hồ ở `shift_vehicles` trừ km các chặng |
| Tổng km của ca | Ba dòng trên cộng lại |
| Số chuyến, số điểm đã giao | `trip_legs`, `trip_checkpoints` |
| Giờ làm, công X, X/2, Y/2 | `driver_shifts` |
| Giờ chờ ở kho | `trip_checkpoints` |
| Số lần báo sai km | `trip_km_reports` |

- **Chuyến hủy vẫn tính KPI.** Trước khi đến điểm lấy là không hàng; từ điểm lấy đến lúc hủy là có hàng, như cách tính hiện nay. Báo cáo xe hiện bỏ qua chuyến hủy (`VehicleKmReportService.php:144`), bản mới tính vào để khớp báo cáo lái xe.
- **Ví dụ một ca.** Chuyến hoàn thành: 120 km có hàng, 80 km không hàng. Chuyến hủy: 30 km có hàng, 10 km không hàng. Ngoài chuyến: 15 km. KPI là 255 km, gồm 150 km có hàng và 105 km không hàng.
- **Km lúc nhận xe.** Tự điền bằng số đồng hồ gần nhất của xe, lái xe không phải nhập thêm. Bản cũ làm y như vậy khi bắt đầu chuyến (`StartedHandler.php:29`).
- **Database bảo đảm:** mỗi lái xe một ca mở; chặng chỉ gắn được vào ca **của chính người lái đó**; mỗi chuyến một chặng đang chạy; không kết thúc ca khi còn chặng đang chạy; km không ngược.
- **Lợi ích.** Mỗi km thuộc đúng một ca. **Cái giá.** Phải dựng lại chặng cho chuyến cũ bằng đúng cách chia hiện nay. Ca nào từng bị cộng đôi thì km sẽ giảm so với báo cáo cũ. Ca cũ không có km lúc nhận xe, nên chỉ ca mới có "km ngoài chuyến".

### 3.10. Các thay đổi khác giữ từ bản trước

| Thay đổi | Vấn đề và bằng chứng | Lợi ích | Cái giá |
| --- | --- | --- | --- |
| Tách `vehicle_positions` | GPS ghi lại cả dòng xe mỗi 30 giây (`routes/console.php:16-18`, `EupGpsService.php:113-115`) | Sửa hồ sơ xe không tranh chấp với GPS | Bản đồ nối thêm một bảng |
| Thêm `vehicle_owners` có `tracks_km_over` | Tính km vượt dựa vào so chữ `'ASGT'` (`Vehicle.php:365-368`) | Gõ sai tên không làm sai tiền | Thêm 1 bảng |
| Bỏ `vehicles.monthly_start_km` | Trùng số đầu kỳ (`VehicleKmCycleRecorder.php:46-68`) | Một nơi lưu | Kỳ đang mở là dòng chưa có km cuối |
| Khóa kỳ km theo ngày bắt đầu | Code tìm theo `cycle_start`, unique lại theo `cycle_end` (mig 2026_11_22_172032:30) | Không tạo trùng kỳ | Kiểm tra dữ liệu |
| Bỏ trạng thái xe `running` | Suy ra từ chuyến (`Vehicle.php:97-145`) | Không kẹt | Nối thêm chuyến đang chạy |
| Bỏ `order_edit_logs` | Chỉ ghi, không ai đọc (`OrderObserver.php:67`) | Bớt 1 bảng | Lưu trữ dữ liệu cũ |
| Bỏ `customers.location_id` | Trùng `customer_location` | Một nơi lưu | Thêm cột `is_default` |
| Bỏ `trip_photos.photo_url` | Đã có `photo_path`; URL chứa tên miền (`TripPhotoAttacher.php:37`) | Đổi tên miền không hỏng ảnh | Tạo URL khi trả về |
| Mã chuyến do database cấp số | Lấy số lớn nhất cộng 1 (`Trip.php:409-414`) | Hai người tạo cùng lúc không lỗi | Số có thể nhảy cách |

**Cách xóa.** Hiện nay xóa có thể mất dữ liệu gốc:

| Xóa | Hậu quả hiện nay | Bản mới |
| --- | --- | --- |
| Chuyến | Mất đơn và cước, kể cả đã khóa (`TripObserver.php:141-151`, mig 000034:13) | Chỉ xóa được chuyến chưa chạy, khi thu hồi đơn |
| Ca | Mất mốc km (`DriverShift.php:58-61`) | Không cho xóa ca đã có chặng |
| Vùng cước | Mất bảng giá của mọi khách ở tuyến đó (mig 000018:14-15) | Không cho xóa |
| Khách có phí riêng | Phí riêng thành phí dùng chung (mig 000016:17) | Không cho xóa |
| Lái xe | Chuyến mất tên lái xe (mig 000031:15) | Không cho xóa; khóa tài khoản |

---

## 4. Bảng đánh giá từng bảng

| Bảng cũ | Kết luận | Bảng mới | Mục |
| --- | --- | --- | --- |
| `users` | Tách | `users`, `drivers`, `documents` | 3.1, 3.2 |
| `vehicle_documents` | Gộp | `documents` | 3.2 |
| `vehicles` | Sửa, tách | `vehicles`, `vehicle_positions`, `vehicle_owners` | 3.1, 3.10 |
| `vehicle_maintenance_jobs` | Sửa | `vehicle_maintenance_jobs` | "Quá hạn" tính khi đọc (`FleetComplianceAlertWidget.php:88-94`) |
| `vehicle_gps_logs` | Giữ | `vehicle_gps_logs` | |
| `vehicle_km_cycles` | Sửa | `vehicle_km_cycles` | 3.10 |
| `areas` | Giữ | `areas` | 3.4 |
| `billing_zones` | Đổi tên, sửa | `zones` | 3.4 |
| `locations` | Sửa | `locations` | 3.4 |
| `area_location` | Bỏ | – | 3.4 |
| `customers` | Sửa | `customers` | 3.10 |
| `customer_location` | Sửa | `customer_location` | 3.10 |
| `route_travel_times` | Giữ | `route_travel_times` | |
| `orders` | Sửa | `orders` | 3.3, 3.6, 3.8 |
| `order_delivery_points` | Thay | `route_stops` | 3.8 |
| `trips` | Sửa | `trips` | 3.3, 3.6, 3.8 |
| `driver_swaps` | Thay | `trip_legs` | 3.9 |
| `trip_checkpoints` | Sửa | `trip_checkpoints` | 3.8 |
| `trip_photos` | Sửa | `trip_photos` | 3.10 |
| `trip_km_reports` | Giữ | `trip_km_reports` | |
| `driver_shifts` | Sửa, tách | `driver_shifts`, `shift_vehicles` | 3.9 |
| `overtime_registrations` | Giữ | `overtime_registrations` | |
| `freight_rates` | Tách | `freight_rates`, `freight_rate_tiers` | 3.5 |
| `waiting_fee_rates` | Tách, sửa | `waiting_fee_rates`, `waiting_fee_tiers` | 3.5 |
| `fee_types` | Tách | `fee_types`, `fee_rates`, `fee_rate_places` | 3.5 |
| `order_charges` | Đổi tên, tách | `trip_charges`, `trip_charge_notes`, `trip_charge_waits` | 3.5 |
| `order_charge_fees` | Đổi tên, sửa | `trip_charge_fees` | 3.5 |
| `order_edit_logs` | Bỏ | – | 3.10 |
| – | Mới | `trip_settlements`, `trip_settlement_items` | 3.7 |

**Bảng hệ thống**

| Bảng cũ | Xử lý |
| --- | --- |
| `sessions`, `cache`, `jobs`, `failed_jobs`, `password_reset_tokens` | Dùng bảng của laravel-rust, không chuyển dữ liệu. Mọi người đăng nhập lại |
| `personal_access_tokens` | Không chuyển. App điện thoại đăng nhập lại. laravel-rust yêu cầu tự lưu mã băm của token |
| `permissions`, `roles` và 3 bảng nối | Thiết kế lại khi làm phân quyền. Lưu danh sách quyền hiện tại làm mẫu đối chiếu |
| `imports`, `exports`, `failed_import_rows` | Bỏ, chỉ phục vụ Filament |
| `activity_log` | Giữ và chuyển, vì là lịch sử |
| `notifications` | Không chuyển thông báo cũ. Bản mới lưu mã báo cáo km ở cột riêng thay vì tìm chữ trong JSON (`TripObserver.php:338-349`) |
| `agent_conversations` và bảng tin nhắn | Để lại cho đến khi làm trợ lý AI |

---

## 5. Sơ đồ quan hệ mới

Sơ đồ chỉ ghi các cột đáng chú ý.

### 5.1. Người, xe, giấy tờ

```mermaid
erDiagram
    users ||--o| drivers : "tài khoản của lái xe"
    vehicles |o--o{ drivers : "phân công chẵn/lẻ"
    drivers |o--o{ documents : "giấy tờ lái xe"
    vehicles |o--o{ documents : "giấy tờ xe"
    vehicle_owners ||--o{ vehicles : "sở hữu"
    vehicles ||--o| vehicle_positions : "vị trí hiện tại"
    vehicles ||--o{ vehicle_gps_logs : "lịch sử GPS"
    vehicles ||--o{ vehicle_maintenance_jobs : "bảo dưỡng"
    vehicles ||--o{ vehicle_km_cycles : "kỳ km"

    users {
        text name
        text email UK
        text phone
        text employee_code
        text password
        boolean is_active
    }
    drivers {
        bigint user_id UK
        date date_of_birth
        bigint vehicle_id FK
        text work_shift "even, odd"
    }
    documents {
        bigint driver_id FK "một trong hai"
        bigint vehicle_id FK "một trong hai"
        text doc_type
        text number
        date expires_on
        jsonb images
    }
    vehicles {
        text plate_number UK
        bigint owner_id FK
        text ownership "company, rent"
        text availability "available, off, maintenance"
        numeric odometer_km
    }
    vehicle_owners {
        text name UK
        boolean tracks_km_over
    }
```

### 5.2. Địa điểm, đơn, lộ trình, chuyến

```mermaid
erDiagram
    areas ||--o{ zones : ""
    zones |o--o{ locations : ""
    locations ||--o{ route_travel_times : "định mức đi/đến"
    customers ||--o{ customer_location : ""
    locations ||--o{ customer_location : ""
    areas ||--o{ orders : "phân loại chuyến"
    customers ||--o{ orders : "đặt"
    orders ||--o| trips : "1-1"
    orders |o--o{ route_stops : "điểm lấy, điểm trả"
    trips |o--o{ route_stops : "chỉ chuyến rỗng, bảo dưỡng"
    locations |o--o{ route_stops : ""
    trips ||--o{ trip_checkpoints : "mốc"
    route_stops |o--o{ trip_checkpoints : "mốc của điểm"
    trip_checkpoints ||--o{ trip_photos : ""
    vehicles ||--o{ trips : ""
    drivers |o--o{ trips : "đang được giao"

    zones {
        bigint area_id FK
        text code UK
    }
    locations {
        bigint zone_id FK "trống nếu là xưởng"
        text code UK
        text name
    }
    orders {
        text order_code UK
        bigint area_id FK
        timestamptz planned_loading_at
        timestamptz cancelled_at "chỉ khi chưa có chuyến"
    }
    route_stops {
        bigint order_id FK "một trong hai"
        bigint trip_id FK "một trong hai"
        text kind "pickup, delivery, start, end"
        smallint sequence
        bigint location_id FK
    }
    trips {
        text trip_code UK
        text kind "cargo, empty, maintenance"
        bigint order_id UK
        text status
        timestamptz sent_at
        timestamptz delivered_at
    }
    trip_checkpoints {
        bigint trip_id FK
        bigint stop_id FK
        text checkpoint_type
        timestamptz occurred_at
        numeric km_reading
    }
```

### 5.3. Ca trực và km

```mermaid
erDiagram
    drivers ||--o{ driver_shifts : "vào ca"
    driver_shifts ||--o{ shift_vehicles : "nhận xe"
    vehicles ||--o{ shift_vehicles : ""
    trips ||--o{ trip_legs : "chặng lái"
    driver_shifts |o--o{ trip_legs : "km của ca"
    drivers |o--o{ trip_legs : "người lái"
    trips ||--o{ trip_km_reports : "báo sai km"
    drivers ||--o{ overtime_registrations : ""

    driver_shifts {
        bigint driver_id FK
        text shift_type
        timestamptz started_at
        timestamptz ended_at "trống khi đang mở"
        date work_date "tự tính"
    }
    shift_vehicles {
        bigint shift_id FK
        bigint vehicle_id FK
        numeric start_km
        numeric end_km
    }
    trip_legs {
        bigint trip_id FK
        smallint sequence
        bigint driver_id FK
        bigint shift_id FK
        numeric start_km
        numeric end_km
        numeric loaded_km
        numeric total_km "tự tính"
        numeric empty_km "tự tính"
        text handover_reason
    }
```

### 5.4. Giá, tạm tính, chốt cước

```mermaid
erDiagram
    customers ||--o{ freight_rates : ""
    zones ||--o{ freight_rates : "vùng đi / vùng đến"
    freight_rates ||--|{ freight_rate_tiers : "bậc giá"
    customers |o--o{ waiting_fee_rates : "trống = mọi khách"
    locations |o--o{ waiting_fee_rates : "nơi chờ, hoặc vùng"
    waiting_fee_rates |o--o{ trip_charge_waits : "giá đã dùng"
    waiting_fee_rates ||--|{ waiting_fee_tiers : "bậc phí"
    fee_types ||--o{ fee_rates : "đơn giá"
    customers |o--o{ fee_rates : "trống = dùng chung"
    fee_rates ||--o{ fee_rate_places : "địa điểm hoặc vùng"
    trips ||--o| trip_charges : "tạm tính"
    freight_rates |o--o{ trip_charges : "giá đã dùng"
    trip_charges ||--o{ trip_charge_notes : "phiếu giao hàng"
    trip_charges ||--o{ trip_charge_waits : "giờ chờ"
    trip_charges ||--o{ trip_charge_fees : "phí khác"
    route_stops ||--o{ trip_charge_waits : "từng điểm"
    route_stops |o--o{ trip_charge_fees : "trống = cả chuyến"
    fee_types ||--o{ trip_charge_fees : ""
    trips ||--o{ trip_settlements : "một bản còn hiệu lực"
    trip_settlements ||--|{ trip_settlement_items : "dòng chi tiết"

    freight_rates {
        text cargo_type
        text rate_type
        text pricing_method
        date effective_from
        date effective_to
    }
    freight_rate_tiers {
        numeric tonnage "cố định, hoặc dùng khoảng"
        text vehicle_type "trống = mọi loại xe"
        numeric from_ton
        numeric to_ton "trống = trở lên"
        numeric price
    }
    waiting_fee_rates {
        bigint customer_id FK "trống = mọi khách"
        text surcharge_type "trống = mọi loại"
        text stop_kind "pickup, delivery, both"
        text waiting_mode "normal, engine_on, engine_off"
        bigint location_id FK "tối đa một trong hai"
        bigint zone_id FK "tối đa một trong hai"
        integer block_minutes
        integer grace_minutes
    }
    waiting_fee_tiers {
        numeric tonnage "cố định, hoặc dùng khoảng"
        numeric from_ton
        numeric to_ton "trống = trở lên"
        numeric fee "0 = miễn phí"
        integer free_minutes
    }
    fee_rates {
        text label
        text calc_method
        numeric amount
        boolean auto_apply
    }
    trip_charges {
        bigint trip_id UK
        numeric base_price
        numeric adjusted_price
        numeric waiting_fee
        numeric other_fees_total
        numeric total
    }
    trip_charge_waits {
        bigint stop_id FK
        text waiting_mode "trống = chưa chọn"
        integer service_minutes
        integer queue_minutes
        integer free_minutes
        integer billable_minutes
        numeric unit_price
        bigint waiting_fee_rate_id FK
    }
    trip_charge_fees {
        bigint stop_id FK
        numeric quantity
        numeric amount
        boolean is_auto
        text note
    }
    trip_settlements {
        text customer_name "chép lại"
        text plate_number "chép lại"
        numeric total
        timestamptz settled_at
        text invoice_number
        timestamptz voided_at
        text void_reason
    }
```

### 5.5. Ràng buộc

Tất cả đã chạy thử trên PostgreSQL 16 tạm, với dữ liệu tự đặt.

| Mã | Bảng | Ràng buộc |
| --- | --- | --- |
| R1 | `drivers` | `UNIQUE (user_id)`; `UNIQUE (vehicle_id, work_shift)` |
| R2 | `documents` | Đúng một trong `driver_id`, `vehicle_id`; loại giấy khớp với chủ |
| R3 | `zones`, `locations` | `area_id` bắt buộc có; `zone_id` bắt buộc có, trừ `loc_type = 'bdsc'`; `locations.code`, `zones.code`, `zones.name` không trùng |
| R4 | `trips` | `UNIQUE (order_id)`; `CHECK ((kind = 'cargo') = (order_id IS NOT NULL))` |
| R5 | `trips` | `UNIQUE (driver_id)` và `UNIQUE (vehicle_id)` kèm `WHERE status IN ('started','delivering','delivered')` (áp dụng cho cả chuyến hàng, chuyến rỗng và bảo dưỡng, chốt 25/12/2026) |
| R6 | `trips` | Chuyến có hàng ở `delivered`, `completed` phải có `delivered_at`; chuyến rỗng, bảo dưỡng không có `delivering`, `delivered` |
| R7 | `route_stops` | Đúng một trong `order_id`, `trip_id`; `kind` khớp với chủ; `UNIQUE (order_id, kind, sequence) DEFERRABLE` |
| R8 | `trip_checkpoints` | `UNIQUE NULLS NOT DISTINCT (trip_id, checkpoint_type, stop_id) WHERE checkpoint_type <> 'driver_swap'`; `trip_id` bắt buộc có |
| R9 | `driver_shifts` | `UNIQUE (driver_id) WHERE ended_at IS NULL`; giờ ra sau giờ vào; trigger: không kết thúc ca khi còn chặng đang chạy |
| R10 | `shift_vehicles` | `UNIQUE (shift_id) WHERE ended_at IS NULL`; `end_km >= start_km` |
| R11 | `trip_legs` | `UNIQUE (trip_id, sequence)`; một chặng đang chạy mỗi chuyến; `end_km >= start_km`; có `end_km` thì phải có `start_km`; chặng có lái xe mà đã kết thúc thì phải có `end_km`; `loaded_km` không quá tổng; khóa ngoại kép `(shift_id, driver_id)` |
| R12 | `trip_km_reports` | `UNIQUE (trip_id) WHERE status = 'pending'` |
| R13 | `freight_rates` | Không trùng ngày: `EXCLUDE USING gist (customer_id WITH =, origin_zone_id WITH =, destination_zone_id WITH =, cargo_type WITH =, rate_type WITH =, daterange(effective_from, effective_to, '[]') WITH &&)`; `effective_to >= effective_from` |
| R14 | `freight_rate_tiers` | Có `tonnage` hoặc `from_ton`, không cả hai; `UNIQUE NULLS NOT DISTINCT (freight_rate_id, tonnage, vehicle_type) WHERE tonnage IS NOT NULL`; khoảng tấn của cùng loại xe không đè nhau; giá không âm |
| R15 | `waiting_fee_rates`, `waiting_fee_tiers` | Tối đa một trong `location_id`, `zone_id`; không có khách thì phải có nơi; không trùng ngày với dòng cùng khách, loại phụ phí, `stop_kind`, `waiting_mode` và nơi; `effective_to >= effective_from`; không vừa cố định vừa khoảng; không trùng số tấn; khoảng không đè nhau; tối đa một dòng "mọi số tấn"; giá không âm |
| R16 | `trip_charges` | `UNIQUE (trip_id)`; tổng trước VAT = cước + phí chờ + phí khác; tổng = trước VAT + VAT |
| R17 | `trip_charges` | Trigger: không sửa, không xóa khi chuyến có bản chốt còn hiệu lực |
| R18 | `trip_settlements` | `UNIQUE (trip_id) WHERE voided_at IS NULL`; trigger chỉ cho sửa cột hóa đơn và cột hủy, không cho xóa; tổng cộng phải đúng như R16, trừ dòng `is_migrated` |
| R19 | `trip_settlement_items` | Trigger: chỉ thêm được trong cùng giao dịch tạo bản chốt; không sửa, không xóa |
| R20 | `vehicle_km_cycles` | `UNIQUE (vehicle_id, cycle_start)`; một kỳ đang mở mỗi xe |
| R21 | `customer_location` | `UNIQUE (customer_id, location_id)`; một địa điểm mặc định mỗi khách |
| R22 | `route_travel_times` | `UNIQUE (from_location_id, to_location_id)`; số phút > 0 |

Ghi chú:

- R13 và R15 cần extension `btree_gist`. laravel-rust không có hàm sẵn cho loại ràng buộc này, nên viết bằng SQL thường trong migration.
- R5 chặn chạy song song cho mọi loại chuyến gồm cả chuyến rỗng (chốt 25/12/2026: một xe / một lái xe chỉ chạy tối đa một chuyến tại một thời điểm).
- Mỗi đơn phải có ít nhất một điểm lấy lúc gán xe; điểm trả được phép để trống lúc gán để lái xe chọn thêm sau (chốt 25/12/2026).
- R9 và R11: hàm nhận chuyến và hàm kết thúc ca đều phải khóa dòng ca trước, để hai thao tác cùng lúc không lọt qua trigger.
- Trước khi bật R11 phải sửa các chuyến có km ngược (câu K12) các chuyến có km cuối mà thiếu km đầu, và các chuyến của lái xe công ty đã xong mà thiếu km cuối.

### 5.6. Index

**Không tạo lại**, vì ràng buộc unique đã có sẵn index hoặc cột ít giá trị khác nhau: `areas(code)`, `zones(code)`, `vehicles(plate_number)`, các index `is_active`, `orders(priority)`, `driver_shifts(is_overtime)`, `trips(is_bdsc)`, `trip_checkpoints(checkpoint_type)`.

| Index cần có | Phục vụ |
| --- | --- |
| `trip_legs(shift_id)`, `trip_legs(driver_id, started_at)` | Km ca, km lái xe |
| `driver_shifts(driver_id, work_date)`, `shift_vehicles(vehicle_id, started_at)` | KPI, bảng công |
| `trips(status, sent_at)`, `trips(vehicle_id, started_at)` | Danh sách đơn theo trạng thái, bảng điều phối (`HasVehicleDispatchRows.php:87`) |
| `route_stops(location_id)`, `locations(zone_id)`, `zones(area_id)` | Đi ngược từ khu vực xuống |
| `orders(customer_id, planned_loading_at)`, `orders(area_id)` | Lọc và thống kê đơn |
| `trip_checkpoints(stop_id)`, `trip_checkpoints(vehicle_id, (COALESCE(adjusted_at, occurred_at)))` | Giờ từng điểm; km xe (`VehicleKmReportService.php:17`) |
| `documents(expires_on)`, `documents(driver_id)`, `documents(vehicle_id)` | Cảnh báo hạn |
| `trip_settlements(customer_id, settled_at)`, `trip_settlements(invoice_number)` | Bảng kê theo khách, tìm theo hóa đơn |
| `fee_rates(customer_id)`, `waiting_fee_rates(customer_id)`, `trip_charges(freight_rate_id)` | Tra phí; tính lại khi giá đổi |

PostgreSQL không tự tạo index cho khóa ngoại. Danh sách này suy ra từ code; trước khi chốt nên xem thống kê thật (câu K13).

---

## 6. Đối chiếu cột cũ sang cột mới

### 6.1. Quy tắc chung

| Loại | Cách chuyển |
| --- | --- |
| Mốc thời gian do app ghi (giờ Việt Nam) | `cot AT TIME ZONE 'Asia/Ho_Chi_Minh'` |
| Mốc do database tự ghi: `driver_swaps.created_at`, `trip_checkpoints.created_at`, `trip_photos.created_at` | `cot AT TIME ZONE 'UTC'`, **sau khi** câu K1 xác nhận |
| Cột ngày không có giờ | Giữ nguyên, không quy đổi |
| Tiền | `numeric(14,2)` |
| Km | `numeric(12,1)`; giữ một số lẻ như cũ |
| Mã `id` | Giữ nguyên để đối chiếu; đặt lại bộ đếm sau khi chuyển |

Vì sao có hai cách quy đổi: các cột ở dòng thứ hai dùng `useCurrent()` (mig 000036:38, mig 000037:21, mig 000039:23). Code cũ đã phải tự đổi từ UTC cho đảo lái (`TripKmSplitService.php:93-98`).

Ví dụ: `2026-12-25 07:30` giờ Việt Nam chuyển thành `2026-12-25 00:30+00`.

**Bẫy ngày hiệu lực.** Đơn lúc 03:00 ngày 01/12 ở Việt Nam là 20:00 ngày 30/11 theo UTC. Bản mới phải đổi về giờ Việt Nam trước khi lấy ngày, nếu không sẽ tính giá tháng 11.

Cột không nhắc tới là giữ nguyên. `created_at`, `updated_at` luôn theo quy tắc trên. "Xem tay" nghĩa là đưa vào danh sách cho người kiểm tra, không tự đoán.

### 6.2. Người, xe, giấy tờ

| Cũ | Mới |
| --- | --- |
| `users`: `name, email, email_verified_at, password, phone, employee_code, is_active, fcm_token, fcm_token_updated_at, remember_token` | Giữ ở `users` |
| `users`: `date_of_birth, address, avatar, station, vehicle_id, work_shift` | `drivers`, với `drivers.id = users.id` |
| Ai được tạo dòng `drivers`? | Mọi người có quyền lái xe, hoặc từng xuất hiện ở cột `driver_id` của ca, chuyến, mốc, đảo lái, báo sai km, tăng ca |
| `users.license_number, license_class, license_issue_date, license_expiry_date, license_image` | `documents` loại `driving_license`: `number, license_class, issued_on, expires_on, images` |
| `users.cccd, cccd_issue_date` | `documents` loại `national_id` |
| `users.aviation_security_cert_*` | `documents` loại `aviation_security` |
| `users.dangerous_goods_cert_*` | `documents` loại `dangerous_goods_cert` |
| `users.certificates` | Bỏ. Chỉ có trong danh sách cột được ghi (`User.php:32`), không màn hình nào dùng |
| `vehicle_documents`: `certificate_number, issued_by, issued_date, expiry_date, last_renewed_date` | `documents`: `number, issued_by, issued_on, expires_on, last_renewed_on` |
| `vehicle_documents.status` | Bỏ, tính từ ngày hết hạn |
| `vehicles.dangerous_goods_permit_*` | `documents` loại `dangerous_goods_permit` |
| `vehicles.even_driver_id, odd_driver_id` | Đối chiếu với `drivers.vehicle_id, work_shift` rồi bỏ; lệch thì xem tay (K4) |
| `vehicles.current_driver_id` | Bỏ |
| `vehicles.owner` | `vehicle_owners.name`; `tracks_km_over` đúng khi tên khác `ASGT` |
| `vehicles.type`, `current_mileage` | `ownership`, `odometer_km` |
| `vehicles.status` | `availability`: `on`, `running` → `available`; `off` → `off`; `bdsc` → `maintenance` |
| `vehicles.gps_*, last_gps_update, car_status, idle_engine_since` | `vehicle_positions`; `source = eup` nếu có `last_gps_update`, ngược lại `phone` |
| `vehicles.monthly_start_km` | `vehicle_km_cycles.start_km` của kỳ đang mở |
| `vehicles.box_length, box_width, box_height, fuel_type, total_weight` | Bỏ: không màn hình nào dùng. Dữ liệu mẫu có số cho 62/863 xe |
| `vehicles.off_reason` | Bỏ: không nơi nào ghi |
| `vehicle_maintenance_jobs.status = overdue` | `pending` |

### 6.3. Khu vực, vùng, địa điểm, giá

| Cũ | Mới |
| --- | --- |
| `areas`, `orders.area_id` | Giữ nguyên cả 6 khu vực và mã; `excess_travel_as_loading` đúng cho ASG |
| `billing_zones` | `zones`; `area_id` lấy theo địa điểm thuộc vùng, coi ASG là NBA và NBO là TN; vùng chưa có địa điểm hoặc nằm ở hai khu vực thì người dùng chọn |
| `locations.billing_zone_id` | `locations.zone_id`; trống thì vào vùng "Chưa xếp" của khu vực; riêng `loc_type = bdsc` để trống |
| `locations.code` | Giữ nguyên; mã trùng thì gộp hoặc đổi trước khi chuyển (K6) |
| `locations.area_id`, bảng `area_location` | Dùng để suy ra `zones.area_id` rồi bỏ |
| `locations.geofence_bounds` | `geofence_south, geofence_west, geofence_north, geofence_east` |
| `locations.geofence_type = square` | `rectangle` |
| `customers.location_id` | `customer_location` với `is_default = true` |
| `freight_rates.vehicle_type` | `freight_rate_tiers.vehicle_type`. Bảng giá riêng loại xe được gộp vào bảng giá chung cùng tuyến; khác ngày hiệu lực hoặc cách tính thì xem tay (K7) |
| `freight_rates.prices{}` | `freight_rate_tiers`: mỗi khóa một dòng `tonnage, price` |
| `freight_rates.range_prices[]` | `freight_rate_tiers`: `from_ton, to_ton, label, price` |
| `freight_rates.rate_type` trống hoặc `Chuẩn` | Cùng một giá trị `''` (`OrderChargeCalculator.php:326`) |
| `waiting_fee_rates.waiting_mode` = `normal`, `loading`, `unloading` | `stop_kind` = `both`, `pickup`, `delivery`; `waiting_mode = normal`. Khách chỉ có một dòng một phía thì thành `both`, vì code cũ dùng dòng đó cho cả hai phía |
| `waiting_fee_rates.waiting_mode` = `engine_on`, `engine_off` | Giữ nguyên kiểu, `stop_kind = both` cho ASGS (VFC). Khách khác có hai kiểu này thì xem tay (câu K18), vì trước đây chúng còn được dùng thay cho hạ hàng và đóng hàng (`OrderChargeCalculator.php:435-443`) |
| Quy tắc đổi cân nặng ra tải trọng xe trong code (`OrderChargeCalculator.php:32-42`) | Với khách có bảng giá theo khoảng: thêm 4 dòng khoảng vào `waiting_fee_tiers`, chép giá và phút miễn phí từ dòng xe 2,5 – 3,5 – 5 – 8 tấn. Trong dữ liệu mẫu chỉ có ASGS (VFC) |
| Dòng phí chờ có từ 9.999 phút miễn phí | Một dòng giá 0 cho mọi số tấn |
| `waiting_fee_rates.surcharge_type` | Giữ nguyên, `''` vẫn là "Chuẩn". Loại "CLC/SDV NBA", "CLC/SDV SDV" giữ khi chuyển; sau đó người dùng có thể thay bằng dòng theo nơi |
| `waiting_fee_rates.fee_block_minutes` | `block_minutes` |
| `waiting_fee_rates.tiers[]` | `waiting_fee_tiers`: `tonnage, fee, free_minutes` |
| `fee_types.code`, và tên của dòng dùng chung | `fee_types`: mỗi mã một dòng |
| `fee_types` còn lại: `customer_id, name, calc_method, amount, auto_apply, pickup_location_id, destination_zone_id, location_match_mode, sort, is_active, description` | `fee_rates`; `name` thành `label` |
| `fee_types.match_location_ids[]` | `fee_rate_places.location_id`; mã không còn tồn tại thì xem tay |

Trong dữ liệu mẫu có 3 cặp giá trùng hệt nhau của khách CLC (id 37/147, 38/148, 39/149). Giữ một dòng mỗi cặp. 6 bảng giá xe cánh dơi đều gộp được vào bảng giá chung. `trip_charges.freight_rate_id` phải trỏ sang bảng giá còn giữ lại.

### 6.4. Đơn, chuyến, lộ trình, ca

| Cũ | Mới |
| --- | --- |
| `orders.trip_id` | `trips.order_id` |
| `orders.status` | Bỏ. Đối chiếu bằng câu K14; lệch thì xem tay |
| `orders.sent_at` | `trips.sent_at` |
| `orders.cancelled_at, cancel_reason` | Đơn có chuyến: sang `trips`. Đơn chưa có chuyến: giữ ở `orders` |
| `orders.is_return_trip` | `orders.is_return_load` (hàng quay đầu, khác chuyến rỗng) |
| `orders.parent_order_id` | Bỏ. Nút "Tạo quay đầu" đã tắt (`OrdersTable.php:240`), không nơi nào khác ghi. Đơn `-RT` cũ đứng thành dòng riêng khi xuất lại bảng kê |
| `orders.pickup_location_id, pickup_address` | `route_stops` loại `pickup`, `sequence = 1` |
| `orders.pickup_contact, pickup_phone` | Bỏ. Ô nhập đã tắt (`OrderForm.php:186-192`) |
| `orders.trip_sequence, loaded_km` | Bỏ; `loaded_km` đối chiếu bằng câu K10 trước |
| `orders.priority` | Đề nghị bỏ. Ô nhập đã tắt (`OrderForm.php:117`), đơn mới luôn là "trung bình" |
| `order_delivery_points`: `location_id, address, sequence, is_driver_added` | `route_stops` loại `delivery` |
| `order_delivery_points.contact_person, contact_phone, total_packages, total_weight` | Bỏ. Ô nhập đã tắt (`OrderForm.php:266-284`). Số kiện, số kg của cả đơn vẫn ở `orders` |
| `order_delivery_points.arrived_at, delivered_at, status` | Bỏ. Điểm có giờ mà không có mốc thì tạo mốc trước (câu K15) |
| `trips.start_location_id, end_location_id` | Chuyến có hàng: bỏ, đã có ở đơn. Chuyến rỗng, bảo dưỡng: `route_stops` loại `start`, `end` |
| `trips.is_empty_run, is_bdsc` | `kind`: có `is_bdsc` → `maintenance`; chỉ `is_empty_run` → `empty`; còn lại → `cargo` |
| `trips.status` | Theo bảng ở mục 3.6 |
| `trips.started_at` | Lấy giờ mốc `started` nếu có, vì màn hình kế toán có thể đã ghi đè. Không có mốc thì giữ số cũ |
| – | `trips.delivered_at` = giờ của mốc `completed` cuối cùng, khi mọi điểm trả đã xong |
| `trips.start_km, end_km, total_km, total_km_loaded, total_km_empty, shift_id` | `trip_legs` |
| `trips.is_paused, paused_reason` | Bỏ; tạm dừng mà không có báo cáo chờ thì xem tay |
| `driver_swaps.*` | `trip_legs`, dựng bằng đúng thuật toán `TripKmSplitService::segments`. Dòng gốc được lưu trữ |
| Chuyến không đảo lái | Một dòng `trip_legs` |
| `driver_shifts.start_time, end_time` | `started_at, ended_at` |
| `driver_shifts.vehicle_id` | Dòng `shift_vehicles` đầu tiên; `start_km` để trống |
| `trip_checkpoints` không có `trip_id` | `shift_vehicles.end_km, ended_at` |
| `trip_checkpoints.order_id` | Bỏ, lấy qua chuyến |
| `trip_checkpoints.delivery_point_id` | `stop_id`; trống mà đơn chỉ có một điểm trả thì gắn vào điểm đó; mốc `arrived_pickup`, `left_pickup` gắn vào điểm lấy |
| `driver_shifts.total_km*` | Bỏ; lưu số cũ vào bảng đối chiếu tạm |
| `driver_shifts.is_overtime` | Bỏ. Không nơi nào ghi, chỉ trợ lý AI đọc (`AggregateData.php:156`) |

### 6.5. Cước

| Cũ | Mới |
| --- | --- |
| `order_charges.order_id, trip_id` | `trip_charges.trip_id` |
| `order_charges.delivery_notes[]` | `trip_charge_notes`: `sequence, number, actual_kg, chargeable_kg` |
| `order_charges.waiting_minutes` | Giữ tổng ở `trip_charges`. Số phút trong `trip_charge_waits` của chuyến cũ để 0, vì trước đây không lưu từng điểm |
| `order_charges.waiting_modes{}` (thêm ngày 25/12/2026, commit `e476d44f`) | `trip_charge_waits.waiting_mode`: `loading` cho điểm lấy, `unloading` theo mã từng điểm trả |
| `order_charges.is_return_trip, return_trip_percent` | `is_return_load, return_load_percent` |
| `order_charges.*` còn lại | **Chép nguyên số, không tính lại** |
| `order_charge_fees.fee_type_id` | `trip_charge_fees.fee_type_id` (danh mục) và `fee_rate_id` (đơn giá riêng đã dùng, nếu có) |
| `order_charge_fees.*` còn lại | `trip_charge_fees`; `stop_id` để trống |
| `order_charges` có `exported_at` | Thêm một dòng `trip_settlements`: chép nguyên số tiền, `settled_at = exported_at`, `settled_by = exported_by` |

Hai giới hạn của dòng chốt cũ:

- Địa chỉ, tên phí là của **ngày chuyển dữ liệu**, vì bản cũ không lưu chữ lúc xuất. Các dòng này được đánh dấu `is_migrated`.
- Không phân biệt được dòng đã xuất thật với dòng chỉ khóa tay. Số và ký hiệu hóa đơn cũ chưa từng được lưu.

---

## 7. Logic cần chuyển và chia giai đoạn

### 7.1. Kết quả phải giữ đúng

Chép các quy tắc này vào đặc tả, mỗi quy tắc có ví dụ bằng số.

**Km**
- Km cuối = số lớn hơn giữa km kết thúc và km của mốc cuối. Tổng = km cuối − km đầu, không âm.
- Có hàng tính từ mốc đến điểm lấy đầu tiên tới mốc hoàn thành điểm trả cuối. Đơn có mốc hoàn thành mà không có mốc lấy hàng: coi như có hàng từ đầu chuyến.
- Đơn nhiều điểm chỉ hết hàng khi đủ số mốc hoàn thành (`OrderLoadedKm.php:83-103`).
- Xe thuê ngoài không tự lấy km đầu/cuối từ mốc (`TripKmAdjustmentService.php:445`).
- Kỳ km từ 12:00 ngày 23 đến 12:00 ngày 23 tháng sau. Vượt định mức 3.000 km thì nhân 10.000 đ/km. Số kế toán đã xác nhận không được tự đổi.

**Cước**
- Tra giá: vùng đi → vùng của điểm giao đầu tiên, không có thì thử chiều ngược. Hàng DGR không có giá thì dùng giá GCR.
- Giá gốc = giá × % quay đầu × % hủy, làm tròn đến đồng. Giá sau phụ phí nhiên liệu làm tròn **lên** hàng nghìn.
- Ví dụ: giá 1.250.000, phụ phí 3,5% → 1.293.750 → **1.294.000**. Phí chờ 200.000 → 1.494.000. VAT 8% là 119.520 → tổng **1.613.520**.
- Khoảng tải: `từ ≤ tải < đến`, riêng khoảng cuối tính cả đầu mút (`FreightRate.php:145-153`).
- Phí chờ: mỗi điểm lấy dòng giá theo nơi, trừ phút miễn phí từng điểm, cộng phút theo mức giá, chia khối; phần lẻ vượt thời gian miễn thêm thì tính thêm một khối. Thời gian xếp hàng vào kho được cộng vào giờ hạ hàng.
- Phí nhập tay không bị phí tự động ghi đè. Phí riêng của khách được ưu tiên hơn phí chung.
- Phút chờ của các điểm cộng lại rồi mới chia khối (ví dụ ở mục 3.5).
- Chuyến đã chốt không bao giờ tính lại.
- **Cách làm tròn:** PHP làm tròn 0,5 ra xa số 0. Ví dụ 1.250.001 × 50% = 625.000,5 → 625.001. Bản Rust phải chỉ rõ cách này, vì kiểu làm tròn về số chẵn sẽ ra 625.000.

**Ca**
- Ngày làm việc từ 08:00 đến 08:00 hôm sau, được vào sớm 2 giờ. Ngày 01/10/2026 là ca lẻ.
- Hạn tự kết thúc ca: ca X/2 là 20:00; ca X và Y/2 là 08:00 hôm sau. Còn chuyến chưa xong thì không tự kết thúc.
- Công tính theo giờ làm thật: khung ngày 08–20 và khung đêm 20–08, mỗi khung cần ít nhất 6 giờ.

### 7.2. Logic đang nằm rải rác

| Nơi hiện tại | Việc đang làm | Nơi mới |
| --- | --- | --- |
| `TripObserver` (520 dòng) | Xóa dây chuyền, điểm đầu chuyến, thông báo, tên lái xe ngoài | Hàm nghiệp vụ gọi rõ ràng; sự kiện chỉ để báo tin |
| `OrderObserver` | Ghi lịch sử, gọi tính cước khi đơn xong | Hàm đổi trạng thái chuyến xếp job tính cước khi có `delivered_at` |
| `RateChangeObserver`, `RouteTravelTimeObserver` | Tính lại cước khi giá đổi | Hàm "lưu bảng giá" xếp job; bỏ qua chuyến đã chốt |
| Hook trong `Vehicle`, `User` | Đồng bộ phân công xe | Bỏ (3.1) |
| `DeliveryProgressSyncService` (693 dòng) | Sửa trạng thái đơn, chuyến, điểm giao cho khớp mốc | Phần lớn bỏ. Còn một hàm tính trạng thái chuyến từ mốc |
| `ShiftKmCalculatorService`, `TripKmCalculatorService`, `TripKmSplitService` | Ba nơi tính km | Một hàm thuần: nhận mốc, trả về các chặng |
| Các Action đảo lái, kết thúc ca (web) và `DriverSwapController` (API) | Đảo lái theo hai cách | Một hàm "bàn giao chuyến": đóng chặng cũ, mở chặng mới |
| `VehicleKmOverChartWidget.php:20-22` | Chứa định mức 3.000 km và đơn giá 10.000 | Cấu hình cước km |
| `TripStatisticsReport` (2.770 dòng) | Sửa cước, thêm giá, khóa, xuất | Module cước và module chốt cước |
| `VehicleDispatchBoard` (2.773 dòng) | Điều phối, tạo và gán chuyến | Module điều phối |
| `Location.php:242-263` | Tự thêm cột khi app đang chạy | Bỏ |

### 7.3. Giai đoạn

| Giai đoạn | Nội dung | Service cũ cần chuyển | Xong khi |
| --- | --- | --- | --- |
| **0. Chuẩn bị** | Chuyển project sang PostgreSQL, cả khi test. Chạy câu kiểm tra mục 8 trên bản sao lưu. Lấy mẫu: 1 tháng chuyến, ca, cước | – | Có danh sách dữ liệu cần dọn và bộ mẫu |
| **1. Danh mục** | `users`, `drivers`, `documents`, xe, khu vực → vùng → địa điểm, khách | `VehicleDocumentImporter`, `CheckpointGeofenceService`, phần chẵn/lẻ của `ShiftScheduleService` | Mỗi địa điểm có đúng một khu vực; cảnh báo hạn khớp bản cũ |
| **2. Đơn, lộ trình, điều phối** | `orders`, `route_stops`, `trips`, hàm đổi trạng thái | `OrderDispatchService`, `VehicleSuggestionService`, `OrderPackagesImporter`, `TripCancellationService` | Trạng thái đơn khớp bảng 3.6; hai người gán cùng lúc chỉ một người được |
| **3. Ca, mốc, km** | `driver_shifts`, `shift_vehicles`, `trip_checkpoints`, `trip_legs`, đảo lái, báo sai km, GPS, kỳ km | `TripCheckpointService` và các Handler, `DriverSwapService`, nhóm `Services/Km`, `ShiftEndService`, `AutoEndShiftService`, `LeaveVehicleService`, `DriverTimesheetService`, `EupGpsService`, `VehicleKmCycleRecorder` | Tổng km các ca bằng tổng km các chuyến; chỗ khác bản cũ giải thích được |
| **4. Giá và tạm tính** | Bảng giá, phí chờ, phí theo điểm, `trip_charges` | `OrderChargeCalculator`, `TravelTimeFormula`, `FreightRateExcelImporter`, `RouteTravelTimeImporter`, 3 job tính lại | Tổng tiền từng chuyến mẫu khớp đến đồng |
| **5. Chốt cước** | `trip_settlements`, hủy bản chốt, xuất Excel | `BillingStatementExporter`, `BillingStatementTemplates`, `VietnameseMoneyWords` | Đổi giá, đổi tên khách rồi tải lại vẫn ra đúng bản cũ |
| **6. Báo cáo, KPI, phụ trợ** | KPI theo ca, thống kê, bảo dưỡng, thông báo, nhật ký, trợ lý AI | `TripExcelExportService`, `DriverMonthlyKmReportService`, `VehicleKmReportService`, `MaintenanceWorkflowService`, `DriverNotificationService`, `TripKmAuditService` | Báo cáo tháng khớp mẫu |
| **7. Chuyển hệ thống** | Chuyển thử, chạy song song, chuyển thật | Viết công cụ chuyển và so sánh | Số dòng, tổng km, tổng tiền khớp; có đường quay lại |

Giai đoạn 3 rủi ro nhất vì km có nhiều trường hợp đặc biệt. Nên làm trước phần tính thuần, chạy trên dữ liệu mẫu, rồi mới làm màn hình.

Lịch chạy của laravel-rust tính theo UTC. Các mốc 12:00 ngày 23, 20:00 và 08:00 giờ Việt Nam là 05:00, 13:00 và 01:00 UTC.

---

## 8. Câu kiểm tra dữ liệu cũ

Chạy trên **bản sao lưu đã khôi phục**, không chạy trên hệ thống thật. Tất cả chỉ đọc. Các câu đã chạy đúng cú pháp trên một bản cấu trúc cũ rút gọn với vài dòng giả.

```sql
-- K1. Giờ database tự ghi là UTC hay giờ Việt Nam? Khoảng -7 giờ nghĩa là UTC, gần 0 nghĩa là giờ Việt Nam.
-- (SHOW timezone trên bản khôi phục cho biết giờ của máy đang khôi phục, không phải của hệ thống thật.)
SELECT percentile_cont(0.5) WITHIN GROUP (ORDER BY created_at - occurred_at) FROM trip_checkpoints;

-- K2. Đơn có nhiều bảng cước
SELECT order_id, count(*) FROM order_charges GROUP BY order_id HAVING count(*) > 1;

-- K3. Lái xe có nhiều ca đang mở
SELECT driver_id, count(*) FROM driver_shifts WHERE end_time IS NULL GROUP BY driver_id HAVING count(*) > 1;

-- K4. Phân công xe bị lệch, và hai lái xe cùng một chỗ
SELECT v.id, v.plate_number, v.even_driver_id, v.odd_driver_id, v.current_driver_id
FROM vehicles v
LEFT JOIN users e ON e.id = v.even_driver_id
LEFT JOIN users o ON o.id = v.odd_driver_id
WHERE (v.even_driver_id IS NOT NULL AND (e.vehicle_id IS DISTINCT FROM v.id OR e.work_shift IS DISTINCT FROM 'even'))
   OR (v.odd_driver_id IS NOT NULL AND (o.vehicle_id IS DISTINCT FROM v.id OR o.work_shift IS DISTINCT FROM 'odd'));
SELECT vehicle_id, work_shift, count(*) FROM users
WHERE vehicle_id IS NOT NULL AND work_shift IS NOT NULL GROUP BY 1, 2 HAVING count(*) > 1;

-- K5. Giá trùng thời gian hiệu lực
SELECT a.id, b.id AS id_trung FROM freight_rates a JOIN freight_rates b ON a.id < b.id
 AND a.customer_id = b.customer_id AND a.origin_zone_id = b.origin_zone_id
 AND a.destination_zone_id = b.destination_zone_id AND a.cargo_type = b.cargo_type
 AND replace(a.rate_type, 'Chuẩn', '') = replace(b.rate_type, 'Chuẩn', '')
 AND a.vehicle_type IS NOT DISTINCT FROM b.vehicle_type
 AND daterange(a.effective_from, a.effective_to, '[]') && daterange(b.effective_from, b.effective_to, '[]');

-- K6. Mã địa điểm trùng; địa điểm thiếu trong bảng nối
SELECT code, count(*) FROM locations GROUP BY code HAVING count(*) > 1;
SELECT l.id FROM locations l WHERE l.area_id IS NOT NULL
 AND NOT EXISTS (SELECT 1 FROM area_location al WHERE al.location_id = l.id AND al.area_id = l.area_id);

-- K7. Bảng giá riêng loại xe cần gộp vào bảng giá chung. gia_chung trống hoặc xem_tay = true thì xử lý bằng tay.
SELECT b.id AS gia_rieng, b.vehicle_type, a.id AS gia_chung,
       (a.pricing_method, a.effective_from, a.effective_to)
         IS DISTINCT FROM (b.pricing_method, b.effective_from, b.effective_to) AS xem_tay
FROM freight_rates b LEFT JOIN freight_rates a ON a.vehicle_type IS NULL
 AND a.customer_id = b.customer_id AND a.origin_zone_id = b.origin_zone_id
 AND a.destination_zone_id = b.destination_zone_id AND a.cargo_type = b.cargo_type
 AND replace(a.rate_type, 'Chuẩn', '') = replace(b.rate_type, 'Chuẩn', '')
WHERE b.vehicle_type IS NOT NULL;

-- K8. Chuyến mà cùng một lái xe có mốc ở nhiều ca. Chỉ đúng khi lái xe đã bàn giao rồi nhận lại; còn lại thì xem tay
SELECT trip_id, driver_id, count(DISTINCT shift_id) FROM trip_checkpoints
WHERE trip_id IS NOT NULL AND shift_id IS NOT NULL GROUP BY 1, 2 HAVING count(DISTINCT shift_id) > 1;

-- K9. Lái xe hoặc xe có nhiều chuyến có hàng / bảo dưỡng đang chạy
SELECT 'lai_xe' AS loai, driver_id AS ma, count(*) FROM trips
WHERE driver_id IS NOT NULL AND (NOT is_empty_run OR is_bdsc)
  AND status IN ('started','arrived_pickup','delivering','arrived_delivery','delivered')
GROUP BY 2 HAVING count(*) > 1
UNION ALL
SELECT 'xe', vehicle_id, count(*) FROM trips
WHERE (NOT is_empty_run OR is_bdsc)
  AND status IN ('started','arrived_pickup','delivering','arrived_delivery','delivered')
GROUP BY 2 HAVING count(*) > 1;

-- K10. Km có hàng của đơn khác của chuyến
SELECT o.id, o.loaded_km, t.total_km_loaded FROM orders o JOIN trips t ON t.id = o.trip_id
WHERE o.loaded_km IS NOT NULL AND t.status = 'completed' AND o.loaded_km <> t.total_km_loaded;

-- K11. Điểm đầu/cuối chuyến không tồn tại; mốc bị ghi trùng
SELECT t.id FROM trips t WHERE (t.start_location_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM locations l WHERE l.id = t.start_location_id))
 OR (t.end_location_id IS NOT NULL AND NOT EXISTS (SELECT 1 FROM locations l WHERE l.id = t.end_location_id));
SELECT trip_id, checkpoint_type, delivery_point_id, count(*) FROM trip_checkpoints
WHERE trip_id IS NOT NULL AND checkpoint_type <> 'driver_swap' GROUP BY 1, 2, 3 HAVING count(*) > 1;

-- K12. Km bị ngược, thiếu km đầu hoặc km cuối, hoặc km có hàng lớn hơn tổng km
SELECT id, start_km, end_km, total_km, total_km_loaded FROM trips
WHERE end_km < start_km OR total_km_loaded > total_km OR (start_km IS NULL AND end_km IS NOT NULL)
   OR (status = 'completed' AND driver_id IS NOT NULL AND end_km IS NULL);

-- K13. Index ít được dùng. Câu này phải chạy trên hệ thống thật, vì bản khôi phục không có thống kê.
SELECT relname, indexrelname, idx_scan FROM pg_stat_user_indexes ORDER BY idx_scan LIMIT 40;

-- K14. Trạng thái đơn và chuyến không khớp bảng ở mục 3.6. Không có dòng nào nghĩa là bỏ orders.status an toàn.
SELECT o.status AS don, t.status AS chuyen, count(*) FROM orders o LEFT JOIN trips t ON t.id = o.trip_id
WHERE NOT CASE
  WHEN t.id IS NULL THEN o.status IN ('draft', 'cancelled')
  WHEN t.status = 'pending' THEN o.status = CASE WHEN o.sent_at IS NULL THEN 'assigned' ELSE 'sent' END
  WHEN t.status IN ('started', 'arrived_pickup') THEN o.status = 'sent'
  WHEN t.status IN ('delivering', 'arrived_delivery') THEN o.status = 'in_transit'
  WHEN t.status IN ('delivered', 'completed') THEN o.status = 'completed'
  WHEN t.status = 'driver_swap' THEN o.status = 'driver_swap'
  WHEN t.status = 'cancelled' THEN o.status IN ('cancelled', 'completed')
  ELSE false END
GROUP BY 1, 2 ORDER BY 3 DESC;

-- K15. Điểm trả có giờ nhưng không có mốc tương ứng
SELECT p.id, p.order_id FROM order_delivery_points p
WHERE (p.arrived_at IS NOT NULL AND NOT EXISTS (SELECT 1 FROM trip_checkpoints c
        WHERE (c.delivery_point_id = p.id OR (c.delivery_point_id IS NULL AND c.order_id = p.order_id)) AND c.checkpoint_type = 'arrived_delivery'))
   OR (p.delivered_at IS NOT NULL AND NOT EXISTS (SELECT 1 FROM trip_checkpoints c
        WHERE (c.delivery_point_id = p.id OR (c.delivery_point_id IS NULL AND c.order_id = p.order_id)) AND c.checkpoint_type = 'completed'));

-- K16. Xếp khu vực: địa điểm chưa có vùng; vùng nằm ở nhiều khu vực sau khi gộp ASG vào NBA, NBO vào TN; vùng chưa có địa điểm
SELECT id, name FROM locations WHERE billing_zone_id IS NULL;
SELECT l.billing_zone_id, string_agg(DISTINCT CASE a.code WHEN 'ASG' THEN 'NBA' WHEN 'NBO' THEN 'TN' ELSE a.code END, ', ') AS khu_vuc
FROM locations l JOIN area_location al ON al.location_id = l.id JOIN areas a ON a.id = al.area_id
WHERE l.billing_zone_id IS NOT NULL GROUP BY 1
HAVING count(DISTINCT CASE a.code WHEN 'ASG' THEN 'NBA' WHEN 'NBO' THEN 'TN' ELSE a.code END) > 1;
SELECT z.id, z.code FROM billing_zones z WHERE NOT EXISTS (SELECT 1 FROM locations l WHERE l.billing_zone_id = z.id);

-- K17. Số điện thoại hoặc mã nhân viên dùng chung nhiều tài khoản (đều dùng để đăng nhập)
SELECT phone, count(*) FROM users WHERE phone <> '' GROUP BY 1 HAVING count(*) > 1;
SELECT employee_code, count(*) FROM users WHERE employee_code <> '' GROUP BY 1 HAVING count(*) > 1;

-- K18. Khách có giá chờ nổ máy / không nổ máy. Ngoài ASGS (VFC) thì hỏi lại kế toán từng dòng.
SELECT w.id, c.code, w.surcharge_type, w.waiting_mode FROM waiting_fee_rates w JOIN customers c ON c.id = w.customer_id
WHERE w.waiting_mode IN ('engine_on', 'engine_off') ORDER BY c.code, w.surcharge_type;
```

---

## 9. Các quyết định đã chốt

Trả lời ngày 25/12/2026:

| # | Vấn đề | Quyết định | Mục |
| --- | --- | --- | --- |
| 1 | Giá theo loại xe | Mỗi dòng giá gồm số tấn – loại xe – giá | 3.5 |
| 2 | Một chuyến ở hai ca | Không xảy ra: chưa xong chuyến thì không kết thúc được ca, trừ khi đảo lái và bàn giao | 3.9 |
| 3 | Vùng thuộc khu vực nào | Người dùng tự chọn | 3.4 |
| 4 | Nhiều điểm lấy | Giữ đơn giản: tính theo điểm lấy đầu → điểm trả đầu | 3.8 |
| 5 | Km tính KPI | Tính cả km ngoài chuyến và chuyến hủy. Trước khi lấy hàng và sau khi trả xong là không hàng | 3.9 |
| 6 | Giá cuối | Giữ nguyên sau khi chốt | 3.7 |
| 7 | Phí chờ ở từng nơi | Đặt giá riêng hoặc miễn phí theo địa điểm hoặc vùng; tách lấy hàng và trả hàng | 3.5 |
| 8 | Số tấn | Giá cước và phí chờ đều nhập được số tấn cố định hoặc khoảng từ tấn đến tấn | 3.5 |
| 9 | ASG ở NBA | Khách ASG lấy hàng ở vùng NBA thì miễn phí chờ | 3.5 |
| 10 | Kiểu chờ của VFC | Nổ máy và không nổ máy có giá riêng, tính đúng giá của từng kiểu | 3.5 |
| 11 | Khu vực và vùng | Khu vực để phân loại chuyến khi tạo đơn; vùng để tính giá | 3.4 |
| 12 | Ai chọn nổ máy hay không nổ máy | Kế toán chọn ở bảng kê | 3.5 |
| 13 | Vùng NBA | Là vùng "NỘI BÀI" hiện nay, chỉ khác tên | 3.4 |
| 14 | Nhóm bảng `users`, `drivers`, `documents` | Đã duyệt | 3.1, 3.2 |
| 15 | Mã DBG và RQ bị trùng | Gộp, giữ id 1170 và 1171, chuyển các đơn cũ sang bản ghi được giữ. Lấy theo đề xuất khi tài liệu được duyệt | 3.4 |
| 16 | 8 cột không còn dùng | Bỏ đơn gốc của đơn quay đầu; người liên hệ, số kiện, số kg của từng điểm; lý do xe nghỉ và tổng trọng lượng xe; đơn vị của loại phí. Vẫn giữ ô "Quay đầu" vì nó giảm cước | 6 |

**Tôi tạm chọn, bạn có thể đổi:**

- Hai bảng giá cũ trùng ngày: lấy giá có ngày bắt đầu muộn hơn. Bản mới chặn trùng.
- Tên bảng `trip_settlements`. Phương án khác: `trip_final_prices`.
- Chỉ đơn hàng ngoài mới có cước, như hiện nay.

**Điểm nhỏ, sẽ hỏi khi làm tới:**

- Hàng trên 7 tấn tính giá theo khoảng: chưa có mức phí chờ. Kế toán thêm một dòng khoảng là xong.
- Hủy từ màn hình đơn không ghi giờ hủy và km cho chuyến; hủy từ màn hình chuyến thì có (`TripCancellationService.php:70-87`).
- Khi đảo lái trên app điện thoại, mốc bàn giao ghi tên người **nhận**; trên web ghi tên người **giao** (`DriverSwapController.php:93`, `DriverSwapAction.php:143-159`).
- Số km đồng hồ xe có thể giảm, vì nhiều nơi ghi đè thẳng.

---

## Phụ lục. Kết quả kiểm chứng 11 nghi vấn ban đầu

| # | Nghi vấn | Kết luận | Bằng chứng | Mục |
| --- | --- | --- | --- | --- |
| 1 | `orders.trip_id` unique nhưng Trip có nhiều đơn | **Bác bỏ một phần.** Mỗi chuyến tối đa một đơn; phần "nhiều đơn" là code còn sót | mig 000032:28; `TripCancellationService.php:71`; `CheckpointFactory.php:34` | 3.3 |
| 2 | Xe và lái xe gắn ở 4 nơi | **Đúng**, và lệch được | `Vehicle.php:50-75`, `User.php:82-95` | 3.1 |
| 3 | Giá, bậc phí, địa điểm là JSON | **Đúng** | `FreightRate.php:135-177`, `WaitingFeeRate.php:57-84`, `FeeType.php:88-107` | 3.5 |
| 4 | Thiếu ràng buộc ca mở, cước, giá trùng ngày | **Đúng cả ba** | `DriverShiftController.php:48-60`; `OrderChargeCalculator.php:54`; `FreightRateForm.php:120-124` | 5.5 |
| 5 | GPS hiện tại nằm trong `vehicles` | **Đúng**, cập nhật mỗi 30 giây | `routes/console.php:16-18`, `EupGpsService.php:113-115` | 3.10 |
| 6 | Giấy tờ lái xe trong `users`, giấy phép hàng nguy hiểm trong `vehicles` | **Đúng** | mig 000000:21-45, mig 000020:42-45, mig 000021:20 | 3.2 |
| 7 | Loại chuyến và tạm dừng | **Đúng.** Loại chuyến còn lẫn trong trạng thái `return_trip` | `TripStatus.php:33`, `CreateBdscTripAction.php:241-242`, `Trip.php:232-235` | 3.6 |
| 8 | Km lưu ở cả `trips` và `driver_shifts` | **Đúng**, thêm cả `orders.loaded_km` | `TripKmCalculatorService.php:95-97`, `ShiftKmCalculatorService.php:156-159`, `DriverShiftController.php:279` | 3.9 |
| 9 | `area_id`, `location_id` trùng bảng nối | **Đúng** | `CreatesOrderTransportCards.php:871-874`, `OrderForm.php:248-249` | 3.4 |
| 10 | Lưu trạng thái "sắp hết hạn", "quá hạn" | **Đúng.** Không có job cập nhật hằng ngày | `VehicleDocumentForm.php:62`, `VehicleDocumentImporter.php:206`, `FleetComplianceAlertWidget.php:88-94` | 3.2 |
| 11 | Điểm đầu, điểm cuối chuyến không có khóa ngoại | **Đúng**, kiểu số cũng khác | mig 000031:29-30 | 3.8 |
