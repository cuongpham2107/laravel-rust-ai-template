# Proposal

## Why

Database đã có bảng ca, mốc, chặng lái và báo sai km, nhưng chưa có code nào ghi vào. App cũ đảo lái theo hai cách khác nhau ở app và web, nên phải đoán km thuộc về ai. Đây là phần chính của giai đoạn 3 ở mục 7.3 trong [tài liệu thiết kế](../../../docs/thiet-ke-database.md).

## What Changes

- **Ca:** mở ca, nhận xe, trả xe, kết thúc ca. Điều hành kết thúc ca hộ được.
- **Tự kết thúc ca:** 20:00 với ca X/2, 08:00 hôm sau với ca X và Y/2. Còn chuyến chưa xong thì bỏ qua.
- **Mốc hành trình:** bắt đầu, đến và rời điểm lấy, đến điểm trả, trả xong. Mỗi mốc kiểm tra thứ tự, giờ và số km, rồi tính ra bước của chuyến.
- **Lái xe chọn thêm điểm trả** khi đơn chưa có điểm trả định sẵn.
- **Kết thúc chuyến** và **hủy chuyến đang chạy**, đều phải có số km.
- **Bàn giao chuyến:** một hàm duy nhất cho app, web và kết thúc ca hộ. Người giao đóng chặng, người nhận mở chặng mới ở đúng số km đó.
- **Báo sai km:** lái xe báo thì chuyến tạm dừng. Điều hành sửa km hoặc từ chối thì chuyến chạy tiếp. Sửa km thì các chặng được tính lại.

**Khác app cũ:** danh sách kèm số cũ, số mới và quyết định nằm ở [design.md](design.md), mục "Phân loại test cũ".

**Chưa làm trong thay đổi này:**

- GPS, kỳ km của xe, bảng công, API, giao diện, phân quyền theo vai trò.
- Điều hành ghi, sửa hoặc xóa mốc đã có, ngoài việc sửa km khi xử lý báo sai km. Làm cùng màn hình sửa chuyến.
- Chuyến không có lái xe công ty. Lái xe thuê ngoài không dùng app, nên các chuyến này chờ màn hình sửa mốc.
- Tạo chuyến rỗng và chuyến bảo dưỡng. Khi đã có chuyến thì bắt đầu, bàn giao và kết thúc được.
- Tính cước khi giao xong (giai đoạn 4), thông báo cho lái xe và điều hành (giai đoạn 6).

## Capabilities

### New Capabilities

- `driver-shifts`: mở ca, nhận và trả xe, kết thúc ca, tự kết thúc ca.
- `trip-checkpoints`: ghi mốc, thứ tự mốc, giới hạn số km, thêm điểm trả, kết thúc và hủy chuyến đang chạy.
- `trip-handover`: bàn giao chuyến, chọn người nhận, nhận chuyến.
- `km-reports`: báo sai km, tạm dừng chuyến, sửa km hoặc từ chối.

### Modified Capabilities

Không có. Quy tắc lưu dữ liệu của `tms-database` giữ nguyên.

## Impact

- **Code mới:** bốn file trong `src/actions/`, một lịch chạy 30 phút một lần trong `src/console/mod.rs`, bốn file test. Thêm hai hàm vào `src/actions/trips.rs` của `tms-dieu-phoi`.
- **Database:** không thêm hay sửa bảng, cột, ràng buộc nào.
- **Thư viện:** không thêm.
- **Phải làm trước:** `tms-tinh-km` (tính chặng) và `tms-dieu-phoi` (đổi bước chuyến). Các giả định về hai phần này nằm ở `design.md`.
- **Người dùng:** chưa thấy gì mới, vì chưa có màn hình và API. App TMS cũ không bị ảnh hưởng.
