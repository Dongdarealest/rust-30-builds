# Day 2: Functions, expressions, and control flow

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Write functions that return values as expressions, and drive them with `if`, `loop`, and `for`.

**Time.** About 40 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day02 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day02/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

In Rust, `if` is an expression: `let label = if hot { "hot" } else { "cool" };`. The last expression in a function body is its return value, with no semicolon. Ranges like `1..=5` include both ends, and `for` iterates without an index variable to get wrong.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `return x` almost everywhere | Last expression wins, `return` only for early exit |
| `for i in range(1, 6)` | `for i in 1..=5` |
| Ternary `a if cond else b` | `if cond { a } else { b }` is a normal expression |

### Toolbox step

Toolbox step: a temperature converter, the first numeric command of the Toolbox.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: semicolon kills the return value.

```rust
fn double(x: i32) -> i32 {
    x * 2;
}
```

<details><summary>The fix</summary>

```rust
fn double(x: i32) -> i32 {
    x * 2
}
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day02 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day02 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- expected expression, found `;`: a semicolon turned your return value into `()`.
- `if` and `else` arms have incompatible types: both arms must return the same type.
- cannot find value in scope: check spelling and where the variable was declared.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Every exercise mirrors an example above it in lib.rs.

</details>

<details><summary>Hint tier 2: near solution</summary>

For countdown, mutate two variables inside `loop` and `break` at zero.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day02)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Viết hàm trả giá trị bằng biểu thức, điều khiển bằng `if`, `loop` và `for`.

**Thời lượng.** Khoảng 40 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day02 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day02/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Trong Rust, `if` là biểu thức: `let label = if hot { "hot" } else { "cool" };`. Biểu thức cuối thân hàm là giá trị trả về, không có dấu chấm phẩy. Khoảng `1..=5` gồm cả hai đầu, và `for` lặp mà không cần biến chỉ số dễ sai.

### Bước Toolbox

Bước Toolbox: bộ đổi nhiệt độ, lệnh số đầu tiên của Toolbox.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day02 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day02 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- thừa dấu `;`: dấu chấm phẩy biến giá trị trả về thành `()`.
- hai nhánh `if` và `else` khác kiểu: phải trả cùng một kiểu.
- không tìm thấy biến: kiểm tra chính tả và nơi khai báo.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Mỗi bài tập soi theo một ví dụ ngay trên nó trong lib.rs.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Bài đếm ngược: sửa hai biến trong `loop`, `break` khi về 0.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day02).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [How Functions Work](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)
- [Glossary song ngữ](../GLOSSARY.md)
