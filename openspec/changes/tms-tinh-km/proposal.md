# Proposal

## Why

App cũ tính km ở ba nơi, mỗi nơi một cách, nên một km có thể được cộng cho hai ca hoặc không thuộc ca nào. Database mới đã có bảng chặng lái, nhưng chưa có phần tính ra các chặng đó. Cần có phần này trước khi làm ghi mốc, đảo lái và kết thúc ca.

## What Changes

- Thêm một cách tính duy nhất: đưa vào các mốc và lần bàn giao của một chuyến, nhận về các chặng lái. Mỗi chặng có người lái, ca, km đầu, km cuối và km có hàng.
- Tổng km các chặng luôn bằng tổng km của chuyến, kể cả khi đảo lái nhiều lần.
- Tính km của một chuyến, km của một ca và đầy đủ KPI của ca: km có hàng, km không hàng, km ngoài chuyến, số chuyến, số điểm đã giao, giờ làm, công (X, X/2, Y/2), giờ chờ ở kho và số lần báo sai km.
- Chuyến dùng xe thuê ngoài (kể cả do lái xe công ty lái) không tính km chặng và không cộng vào KPI ca.
- Thiếu km hoặc km bị ngược thì báo lỗi rõ ràng, không tự đoán và không tính thành 0.
- Km tính chính xác đến 0,1 km.

**Khác app cũ:** danh sách đầy đủ kèm số cũ, số mới và lý do nằm ở [design.md](design.md), mục "Những chỗ kết quả khác bản cũ".

**Chưa làm trong thay đổi này:**

- Mở và kết thúc ca, ghi mốc, đảo lái, GPS, API, giao diện.
- Đọc hoặc lưu database. Phần tính chỉ nhận số vào và trả số ra; các chức năng sau sẽ gọi nó.
- Kỳ km của xe, phí vượt km, bảng công tổng hợp theo tháng và chuyển dữ liệu cũ.

## Capabilities

### New Capabilities

- `trip-km`: chia một chuyến thành các chặng lái và tính km có hàng, không hàng của từng chặng và cả chuyến.
- `shift-kpi`: cộng km theo ca, tính km ngoài chuyến, số chuyến, số điểm đã giao, giờ làm, công (X, X/2, Y/2), giờ chờ ở kho và số lần báo sai km của ca.

### Modified Capabilities

Không có. Quy tắc lưu chặng trong `shift-km-records` (thay đổi `tms-database`, chưa lưu trữ) giữ nguyên.

## Impact

- **Code:** thêm `src/support/km.rs`, hai file test và một dòng khai báo module. Không sửa code đang có.
- **Database:** không đổi. Không thêm cột tổng km ở `trips` hay `driver_shifts`.
- **Thư viện:** không thêm.
- **App cũ:** chỉ đọc, không sửa.
