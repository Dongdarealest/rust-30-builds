# Day 5: Milestone: a working CLI calculator

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Combine Days 1 to 4 into one calculator command that parses and evaluates expressions.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day05 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day05/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

`match` replaces chains of `if` when one value decides the branch, and the compiler checks every case is covered. Splitting text with `split_whitespace` gives you tokens; parsing each token is Day 4 again. This is the first Toolbox command that feels like a real tool.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `if op == "+": ... elif ...` | `match op { "+" => ..., _ => ... }`, exhaustive |
| `eval(expr)` temptation | Parse it yourself, typed and safe |
| Division by zero raises | Return `None`, the caller decides the message |

### Toolbox step

Toolbox milestone 1: `calc "3 + 4"` works end to end. Tag this point in your fork.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: non-exhaustive match.

```rust
match op {
    "+" => a + b,
}
```

<details><summary>The fix</summary>

```rust
match op {
    "+" => a + b,
    _ => 0.0,
}
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day05 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day05 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- non-exhaustive patterns: `match` needs a `_` arm or every case.
- division by zero returns `None` here by design, not a crash.
- token count wrong: expressions need spaces around the operator.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

`apply` and `evaluate` do the heavy lifting; exercises compose them.

</details>

<details><summary>Hint tier 2: near solution</summary>

For the chain, fold left to right: accumulator, operator, next number, repeat.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day05)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Gộp Day 1 tới 4 thành một lệnh máy tính phân tích và tính biểu thức.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day05 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day05/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

`match` thay chuỗi `if` khi một giá trị quyết định nhánh, và trình biên dịch kiểm tra đủ mọi trường hợp. Tách chữ bằng `split_whitespace` cho các token; chuyển từng token là bài Day 4. Đây là lệnh Toolbox đầu tiên ra dáng công cụ thật.

### Bước Toolbox

Cột mốc Toolbox 1: `calc "3 + 4"` chạy trọn vẹn. Đánh dấu điểm này trong fork của bạn.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day05 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day05 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- match thiếu trường hợp: cần nhánh `_` hoặc đủ mọi trường hợp.
- chia cho 0 ở đây trả `None` theo thiết kế, không phải sập.
- sai số token: biểu thức cần khoảng trắng quanh toán tử.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

`apply` và `evaluate` gánh phần nặng; bài tập ghép chúng lại.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Bài chuỗi phép tính: gấp từ trái sang phải, biến tích lũy, toán tử, số tiếp theo.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day05).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [The match Control Flow Construct](https://doc.rust-lang.org/book/ch06-02-match.html)
- [Glossary song ngữ](../GLOSSARY.md)
