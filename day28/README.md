# Day 28: Packaging and release builds

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Build the Toolbox in release mode, name the binary per platform, and version it like a product: semantic versioning, changelog, tag.

**Time.** About 60 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day28 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day28/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

`cargo build --release` turns your crate into one optimized binary file you can copy anywhere. A release is that binary plus three promises: a version number that means something, a changelog entry saying what changed, and a name that tells users which file is for their machine. Semantic versioning carries the meaning: breaking change bumps major, new feature bumps minor, fix bumps patch. Today you write the version and asset-name logic a release script would use.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python: ship the interpreter too | One native binary, copy and run |
| JS: node_modules travels along | `cargo build --release`, a single file in target/release |
| Version = date or vibes | Semver: major breaking, minor feature, patch fix |
| `final_v2_REAL.zip` | Asset names carry tool, version, OS, architecture |

### Toolbox step

The Toolbox gets release packaging: version 1.0.0, per-platform asset names, install by copying one binary.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: shipping the debug build by accident.

```rust
cargo build
cp target/debug/toolbox ./toolbox
```

<details><summary>The fix</summary>

```rust
cargo build --release
cp target/release/toolbox ./toolbox
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day28 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day28 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- Binary is huge and slow: that is the debug build, use `--release` and copy from `target/release`.
- `version` in Cargo.toml disagrees with the tag: bump Cargo.toml first, tag the same number, changelog matches both.
- Users download the wrong file: put OS and architecture in every asset name, `toolbox-1.0.0-linux-x86_64`.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Parse splits on `.` into three numbers. Bump resets the lower numbers to zero.

</details>

<details><summary>Hint tier 2: near solution</summary>

`parse_version` collects `split('.')` parses, needs exactly three. `bump` matches the level string. `asset_name` is one `format!` with a `.exe` suffix only on Windows.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day28)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Dựng Toolbox ở chế độ release, đặt tên binary theo nền tảng, đánh phiên bản như sản phẩm: semantic versioning, changelog, thẻ tag.

**Thời lượng.** Khoảng 60 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day28 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day28/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

`cargo build --release` biến crate thành một tệp binary tối ưu sao chép đi đâu cũng chạy. Một bản phát hành là binary đó cộng ba lời hứa: số phiên bản có ý nghĩa, mục changelog nói rõ thay đổi gì, và cái tên cho người dùng biết tệp nào cho máy của họ. Semantic versioning mang ý nghĩa đó: thay đổi phá vỡ tăng major, tính năng mới tăng minor, sửa lỗi tăng patch. Hôm nay bạn viết logic phiên bản và tên tệp mà một script phát hành sẽ dùng.

### Bước Toolbox

Toolbox có đóng gói phát hành: phiên bản 1.0.0, tên tệp theo nền tảng, cài đặt bằng sao chép một binary.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day28 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day28 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- Binary to và chậm: đó là bản debug, dùng `--release` và sao chép từ `target/release`.
- `version` trong Cargo.toml lệch với tag: tăng Cargo.toml trước, tag cùng số, changelog khớp cả hai.
- Người dùng tải nhầm tệp: ghi hệ điều hành và kiến trúc vào mọi tên tệp, `toolbox-1.0.0-linux-x86_64`.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Parse cắt theo `.` thành ba số. Bump đặt các số thấp hơn về 0.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`parse_version` gom các lần parse của `split('.')`, cần đúng ba. `bump` khớp chuỗi cấp độ. `asset_name` là một `format!` với hậu tố `.exe` chỉ trên Windows.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day28).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Release Profiles](https://doc.rust-lang.org/book/ch14-01-release-profiles.html)
- [Glossary song ngữ](../GLOSSARY.md)
