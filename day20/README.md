# Day 20: Milestone: a tested library

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Assemble collections, modules, traits, and generics into one library core, proven by unit, integration, and doc tests.

**Time.** About 60 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day20 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day20/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Stage 4 closes by assembling the Toolbox library: tasks own tags, a `HashMap` counts them, a `Summary` trait reports state, and three kinds of tests guard it all. Unit tests live beside the code, integration tests in `tests/` use only the public API like a real user, and doc tests run the example inside the documentation so docs can never rot. A library you can trust is a library whose tests you can read.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python `unittest` in separate files | Unit tests beside code, integration in `tests/` |
| JS doctest is a plugin | Doc tests are built into `cargo test` |
| Mock-heavy test suites | Small pure core, tests need no mocks |
| Coverage as the goal | Behavior cases: happy, boundary, edge |

### Toolbox step

Toolbox milestone 4: a tested library core with tags and summaries. Files and config come next stage.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: asserting against the wrong collection type in a test.

```rust
let titles = list.tasks_with_tag("rust");
assert_eq!(titles, vec!["write".to_string()]);
```

<details><summary>The fix</summary>

```rust
let titles = list.tasks_with_tag("rust");
assert_eq!(titles, vec!["write"]);
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day20 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day20 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `mismatched types` inside `assert_eq!`: the expected value must match the returned type exactly, `&str` is not `String`.
- Doc test fails but unit tests pass: the example in the doc comment is real code, fix it like code.
- Integration test cannot see a private helper: that is the point, test through the public API or move the case to unit tests.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Reuse the stage: `retain` for removal, iterators for filtering, integer math for percent.

</details>

<details><summary>Hint tier 2: near solution</summary>

`remove_done` counts before and after `retain`. `tasks_with_tag` filters on `tags.contains`. `completion_percent` guards the empty list first.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day20)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Ghép bộ sưu tập, module, trait và generic thành một lõi thư viện, chứng minh bằng test đơn vị, test tích hợp và doc test.

**Thời lượng.** Khoảng 60 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day20 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day20/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Chặng 4 khép lại bằng cách ghép thư viện Toolbox: việc sở hữu thẻ, `HashMap` đếm thẻ, trait `Summary` báo cáo trạng thái, ba loại test canh giữ tất cả. Test đơn vị nằm cạnh code, test tích hợp trong `tests/` chỉ dùng API công khai như người dùng thật, doc test chạy ví dụ trong tài liệu để tài liệu không bao giờ mục. Thư viện đáng tin là thư viện có test đọc được.

### Bước Toolbox

Cột mốc Toolbox 4: lõi thư viện có kiểm chứng với thẻ và tóm tắt. Tệp và cấu hình ở chặng sau.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day20 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day20 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `mismatched types` trong `assert_eq!`: giá trị kỳ vọng phải khớp đúng kiểu trả về, `&str` không phải `String`.
- Doc test đỏ mà test đơn vị xanh: ví dụ trong chú thích tài liệu là code thật, sửa như code.
- Test tích hợp không thấy hàm phụ riêng tư: đó là chủ ý, kiểm qua API công khai hoặc chuyển ca vào test đơn vị.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Dùng lại cả chặng: `retain` để xóa, iterator để lọc, số nguyên cho phần trăm.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`remove_done` đếm trước và sau `retain`. `tasks_with_tag` lọc theo `tags.contains`. `completion_percent` chặn danh sách rỗng trước.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day20).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Glossary song ngữ](../GLOSSARY.md)
