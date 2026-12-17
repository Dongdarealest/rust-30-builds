# Day 12: Methods and associated functions

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Put behavior on `Task` with `impl`: methods that borrow, mutate, and an associated `new` constructor.

**Time.** About 45 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day12 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day12/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

`impl` attaches functions to a type. `&self` reads, `&mut self` changes, and an associated function without `self` like `Task::new` acts as the constructor. The receiver in the signature tells every caller exactly what a method may do to the value.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `task.complete()` mutates, nothing in the signature says so | `fn complete(&mut self)`, mutation is in the signature |
| Constructor is a convention, `__init__` | `Task::new(...)` associated function, typed |
| Methods found by duck typing at runtime | Methods resolved at compile time |

### Toolbox step

`Task` learns to complete, rename, and label itself. The CLI will call these methods, not poke fields.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: calling a `&mut self` method on an immutable binding.

```rust
let task = Task::new("ship it", 1);
task.complete();
```

<details><summary>The fix</summary>

```rust
let mut task = Task::new("ship it", 1);
task.complete();
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day12 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day12 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `cannot borrow task as mutable`: the binding needs `mut`, the method already asks for `&mut self`.
- `no method named new`: associated functions are called with `Task::new`, not `task.new`.
- Forgetting `Self` in the constructor return type: `-> Self` means the type being implemented.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Each exercise is one method. Decide the receiver first: read, mutate, or construct.

</details>

<details><summary>Hint tier 2: near solution</summary>

`toggle` flips `self.done` and returns it. `rename` trims, rejects empty with `false`. `label` reuses the Day 11 display format.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day12)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Đặt hành vi lên `Task` bằng `impl`: method mượn, method sửa, và hàm liên kết `new` để khởi tạo.

**Thời lượng.** Khoảng 45 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day12 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day12/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

`impl` gắn hàm vào một kiểu. `&self` để đọc, `&mut self` để sửa, hàm liên kết không có `self` như `Task::new` đóng vai hàm khởi tạo. Phần nhận trong chữ ký nói rõ cho người gọi method được làm gì với giá trị.

### Bước Toolbox

`Task` học cách tự hoàn thành, đổi tên và tự gắn nhãn. CLI sẽ gọi các method này, không chọc thẳng vào trường.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day12 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day12 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `cannot borrow task as mutable`: biến cần `mut`, method đã xin `&mut self` rồi.
- `no method named new`: hàm liên kết gọi bằng `Task::new`, không phải `task.new`.
- Quên `Self` ở kiểu trả về của hàm khởi tạo: `-> Self` là kiểu đang implement.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Mỗi bài là một method. Quyết phần nhận trước: đọc, sửa hay khởi tạo.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`toggle` lật `self.done` rồi trả về. `rename` cắt khoảng trắng, rỗng thì trả `false`. `label` dùng lại định dạng hiển thị Day 11.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day12).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Method Syntax](https://doc.rust-lang.org/book/ch05-03-method-syntax.html)
- [Glossary song ngữ](../GLOSSARY.md)
