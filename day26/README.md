# Day 26: Testing strategy and CI

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Decide what to test at which level, and let CI run the same checks on every push: format, clippy, tests, structure.

**Time.** About 60 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day26 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day26/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

You have written tests for 25 days. Today is strategy: unit tests for pure logic, integration tests for the public API, doc tests for examples users copy. CI is not magic, it is the same commands you run locally, executed on Linux, macOS, and Windows for every push so a green badge means something. This repo runs `cargo fmt --check`, clippy with warnings as errors, the full workspace test suite, and a lesson structure check. One local command, `python3 scripts/verify.py`, runs exactly that list before you push.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| pytest / Jest locally, hope in CI | Same commands locally and in CI, one verify script |
| Snapshot tests for everything | Behavior tests first: inputs, outputs, error paths |
| Coverage percentage as the goal | Cover the risky paths: parsing, errors, boundaries |
| Works on my machine | CI matrix: Linux, macOS, Windows on every push |

### Toolbox step

The Toolbox gets its safety net documented: what is unit, integration, and doc tested, and the CI gate every change must pass.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: a test that passes because it asserts nothing.

```rust
#[test]
fn add_works() {
    let tasks = add_task(&mut Vec::new(), "write");
}
```

<details><summary>The fix</summary>

```rust
#[test]
fn add_works() {
    let mut tasks = Vec::new();
    assert_eq!(add_task(&mut tasks, "write").unwrap(), "added: write");
    assert_eq!(tasks.len(), 1);
}
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day26 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day26 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- Test passes but proves nothing: every test needs an `assert` on the result or the state change.
- `#[ignore]` left on finished exercises: CI stays green while the exercise is never checked, remove it when done.
- CI red, local green: usually formatting or a platform path difference, run `python3 scripts/verify.py` before pushing.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Classify by path first: `tests/` means integration, doc examples live in comments, the rest is unit.

</details>

<details><summary>Hint tier 2: near solution</summary>

`classify_test` checks `starts_with("tests/")`, then `contains("///")`. `ci_summary` is one `format!` with a pass rate. `is_flaky` compares failures to runs with integer math, no floats needed.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day26)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Quyết định kiểm thử cái gì ở tầng nào, để CI chạy cùng bộ kiểm tra ở mỗi lần đẩy: định dạng, clippy, test, cấu trúc.

**Thời lượng.** Khoảng 60 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day26 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day26/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Bạn đã viết test suốt 25 ngày. Hôm nay là chiến lược: unit test cho logic thuần, integration test cho API công khai, doc test cho ví dụ người dùng sao chép. CI không phải phép màu, nó là cùng các lệnh bạn chạy tại máy, chạy trên Linux, macOS và Windows ở mỗi lần đẩy để huy hiệu xanh có ý nghĩa. Repo này chạy `cargo fmt --check`, clippy coi cảnh báo là lỗi, toàn bộ test của workspace và kiểm cấu trúc bài học. Một lệnh tại máy, `python3 scripts/verify.py`, chạy đúng danh sách đó trước khi bạn đẩy.

### Bước Toolbox

Toolbox có lưới an toàn được ghi rõ: phần nào unit, integration, doc test, và cổng CI mọi thay đổi phải qua.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day26 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day26 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- Test xanh nhưng không chứng minh gì: mỗi test cần một `assert` trên kết quả hoặc thay đổi trạng thái.
- `#[ignore]` còn sót trên bài đã xong: CI xanh trong khi bài không bao giờ được kiểm, xong là gỡ.
- CI đỏ, máy nhà xanh: thường là định dạng hoặc khác biệt đường dẫn theo hệ điều hành, chạy `python3 scripts/verify.py` trước khi đẩy.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Phân loại theo đường dẫn trước: `tests/` là integration, ví dụ doc nằm trong chú thích, còn lại là unit.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`classify_test` kiểm `starts_with("tests/")`, rồi `contains("///")`. `ci_summary` là một `format!` kèm tỉ lệ đạt. `is_flaky` so số lần lỗi với số lần chạy bằng số nguyên, không cần số thực.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day26).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Writing Automated Tests](https://doc.rust-lang.org/book/ch11-00-testing.html)
- [Glossary song ngữ](../GLOSSARY.md)
