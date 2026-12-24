# Implementation, Concurrency & Safety

## Safety & Ranh giới ngôn ngữ

### Hạn chế tối đa và cô lập `unsafe`
Không viết `unsafe` nếu Rust an toàn (safe Rust) làm được tương đương. Khi bắt buộc phải dùng `unsafe`:
- Cô lập nó trong một abstraction an toàn tối thiểu (lý tưởng là tách riêng thành crate/module nhỏ, tách biệt khỏi logic nghiệp vụ).
- Viết mục `# Safety` trong doc comment của mọi `unsafe fn` / `unsafe trait` nêu rõ điều kiện bất biến mà người gọi phải đảm bảo.
- Đặt comment `// SAFETY: ...` ngay phía trên mọi khối `unsafe { ... }` và `unsafe impl` giải thích vì sao đoạn code đó an toàn về bộ nhớ.
- Ghi rõ lý do kỹ thuật: tại sao không thể viết bằng safe Rust, và đính kèm benchmark nếu lý do là hiệu năng.

### Rust ổn định & Khởi động sạch
- **Không dùng unstable features** (`#![feature(...)]`) trong crate production thông thường.
- **Không chạy code trước `main()`**: Không cài hook chạy ngầm trước `main()` (ví dụ qua crate `ctor`).
- **Không dùng `panic::catch_unwind`**: Code ứng dụng/first-party không nên dựa vào `panic::catch_unwind`, vì nó không hoạt động trong các môi trường biên dịch với `panic=abort`.

### Concurrency: xử lý Mutex bị poison đúng cách
Không bao giờ chui vào lấy dữ liệu bên trong một `Mutex` đã bị poison (ví dụ qua `PoisonError::into_inner()`), vì nếu một thread đã panic khi đang giữ lock thì dữ liệu được bảo vệ có thể đang ở trạng thái hỏng/nửa vời.

## Type Inference & Độ rõ ràng

### Không lạm dụng type inference
Hãy ghi chú thích kiểu (`let x: Type = ...`) tường minh bất cứ khi nào người đọc code (không có IDE gợi ý) khó đoán được kiểu suy luận — đặc biệt với `.into()`, `.parse()`, và các chuỗi iterator phức tạp. Ưu tiên ghi kiểu trên biến `let` hơn là viết turbofish (`::<T>`) ở lệnh gọi; nếu compiler bắt buộc dùng turbofish thì có thể dùng `_` cho phần suy luận được (`::<_, T>`).

```rust
// Tốt
let port: u16 = raw_port.parse()?;

// Kém rõ hơn
let port = raw_port.parse::<u16>()?;
```

## Luồng điều khiển, Pattern Matching & Panics

### Dùng pattern matching thay cho kiểm tra rồi `unwrap()`
Hãy để hệ thống kiểu của Rust chứng minh giá trị hợp lệ thay vì kiểm tra runtime rồi mới `.unwrap()`:

```rust
// Tốt: Nhánh match chứng minh với compiler rằng `value` chắc chắn tồn tại.
if let Some(value) = option {
    use_value(value);
}

// Chưa tốt: Tính đúng đắn phụ thuộc vào kiểm tra runtime rồi mới unwrap.
if option.is_some() {
    use_value(option.unwrap());
}
```

### Ưu tiên `expect` hơn `unwrap`
Nếu bất biến không thể biểu diễn bằng hệ thống kiểu và buộc phải panic khi sai sót xảy ra, hãy dùng `.expect("lý do bất biến phải đúng")` thay vì `.unwrap()` để người đọc biết nguyên nhân.

### Không bỏ qua các variant đã biết khi `match` enum `#[non_exhaustive]`
Hãy liệt kê tường minh tất cả các variant hiện có cùng nhánh `_`, hoặc dùng `if let` / `let ... else` nếu bạn chỉ quan tâm tới một vài variant cụ thể:

```rust
// Tốt: liệt kê rõ variant đã biết gộp cùng wildcard
match shape {
    Shape::Circle => handle_circle(),
    Shape::Square => handle_square(),
    Shape::Triangle | _ => {}
}

// Tốt: chỉ quan tâm một variant duy nhất
if let Shape::Circle = shape {
    handle_circle();
}

// Chưa tốt: giấu các variant đã biết vào `_`
match shape {
    Shape::Circle => handle_circle(),
    _ => {}
}
```

## Assertions, Iterators & Xử lý chuỗi

### Truyền chuỗi ngữ cảnh rõ ràng vào `assert!`
Khi một assertion có thể thất bại, hãy truyền format message giải thích *vì sao* điều kiện phải đúng, in ra giá trị gây lỗi, hoặc chỉ ra người gọi đang dùng sai API — tuyệt đối không viết câu lặp lại y nguyên biểu thức điều kiện:

```rust
// Tốt
assert!(refund > 0, "Refund must be positive, got {refund:?}");
assert!(self.stream.is_some(), "Call connect() before executing queries");

// Chưa tốt
assert!(values.is_sorted(), "values should always be sorted");
```

### Ưu tiên vòng lặp `for` rõ ràng thay cho chuỗi combinator rối rắm
- Tránh các chuỗi combinator dài/phức tạp, đặc biệt là chuỗi có side effect hoặc thay đổi biến bên ngoài.
- Không nhét thẳng một chuỗi combinator nhiều bước vào phần đầu vòng lặp `for ... in <chain>` — hãy gán vào một biến có tên rõ nghĩa trước.
- Tránh `Iterator::for_each`; một vòng lặp `for` thông thường dễ đọc hơn nhiều.
- Giữ lại các combinator ngắn gọn, giàu biểu đạt như `values.iter().any(|&v| v > threshold)` thay vì viết vòng lặp thủ công.

```rust
// Tốt
let urgent_bugs = bug_descriptions
    .iter()
    .filter_map(|desc| parse_bug(desc).ok())
    .filter(|bug| bug.priority <= Priority::P1);

for bug in urgent_bugs {
    assign_bug(bug);
}
```

### Ưu tiên `format!` / `write!` khi xử lý chuỗi
- Dùng `format!("{a}{b}{c}")` hoặc `write!` thay cho phép cộng `+` khi nối từ 3 chuỗi trở lên (tránh cấp phát bộ nhớ trung gian).
- Dùng `format!` / `write!` thay cho `str::replace` khi cần chèn giá trị vào chuỗi mẫu cố định.
