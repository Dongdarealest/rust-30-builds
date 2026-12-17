# Day 11: Structs: your own types

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Group related data into a `Task` struct with named fields, and build values with struct literal and update syntax.

**Time.** About 45 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day11 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day11/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

A struct is a type you design: named fields, each with its own type, checked at compile time. The Toolbox stops passing loose strings and booleans around and starts passing one `Task`. Field init shorthand and struct update syntax (`..task`) keep construction short without hiding what is copied or moved.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `{"title": ..., "done": False}` dict, keys checked at runtime | `Task { title, done }`, fields checked at compile time |
| A typo in a key is a runtime `KeyError` | A typo in a field does not compile |
| Class with `__init__` boilerplate | Struct literal, no constructor ceremony |

### Toolbox step

Toolbox gains its first real type: `Task` with title, done flag, and priority. Every later stage builds on it.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: missing field in a struct literal.

```rust
let task = Task {
    title: String::from("ship it"),
    done: false,
};
```

<details><summary>The fix</summary>

```rust
let task = Task {
    title: String::from("ship it"),
    done: false,
    priority: 2,
};
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day11 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day11 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `missing field priority in initializer`: struct literals must set every field, or use `..other` update syntax.
- Moving `task.title` out of a borrowed task: clone the `String` or borrow the field.
- Comparing structs with `==`: derive `PartialEq` and `Debug` first, as the example does.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Exercise 1 is one struct literal. Exercise 2 is update syntax. Exercise 3 is one `format!`.

</details>

<details><summary>Hint tier 2: near solution</summary>

`Task { priority, ..task }` moves the title and replaces only priority. For describe, match on `task.done` to pick `[x]` or `[ ]`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day11)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Gom dữ liệu liên quan vào struct `Task` có trường đặt tên, tạo giá trị bằng cú pháp literal và cú pháp cập nhật.

**Thời lượng.** Khoảng 45 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day11 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day11/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Struct là kiểu bạn tự thiết kế: các trường có tên, mỗi trường một kiểu, kiểm tra lúc biên dịch. Toolbox thôi truyền chuỗi và boolean rời rạc, bắt đầu truyền một `Task` duy nhất. Cú pháp rút gọn khi khởi tạo và cú pháp cập nhật (`..task`) giữ code ngắn mà không giấu điều gì được sao chép hay chuyển quyền.

### Bước Toolbox

Toolbox có kiểu thật đầu tiên: `Task` gồm tiêu đề, cờ xong và mức ưu tiên. Mọi chặng sau xây trên nền này.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day11 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day11 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `missing field priority in initializer`: literal phải đặt đủ mọi trường, hoặc dùng cú pháp cập nhật `..other`.
- Chuyển `task.title` ra khỏi task đang mượn: clone `String` hoặc mượn trường đó.
- So sánh struct bằng `==`: derive `PartialEq` và `Debug` trước như ví dụ.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Bài 1 là một literal. Bài 2 là cú pháp cập nhật. Bài 3 là một `format!`.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`Task { priority, ..task }` chuyển tiêu đề và chỉ thay ưu tiên. Bài mô tả: match `task.done` để chọn `[x]` hoặc `[ ]`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day11).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Defining and Instantiating Structs](https://doc.rust-lang.org/book/ch05-01-defining-structs.html)
- [Glossary song ngữ](../GLOSSARY.md)
