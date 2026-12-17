# Day 23: Errors users can understand

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Replace panics and raw OS errors with one `ToolboxError` type that speaks to users and maps to exit codes.

**Time.** About 55 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day23 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day23/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Users do not care which syscall failed; they care what to do next. A real CLI defines one error enum for the whole program, implements `Display` with a human sentence per variant, and lets `?` convert lower errors upward with `From`. The top level prints one friendly line and exits with a code scripts can branch on: 1 for user mistakes, 2 for environment problems. Inside the program, errors stay typed values you can match, never strings you have to grep.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python exceptions with messages | One error enum, `Display` writes the human sentence |
| JS `throw new Error(...)` | `Err(ToolboxError::...)`, failure is in the type |
| `console.error` and exit 1 | Friendly line plus exit code by error kind |
| Stringly typed errors | Match on variants, the compiler checks every case |

### Toolbox step

Every Toolbox failure now arrives as `ToolboxError` with a next step for the user.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: printing a Result as if it were the value.

```rust
let count = "42".parse::<u32>();
println!("count is {count}");
```

<details><summary>The fix</summary>

```rust
let count = "42".parse::<u32>()?;
println!("count is {count}");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day23 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day23 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `ToolboxError doesn't implement Debug`: derive `Debug` on the enum, `main` returning `Result` needs it.
- Friendly message shows the raw OS text: write your own sentence in `Display`, keep the source error for logs.
- Every failure exits 1: map kinds to codes, scripts and shells branch on the number.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Match the variant, write the sentence a user needs. Exit codes: user mistake 1, environment 2.

</details>

<details><summary>Hint tier 2: near solution</summary>

`friendly_message` matches three variants into three sentences. `exit_code` returns 1 for `NotFound` and `InvalidInput`, 2 for `Io`. `parse_positive` parses, then rejects zero and negatives via `InvalidInput`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day23)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Thay panic và lỗi hệ điều hành thô bằng một kiểu `ToolboxError` nói tiếng người dùng và ánh xạ tới mã thoát.

**Thời lượng.** Khoảng 55 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day23 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day23/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Người dùng không quan tâm lời gọi hệ thống nào hỏng; họ quan tâm bước tiếp theo là gì. CLI thật định nghĩa một enum lỗi cho toàn chương trình, cài `Display` với một câu người đọc được cho mỗi biến thể, để `?` chuyển lỗi cấp dưới lên trên bằng `From`. Tầng trên cùng in một dòng thân thiện và thoát với mã để script rẽ nhánh: 1 cho lỗi người dùng, 2 cho lỗi môi trường. Bên trong chương trình, lỗi là giá trị có kiểu để match, không bao giờ là chuỗi phải lục tìm.

### Bước Toolbox

Mọi hỏng hóc của Toolbox giờ đến dưới dạng `ToolboxError` kèm bước tiếp theo cho người dùng.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day23 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day23 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `ToolboxError doesn't implement Debug`: derive `Debug` cho enum, `main` trả `Result` cần nó.
- Thông điệp thân thiện hiện nguyên văn lỗi hệ điều hành: tự viết câu trong `Display`, giữ lỗi gốc cho nhật ký.
- Mọi hỏng hóc đều thoát 1: ánh xạ loại lỗi tới mã, script và shell rẽ nhánh theo con số.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Match biến thể, viết câu người dùng cần. Mã thoát: lỗi người dùng 1, môi trường 2.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`friendly_message` khớp ba biến thể thành ba câu. `exit_code` trả 1 cho `NotFound` và `InvalidInput`, 2 cho `Io`. `parse_positive` phân tích rồi loại số không và số âm qua `InvalidInput`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day23).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Error Handling](https://doc.rust-lang.org/book/ch09-00-error-handling.html)
- [Glossary song ngữ](../GLOSSARY.md)
