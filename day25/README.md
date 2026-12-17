# Day 25: Milestone: the Toolbox takes shape

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Assemble files, config, friendly errors, and CLI manners into one working Toolbox core you can drive end to end.

**Time.** About 55 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day25 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day25/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Stage 5 closes by wiring the week together: tasks load from the config file path, commands dispatch through one `run` function, mistakes come back as friendly errors with exit codes, and saving happens after every change. The core stays pure and testable, `run` takes arguments and a task list and returns text, so the whole tool is proven by tests before any `main` prints a word. This is the shape every real CLI keeps: thin shell, tested core.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python script with globals | Pure core, `run` returns text, shell only prints |
| JS CLI wired to `process.argv` | Arguments in, `Result` out, testable without a terminal |
| Save on exit and hope | Save after every change, a crash loses nothing |
| Features first, errors later | Friendly errors and exit codes are part of the feature |

### Toolbox step

Toolbox milestone 5: add, list, and done over a real file, configured, with manners. Release work is next stage.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: mutating a list while iterating over it.

```rust
for task in &mut tasks {
    if task.done {
        tasks.retain(|t| !t.done);
    }
}
```

<details><summary>The fix</summary>

```rust
tasks.retain(|task| !task.done);
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day25 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day25 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `cannot borrow tasks as mutable because it is also borrowed as immutable`: finish reading before you mutate, or collect what you need first.
- Task numbers off by one: users count from 1, vectors from 0, convert once at the boundary.
- Done on a missing number panics: check the range and return a friendly error naming the number.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Dispatch on the command word. Each command is a small function over the task list returning text or an error.

</details>

<details><summary>Hint tier 2: near solution</summary>

`add_task` trims and rejects empty titles. `list_tasks` numbers from 1 with `[x]` and `[ ]`, empty list says so. `complete_task` converts the 1-based number, checks range, marks done, names the task.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day25)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Ghép tệp, cấu hình, lỗi thân thiện và phép lịch sự CLI thành một lõi Toolbox chạy được trọn vẹn từ đầu tới cuối.

**Thời lượng.** Khoảng 55 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day25 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day25/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Chặng 5 khép lại bằng cách nối cả tuần lại: việc nạp từ đường dẫn trong cấu hình, lệnh đi qua một hàm `run` duy nhất, sai sót quay về dạng lỗi thân thiện kèm mã thoát, lưu sau mỗi thay đổi. Lõi giữ thuần và kiểm thử được, `run` nhận tham số và danh sách việc rồi trả văn bản, nên toàn bộ công cụ được chứng minh bằng test trước khi bất cứ `main` nào in một chữ. Đây là hình dạng mọi CLI thật giữ: vỏ mỏng, lõi có kiểm chứng.

### Bước Toolbox

Cột mốc Toolbox 5: add, list, done trên tệp thật, có cấu hình, có phép lịch sự. Việc phát hành ở chặng sau.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day25 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day25 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `cannot borrow tasks as mutable because it is also borrowed as immutable`: đọc xong rồi mới sửa, hoặc thu thập thứ cần trước.
- Số việc lệch một: người dùng đếm từ 1, vector đếm từ 0, chuyển đổi một lần ở biên.
- Done số không tồn tại gây panic: kiểm khoảng và trả lỗi thân thiện nêu rõ con số.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Điều phối theo từ lệnh. Mỗi lệnh là một hàm nhỏ trên danh sách việc, trả văn bản hoặc lỗi.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`add_task` trim và từ chối tiêu đề rỗng. `list_tasks` đánh số từ 1 với `[x]` và `[ ]`, danh sách rỗng nói rõ. `complete_task` chuyển số đếm từ 1, kiểm khoảng, đánh dấu xong, nêu tên việc.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day25).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [An I/O Project: Building a Command Line Program](https://doc.rust-lang.org/book/ch12-01-accepting-command-line-arguments.html)
- [Glossary song ngữ](../GLOSSARY.md)
