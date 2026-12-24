# Ownership, Thiết kế API, Types, Traits & Macros

Áp dụng nghiêm ngặt các quy tắc này cho **code thư viện (library)**, và xem như **khuyến nghị mạnh** cho **code ứng dụng (application)** (nơi sự đơn giản và trực tiếp được ưu tiên hơn tổng quát hóa sớm).

## Ownership & Borrowing

### Tránh `Rc` và `Arc`
Ưu tiên unique ownership và borrowing. Chỉ dùng `Rc` / `Arc` khi cấu trúc ownership/lifetime thay thế trở nên quá phức tạp để viết, đọc hiểu hoặc bảo trì.

### Ưu tiên borrow thay vì deep `.clone()`
Chỉ gọi `.clone()` khi thực sự cần một bản sao độc lập (deep copy), đừng dùng `.clone()` như cách né borrow checker — trừ khi quan hệ lifetime quá rối rắm và chi phí clone chấp nhận được. Lưu ý: clone `Rc` hoặc `Arc` chỉ là tăng biến đếm tham chiếu (rất rẻ), không phải deep copy.

## Input & Output của hàm

### Nhận tham chiếu bất biến linh hoạt
Truyền tham chiếu tới dữ liệu lõi thay vì tham chiếu tới smart pointer hay container (xem Clippy `borrowed_box` và `ptr_arg`):

| Nên dùng | Thay cho | Lý do |
| --- | --- | --- |
| `&T` | `&Box<T>` | Mượn trực tiếp giá trị bên trong `Box` |
| `&[T]` | `&Vec<T>` | Nhận mọi slice liên tiếp thay vì ép dùng `Vec` |
| `&str` | `&String` | Nhận cả string slice lẫn string literal |
| `Option<&T>` | `&Option<T>` | Mượn giá trị bên trong `Option` |

Ngoại lệ: các cấu trúc chuỗi không liên tiếp như rope/cord.

### Trả về Iterator hay Collection (`Vec<T>`)
Trong library, ưu tiên trả về iterator (`impl Iterator<Item = ...>` hoặc concrete iterator type) thay vì `Vec<T>` để tránh cấp phát bộ nhớ bắt buộc và cho phép người gọi nối chuỗi xử lý. Trong application code, trả về `Vec<T>` hoàn toàn ổn nếu giúp code gọn hơn.

Ngoại lệ (nên trả về `Vec<T>`):
- Đa số nơi gọi đều cần `Vec` sở hữu riêng hoặc cần truy cập ngẫu nhiên theo index.
- Thuật toán tự nhiên tạo ra `Vec`, viết bằng vòng lặp `for` sáng hơn, trả về một `Vec` có sẵn, hoặc mục đích chính của hàm là cấp phát collection mới.

### Nhận Iterator hay Slice ở tham số
Trong library, nên nhận `impl IntoIterator<Item = ...>` nếu hàm chỉ duyệt qua phần tử; trong application code, nhận `&[T]` ổn nếu đơn giản và nơi gọi luôn có sẵn slice/`Vec`.

### Nhận `impl Into<T>`
Trong library API, chỉ cân nhắc nhận `impl Into<T>` khi sự tiện lợi ở điểm gọi là tối quan trọng (ví dụ nhận cả `&str` lẫn `String`), đổi lại phải cân nhắc phình code (monomorphization) và khả năng gây khó suy luận kiểu. Code ứng dụng hầu như không nên dùng `impl Into<T>`.

### Ưu tiên `enum` thay cho `bool`
Dùng `enum` hai trạng thái có tên rõ nghĩa thay cho tham số `bool` ở những chỗ nhìn vào điểm gọi không đoán được `true`/`false` nghĩa là gì (hoặc thêm comment inline giải thích nếu vẫn giữ `bool`).

### Chọn cơ chế báo lỗi phù hợp
- **`Option<T>`**: Khi vắng mặt giá trị là kết quả bình thường và nguyên nhân quá hiển nhiên (tràn số khi `checked_add`, tìm không thấy, không khớp cú pháp).
- **`Result<T, E>`**: Khi lỗi có thể khôi phục và người gọi cần ngữ cảnh để xử lý (`NotFound` vs `PermissionDenied`, lỗi I/O, mạng).
- **`panic!`**: Khi phát hiện bug lập trình hoặc vi phạm precondition/invariant (hoặc trong CLI dev / test assertion), trừ khi codebase cấm hoàn toàn việc panic.

## Types

### Newtype vs. Type Alias
Dùng newtype (`struct UserId(i64);`) thay vì `type` alias khi:
- Kiểu mới có ngữ nghĩa khác biệt rõ ràng hoặc cần bộ method/trait riêng.
- Muốn giữ quyền tự do thay đổi kiểu biểu diễn bên trong về sau.
- Tránh nhầm lẫn giữa các kiểu nguyên thủy giống nhau (ví dụ tách `Day`, `Month`, `Year` thay vì cùng dùng `u8`/`i32`).

### Dùng struct có tên trường thay cho tuple
Ưu tiên struct với tên trường rõ ràng thay vì tuple hoặc tuple struct nhiều phần tử (tránh đọc `.0`, `.1`). Ngoại lệ: newtype 1 phần tử và phạm vi cục bộ rất nhỏ, khó nhầm lẫn.

## Traits & Implementations

