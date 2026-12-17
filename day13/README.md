# Day 13: Enums and pattern matching

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Model priority and status as enums, and handle every variant with exhaustive `match`.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day13 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day13/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

An enum is a type with a fixed set of variants, and `match` must handle every one. Priority stops being a bare number anyone can set to 99 and becomes `Low`, `Medium`, or `High`. Add a variant later and the compiler points at every place that must change.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Priority as `1`, `2`, `3`, or accidentally `99` | `Priority::High`, invalid values cannot exist |
| `if/elif` chain, a missing case slips through | `match` is exhaustive, a missing case does not compile |
| String status, typos are new states | Enum status, typos are compile errors |

### Toolbox step

Toolbox tasks get typed priority and status. The CLI prints labels from `match`, never raw numbers.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: non-exhaustive match.

```rust
let label = match priority {
    Priority::High => "high",
    Priority::Medium => "medium",
};
```

<details><summary>The fix</summary>

```rust
let label = match priority {
    Priority::High => "high",
    Priority::Medium => "medium",
    Priority::Low => "low",
};
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day13 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day13 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `non-exhaustive patterns`: a variant is missing in the match, add it or a deliberate `_` arm.
- Comparing enums with `==`: derive `PartialEq`, and `Copy` makes small enums easy to pass around.
- Matching on a reference gives `&Priority`: match on `*priority` when the enum is `Copy`.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Every exercise is one `match` over three variants. No `_` arm needed.

</details>

<details><summary>Hint tier 2: near solution</summary>

Weights: High 3, Medium 2, Low 1. Advance moves Open to Doing to Done, and Done stays Done.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day13)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Mô hình hóa ưu tiên và trạng thái bằng enum, xử lí mọi biến thể bằng `match` đầy đủ.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day13 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day13/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Enum là kiểu có tập biến thể cố định, và `match` phải xử lí đủ mọi biến thể. Ưu tiên thôi là con số trần ai cũng đặt thành 99, trở thành `Low`, `Medium` hoặc `High`. Thêm biến thể sau này, trình biên dịch chỉ đúng mọi chỗ phải sửa.

### Bước Toolbox

Task của Toolbox có ưu tiên và trạng thái có kiểu. CLI in nhãn từ `match`, không in số trần.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day13 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day13 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `non-exhaustive patterns`: match thiếu một biến thể, thêm vào hoặc thêm nhánh `_` có chủ ý.
- So sánh enum bằng `==`: derive `PartialEq`, thêm `Copy` để enum nhỏ truyền đi dễ dàng.
- Match trên tham chiếu cho `&Priority`: match trên `*priority` khi enum là `Copy`.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Mỗi bài là một `match` trên ba biến thể. Không cần nhánh `_`.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Trọng số: High 3, Medium 2, Low 1. Advance đi Open sang Doing sang Done, Done giữ nguyên Done.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day13).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Defining an Enum](https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html)
- [Glossary song ngữ](../GLOSSARY.md)
