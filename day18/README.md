# Day 18: Traits: shared behavior

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Define behavior once as a trait, implement it per type, and write functions that accept any type with that behavior.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day18 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day18/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

A trait is a contract: `trait Label { fn label(&self) -> String; }` says what a type can do, each `impl Label for Task` says how. Default methods give shared behavior for free, trait bounds (`T: Label`) let one function serve every implementing type, and `&dyn Label` accepts mixed types behind one reference. This is how Rust does polymorphism: no inheritance tree, behavior attaches to types from the outside.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python duck typing, checked at runtime | Trait bounds, checked at compile time |
| JS interface in TypeScript, erased at runtime | Trait exists in the type system, `dyn` dispatches at runtime |
| Class inheritance shares behavior | Default trait methods share behavior |
| `__str__` convention | `Display` trait, same idea, enforced |

### Toolbox step

Tasks and notes both get labels today; Day 20's library summarizes through a trait.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: calling a trait method without the trait in scope.

```rust
// in another crate, Label is not imported
let loud = task.shout();
```

<details><summary>The fix</summary>

```rust
use day18::Label;
let loud = task.shout();
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day18 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day18 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `no method named shout`: trait methods only exist when the trait is in scope. Import the trait, not just the type.
- `the trait bound T: Label is not satisfied`: the type has no `impl Label` yet, or the bound is missing on your function.
- Implementing a foreign trait for a foreign type is refused (orphan rule): wrap one side in your own type.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Exercise 1 is one `format!`. Exercises 2 and 3 iterate over `T: Label` slices.

</details>

<details><summary>Hint tier 2: near solution</summary>

`labels_of` maps and collects. `longest_label` keeps the first longest label, ties keep the earlier one.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day18)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Định nghĩa hành vi một lần dạng trait, cài đặt cho từng kiểu, viết hàm nhận mọi kiểu có hành vi đó.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day18 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day18/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Trait là một hợp đồng: `trait Label { fn label(&self) -> String; }` nói kiểu làm được gì, mỗi `impl Label for Task` nói làm thế nào. Method mặc định cho hành vi chung miễn phí, ràng buộc trait (`T: Label`) để một hàm phục vụ mọi kiểu cài đặt, `&dyn Label` nhận nhiều kiểu lẫn nhau sau một tham chiếu. Đây là đa hình kiểu Rust: không cây kế thừa, hành vi gắn vào kiểu từ bên ngoài.

### Bước Toolbox

Việc và ghi chú hôm nay cùng có nhãn; thư viện Day 20 tóm tắt qua một trait.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day18 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day18 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `no method named shout`: method của trait chỉ tồn tại khi trait trong phạm vi. Import trait, không chỉ kiểu.
- `the trait bound T: Label is not satisfied`: kiểu chưa có `impl Label`, hoặc hàm của bạn thiếu ràng buộc.
- Cài trait lạ cho kiểu lạ bị từ chối (luật mồ côi): bọc một phía trong kiểu của bạn.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Bài 1 là một `format!`. Bài 2 và 3 duyệt slice `T: Label`.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`labels_of` map rồi gom. `longest_label` giữ nhãn dài nhất đầu tiên, hòa thì giữ nhãn trước.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day18).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Traits: Defining Shared Behavior](https://doc.rust-lang.org/book/ch10-02-traits.html)
- [Glossary song ngữ](../GLOSSARY.md)
