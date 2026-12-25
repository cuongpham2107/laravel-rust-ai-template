---
name: google-rust-style
description: Áp dụng Google Rust Style Guide cho thiết kế API, tổ chức module/import, đặt tên, ownership, traits, safety và implementation rõ ràng (đã bỏ các quy tắc nội bộ Chromium/Fuchsia). Use when writing, reviewing, or refactoring Rust code, designing Rust public APIs/traits, hoặc khi cần kiểm tra chuẩn code Rust.
---

# Google Rust Style Guide

Ưu tiên **tính dễ đọc, dễ bảo trì và dễ refactor** hơn là viết nhanh. Tuân theo Rust Style Guide chính thức (`rustfmt`) và Rust API Guidelines ở những chỗ không xung đột với bộ quy tắc này.

## Ngữ cảnh & Thứ tự ưu tiên

- **Code thư viện (Library)**: Các quy tắc thiết kế API (tham số linh hoạt, `#[non_exhaustive]`, `#[must_use]`, trait, doc comment) là **bắt buộc**.
- **Code ứng dụng (Application)**: Các quy tắc API là **khuyến nghị mạnh**; ưu tiên sự đơn giản, trực diện thay vì trừu tượng hóa sớm.
- **Quy ước framework**: Ưu tiên quy ước của repo/framework nếu có khác biệt rõ ràng (ví dụ `use laravel::prelude::*;` trong ứng dụng Laravel for Rust).

## Trong project Laravel for Rust này

`src/` là code ứng dụng, nên các quy tắc ghi "library" không áp dụng. Khi khác nhau, `AGENTS.md` và skill `writing-laravel-rust-apps` thắng:

- Độ dài dòng theo `rustfmt.toml` của project (120), không phải 100.
- Model, enum riêng của nó, policy và factory nằm chung một file; không tách mỗi kiểu một file.
- `src/console/mod.rs` được chứa lịch chạy, dù là module cha.
- Mỗi model có comment `///` ngắn bằng tiếng Việt, xem `STYLE.md`. Chỗ khác hầu như không viết comment.
- `use laravel::prelude::*;` là cách dùng chuẩn trong handler và route.

## Checklist cốt lõi

### Tổ chức code, Imports & Đặt tên
- Đặt tên leaf module và file theo item chính bên trong (`mod foo` / `foo.rs` cho `Foo`).
- Module cha (`mod.rs`, `lib.rs`) chỉ nên chứa khai báo module và `re-export` (trừ glue code rất nhỏ hoặc `mod test`).
- Tránh glob import (`*`), trừ `use super::*`, `use Enum::*` bên trong method của enum đó, `pub use sub::*` ở module cha, hoặc prelude của framework; tránh tự tạo prelude mới.
- Mỗi lệnh `use` chỉ import từ một module (`imports_granularity = Module`); ưu tiên import trait cục bộ trong thân hàm trừ khi dùng xuyên suốt cả file.
- Gọi hàm top-level từ crate/module khác kèm tên module (`mem::swap`), còn tên type/trait thì import và dùng trực tiếp (`Regex`, trừ khi cần phân biệt như `io::Error`).
- Đặt tên method theo chuẩn std (`as_`/`to_`/`into_`, `new`/`try_new`/`from_foo`), lifetime có ý nghĩa trên struct/type, generic ngắn gọn dễ đoán, extension trait có hậu tố `~Ext`, tránh viết tắt khó hiểu.
- Viết doc comment `///` (và `//!` cho module) ở public API giải thích hành vi, trường hợp panic và `# Safety`; không viết comment lặp lại hiển nhiên tên hàm.

