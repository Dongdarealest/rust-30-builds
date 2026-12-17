# Day 29: Publish your crate

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Prepare a crate other people can find and trust: name, description, license, keywords, and a dry run before anything goes public.

**Time.** About 60 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day29 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day29/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Publishing is a checklist, not a leap. crates.io asks for a name nobody took, a description that says what it does, a license, and metadata so search can find it. `cargo publish --dry-run` packages everything and verifies it builds from the package alone, catching the classic bug: files that exist on your disk but not in the crate. A binary tool can also ship through GitHub Releases, which is how the Toolbox goes out tomorrow. Either way the rule is the same: metadata honest, package verified, then publish once.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| PyPI: name, version, upload | crates.io: same idea, `cargo publish --dry-run` first |
| npm keywords for search | Cargo keywords, at most five, chosen for searchers |
| README on the package page | Same: README renders on crates.io and docs.rs |
| Yank a bad release | Yank exists, but published versions are forever: dry run |

### Toolbox step

The Toolbox release metadata is final: name, description, license, keywords, dry-run verified package.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: publishing without a dry run.

```rust
cargo publish
```

<details><summary>The fix</summary>

```rust
cargo publish --dry-run
cargo publish
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day29 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day29 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `crate name is already taken`: search crates.io first, a distinct name beats a fight, remember rust-30-builds was chosen clean.
- Package builds locally, fails in dry run: a file your code needs is gitignored or outside the crate, include it or move it in.
- Missing license or description warning: metadata is the storefront, fill every field before publishing.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Name rules: starts with a letter, then letters, digits, dashes, underscores. Metadata check collects what is empty.

</details>

<details><summary>Hint tier 2: near solution</summary>

`valid_crate_name` checks first char alphabetic, rest alphanumeric, `-`, `_`, length 2 to 64. `missing_metadata` walks the field list. `publish_ready` is missing list empty plus valid name.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day29)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Chuẩn bị crate người khác tìm thấy và tin được: tên, mô tả, giấy phép, từ khóa, và chạy thử khô trước khi bất cứ thứ gì công khai.

**Thời lượng.** Khoảng 60 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day29 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day29/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Xuất bản là một danh sách kiểm, không phải cú nhảy. crates.io đòi tên chưa ai lấy, mô tả nói rõ nó làm gì, giấy phép, và siêu dữ liệu để tìm kiếm thấy được. `cargo publish --dry-run` đóng gói mọi thứ và kiểm chứng nó dựng được chỉ từ gói, bắt lỗi kinh điển: tệp có trên đĩa của bạn nhưng không có trong crate. Công cụ binary cũng phát hành qua GitHub Releases, đó là đường Toolbox đi ngày mai. Đường nào luật cũng một: siêu dữ liệu trung thực, gói đã kiểm chứng, rồi mới xuất bản một lần.

### Bước Toolbox

Siêu dữ liệu phát hành của Toolbox chốt xong: tên, mô tả, giấy phép, từ khóa, gói đã kiểm chứng chạy thử khô.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day29 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day29 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `crate name is already taken`: tra crates.io trước, tên riêng sạch hơn tranh giành, nhớ rust-30-builds đã được chọn sạch.
- Gói dựng được tại máy, lỗi khi chạy thử khô: tệp code cần đang bị gitignore hoặc nằm ngoài crate, đưa vào hoặc chuyển vào trong.
- Cảnh báo thiếu giấy phép hoặc mô tả: siêu dữ liệu là mặt tiền cửa hàng, điền đủ mọi trường trước khi xuất bản.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Luật tên: bắt đầu bằng chữ cái, sau đó chữ, số, gạch nối, gạch dưới. Kiểm siêu dữ liệu gom những trường trống.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`valid_crate_name` kiểm ký tự đầu là chữ, còn lại chữ số, `-`, `_`, dài 2 tới 64. `missing_metadata` đi qua danh sách trường. `publish_ready` là danh sách thiếu rỗng cộng tên hợp lệ.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day29).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Publishing a Crate to Crates.io](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html)
- [Glossary song ngữ](../GLOSSARY.md)
