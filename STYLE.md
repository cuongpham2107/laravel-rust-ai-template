# Style code Rust

Cách viết code trong `src/`, `database/` và `tests/`, ngoài những gì `cargo fmt` và clippy đã bắt. Dựa trên [style nội bộ của Filament cho Laravel Rust](https://github.com/filamentphp/filament/blob/5.x/laravel-rust/STYLE.md). Khác với skill `google-rust-style` thì theo file này.

## File và thứ tự

- `mod` đứng đầu, rồi đến `use`, rồi phần còn lại.
- `use` nằm ở đầu file, chia ba nhóm cách nhau một dòng trống: `std`; crate ngoài; `super`, `crate` và module trong project. Không `use` trong thân hàm.
- Import tên cần dùng thay vì viết cả đường dẫn. Gọi hàm kèm tên module khi tên trần khó hiểu, ví dụ `laravel::now()`.
- Sau một kiểu là `impl` của nó, rồi các `impl Trait`, rồi hàm phụ. Hằng số đặt trước kiểu hoặc sau các `impl`.
- File model theo thứ tự: enum riêng của model, struct, `impl`, factory.

## Hàm và lỗi

- Dùng một dòng trống để tách các bước trong hàm: kiểm tra, xử lý, lưu, trả kết quả. Hàm ngắn thì viết liền.
- Bỏ hàm phụ chỉ gọi lại hàm khác và chỉ có một nơi dùng. Logic viết hai lần thì tách ra dùng chung.
- Lỗi dành cho lập trình viên (`laravel::Error::msg`) viết thường, không dấu chấm cuối. Thông báo cho người dùng viết thành câu.
- Dùng `#[expect(lint, reason = "...")]`, không dùng `#[allow]`.
- Tên biến viết đủ chữ: `error`, `request`, `context`. Đổi `&str` thành `String` bằng `.to_owned()`.

## Comment

- Mỗi model có comment `///` bằng tiếng Việt, 1 đến 3 dòng: bảng này là gì trong nghiệp vụ, và điều dễ nhầm nếu có. Ví dụ: `Zone` dùng để tính giá, còn `Area` thì không.
- Enum và cột chỉ comment khi tên chưa nói hết ý, ví dụ `Gcr` là hàng thường.
- Chỗ khác chỉ comment để nói **vì sao**. Không viết lại điều dòng code bên dưới đã nói.
- Nhắc đến kiểu khác thì đặt tên trong dấu nháy ngược, ví dụ `TripLeg`.

## Test

- Tên test là một câu mô tả hành vi.
- Hàm phụ dùng ở nhiều file test đặt trong `src/testing.rs`.