### Ownership, API, Types & Traits
- Tránh `Rc` và `Arc` trừ khi cấu trúc ownership/borrowing quá phức tạp; ưu tiên mượn (`&T`) thay vì `.clone()` deep copy.
- Nhận tham chiếu bất biến linh hoạt: `&T` (thay `&Box<T>`), `&[T]` (thay `&Vec<T>`), `&str` (thay `&String`), `Option<&T>` (thay `&Option<T>`).
- Trong library, ưu tiên trả về iterator và nhận `impl IntoIterator` (trong app, dùng `Vec<T>` / `&[T]` được phép nếu đơn giản hơn). Chỉ dùng `impl Into<T>` ở library khi thực sự cần sự tiện lợi tại điểm gọi.
- Dùng `enum` thay cho tham số `bool` tối nghĩa; chọn đúng kiểu báo lỗi: `Option` (thiếu giá trị hiển nhiên), `Result` (lỗi khôi phục được cần ngữ cảnh), `panic!` (vi phạm invariant / bug lập trình).
- Dùng newtype khi cần ngữ nghĩa hoặc API riêng; ưu tiên struct có tên trường thay cho tuple nhiều phần tử.
- Ưu tiên `#[derive()]` và trait chuẩn (`FromStr`, `Default`, `Display`) thay vì tự viết method riêng; dùng inherent `impl` trừ khi cần generic, `impl`/`dyn Trait`, hoặc extension trait.
- Trong library, ưu tiên generic (`T: Trait` / `impl Trait`) hơn `dyn Trait` trừ khi cần tối ưu kích thước binary; struct options public mọi trường nên implement `Default`; có `len()` thì phải có `is_empty()`.
- Gắn `#[non_exhaustive]` cho public enum và struct có public field dùng liên team/crate (trừ tập giá trị cố định hoặc khi cần struct-update syntax); gắn `#[must_use]` cho hàm thuần túy, error type và giá trị lazy.
- Thứ tự ưu tiên khi thiết kế: Rust thuần > `macro_rules!` > codegen > `proc_macro`.

### Implementation & Safety
- Tránh `unsafe` trừ khi Rust an toàn không làm được; nếu bắt buộc phải dùng, bọc sau abstraction an toàn kèm `# Safety` docs, comment `// SAFETY:` và lý do kỹ thuật.
- Không đụng vào bên trong `Mutex` đã bị poison, không dùng `#[doc(hidden)]` của crate khác, không chạy code trước `main()`, và không dùng `panic::catch_unwind`.
- Ghi rõ kiểu cho biến `let` khi type inference làm code khó đọc (`.into()`, `.parse()`, chuỗi iterator phức tạp) thay vì lạm dụng turbofish.
- Dùng `if let` / pattern matching thay cho check-rồi-`unwrap()`; dùng `expect("lý do")` thay cho `unwrap()`.
- Khi `match` trên enum `#[non_exhaustive]`, liệt kê đủ các variant đã biết trước `_` (hoặc dùng `if let` / `let ... else`).
- Luôn truyền chuỗi ngữ cảnh vào `assert!` giải thích *tại sao* hoặc in giá trị lỗi (không lặp lại y nguyên biểu thức điều kiện).
- Gán chuỗi iterator vào biến trước khi đưa vào `for`; ưu tiên vòng lặp `for` hơn chuỗi combinator phức tạp hoặc `for_each`.
- Dùng `format!` / `write!` khi nối từ 3 chuỗi trở lên hoặc thay thế vào chuỗi mẫu (thay cho `+` hoặc `str::replace`).

## Tài liệu tham khảo chi tiết

- Tổ chức code, imports, `rustfmt`, đặt tên và doc comments: [references/organization-and-naming.md](references/organization-and-naming.md)
- Ownership, hàm/API, types, traits, macros và các attribute public API: [references/api-types-and-traits.md](references/api-types-and-traits.md)
- Safety, xử lý lỗi, pattern matching, type inference, iterators và assertions: [references/implementation-and-safety.md](references/implementation-and-safety.md)

## Nguồn

Tóm tắt và dịch từ [Google Rust Style Guide](https://google.github.io/styleguide/rustguide.html), giấy phép [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/), có lược bỏ quy tắc nội bộ của Chromium và Fuchsia.
