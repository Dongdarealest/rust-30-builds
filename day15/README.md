# Day 15: Milestone: a task manager core

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Combine structs, methods, enums, and `Result` into a task manager core the Toolbox CLI can drive.

**Time.** About 60 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day15 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day15/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Stage 3 closes by wiring it together: a `TaskList` owns many `Task` values, methods add and complete them, priority is an enum, and every failure returns a `Result` with a message a user can act on. This core is what the file and CLI stages will persist and expose.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| List of dicts, shape by convention | `TaskList` of `Task`, shape by type |
| Missing task raises `KeyError` | Missing task returns `Err` with the title |
| State scattered across globals | One owner, methods guard the invariants |

### Toolbox step

Toolbox milestone 3: a working task manager core, add, complete, list, count. Files and flags come next stage.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: borrowing a task while mutating the list that owns it.

```rust
let first = &list.tasks[0];
list.add("second", Priority::Low);
println!("{}", first.title);
```

<details><summary>The fix</summary>

```rust
let first = list.tasks[0].title.clone();
list.add("second", Priority::Low);
println!("{first}");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day15 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day15 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `cannot borrow list as mutable because it is also borrowed as immutable`: finish the read, or clone the small piece you need.
- Completing a missing title must be `Err`, not a panic: search first, then mutate.
- Counting with a loop that borrows and pushes: count first, mutate after.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Reuse the stage: enum priority, method receivers, `Result` for missing titles.

</details>

<details><summary>Hint tier 2: near solution</summary>

`remove` finds the position, then `Vec::remove`. `count_done` filters and counts. `titles_with` collects borrowed titles.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day15)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Gộp struct, method, enum và `Result` thành lõi quản lí việc mà CLI Toolbox điều khiển được.

**Thời lượng.** Khoảng 60 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day15 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day15/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Chặng 3 khép lại bằng cách nối mọi thứ: `TaskList` sở hữu nhiều `Task`, method thêm và hoàn thành, ưu tiên là enum, mọi thất bại trả `Result` kèm thông báo người dùng hành động được. Lõi này là thứ các chặng tệp và CLI sẽ lưu trữ và phơi ra.

### Bước Toolbox

Cột mốc Toolbox 3: lõi quản lí việc chạy được, thêm, hoàn thành, liệt kê, đếm. Tệp và cờ lệnh ở chặng sau.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day15 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day15 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `cannot borrow list as mutable because it is also borrowed as immutable`: đọc xong trước, hoặc clone mảnh nhỏ bạn cần.
- Hoàn thành tiêu đề không tồn tại phải là `Err`, không hoảng loạn: tìm trước, sửa sau.
- Đếm bằng vòng lặp vừa mượn vừa đẩy: đếm trước, sửa sau.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Dùng lại cả chặng: ưu tiên enum, phần nhận của method, `Result` cho tiêu đề không tồn tại.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`remove` tìm vị trí rồi `Vec::remove`. `count_done` lọc rồi đếm. `titles_with` gom các tiêu đề mượn.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day15).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [An Example Program Using Structs](https://doc.rust-lang.org/book/ch05-02-example-structs.html)
- [Glossary song ngữ](../GLOSSARY.md)
