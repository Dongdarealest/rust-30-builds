# Day 14: Option and Result in depth

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Handle absence with `Option` and failure with `Result`, and propagate errors with `?` instead of panicking.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day14 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day14/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

`Option<T>` says a value may be missing. `Result<T, E>` says an operation may fail, and why. Both are enums from Day 13, so `match` handles them, and `?` propagates the error to the caller who can actually decide. No null, no exceptions, no surprises.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `None` can hide anywhere, crash at runtime | `Option<T>` in the signature, handled or it does not compile |
| Exceptions jump, easy to forget a path | `Result` returns, `?` makes propagation visible |
| `try/except` around everything | Match the exact error, recover where it makes sense |

### Toolbox step

Toolbox parsing returns `Result` with readable messages. Bad input becomes a helpful error, not a crash.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: using `?` in a function that does not return `Result`.

```rust
fn run() {
    let n: i32 = "42".parse()?;
    println!("{n}");
}
```

<details><summary>The fix</summary>

```rust
fn run() -> Result<(), std::num::ParseIntError> {
    let n: i32 = "42".parse()?;
    println!("{n}");
    Ok(())
}
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day14 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day14 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `the ? operator can only be used in a function that returns Result`: change the return type, or match instead.
- `unwrap` panics on bad input: fine in tests, a bug in the CLI path. Return the error.
- Mismatched error types with `?`: map the error with `map_err` to your message type.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Option for maybe-missing, Result for maybe-failed. Match both, panic on neither.

</details>

<details><summary>Hint tier 2: near solution</summary>

`find_task` is `tasks.iter().find(...)`. `parse_priority` matches the three words and errors with the input in the message.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day14)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Xử lí sự vắng mặt bằng `Option`, thất bại bằng `Result`, truyền lỗi bằng `?` thay vì hoảng loạn.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day14 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day14/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

`Option<T>` nói một giá trị có thể vắng. `Result<T, E>` nói một thao tác có thể thất bại, kèm lí do. Cả hai là enum từ Day 13 nên `match` xử lí được, và `?` truyền lỗi lên nơi gọi, nơi thật sự quyết định được. Không null, không ngoại lệ, không bất ngờ.

### Bước Toolbox

Phần phân tích của Toolbox trả `Result` kèm thông báo dễ đọc. Đầu vào sai thành lỗi hữu ích, không thành sập chương trình.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day14 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day14 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `the ? operator can only be used in a function that returns Result`: đổi kiểu trả về, hoặc dùng match.
- `unwrap` hoảng loạn với đầu vào sai: ổn trong test, là lỗi ở đường CLI. Hãy trả lỗi về.
- Lệch kiểu lỗi khi dùng `?`: đổi lỗi bằng `map_err` sang kiểu thông báo của bạn.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Option cho có thể vắng, Result cho có thể thất bại. Match cả hai, không hoảng loạn ở đâu.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`find_task` là `tasks.iter().find(...)`. `parse_priority` match ba từ và báo lỗi kèm đầu vào trong thông báo.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day14).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Recoverable Errors with Result](https://doc.rust-lang.org/book/ch09-02-recoverable-errors-with-result.html)
- [Glossary song ngữ](../GLOSSARY.md)
