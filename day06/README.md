# Day 6: Ownership: move, copy, clone

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Understand the one idea that makes Rust Rust: every value has exactly one owner.

**Time.** About 45 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day06 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day06/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Assigning a `String` moves it: the old variable can no longer be used. Numbers and booleans are `Copy`, so they duplicate silently. `.clone()` makes an explicit deep copy when you truly need two owners. The compiler error `borrow of moved value` is this rule speaking.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| `b = a` shares one list, mutations leak | `let b = a;` moves a `String`, `a` is gone |
| Garbage collector frees memory later | Owner goes out of scope, memory freed now, deterministically |
| Copying is implicit and invisible | `clone()` is explicit, you see the cost in code |

### Toolbox step

Toolbox step: text commands that take ownership and hand back a new string.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: borrow of moved value.

```rust
let a = String::from("rust");
let b = a;
println!("{a}");
```

<details><summary>The fix</summary>

```rust
let a = String::from("rust");
let b = a.clone();
println!("{a} {b}");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day06 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day06 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- borrow of moved value: the value has a new owner; clone before moving or borrow.
- use of moved value in a loop: clone inside the loop or iterate by reference.
- cannot move out of borrowed content: you cannot take ownership through `&`.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

If the compiler says a value was moved, clone before the move or reorder.

</details>

<details><summary>Hint tier 2: near solution</summary>

Exercise 2: compute the uppercase copy first, then return the original with it.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day06)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Hiểu ý tưởng làm nên Rust: mỗi giá trị có đúng một chủ sở hữu.

**Thời lượng.** Khoảng 45 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day06 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day06/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Gán một `String` là chuyển quyền sở hữu: biến cũ không dùng được nữa. Số và boolean thuộc loại `Copy` nên nhân bản lặng lẽ. `.clone()` tạo bản sao sâu rõ ràng khi thật sự cần hai chủ. Lỗi `borrow of moved value` chính là luật này lên tiếng.

### Bước Toolbox

Bước Toolbox: lệnh xử lý chữ nhận quyền sở hữu và trả về chuỗi mới.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day06 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day06 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- borrow of moved value: giá trị đã có chủ mới; clone trước khi move hoặc mượn.
- dùng giá trị đã move trong vòng lặp: clone trong vòng lặp hoặc lặp theo tham chiếu.
- không lấy quyền sở hữu qua `&`: muốn sở hữu phải clone.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Trình biên dịch báo giá trị đã bị move thì clone trước khi move hoặc đổi thứ tự.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Bài 2: tính bản viết hoa trước, rồi trả bản gốc kèm theo.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day06).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [What Is Ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)
- [Glossary song ngữ](../GLOSSARY.md)
