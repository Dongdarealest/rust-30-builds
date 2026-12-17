# Day 7: Borrowing and references

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Use values without taking them: shared borrows to read, one mutable borrow to change.

**Time.** About 45 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day07 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day07/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

`&String` borrows for reading; many readers may coexist. `&mut String` borrows for writing; only one may exist at a time, and no readers during it. That single rule prevents data races at compile time. Most functions should borrow, not take ownership.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Passing a list shares it, anyone can mutate | `&Vec` reads, `&mut Vec` writes, compiler enforces |
| Aliasing bugs found in production | Aliasing plus mutation is a compile error |
| Defensive copies everywhere | Borrow by default, clone only with a reason |

### Toolbox step

Toolbox step: commands that inspect and edit text in place, no needless copies.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: mutable borrow while reading.

```rust
let r = &text;
text.push_str("!");
println!("{r}");
```

<details><summary>The fix</summary>

```rust
text.push_str("!");
let r = &text;
println!("{r}");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day07 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day07 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- cannot borrow as mutable because also borrowed as immutable: end the read borrow first.
- cannot borrow as mutable more than once: one writer at a time.
- missing `&` or `&mut` at the call site: match the function signature.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Reading needs `&`, changing needs `&mut`. Check which one each exercise asks for.

</details>

<details><summary>Hint tier 2: near solution</summary>

To change a borrowed number, dereference: `*value += amount;`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day07)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Dùng giá trị mà không lấy mất: mượn đọc nhiều nơi, mượn sửa chỉ một nơi.

**Thời lượng.** Khoảng 45 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day07 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day07/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

`&String` mượn để đọc; nhiều người đọc cùng lúc được. `&mut String` mượn để sửa; chỉ một tồn tại tại một thời điểm và không ai đọc trong lúc đó. Một luật này chặn data race ngay lúc biên dịch. Hầu hết hàm nên mượn, không lấy quyền sở hữu.

### Bước Toolbox

Bước Toolbox: lệnh xem và sửa chữ tại chỗ, không sao chép thừa.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day07 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day07 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- không mượn sửa khi đang mượn đọc: kết thúc borrow đọc trước.
- không mượn sửa hai lần: mỗi lúc một người sửa.
- thiếu `&` hoặc `&mut` chỗ gọi: khớp với chữ ký hàm.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Đọc cần `&`, sửa cần `&mut`. Xem từng bài tập đòi loại nào.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

Sửa số đang mượn thì giải tham chiếu: `*value += amount;`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day07).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [References and Borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)
- [Glossary song ngữ](../GLOSSARY.md)
