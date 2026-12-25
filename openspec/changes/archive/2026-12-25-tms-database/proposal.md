# Proposal

## Why

App TMS mới chưa có bảng dữ liệu nào ngoài `users`. Thiết kế 38 bảng đã duyệt ở [docs/thiet-ke-database.md](../../../docs/thiet-ke-database.md), và mọi chức năng sau này (tạo đơn, điều phối, ca trực, tính cước) đều cần nền này trước.

## What Changes

- **BREAKING**: chuyển project từ SQLite sang PostgreSQL 16, cả khi chạy, khi test và trên CI. Dữ liệu trong file SQLite trên máy lập trình không được chuyển sang.
- Tạo 38 bảng nghiệp vụ theo tài liệu đã duyệt, kèm khóa ngoại, index và các ràng buộc R1–R22.
- Database tự từ chối dữ liệu sai: hai chuyến cho một đơn, hai ca đang mở, giá trùng ngày, sửa cước đã chốt.
- Database tự cấp mã đơn, mã chuyến và tự tính ngày làm việc của ca, km tổng, km không hàng.
- Mỗi bảng có model, enum, quan hệ và factory (công cụ tạo dữ liệu giả để test).

**Chưa làm trong thay đổi này:**

- Service, giao diện, API, phân quyền.
- Cách tính cước, phí chờ, km và cách đổi trạng thái chuyến.
- Trạng thái chỉ tính khi đọc: trạng thái đơn, giấy tờ sắp hết hạn.
- Chuyển dữ liệu từ app cũ.

## Capabilities

### New Capabilities

- `driver-vehicle-records`: hồ sơ lái xe, xe, giấy tờ và kỳ km của xe.
- `zone-locations`: khu vực, vùng tính cước, địa điểm, địa điểm của khách và định mức di chuyển.
- `order-trip-records`: đơn, chuyến, các điểm phải đi, các mốc đã xảy ra và mã tự cấp.
- `shift-km-records`: ca trực, xe nhận trong ca, chặng lái và báo sai km.
- `pricing-tables`: bảng giá cước, phí chờ và phí khác.
- `trip-settlement`: cước tạm tính và cước đã chốt.

### Modified Capabilities

Không có. Project chưa có đặc tả nào.

## Impact

- **Máy lập trình:** cần PostgreSQL 16. Có sẵn `compose.yaml` để bật bằng Docker. Mỗi người sửa hai dòng `DB_CONNECTION` và `DATABASE_URL` trong `.env`.
- **CI:** thêm PostgreSQL 16 cho phần test Rust và test trình duyệt.
- **Thư viện:** đổi tính năng `database-sqlite` thành `database-postgres` của `laravel-rust`. Không thêm thư viện nào khác.
- **Code:** `database/migrations/`, `src/models/`, `tests/`, `src/config/`, `e2e.config.ts`, `README.md`.
- **App TMS cũ:** không bị ảnh hưởng.
