# Day 4: Command line input and parsing

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Read arguments the way a real CLI does, and parse text into numbers without crashing.

**Time.** About 40 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day04 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day04/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

`std::env::args()` yields the program name first, then each argument as a `String`. Parsing can fail, so `"42".parse::<i32>()` returns a `Result`; `.ok()` turns it into an `Option`. In this course, bad input returns `None`, never a panic.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `sys.argv[1:]`, strings until you convert | `env::args().skip(1)`, same idea, typed |
| `int(x)` raises `ValueError` | `x.parse::<i32>()` returns a value you must handle |
| Exceptions for bad input | `Option` and `Result` in the type signature |

### Toolbox step

Toolbox step: argument parsing the final CLI will use for every command.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: unwrap on bad input.

```rust
let n: i32 = text.parse().unwrap();
```

<details><summary>The fix</summary>

```rust
let n: Option<i32> = text.parse().ok();
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day04 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day04 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- called `unwrap` on `None`: bad input is data, handle it with `?` or `match`.
- type annotations needed for parse: write `parse::<i32>()`.
- program name counted as an argument: skip index 0.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

`parse_number` already exists. Reuse it instead of parsing again.

</details>

<details><summary>Hint tier 2: near solution</summary>

For join, skip index 0, collect into a Vec, then `.join(" ")`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day04)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Đọc tham số như CLI thật và chuyển chữ thành số mà không sập chương trình.

**Thời lượng.** Khoảng 40 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day04 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day04/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

`std::env::args()` cho tên chương trình trước, rồi từng tham số dạng `String`. Chuyển đổi có thể hỏng nên `"42".parse::<i32>()` trả `Result`; `.ok()` đổi thành `Option`. Trong khóa này, dữ liệu sai trả `None`, không bao giờ panic.

### Bước Toolbox

Bước Toolbox: phân tích tham số mà CLI cuối khóa dùng cho mọi lệnh.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day04 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day04 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- gọi `unwrap` trên `None`: dữ liệu sai là dữ liệu, xử lí bằng `?` hoặc `match`.
- parse cần ghi kiểu: viết `parse::<i32>()`.
- tên chương trình bị tính là tham số: bỏ phần tử 0.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

`parse_number` đã có sẵn. Dùng lại thay vì phân tích lại.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Bài nối chuỗi: bỏ phần tử 0, gom vào Vec rồi `.join(" ")`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day04).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Accepting Command Line Arguments](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html)
- [Glossary song ngữ](../GLOSSARY.md)
