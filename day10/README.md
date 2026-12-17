# Day 10: Milestone: the text Toolbox

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Combine ownership, borrowing, strings, and lifetimes into one text command set.

**Time.** About 55 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day10 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day10/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Real Rust code borrows by default, owns when it must, and clones with a reason. Today you wire the whole stage together: inspect text through borrows, transform it into owned results, and return slices where copying would be waste. If this day feels calm, ownership has clicked.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| String methods everywhere, copies invisible | Each copy is a visible `to_string` or `clone` |
| One text type for everything | `String` to own, `&str` to borrow, chosen per function |
| Refactor and hope | Refactor and the compiler checks every borrow |

### Toolbox step

Toolbox milestone 2: `slug`, `words`, and `longest` text commands, ready to merge into the CLI.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: moved String where a borrow was enough.

```rust
let name = String::from("toolbox");
let slug = slug_command(name);
println!("{name}");
```

<details><summary>The fix</summary>

```rust
let name = String::from("toolbox");
let slug = slug_command(&name);
println!("{name} {slug}");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day10 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day10 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- clone everywhere compiles but hides cost: borrow first, clone with a reason.
- dispatch returns `None` for unknown commands: that is the error path, print help.
- mixing `String` and `&str` in one match arm: convert with `to_string()` once.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Compose Day 8 and 9 pieces; almost nothing new is needed.

</details>

<details><summary>Hint tier 2: near solution</summary>

`lines().filter(|line| line.contains(needle)).count()` is the whole of exercise 2.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day10)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Gộp ownership, borrowing, chuỗi và lifetime thành một bộ lệnh xử lý chữ.

**Thời lượng.** Khoảng 55 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day10 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day10/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Code Rust thật mặc định mượn, sở hữu khi buộc phải, clone khi có lí do. Hôm nay bạn nối cả chặng: xem chữ qua borrow, biến đổi thành kết quả sở hữu, trả slice chỗ sao chép là lãng phí. Nếu ngày này thấy nhẹ nhàng, ownership đã thông.

### Bước Toolbox

Cột mốc Toolbox 2: lệnh chữ `slug`, `words`, `longest`, sẵn sàng ghép vào CLI.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day10 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day10 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- clone khắp nơi biên dịch được nhưng giấu chi phí: mượn trước, clone khi có lí do.
- lệnh lạ trả `None`: đó là đường lỗi, hãy in hướng dẫn.
- trộn `String` và `&str` trong một nhánh match: đổi bằng `to_string()` một lần.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Ghép mảnh Day 8 và 9; gần như không cần gì mới.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`lines().filter(|line| line.contains(needle)).count()` là trọn bài 2.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day10).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Understanding Ownership, chapter summary](https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html)
- [Glossary song ngữ](../GLOSSARY.md)
