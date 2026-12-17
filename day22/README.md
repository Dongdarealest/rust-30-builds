# Day 22: Config files and environment

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Give the Toolbox settings it can keep: a `key = value` config file, environment overrides, and safe defaults.

**Time.** About 55 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day22 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day22/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Hard-coded file names and page sizes turn every change into a recompile. Real tools layer settings: built-in defaults first, a config file over them, environment variables last because they are the most specific to this run. Today you parse `key = value` lines by hand, ignore comments and unknown keys instead of crashing, and keep the last good value when a line is invalid. No config crate yet: parsing twelve lines yourself teaches exactly what the crate would do for you.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python `os.environ.get` | `std::env::var` returns `Result`, missing is a value |
| JS `process.env.PORT` | Same idea, but parse and validate before trusting it |
| `.env` files and dotenv | Same `key = value` shape, parsed by hand today |
| Crash on bad config | Keep the default, a typo should not brick the tool |

### Toolbox step

The Toolbox reads `toolbox.conf` and `TOOLBOX_FILE`, `TOOLBOX_PAGE_SIZE`, `TOOLBOX_VERBOSE` from the environment.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: treating an environment variable as always present.

```rust
let file = std::env::var("TOOLBOX_FILE");
println!("saving to {file}");
```

<details><summary>The fix</summary>

```rust
let file = std::env::var("TOOLBOX_FILE")
    .unwrap_or_else(|_| "tasks.txt".to_string());
println!("saving to {file}");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day22 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day22 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `environment variable not found` at runtime: `env::var` returns `Err` when unset, fall back with `unwrap_or_else`.
- Config value keeps its quotes or spaces: `trim()` both key and value, the file is written by humans.
- `page_size = abc` resets everything: parse into a temporary and only assign on success, keep the previous good value.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Split each line once on `=`, trim both sides, match the key. Environment pairs reuse the same match.

</details>

<details><summary>Hint tier 2: near solution</summary>

`parse_config` starts from `Config::default()`, skips blank and `#` lines, assigns known keys. `apply_env` matches `TOOLBOX_FILE`, `TOOLBOX_PAGE_SIZE`, `TOOLBOX_VERBOSE`. `config_summary` is one `format!`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day22)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Cho Toolbox cài đặt giữ được: tệp cấu hình `key = value`, biến môi trường ghi đè, giá trị mặc định an toàn.

**Thời lượng.** Khoảng 55 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day22 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day22/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Tên tệp và cỡ trang ghim cứng trong code khiến mỗi lần đổi là một lần biên dịch lại. Công cụ thật xếp lớp cài đặt: mặc định sẵn có trước, tệp cấu hình phủ lên, biến môi trường cuối cùng vì nó cụ thể nhất cho lần chạy này. Hôm nay bạn tự phân tích dòng `key = value`, bỏ qua chú thích và khóa lạ thay vì sập, giữ giá trị tốt cuối cùng khi một dòng sai. Chưa dùng crate cấu hình: tự phân tích mười hai dòng dạy đúng điều crate sẽ làm hộ bạn.

### Bước Toolbox

Toolbox đọc `toolbox.conf` và `TOOLBOX_FILE`, `TOOLBOX_PAGE_SIZE`, `TOOLBOX_VERBOSE` từ môi trường.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day22 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day22 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `environment variable not found` lúc chạy: `env::var` trả `Err` khi chưa đặt, dự phòng bằng `unwrap_or_else`.
- Giá trị cấu hình còn dấu ngoặc hoặc khoảng trắng: `trim()` cả khóa và giá trị, tệp do người viết.
- `page_size = abc` làm mất hết cài đặt: phân tích vào biến tạm, thành công mới gán, giữ giá trị tốt trước đó.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Cắt mỗi dòng một lần theo `=`, trim hai phía, khớp khóa. Cặp biến môi trường dùng lại cùng phép khớp.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`parse_config` bắt đầu từ `Config::default()`, bỏ dòng trống và dòng `#`, gán khóa quen. `apply_env` khớp `TOOLBOX_FILE`, `TOOLBOX_PAGE_SIZE`, `TOOLBOX_VERBOSE`. `config_summary` là một `format!`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day22).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Accepting Command Line Arguments](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html)
- [Glossary song ngữ](../GLOSSARY.md)
