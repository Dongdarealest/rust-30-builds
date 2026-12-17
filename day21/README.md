# Day 21: Reading and writing files

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Save the Toolbox tasks to a plain text file and load them back, with `std::fs`, `Path`, and `io::Result`.

**Time.** About 55 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day21 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day21/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

A CLI that forgets everything on exit is a demo, not a tool. Today the Toolbox learns persistence with the simplest format that works: one task per line, `[x]` for done and `[ ]` for open, in a text file a human can read and fix by hand. `fs::write` saves the whole file, `fs::read_to_string` loads it, and the `?` operator passes IO errors up instead of crashing. Serialize and parse are pure string functions, so they test without touching a disk; only the thin save and load wrappers touch the file system.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python `open(path).read()` | `fs::read_to_string(path)?` returns `io::Result<String>` |
| JS `fs.writeFileSync` | `fs::write(path, text)?`, errors are values, not throws |
| JSON by default | Plain lines first: readable, diffable, fixable by hand |
| Path strings everywhere | `&Path` says this value is a file path, not text |

### Toolbox step

Stage 5 begins: the Toolbox gets a memory. Tasks now survive between runs in `tasks.txt`.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: forgetting that reading a file can fail.

```rust
let text = std::fs::read_to_string("tasks.txt");
println!("{}", text.lines().count());
```

<details><summary>The fix</summary>

```rust
let text = std::fs::read_to_string("tasks.txt")?;
println!("{}", text.lines().count());
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day21 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day21 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `the ? operator can only be used in a function that returns Result`: add `-> io::Result<()>` to your function, or handle the error with `match`.
- `No such file or directory` on first run: the file does not exist yet, treat `ErrorKind::NotFound` as an empty list, like `load_tasks` does.
- Parsed titles keep a leading space: strip the `[x] ` prefix including its space with `strip_prefix`, not manual slicing.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Serialize is a loop building one `String`. Parse is `lines()` plus `strip_prefix` for `[x] ` and `[ ] `. Save is one `fs::write` call.

</details>

<details><summary>Hint tier 2: near solution</summary>

`serialize_tasks` pushes `[x] ` or `[ ] `, the title, then `\n` per task. `parse_tasks` skips blank lines and lines without a known prefix. `save_tasks` is `fs::write(path, serialize_tasks(tasks))`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day21)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Lưu việc của Toolbox vào tệp văn bản thuần và nạp lại, bằng `std::fs`, `Path` và `io::Result`.

**Thời lượng.** Khoảng 55 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day21 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day21/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

CLI tắt đi là quên hết thì chỉ là bản demo, chưa phải công cụ. Hôm nay Toolbox có trí nhớ với định dạng đơn giản nhất mà chạy được: mỗi việc một dòng, `[x]` là xong, `[ ]` là chưa, trong tệp văn bản người đọc và sửa tay được. `fs::write` lưu cả tệp, `fs::read_to_string` nạp lại, toán tử `?` chuyền lỗi IO lên trên thay vì sập chương trình. Serialize và parse là hàm chuỗi thuần nên kiểm thử không cần chạm đĩa; chỉ lớp vỏ lưu và nạp mỏng mới chạm hệ thống tệp.

### Bước Toolbox

Chặng 5 bắt đầu: Toolbox có trí nhớ. Việc sống sót giữa các lần chạy trong `tasks.txt`.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day21 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day21 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `the ? operator can only be used in a function that returns Result`: thêm `-> io::Result<()>` cho hàm, hoặc xử lí lỗi bằng `match`.
- `No such file or directory` ở lần chạy đầu: tệp chưa tồn tại, coi `ErrorKind::NotFound` là danh sách rỗng như `load_tasks` đã làm.
- Tiêu đề parse xong còn khoảng trắng đầu: cắt tiền tố `[x] ` gồm cả khoảng trắng bằng `strip_prefix`, đừng cắt tay theo chỉ số.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Serialize là vòng lặp dựng một `String`. Parse là `lines()` cộng `strip_prefix` cho `[x] ` và `[ ] `. Lưu là một lời gọi `fs::write`.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`serialize_tasks` đẩy `[x] ` hoặc `[ ] `, tiêu đề, rồi `\n` cho mỗi việc. `parse_tasks` bỏ dòng trống và dòng không có tiền tố quen. `save_tasks` là `fs::write(path, serialize_tasks(tasks))`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day21).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [An I/O Project: Building a Command Line Program](https://doc.rust-lang.org/book/ch12-00-an-io-project.html)
- [Glossary song ngữ](../GLOSSARY.md)
