# Day 1: Hello, Cargo: variables and types

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Run your first Rust crate, declare variables, and see why Rust makes mutability explicit.

**Time.** About 35 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day01 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day01/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Rust variables are immutable by default. `let x = 5;` cannot be reassigned; `let mut x = 5;` can. Types are inferred, but every value has one fixed type known at compile time. `println!` is a macro, note the `!`, and `{}` marks where a value is printed.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `x = 5` then `x = 6` is fine | `let x = 5;` then `x = 6;` is a compile error, write `let mut x = 5;` |
| `print(f"Hi {name}")` | `println!("Hi {name}")` or `println!("Hi {}", name)` |
| Types checked at runtime | Types checked before the program runs |

### Toolbox step

Toolbox step: the `greet` command logic, formatting a greeting you will reuse in the final CLI.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: immutable variable.

```rust
let score = 10;
score = 20;
```

<details><summary>The fix</summary>

```rust
let mut score = 10;
score = 20;
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day01 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day01 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- cannot assign twice to immutable variable: add `mut`.
- mismatched types: the value type differs from the declared type.
- unused variable warning: prefix the name with `_` if intentional.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Re-read the doc comment on each exercise; the tests show exact expected strings.

</details>

<details><summary>Hint tier 2: near solution</summary>

Exercise 2 is one comparison as the last expression. Exercise 3 needs `let mut`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day01)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Chạy crate Rust đầu tiên, khai báo biến và hiểu vì sao Rust bắt ghi rõ biến có thay đổi hay không.

**Thời lượng.** Khoảng 35 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day01 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day01/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Biến trong Rust mặc định không đổi được. `let x = 5;` không gán lại được; `let mut x = 5;` thì được. Kiểu được suy luận nhưng mỗi giá trị có một kiểu cố định biết lúc biên dịch. `println!` là macro, để ý dấu `!`, và `{}` là chỗ in giá trị.

### Bước Toolbox

Bước Toolbox: logic lệnh `greet`, định dạng lời chào sẽ dùng lại trong CLI cuối khóa.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day01 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day01 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- không gán hai lần cho biến bất biến: thêm `mut`.
- mismatched types: kiểu giá trị khác kiểu đã khai.
- cảnh báo biến không dùng: thêm `_` trước tên nếu cố ý.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Đọc lại chú thích từng bài tập; test cho thấy chuỗi kỳ vọng chính xác.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Bài 2 là một phép so sánh ở biểu thức cuối. Bài 3 cần `let mut`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day01).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Variables and Mutability](https://doc.rust-lang.org/book/ch03-01-variables-and-mutability.html)
- [Glossary song ngữ](../GLOSSARY.md)
