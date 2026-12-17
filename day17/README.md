# Day 17: Modules and project layout

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Split a crate into modules with clear visibility, so the Toolbox can grow past one file.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day17 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day17/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

A module is a namespace with a door: items are private by default, `pub` opens the door, `pub(crate)` opens it only inside your crate. `mod text;` loads `src/text.rs`, paths like `crate::text::slug` name things unambiguously, and `pub use` re-exports the pieces users should reach first. This is the layout every real Rust project uses: a thin `lib.rs` that declares modules and re-exports the public surface.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python package, `__init__.py` re-exports | `lib.rs` declares modules, `pub use` re-exports |
| JS `export` per symbol | `pub` per item, private by default |
| Import path by file location | `crate::text::slug`, path by module tree |
| Underscore means private by convention | Private is enforced by the compiler |

### Toolbox step

The Toolbox splits into `text` and `stats` modules today; Day 20 assembles them into the tested library.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: calling a private helper from outside its module.

```rust
// in lib.rs, normalize is private inside text.rs
let clean = text::normalize("Hello Rust");
```

<details><summary>The fix</summary>

```rust
// make the helper pub(crate) in text.rs, or call the public slug
let clean = text::slug("Hello Rust");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day17 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day17 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `function normalize is private`: visibility is the fix, not a path change. Decide `pub`, `pub(crate)`, or call the public API.
- `unresolved import crate::text`: the `mod text;` line in `lib.rs` is what loads the file; the file alone is invisible.
- Circular-feeling imports usually mean a helper belongs in a lower module both sides can use.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

The exercises only compose the two modules; no new logic beyond formatting.

</details>

<details><summary>Hint tier 2: near solution</summary>

`headline` formats title plus `text::slug`. `report` matches on `stats::mean`. `shout_slug` uppercases the slug.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day17)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Chia một crate thành các module với phạm vi hiển thị rõ ràng, để Toolbox lớn lên vượt khỏi một tệp.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day17 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day17/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Module là không gian tên có cửa: mọi thứ mặc định riêng tư, `pub` mở cửa, `pub(crate)` chỉ mở trong crate của bạn. `mod text;` nạp `src/text.rs`, đường dẫn như `crate::text::slug` gọi tên không nhập nhằng, `pub use` xuất lại những mảnh người dùng nên chạm tới trước. Đây là bố cục mọi dự án Rust thật đều dùng: `lib.rs` mỏng khai báo module và xuất lại bề mặt công khai.

### Bước Toolbox

Toolbox hôm nay tách thành module `text` và `stats`; Day 20 ghép chúng thành thư viện có kiểm chứng.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day17 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day17 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `function normalize is private`: sửa phạm vi hiển thị, không phải đổi đường dẫn. Chọn `pub`, `pub(crate)`, hoặc gọi API công khai.
- `unresolved import crate::text`: dòng `mod text;` trong `lib.rs` mới nạp tệp; tệp đứng một mình thì vô hình.
- Import vòng vòng thường nghĩa là hàm phụ nên nằm ở module thấp hơn mà cả hai phía dùng được.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Bài tập chỉ ghép hai module lại; không có logic mới ngoài định dạng.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`headline` định dạng tiêu đề kèm `text::slug`. `report` khớp trên `stats::mean`. `shout_slug` viết hoa slug.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day17).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Managing Growing Projects with Packages, Crates, and Modules](https://doc.rust-lang.org/book/ch07-00-managing-growing-projects-with-packages-crates-and-modules.html)
- [Glossary song ngữ](../GLOSSARY.md)
