# Day 9: Lifetimes without fear

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Read lifetime annotations as what they are: a promise about how long a borrow stays valid.

**Time.** About 45 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day09 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day09/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

A lifetime `'a` names how long a reference must stay valid. Most of the time the compiler infers it, called elision. You write it when a function returns a borrow chosen from several inputs, so the compiler knows the output cannot outlive either input. Lifetimes change no runtime behavior; they only prove safety.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| References can dangle, crashes at runtime | Dangling references fail to compile |
| No annotation concept at all | `'a` appears only where inference needs help |
| Lifetime means object lifetime in GC terms | Lifetime means borrow validity, nothing more |

### Toolbox step

Toolbox step: pickers that return borrowed text with zero copying.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: missing lifetime specifier.

```rust
fn pick(a: &str, b: &str) -> &str {
```

<details><summary>The fix</summary>

```rust
fn pick<'a>(a: &'a str, b: &'a str) -> &'a str {
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day09 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day09 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- missing lifetime specifier: name the borrow with `'a` on inputs and output.
- borrowed value does not live long enough: the owner died before the borrow ended.
- lifetime mismatch: output may borrow from either input, so both share `'a`.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Lifetimes only describe borrows. If it compiles without `'a`, elision handled it.

</details>

<details><summary>Hint tier 2: near solution</summary>

For longest word, keep a `&str` variable updated inside the loop; it borrows from the input.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day09)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Đọc chú thích lifetime đúng bản chất: lời hứa một borrow còn hiệu lực bao lâu.

**Thời lượng.** Khoảng 45 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day09 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day09/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Lifetime `'a` đặt tên cho thời gian một tham chiếu phải còn hiệu lực. Phần lớn thời gian trình biên dịch tự suy ra, gọi là elision. Bạn viết ra khi hàm trả về borrow chọn từ nhiều đầu vào, để trình biên dịch biết đầu ra không sống lâu hơn đầu vào nào. Lifetime không đổi hành vi lúc chạy; chúng chỉ chứng minh an toàn.

### Bước Toolbox

Bước Toolbox: hàm chọn trả chữ mượn, không sao chép chút nào.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day09 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day09 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- thiếu lifetime: đặt tên borrow `'a` cho đầu vào và đầu ra.
- giá trị mượn sống không đủ lâu: chủ chết trước khi borrow kết thúc.
- lệch lifetime: đầu ra có thể mượn từ một trong hai đầu vào nên cả hai chung `'a`.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Lifetime chỉ mô tả borrow. Biên dịch được không cần `'a` nghĩa là elision đã lo.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Bài từ dài nhất: giữ một biến `&str` cập nhật trong vòng lặp; nó mượn từ đầu vào.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day09).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Validating References with Lifetimes](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html)
- [Glossary song ngữ](../GLOSSARY.md)