- **YAGNI ở app vs chủ động ở lib**: Library nên cài đặt trước các trait chuẩn mà người dùng kỳ vọng; application code chỉ thêm trait impl khi thực sự cần dùng.
- **Trait chuẩn thay cho method tự chế**: Hãy implement `FromStr`, `Display`, `Default`, `From`... thay vì tự đặt method rời rạc cùng mục đích (xem Clippy `should_implement_trait`).
- **Ưu tiên `#[derive()]`**: Luôn dùng `#[derive(...)]` thay vì tự viết tay nếu kết quả tương đương.
- **Generics vs `dyn Trait`**: Trong library, ưu tiên `T: Trait` hoặc `impl Trait` hơn `dyn Trait` (tránh chi phí vtable, hỗ trợ inline, dùng được với trait không `dyn`-compatible), trừ khi kích thước binary là ưu tiên hàng đầu.
- **Trait vs inherent `impl`**: Chỉ định nghĩa trait để: (1) dùng làm ràng buộc generic (`T: Trait`), (2) nhận/trả `impl Trait` hoặc `dyn Trait`, hoặc (3) viết extension trait. **Không** tạo trait chỉ để gom/tổ chức code — hãy dùng inherent `impl`.
- **Extension traits**: Đặt tên hậu tố `~Ext` (`ForeignTypeExt`). Nhóm sở hữu kiểu gốc cũng nên là nhóm sở hữu extension trait để tránh xung đột tên method (trừ các framework nền tảng phổ biến).

### Lưu ý cho một số Trait quan trọng
- **Struct có các field public**: Cân nhắc implement các trait mà mọi field con đều thỏa mãn.
- **Error types**: Implement `Copy` bất cứ khi nào error không chứa field non-`Copy` (như `String`).
- **`Copy`**: Chỉ implement khi chắc chắn kiểu đó sẽ tiếp tục giữ được tính `Copy` lâu dài.
- **`Clone`**: Nên implement cho đa số kiểu, trừ khi kiểu đại diện cho tài nguyên ngoại vi độc quyền.
- **`Default`**: Implement nếu kiểu có hàm `new()` hoặc có trạng thái mặc định tự nhiên (Clippy `new_without_default`).
- **`PartialEq`/`Eq` & `PartialOrd`/`Ord`**: Ưu tiên `PartialEq`/`PartialOrd` khi quan hệ không đảm bảo phản xạ/toàn phần (như số thực); implement `Hash + Eq` (và `Ord` nếu có thứ tự toàn phần) cho kiểu dùng làm key của map hoặc cache.
- **Cặp `From` với constructor tường minh**: Nếu `From` là cách khởi tạo chính, hãy thêm cả `::new()`, `::new_from_foo()` hoặc `::from_foo()`.
- **Options structs**: Struct chỉ chứa các trường public dùng để truyền cấu hình/tùy chọn cho hàm nên implement `Default` để dùng cú pháp `Options { retries: 3, ..Default::default() }`.

## Macros

Ưu tiên theo đúng thứ tự:
1. Hàm, struct/enum, trait và module Rust thuần túy.
2. `macro_rules!` cho các đoạn lặp đơn giản ở mức AST.
3. Các hình thức sinh code khác khi phù hợp.
4. `proc_macro` chỉ khi các cách trên không diễn đạt nổi.

Lý do: macro làm IDE, tìm kiếm code hoạt động kém chính xác hơn, tạo "phương ngữ" riêng khó đọc và gây trở ngại cho việc refactor quy mô lớn.

## Tính năng API & Attributes

- **Getters & setters**:
  - `foo(&self) -> &Foo` (hoặc trả về `Foo` nếu `Copy`), `foo_mut(&mut self) -> &mut Foo`.
  - `take_foo(&mut self) -> Option<Foo>` (xóa/đưa về mặc định và trả lại giá trị cũ).
  - `set_foo(&mut self, foo: Foo)`, `replace_foo(&mut self, foo: Foo) -> Foo`.
  - `with_foo(&self, f: impl FnOnce(&Foo) -> R) -> R` / `with_mut_foo(...)` để giới hạn phạm vi truy cập (ví dụ giữ lock `Mutex`/`RefCell` mà không lộ guard ra ngoài, hoặc chạy validate sau khi sửa mà không cần `Clone`).
- **Bộ API đi cặp**: Nếu có `len()`, hãy viết thêm `is_empty()` (Clippy `len_without_is_empty`).
- **`#[doc(hidden)]`**: Coi các item có `#[doc(hidden)]` của crate khác là private; tuyệt đối không phụ thuộc vào chúng.
- **`const fn`**: Chỉ gắn `const` lên public function nếu bạn cam kết giữ nó `const` lâu dài (gỡ `const` là breaking change).
- **Operator overloading**: Chỉ nạp chồng toán tử cho đúng ý nghĩa toán học/logic, không dùng làm syntax sugar tùy tiện.
- **`#[non_exhaustive]`**: Gắn cho public enum và public struct có public field dùng liên team/crate (Clippy `exhaustive_enums`), trừ khi tập giá trị đã cố định theo bản chất (`Color`, `Visibility`), hoặc bạn chủ đích muốn cho dùng struct-update syntax (`..Default::default()`), hoặc bạn kiểm soát toàn bộ caller.
- **`#[must_use]`**: Gắn cho hàm thuần túy (`map.get()`), hàm trả về trạng thái quan trọng, custom error type, và kiểu tính toán lười (lazy) không làm gì nếu bị bỏ qua (không cần gắn thừa lên hàm trả về `Result`, vì `Result` đã có `#[must_use]`).
