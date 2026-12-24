# Tổ chức code, Formatting, Đặt tên & Tài liệu (Docs)

## Bố cục Module

### Đặt tên file và leaf module theo item chính
Khi một leaf module định nghĩa một kiểu hoặc abstraction chính (ví dụ `Foo`), hãy đặt tên module và tên file theo đúng tên đó (`mod foo` trong `foo.rs`). Các module không xoay quanh một item cụ thể có thể đặt tên theo domain mô tả chức năng.

### Không cài đặt logic API trong non-leaf module
Các module trung gian/cha (như `lib.rs` hoặc `mod.rs`) chỉ nên chứa khai báo module (`mod foo;`) và `re-export` (`pub use foo::Foo;`), giữ phần cài đặt nằm trong các leaf module.

Ngoại lệ:
- Sub-module lá như `#[cfg(test)] mod test` hoặc module binding liên ngôn ngữ (`#[cxx::bridge]`).
- Một lượng nhỏ glue code ở tầng trên dùng để kết nối các submodule lại với nhau.

## Imports & Định danh (Qualification)

### Không dùng glob imports (`*`)
Tránh `use path::*;` vì glob import làm người đọc không biết item đến từ đâu và gây khó khăn cho các công cụ refactor tự động trên diện rộng.

Các ngoại lệ được phép:
- `use super::*;` bên trong inline module (như `mod test`).
- `use MyEnum::*;` bên trong thân các method của `impl MyEnum` hoặc các hàm chủ yếu `match` trên enum đó.
- `pub use submodule::*;` trong non-leaf module để re-export các item của submodule.
- Prelude của framework/crate ngoài nếu đó là cách dùng chuẩn của hệ sinh thái và được reviewer đồng ý; tránh tự định nghĩa thêm prelude mới.

### Mỗi lệnh `use` chỉ import từ một module
Tương ứng với cấu hình `rustfmt` `imports_granularity = Module` — không lồng `::` vào bên trong cặp ngoặc `{ ... }`:

```rust
// Tốt
use foo::Foo;
use foo::bar::{Bar, Baz};

// Chưa tốt
use foo::{Foo, bar::Bar};
```

### Ưu tiên import trait cục bộ
Hãy import trait bên trong thân hàm thay vì ở đầu file (module scope), trừ khi các method của trait đó được dùng xuyên suốt cả file:

```rust
fn parse_byte(s: &str) -> Result<u8, std::num::ParseIntError> {
    use std::str::FromStr;

    u8::from_str(s)
}
```

### Gọi hàm top-level kèm tên module; import trực tiếp tên type
Với các hàm tự do (top-level functions) ở module hoặc crate khác, hãy import module chứa nó và gọi dạng `module::function()`. Ngược lại, với type và trait thì import thẳng tên để dùng trực tiếp không cần path:

```rust
// Tốt
use regex::Regex;
use std::mem;

fn build(re: &Regex, a: &mut i32, b: &mut i32) {
    mem::swap(a, b);
}

// Chưa tốt
use std::mem::swap;

fn build(re: &regex::Regex, a: &mut i32, b: &mut i32) {
    swap(a, b);
}
```

Ngoại lệ:
- Gọi kèm tên module hoặc đổi tên khi type trùng tên phổ biến (ví dụ `io::Error` hoặc `use std::io::Error as IoError`).
- Nhóm các namespace chứa quá nhiều type đồng nhất (như các node AST/IR), trong macro, code sinh tự động, hoặc file có danh sách import quá khổng lồ.
- Hàm tự do từ bên ngoài có tên đủ rõ nghĩa nếu quy ước dự án ưu tiên gọi trực tiếp.

## Formatting & Thẩm mỹ code

- Luôn chạy `rustfmt`. Các quy ước chính:
  - Giới hạn `max_width = 100` ký tự mỗi dòng.
  - Dùng chữ thường cho literal hệ hex (`0xab12_cdef`, thay vì `0xAB12_CDEF`).
  - Format matcher của macro (`format_macro_matchers = true`).
  - Escape các ký tự Unicode vô hình (ví dụ `\u{200D}` cho zero-width joiner).
