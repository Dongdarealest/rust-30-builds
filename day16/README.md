# Day 16: Vec, HashMap, and iterators

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to roadmap](../README.md)

## English

**Goal.** Count, group, and transform data with `Vec`, `HashMap`, and iterator chains instead of manual loops.

**Time.** About 50 minutes, reading plus exercises. Estimate, your pace may differ.

**One command for today:**

```bash
cargo test -p day16 -- --ignored
```

It fails at first because exercises are `todo!()`. Implement them in
`day16/src/lib.rs`, remove each `#[ignore]` as you finish, and run the
same command until it is green. That green run is the day complete.

### The idea

Collections are where real programs keep their data. `Vec<T>` is the growable list, `HashMap<K, V>` is the dictionary, and iterators turn loops into pipelines: `iter().filter(...).map(...).collect()`. The entry API, `map.entry(key).or_insert(0)`, is the idiomatic counter: one lookup, no double borrow. One warning that saves hours: `HashMap` iteration order is not insertion order, so anything user-facing gets sorted before it is shown.

### Coming from Python or JavaScript

| You know | Rust way |
|---|---|
| Python `dict`, JS `Map` or object | `HashMap<K, V>`, keys own their data |
| `collections.Counter(words)` | `entry(word).or_insert(0)` then `+= 1` |
| List comprehension `[x*2 for x in xs]` | `xs.iter().map(|x| x * 2).collect()` |
| Dict keeps insertion order | `HashMap` order is unspecified, sort for display |

### Toolbox step

The Toolbox gains tag counting: Day 20's library reports which tags a task list uses most.

### Fix the compiler

Rustlings style: this snippet does not compile. Find why before opening
the fix. Error family: holding a reference into a map while inserting into it.

```rust
let count = counts.get("rust").unwrap();
counts.insert("cargo".to_string(), 1);
println!("{count}");
```

<details><summary>The fix</summary>

```rust
let count = *counts.get("rust").unwrap_or(&0);
counts.insert("cargo".to_string(), 1);
println!("{count}");
```

</details>

### Grading criteria

- All three exercise tests pass with `cargo test -p day16 -- --ignored`.
- Each exercise has at least three test cases: happy path, boundary, edge.
- `cargo clippy -p day16 --all-targets -- -D warnings` is clean.
- You can explain the day's idea in one sentence without looking.

### Stuck here? Common errors

- `cannot borrow counts as mutable because it is also borrowed as immutable`: copy the small value out first, then insert.
- Tests comparing `HashMap` values pass in any order, but comparing collected keys does not: sort keys before asserting.
- `entry` needs an owned key: `entry(word.to_string())`, not `entry(word)`, when the map owns `String` keys.

More errors decoded in [Decode the Rust Error](../docs/decode-the-rust-error.md).
Still stuck? Ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
with the day label, or open an issue with the "I am stuck" template.

### Two hint tiers

<details><summary>Hint tier 1: direction</summary>

Every exercise is one entry-API loop or one iterator chain over the examples above.

</details>

<details><summary>Hint tier 2: near solution</summary>

`frequencies` lowercases then counts with `entry`. `most_common` scans the counts, ties go to the alphabetically first word. `group_by_length` pushes into `entry(len).or_default()`.

Still stuck after both hints? The full solution lives on the
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day16)
branch. Read it, close it, then write the code yourself.

</details>

---

## Tiếng Việt

**Mục tiêu.** Đếm, gom nhóm và biến đổi dữ liệu bằng `Vec`, `HashMap` và chuỗi iterator thay cho vòng lặp thủ công.

**Thời lượng.** Khoảng 50 phút gồm đọc và làm bài. Đây là ước lượng, nhịp của bạn có thể khác.

**Một lệnh cho hôm nay:**

```bash
cargo test -p day16 -- --ignored
```

Lúc đầu lệnh báo lỗi vì bài tập đang là `todo!()`. Viết code trong
`day16/src/lib.rs`, gỡ từng `#[ignore]` khi xong, chạy lại cùng lệnh
tới khi xanh. Chạy xanh là hoàn thành ngày.

### Ý chính

Bộ sưu tập là nơi chương trình thật giữ dữ liệu. `Vec<T>` là danh sách giãn nở, `HashMap<K, V>` là từ điển, iterator biến vòng lặp thành đường ống: `iter().filter(...).map(...).collect()`. API entry, `map.entry(key).or_insert(0)`, là cách đếm đúng chất Rust: một lần tra, không mượn hai lần. Một cảnh báo tiết kiệm hàng giờ: thứ tự duyệt `HashMap` không phải thứ tự chèn, nên mọi thứ hiển thị cho người dùng đều sắp xếp trước khi đưa ra.

### Bước Toolbox

Toolbox có thêm đếm thẻ: thư viện Day 20 báo cáo thẻ nào được dùng nhiều nhất trong danh sách việc.

### Tiêu chí chấm

- Cả ba bài tập xanh với `cargo test -p day16 -- --ignored`.
- Mỗi bài tập ít nhất ba ca kiểm: đường đúng, biên, trường hợp mép.
- `cargo clippy -p day16 --all-targets -- -D warnings` sạch.
- Bạn giải thích được ý chính của ngày trong một câu không cần nhìn lại.

### Kẹt ở đây? Lỗi thường gặp

- `cannot borrow counts as mutable because it is also borrowed as immutable`: sao chép giá trị nhỏ ra trước, rồi mới chèn.
- Test so sánh giá trị `HashMap` đúng mọi thứ tự, nhưng so sánh khóa đã gom thì không: sắp xếp khóa trước khi khẳng định.
- `entry` cần khóa sở hữu: `entry(word.to_string())`, không phải `entry(word)`, khi map sở hữu khóa `String`.

Thêm lỗi đã giải mã ở [Decode the Rust Error](../docs/decode-the-rust-error.md).
Vẫn kẹt? Hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions)
kèm nhãn ngày, hoặc mở issue mẫu "Tôi đang kẹt".

### Gợi ý hai tầng

<details><summary>Tầng 1: hướng đi</summary>

Mỗi bài tập là một vòng lặp entry hoặc một chuỗi iterator dựa trên ví dụ phía trên.

</details>

<details><summary>Tầng 2: gần đáp án</summary>

`frequencies` hạ chữ thường rồi đếm bằng `entry`. `most_common` quét bảng đếm, hòa thì lấy từ đứng trước theo bảng chữ cái. `group_by_length` đẩy vào `entry(len).or_default()`.

Vẫn kẹt sau hai tầng? Đáp án đầy đủ ở nhánh
[`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions/day16).
Đọc xong đóng lại, tự viết lại bằng tay.

</details>

### Read more / Đọc thêm

- The Rust Book: [Common Collections](https://doc.rust-lang.org/book/ch08-00-common-collections.html)
- [Glossary song ngữ](../GLOSSARY.md)
