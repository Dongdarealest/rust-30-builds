# Day 19: Generics without pain

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Write one function and one container that work for many types, with bounds stating exactly what you need.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day19 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day19/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Generics are templates the compiler stamps out per type: `fn largest<T: PartialOrd + Copy>` works for `i32`, `f64`, and `char` with zero runtime cost. The bound is the contract, it lists the abilities the function actually uses, nothing more. `Vec<T>`, `Option<T>`, and `HashMap<K, V>` from Day 16 are all generic types; today you write your own `Stack<T>`.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python: any type, errors at runtime | Bounds checked at compile time |
| TypeScript generics, erased at runtime | Monomorphized: real code per type, no boxing |
| Copy-paste per type | One definition, compiler stamps each use |
| `Comparable` interface | `PartialOrd` bound on the parameter |

### Toolbox step

A generic `Stack<T>` joins the Toolbox today, ready for undo history in the CLI stage.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: comparing values of a generic type with no bound.

```rust
fn largest<T>(values: &[T]) -> Option<T> {
    values.iter().copied().max() // T might not be ordered
}
```

<details><summary>The fix</summary>

```rust
fn largest<T: PartialOrd + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().max_by(|a, b| a.partial_cmp(b).unwrap())
}
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day19 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day19 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `binary operation < cannot be applied to type T`: add the bound that grants comparison, `T: PartialOrd`.
- `cannot move out of borrowed content`: generic values are not `Copy` unless bounded; borrow, clone, or add `T: Clone`.
- Type inference stuck, `type annotations needed`: name the type once, `Stack::<i32>::new()`, and inference flows from there.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Each exercise needs at most one bound. If you are adding three, re-read the signature.

</details>

<details><summary>Hint tier 2: near solution</summary>

`swap` returns the pair reversed. `pop` delegates to `Vec::pop`. `count_matching` filters by equality.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day19)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Viết một hàm và một hộp chứa dùng cho nhiều kiểu, ràng buộc nói rõ bạn cần gì.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day19 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day19/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Generic là khuôn mẫu trình biên dịch đóng dấu cho từng kiểu: `fn largest<T: PartialOrd + Copy>` dùng cho `i32`, `f64` và `char` với chi phí chạy bằng không. Ràng buộc là hợp đồng, liệt kê đúng khả năng hàm thật sự dùng, không hơn. `Vec<T>`, `Option<T>` và `HashMap<K, V>` của Day 16 đều là kiểu generic; hôm nay bạn tự viết `Stack<T>`.

### Bước Toolbox

Một `Stack<T>` generic vào Toolbox hôm nay, sẵn sàng cho lịch sử hoàn tác ở chặng CLI.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day19 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day19 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `binary operation < cannot be applied to type T`: thêm ràng buộc cho phép so sánh, `T: PartialOrd`.
- `cannot move out of borrowed content`: giá trị generic không tự `Copy` trừ khi có ràng buộc; mượn, clone, hoặc thêm `T: Clone`.
- Suy luận kiểu kẹt, `type annotations needed`: gọi tên kiểu một lần, `Stack::<i32>::new()`, suy luận chảy từ đó.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Mỗi bài tập cần tối đa một ràng buộc. Nếu bạn thêm tới ba, đọc lại chữ ký hàm.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`swap` trả cặp đảo ngược. `pop` ủy quyền cho `Vec::pop`. `count_matching` lọc theo bằng nhau.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day19).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Generic Data Types](https://doc.rust-lang.org/book/ch10-01-syntax.html)
- [Glossary song ngữ](../GLOSSARY.md)
