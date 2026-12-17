# Day 24: CLI polish: help, flags, exit codes

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Parse real command line shape: subcommands, `--verbose`, `--help`, unknown flags rejected with a helpful error.

**Time.** About 55 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day24 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day24/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

The difference between a script and a tool is manners at the boundary. `--help` prints usage and exits 0, an unknown flag fails fast naming the flag instead of silently doing the wrong thing, and every error ends with the one line that unblocks the user. Today you parse arguments into a typed `Cli` struct by hand, so the shape is yours to see; a parser crate later will generate exactly this. Exit codes from yesterday complete the contract: 0 done, 1 user mistake, 2 environment.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python `argparse` subparsers | Hand-rolled match today, same shape, no magic |
| JS `commander` or `yargs` | Typed `Cli` struct, flags checked before work starts |
| `--help` as an afterthought | Help is a command, tested like any other |
| Exit 0 on every path | 0 success, 1 user mistake, 2 environment problem |

### Toolbox step

The Toolbox front door: `add`, `list`, `done`, `help`, plus `-v` and `--verbose` anywhere.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: comparing a String argument to a string literal by value type.

```rust
let args: Vec<String> = std::env::args().collect();
if args[1] == "--help" {
    println!("usage");
}
```

<details><summary>The fix</summary>

```rust
let args: Vec<String> = std::env::args().collect();
if args.get(1).map(String::as_str) == Some("--help") {
    println!("usage");
}
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day24 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day24 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `index out of bounds` with no arguments: use `args.first()` and return a missing-command error, never index blindly.
- Unknown flag treated as a task title: anything starting with `-` that you do not know is an error, name it.
- Help exits as failure: `--help` is success, exit 0, usage on stdout, errors on stderr.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Walk the args once: flags set fields, first plain word is the command, the rest are its arguments.

</details>

<details><summary>Hint tier 2: near solution</summary>

`parse_cli` matches `-v` and `--verbose` to the flag, `-h` and `--help` to command `help`, other `-` words to `Err`. `help_text` lists usage and commands. `format_error` prefixes `error:` and appends the help hint.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day24)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Phân tích hình dạng dòng lệnh thật: lệnh con, `--verbose`, `--help`, cờ lạ bị từ chối kèm lỗi hữu ích.

**Thời lượng.** Khoảng 55 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day24 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day24/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Khác biệt giữa script và công cụ là phép lịch sự ở biên. `--help` in hướng dẫn và thoát 0, cờ lạ hỏng ngay và nêu tên cờ thay vì lặng lẽ làm sai, mọi lỗi kết thúc bằng dòng duy nhất gỡ kẹt cho người dùng. Hôm nay bạn tự phân tích tham số thành struct `Cli` có kiểu, hình dạng hiện rõ trước mắt; crate phân tích sau này sẽ sinh đúng thứ này. Mã thoát hôm qua hoàn thiện hợp đồng: 0 xong, 1 lỗi người dùng, 2 lỗi môi trường.

### Bước Toolbox

Cửa trước của Toolbox: `add`, `list`, `done`, `help`, cộng `-v` và `--verbose` ở bất cứ đâu.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day24 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day24 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `index out of bounds` khi không có tham số: dùng `args.first()` và trả lỗi thiếu lệnh, đừng bao giờ truy chỉ số mù.
- Cờ lạ bị coi là tiêu đề việc: mọi thứ bắt đầu bằng `-` mà bạn không biết đều là lỗi, nêu tên nó.
- Help thoát như thất bại: `--help` là thành công, thoát 0, hướng dẫn ra stdout, lỗi ra stderr.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Đi qua tham số một lượt: cờ đặt trường, từ thường đầu tiên là lệnh, phần còn lại là tham số của lệnh.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`parse_cli` khớp `-v` và `--verbose` vào cờ, `-h` và `--help` vào lệnh `help`, từ `-` khác thành `Err`. `help_text` liệt kê cách dùng và các lệnh. `format_error` thêm tiền tố `error:` và dòng gợi ý help.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day24).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Accepting Command Line Arguments](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html)
- [Glossary song ngữ](../GLOSSARY.md)