- Chỉ dùng `#[rustfmt::skip]` khi cần **căn hàng thủ công có chủ đích** (ma trận, bảng tra cứu thẳng cột) hoặc cho code sinh tự động — tuyệt đối không tắt format vì sở thích cá nhân.

## Đặt tên (Naming)

### Đặt tên method & chuyển đổi kiểu
Tuân theo quy ước của Rust standard library:
- `as_...()` (`&self` -> trả về view tham chiếu, chi phí bằng 0).
- `to_...()` (`&self` -> tạo bản sở hữu mới, có thể cấp phát bộ nhớ/tính toán).
- `into_...()` (`self` -> tiêu thụ `self`, chuyển giao ownership).
- Tham khảo thêm Clippy lint `wrong_self_convention`.

### Đặt tên lifetime
Dùng tên có ý nghĩa mô tả cho lifetime trên struct/type (`'buf`, `'conn`).

Ngoại lệ:
- Các kiểu wrapper cực kỳ tổng quát như `Cow<'a, T>`.
- Dùng lifetime ẩn danh `'_` ở mọi nơi compiler suy luận được.
- Có thể dùng 1–2 lifetime một chữ cái (`'a`, `'b`) cho hàm/method chỉ để nối quan hệ input–output hoặc `for<'a>`; nếu cần nhiều hơn 2 lifetime thì nên đặt tên mô tả rõ ràng.

### Đặt tên generic parameter
Dùng tên ngắn gọn gợi ý loại dữ liệu hoặc trait bound chính (ví dụ `K`, `V`, `R: Read`, `Ctx`). Dùng `T` hoặc `U` khi generic gần như không ràng buộc (như `Vec<T>`).

### Đặt tên extension trait
Luôn gắn hậu tố `Ext` cho extension trait (ví dụ `ForeignTypeExt`).

### Đặt tên hàm khởi tạo (Initialization)
- Hàm khởi tạo thông thường: `new()`, hoặc `new_with_foo()` nếu có nhiều constructor khác nhau.
- Hàm khởi tạo có thể lỗi trả về `Result`: `try_new()`.
- Chuyển đổi giá trị sang giá trị: `from_foo()` đi cặp với implementation của trait `From`.

### Tránh viết tắt
Viết đầy đủ từ, không tự cắt bỏ chữ cái trong từ và tránh các từ viết tắt nội bộ khiến người ngoài dự án khó hiểu.

Ngoại lệ:
- Các từ viết tắt phổ thông có trên Wikipedia hoặc thuật ngữ mạng/hệ thống quá quen thuộc như `IpAddr`.

## Viết tài liệu (Documentation)

Viết doc comment cho mọi public API bằng `///` (cho item đứng ngay sau) và `//!` (đầu file cho module/crate), dùng Markdown chuẩn, viết hoa đầu câu và có dấu chấm câu. Có thể bật lint `missing_docs` để rà soát.

- Đưa vào các ví dụ sử dụng đủ để người đọc hình dung cách các thành phần của crate phối hợp với nhau.
- Ghi rõ mục `# Panics` cho các hàm có thể panic khi đầu vào sai, và `# Safety` cho các hàm/trait `unsafe`.
- Viết thẳng bằng `///` và `//!` thay vì sinh doc bằng macro để IDE và `rustdoc` đọc trực tiếp dễ dàng.
- Tránh viết doc comment vô nghĩa chỉ lặp lại tên hàm (`/// Removes an element.` cho `remove_element()`); không giải thích lại kiến thức Rust cơ bản.
- Kết hợp `///` (tài liệu public) cùng `//` (ghi chú triển khai / TODO nội bộ) là cách làm tốt:

```rust
/// Tìm `FooItem` đầu tiên có `name` tương ứng, trả về `None` nếu không có.
// TODO: Đổi `name` từ `String` sang `&str`.
pub fn get_named(items: &[FooItem], name: &str) -> Option<&FooItem> { ... }
```
