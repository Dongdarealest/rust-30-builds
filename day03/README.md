# Day 3: Numbers, tuples, arrays, and slices

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Know Rust's number types, group values in tuples, and read arrays through slices.

**Time.** About 45 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day03 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day03/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Rust numbers carry their size: `i32`, `u64`, `f64`. Mixing them needs an explicit cast with `as`. A tuple groups mixed types, an array `[i32; 4]` has a fixed length, and a slice `&[i32]` borrows a view of any length. Slices are how one function accepts arrays and vectors alike.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| One `int`, one `float`, silent promotion | `i32`, `u64`, `f64`, casts are explicit with `as` |
| Lists grow and shrink freely | Arrays are fixed, `Vec` grows, slices borrow either |
| `len(xs)`, `sum(xs)` builtins | `xs.len()`, `xs.iter().sum()` methods |

### Toolbox step

Toolbox step: reading statistics, min, max, and average for sensor-style input.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: integer divided by usize.

```rust
let avg = sum / values.len();
```

<details><summary>The fix</summary>

```rust
let avg = sum as f64 / values.len() as f64;
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day03 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day03 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- the trait bound is not satisfied when summing: annotate the sum type, for example `let sum: i64`.
- index out of bounds: prefer `first()`, `last()`, `get()` over direct indexing.
- cannot divide integer by float: cast explicitly with `as f64`.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Slices borrow; iterate with `for &value in values`.

</details>

<details><summary>Hint tier 2: near solution</summary>

`first()` and `last()` return `Option`; match both at once with a tuple pattern.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day03)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Nắm các kiểu số của Rust, gom giá trị bằng tuple và đọc mảng qua slice.

**Thời lượng.** Khoảng 45 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day03 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day03/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Số trong Rust mang kích thước: `i32`, `u64`, `f64`. Trộn kiểu phải ép rõ ràng bằng `as`. Tuple gom nhiều kiểu, mảng `[i32; 4]` dài cố định, còn slice `&[i32]` mượn một góc nhìn dài bất kỳ. Nhờ slice, một hàm nhận được cả mảng lẫn vector.

### Bước Toolbox

Bước Toolbox: thống kê số đo, nhỏ nhất, lớn nhất và trung bình cho dữ liệu kiểu cảm biến.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day03 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day03 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- lỗi trait khi cộng tổng: ghi rõ kiểu tổng, ví dụ `let sum: i64`.
- chỉ số ngoài phạm vi: ưu tiên `first()`, `last()`, `get()` hơn truy cập thẳng.
- không chia số nguyên cho số thực: ép kiểu rõ bằng `as f64`.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Slice là mượn; lặp bằng `for &value in values`.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`first()` và `last()` trả `Option`; khớp cả hai bằng mẫu tuple.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day03).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)
- [Glossary song ngữ](../GLOSSARY.md)
