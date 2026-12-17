# Day 8: String, &str, and slices of text

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Know when text is owned, when it is borrowed, and how to slice it safely.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day08 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day08/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

`String` owns growable text on the heap. `&str` borrows a view of text owned elsewhere, including string literals. Slicing `&text[0..5]` borrows part of a string, but indexes are bytes: slicing inside a multi-byte character panics. Prefer methods like `split_whitespace`, `trim`, and `chars` over manual indexes.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| One `str` type, slicing by character | `String` owns, `&str` borrows, slicing by byte |
| `s.upper()`, `s.split()` return new strings | Same feel, but ownership of results is explicit |
| Unicode handled invisibly | UTF-8 is explicit: `len()` counts bytes, `chars().count()` counts characters |

### Toolbox step

Toolbox step: `slugify` and text inspection commands for the final CLI.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: reference to local variable.

```rust
fn first(text: &str) -> &str {
    let owned = text.to_string();
    &owned[..1]
}
```

<details><summary>The fix</summary>

```rust
fn first(text: &str) -> &str {
    &text[..1]
}
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day08 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day08 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- byte index is not a char boundary: slicing inside a multi-byte character.
- cannot return reference to local variable: return an owned `String` instead.
- `len()` counts bytes: use `chars().count()` for characters.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Borrowed slices must point into the input; never return a slice of a local String.

</details>

<details><summary>Hint tier 2: near solution</summary>

`rfind` mirrors `find`. `matches(needle).count()` counts occurrences.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day08)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Phân biệt chữ sở hữu và chữ mượn, cắt chữ an toàn.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day08 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day08/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

`String` sở hữu chữ co giãn được trên heap. `&str` mượn góc nhìn của chữ nơi khác sở hữu, gồm cả literal. Cắt `&text[0..5]` mượn một phần chuỗi, nhưng chỉ số tính theo byte: cắt giữa ký tự nhiều byte sẽ panic. Ưu tiên `split_whitespace`, `trim`, `chars` hơn chỉ số tay.

### Bước Toolbox

Bước Toolbox: lệnh `slugify` và kiểm tra chữ cho CLI cuối khóa.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day08 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day08 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- chỉ số byte không nằm ở ranh giới ký tự: cắt giữa ký tự nhiều byte.
- không trả tham chiếu tới biến cục bộ: trả `String` sở hữu.
- `len()` đếm byte: dùng `chars().count()` đếm ký tự.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Slice mượn phải trỏ vào đầu vào; không bao giờ trả slice của String cục bộ.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`rfind` soi gương `find`. `matches(needle).count()` đếm số lần xuất hiện.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day08).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [The Slice Type](https://doc.rust-lang.org/book/ch04-03-slices.html)
- [Glossary song ngữ](../GLOSSARY.md)
