# Day 30: Milestone: ship Toolbox v1.0

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Ship it: the complete Toolbox core, a real binary, integration tests end to end, release notes, and your roadmap after day 30.

**Time.** About 60 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day30 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day30/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Thirty days ago this was a greet command. Today the pieces are one product: tasks with persistence format, friendly errors, help and version, statistics, markdown export, and a binary you install by copying one file. The core stays pure, arguments and tasks in, text or error out, so integration tests drive the whole tool without a terminal. Ship means: verify green, changelog written, version 1.0.0 tagged, release notes honest about what is inside. Then the honest part: what you build next is yours, the roadmap after 30 days is at the end of this lesson.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python script you run with python | One binary named `toolbox`, no runtime to install |
| JS CLI via npx and node_modules | `cargo install --path day30`, one file on your PATH |
| Version 0.0.1 forever | 1.0.0: the contract is stable, semver from here |
| Course ends, code abandoned | Your fork is a product: issues, releases, users |

### Toolbox step

Toolbox v1.0 ships: add, list, done, help, version, stats, markdown export, one installable binary.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: declaring done while tests are still ignored.

```rust
cargo test -p day30
# green, ship it
```

<details><summary>The fix</summary>

```rust
cargo test -p day30 -- --ignored
python3 scripts/verify.py
# green everywhere, ship it
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day30 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day30 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `toolbox: command not found` after install: `~/.cargo/bin` is not on your PATH, add it or call the full path once to confirm.
- Tasks file appears in the wrong folder: the Toolbox saves `tasks.txt` in the current directory by design, run it where your list lives.
- Release notes promise features tests do not cover: notes describe what shipped, verified by the test suite, nothing more.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Stats counts done and open. Export is markdown checkboxes. Release notes are a heading plus one bullet per highlight.

</details>

<details><summary>Hint tier 2: near solution</summary>

`toolbox_stats` formats `X done, Y open, Z total`. `export_markdown` maps each task to `- [x] title` or `- [ ] title` joined by newlines, empty store exports `# Tasks` only. `release_notes` joins heading, blank line, bullets.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day30)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Phát hành: lõi Toolbox hoàn chỉnh, binary thật, kiểm thử tích hợp đầu cuối, ghi chú phát hành, và lộ trình của bạn sau ngày 30.

**Thời lượng.** Khoảng 60 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day30 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day30/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Ba mươi ngày trước đây là lệnh chào. Hôm nay các mảnh là một sản phẩm: việc với định dạng lưu trữ, lỗi thân thiện, trợ giúp và phiên bản, thống kê, xuất markdown, và binary cài bằng sao chép một tệp. Lõi vẫn thuần, tham số và việc vào, văn bản hoặc lỗi ra, nên kiểm thử tích hợp lái toàn bộ công cụ không cần terminal. Phát hành nghĩa là: verify xanh, changelog đã viết, phiên bản 1.0.0 đã tag, ghi chú phát hành trung thực về nội dung bên trong. Rồi phần trung thực nhất: bạn dựng gì tiếp là của bạn, lộ trình sau 30 ngày ở cuối bài này.

### Bước Toolbox

Toolbox v1.0 phát hành: add, list, done, help, version, stats, xuất markdown, một binary cài được.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day30 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day30 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `toolbox: command not found` sau khi cài: `~/.cargo/bin` chưa có trong PATH, thêm vào hoặc gọi đường đầy đủ một lần để xác nhận.
- Tệp việc xuất hiện sai thư mục: Toolbox lưu `tasks.txt` ở thư mục hiện tại theo thiết kế, chạy nó nơi danh sách của bạn sống.
- Ghi chú phát hành hứa tính năng test không phủ: ghi chú mô tả thứ đã phát hành, được bộ test kiểm chứng, không hơn.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Thống kê đếm xong và chưa. Xuất là hộp kiểm markdown. Ghi chú phát hành là tiêu đề cộng một gạch đầu dòng cho mỗi điểm nổi bật.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`toolbox_stats` định dạng `X done, Y open, Z total`. `export_markdown` ánh xạ mỗi việc thành `- [x] title` hoặc `- [ ] title` nối bằng xuống dòng, kho trống chỉ xuất `# Tasks`. `release_notes` nối tiêu đề, dòng trống, các gạch đầu dòng.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day30).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Cargo and Crates.io, chapter summary](https://doc.rust-lang.org/book/ch14-00-more-about-cargo.html)
- [Glossary song ngữ](../GLOSSARY.md)


---

## Ship it: install the Toolbox / Cài đặt Toolbox

```bash
cargo install --path day30
toolbox help
toolbox add "ship v1.0"
toolbox list
toolbox done 1
toolbox version
```

`cargo install` puts one binary in `~/.cargo/bin`. Tasks live in
`tasks.txt` in the folder you run it from. No runtime, no
dependencies, copy the binary anywhere.

Binary cài vào `~/.cargo/bin`. Việc nằm trong `tasks.txt` ở thư mục
bạn chạy lệnh. Không cần runtime, không phụ thuộc, sao chép binary
đi đâu cũng được.

## After day 30 / Sau ngày 30

The course ends, the product is yours. Roadmap, certificate, and
next builds: [docs/after-30-days.md](../docs/after-30-days.md).
Khóa học kết thúc, sản phẩm là của bạn. Lộ trình, chứng chỉ và
hướng dựng tiếp: [docs/after-30-days.md](../docs/after-30-days.md).
