# public-and-signed-endpoints Specification

## Purpose

Quy định API tra cứu xe công khai cho hệ thống ngoài (Kakao bot), kiểm tra chữ ký link theo dõi chịu được tham số Zalo/Facebook, tải ảnh chuyến dạng ZIP và tải file Excel xuất nền có chữ ký 24 giờ.

## Requirements

### Requirement: API công khai cho Kakao bot bảo vệ bằng X-Api-Key
`GET /api/public/vehicles/search` MUST xác thực khóa trong header `X-Api-Key` (hoặc Bearer) bằng phép so sánh hằng thời gian (`constant-time`) và giới hạn tốc độ `60 lần/phút`. Khóa sai hoặc thiếu MUST trả 401; hợp lệ gọi `public_tracking::lookup_vehicles` trả tối đa 10 xe.

#### Scenario: Gọi API công khai thiếu hoặc sai X-Api-Key
- **WHEN** gửi `GET /api/public/vehicles/search?q=29H` không có header `X-Api-Key` hoặc sai khóa
- **THEN** hệ thống trả 401 Unauthorized

#### Scenario: Gọi API công khai vượt 60 lần trong 1 phút
- **WHEN** gửi 61 yêu cầu hợp lệ liên tiếp trong 1 phút từ cùng một client
- **THEN** yêu cầu thứ 61 bị từ chối với mã 429

### Requirement: Chữ ký link theo dõi công khai bỏ qua tham số mạng xã hội
Các đường dẫn `/theo-doi/{trip}`, `/theo-doi/{trip}/vi-tri`, `/vi-tri-xe/{vehicle}` và `/vi-tri-xe/{vehicle}/vi-tri` MUST kiểm tra chữ ký HMAC chỉ trên đường dẫn và tham số `expires`, bỏ qua mọi tham số query khác (`zarsrc`, `utm_source`, `fbclid`), giới hạn `120 lần/phút`. Chữ ký sai hoặc quá hạn `expires` MUST trả 403.

#### Scenario: Khách mở link theo dõi qua Zalo có gắn thêm tham số zarsrc
- **GIVEN** link `/theo-doi/15/vi-tri?expires=1893456000&signature=<hợp-lệ>` còn hạn
- **WHEN** trình duyệt mở link kèm `&zarsrc=30&utm_medium=zalo&fbclid=abc`
- **THEN** hệ thống vẫn xác thực chữ ký hợp lệ và trả JSON vị trí (200)

#### Scenario: Link theo dõi đã hết hạn
- **WHEN** mở link có `expires` nằm trong quá khứ
- **THEN** hệ thống từ chối với mã 403

### Requirement: Tải ZIP ảnh chuyến và tải file Excel xuất nền có chữ ký 24 giờ
`GET /trips/{trip}/photos/download` MUST yêu cầu đăng nhập web và quyền xem chuyến (`TripPolicy::view`), nén toàn bộ ảnh của chuyến thành một file `.zip`. `GET /exports/trip-excel/{exportId}` MUST yêu cầu đăng nhập, chữ ký còn hạn 24 giờ và đúng `user_id` của người đã yêu cầu xuất; người dùng khác MUST bị từ chối (403).

#### Scenario: Người dùng khác tải file Excel xuất nền của kế toán A
- **GIVEN** kế toán A tạo lệnh xuất file Excel nền và nhận đường dẫn có chữ ký 24 giờ
- **WHEN** tài khoản kế toán B mở đúng đường dẫn đó
- **THEN** hệ thống từ chối với mã 403
