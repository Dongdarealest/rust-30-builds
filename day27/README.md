# Day 27: Documentation and examples

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Write docs users actually read: a one-line summary, a runnable example, and a README that answers install, use, and help in one screen.

**Time.** About 60 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day27 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day27/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Documentation is part of the product, and in Rust it is tested: doc examples compile and run under `cargo test`, so an example that rots turns CI red. The shape that works is small: first line says what it does, one example shows it, errors and edge cases get one sentence each. The same shape scales to the README: what it is, install in one command, use in three lines, where to get help. Today you build the little text helpers behind that shape.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python docstrings, examples rot quietly | Doc tests: examples compile and run in CI |
| JS README with badges, no usage | Install, use, help: three answers, one screen |
| Long prose before the example | Summary line, example, then details |
| Docs written after release | Docs in the same commit as the code |

### Toolbox step

The Toolbox README takes final shape: summary, install, three usage lines, help pointer. Day 30 ships it.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: a doc example that does not compile.

```rust
/// ```
/// let total = add(2, 3);
/// assert_eq!(total, 6);
/// ```
```

<details><summary>The fix</summary>

```rust
/// ```
/// use day27::add;
/// assert_eq!(add(2, 3), 5);
/// ```
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day27 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day27 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- Doc test fails with `cannot find function`: examples need the full `use` path, they compile as separate crates.
- Example asserts a wrong value: doc tests run, so the example must be true, fix the number or the code.
- README link rots: this repo checks markdown links in CI, rename a file and update its links in the same commit.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Summary is the first non-empty line. Slug is lowercase with spaces and punctuation collapsed to single dashes.

</details>

<details><summary>Hint tier 2: near solution</summary>

`doc_summary` uses `lines().find(|l| !l.trim().is_empty())`. `heading_slug` maps chars: alphanumeric stays lowercase, everything else becomes `-`, then collapse repeats and trim dashes. `missing_sections` filters the required list by `contains`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day27)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Viết tài liệu người dùng thật sự đọc: một dòng tóm tắt, một ví dụ chạy được, README trả lời cài đặt, cách dùng, trợ giúp trong một màn hình.

**Thời lượng.** Khoảng 60 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day27 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day27/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Tài liệu là một phần của sản phẩm, và trong Rust nó được kiểm thử: ví dụ trong doc biên dịch và chạy dưới `cargo test`, ví dụ mục nát là CI đỏ. Hình dạng hiệu quả thì nhỏ: dòng đầu nói nó làm gì, một ví dụ cho thấy, lỗi và trường hợp mép mỗi thứ một câu. Cùng hình dạng đó mở rộng thành README: nó là gì, cài một lệnh, dùng ba dòng, hỏi ở đâu. Hôm nay bạn dựng các hàm văn bản nhỏ phía sau hình dạng đó.

### Bước Toolbox

README của Toolbox thành hình cuối: tóm tắt, cài đặt, ba dòng cách dùng, chỉ chỗ trợ giúp. Day 30 phát hành nó.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day27 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day27 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- Doc test lỗi `cannot find function`: ví dụ cần đường `use` đầy đủ, chúng biên dịch như crate riêng.
- Ví dụ khẳng định sai giá trị: doc test có chạy nên ví dụ phải đúng, sửa số hoặc sửa code.
- Link README mục nát: repo này kiểm link markdown trong CI, đổi tên tệp thì cập nhật link trong cùng commit.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Tóm tắt là dòng không trống đầu tiên. Slug là chữ thường, khoảng trắng và dấu câu gom thành một gạch nối.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`doc_summary` dùng `lines().find(|l| !l.trim().is_empty())`. `heading_slug` ánh xạ ký tự: chữ và số giữ dạng thường, còn lại thành `-`, rồi gom gạch lặp và cắt gạch hai đầu. `missing_sections` lọc danh sách bắt buộc bằng `contains`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day27).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Documentation Comments](https://doc.rust-lang.org/book/ch14-02-publishing-to-crates-io.html)
- [Glossary song ngữ](../GLOSSARY.md)
