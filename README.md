<p align="center">
  <img src="assets/banner.png" alt="30 Builds: Build 1 real Rust CLI in 30 days. Tested by Cargo." width="100%">
</p>

<p align="center">
  <a href="https://github.com/Dongdarealest/rust-30-builds/actions/workflows/ci.yml"><img src="https://github.com/Dongdarealest/rust-30-builds/actions/workflows/ci.yml/badge.svg" alt="CI"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-DE5D2A.svg" alt="License: MIT"></a>
  <a href="https://github.com/codespaces/new?hide_repo_select=true&ref=main&repo=Dongdarealest/rust-30-builds"><img src="https://github.com/codespaces/badge.svg" alt="Open in GitHub Codespaces"></a>
</p>

# 30 Builds

**Build 1 real Rust CLI in 30 days. Tested by Cargo.**

A 30 days of Rust course for people who already know Python or JavaScript.
Every day you build one runnable thing, Cargo tests grade it, and the pieces
accumulate into a real command line tool: the Toolbox.

[English](#english) · [Tiếng Việt](#tiếng-việt)

## English

### Start here, 5 minutes

1. New here? Read [Day 0](day00/README.md): install Rust, verify, first run.
2. Or skip installing: click the Codespaces badge above, everything is ready.
3. Clone and run Day 1:

```bash
git clone https://github.com/Dongdarealest/rust-30-builds.git
cd rust-30-builds
cargo test -p day01 -- --ignored
```

Red at first is correct: exercises start as `todo!()`. Implement them in
`day01/src/lib.rs`, remove each `#[ignore]`, rerun the same command.
Green means the day is done. One command per day, every day.

## The 30 days at a glance

| Day | You build | Time | Status |
|---|---|---|---|
| [Day 1: Hello, Cargo: variables and types](day01/README.md) | greet command | ~35 min | 🟧 Open since 2026-12-17 |
| [Day 2: Functions, expressions, and control flow](day02/README.md) | temperature converter | ~40 min | 🟧 Open since 2026-12-17 |
| [Day 3: Numbers, tuples, arrays, and slices](day03/README.md) | reading statistics | ~45 min | 🟧 Open since 2026-12-17 |
| [Day 4: Command line input and parsing](day04/README.md) | argument parser | ~40 min | 🟧 Open since 2026-12-17 |
| [Day 5: Milestone: a working CLI calculator](day05/README.md) | CLI calculator | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 6: Ownership: move, copy, clone](day06/README.md) | text transforms | ~45 min | 🟧 Open since 2026-12-17 |
| [Day 7: Borrowing and references](day07/README.md) | in-place editing | ~45 min | 🟧 Open since 2026-12-17 |
| [Day 8: String, &str, and slices of text](day08/README.md) | slugify command | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 9: Lifetimes without fear](day09/README.md) | zero-copy pickers | ~45 min | 🟧 Open since 2026-12-17 |
| [Day 10: Milestone: the text Toolbox](day10/README.md) | text Toolbox commands | ~55 min | 🟧 Open since 2026-12-17 |
| [Day 11: Structs: your own types](day11/README.md) | your own types | ~45 min | 🟧 Open since 2026-12-17 |
| [Day 12: Methods and associated functions](day12/README.md) | methods and associated functions | ~45 min | 🟧 Open since 2026-12-17 |
| [Day 13: Enums and pattern matching](day13/README.md) | enums and pattern matching | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 14: Option and Result in depth](day14/README.md) | option and result in depth | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 15: Milestone: a task manager core](day15/README.md) | a task manager core | ~60 min | 🟧 Open since 2026-12-17 |
| [Day 16: Vec, HashMap, and iterators](day16/README.md) | tag counting with HashMap | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 17: Modules and project layout](day17/README.md) | text and stats modules | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 18: Traits: shared behavior](day18/README.md) | labels for tasks and notes | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 19: Generics without pain](day19/README.md) | a generic Stack | ~50 min | 🟧 Open since 2026-12-17 |
| [Day 20: Milestone: a tested library](day20/README.md) | tested Toolbox library core | ~60 min | 🟧 Open since 2026-12-17 |
| [Day 21: Reading and writing files](day21/README.md) | tasks saved to a text file | ~55 min | 🟧 Open since 2026-12-17 |
| [Day 22: Config files and environment](day22/README.md) | layered config and env overrides | ~55 min | 🟧 Open since 2026-12-17 |
| [Day 23: Errors users can understand](day23/README.md) | friendly errors, real exit codes | ~55 min | 🟧 Open since 2026-12-17 |
| [Day 24: CLI polish: help, flags, exit codes](day24/README.md) | help, flags, exit codes | ~55 min | 🟧 Open since 2026-12-17 |
| [Day 25: Milestone: the Toolbox takes shape](day25/README.md) | working Toolbox core, end to end | ~55 min | 🟧 Open since 2026-12-17 |
| [Day 26: Testing strategy and CI](day26/README.md) | test levels and the CI gate | ~60 min | 🟧 Open since 2026-12-17 |
| [Day 27: Documentation and examples](day27/README.md) | docs and examples that run | ~60 min | 🟧 Open since 2026-12-17 |
| [Day 28: Packaging and release builds](day28/README.md) | release binary, semver, asset names | ~60 min | 🟧 Open since 2026-12-17 |
| [Day 29: Publish your crate](day29/README.md) | crate metadata, dry-run verified | ~60 min | 🟧 Open since 2026-12-17 |
| [Day 30: Milestone: ship Toolbox v1.0](day30/README.md) | Toolbox v1.0 shipped, one binary | ~60 min | 🟧 Open since 2026-12-17 |

### Who this is for

- You write Python or JavaScript and want Rust without relearning programming.
- You learn by building: one runnable piece a day, tested by Cargo.
- Complete beginners: start at [Day 0](day00/README.md), it routes you to a
  short refresher first, then Day 1 assumes basic variables, functions, loops.

### Progress board

🟧 All 30 days are open. The full course is here: Day 0 to Day 30,
ending with a shipped Toolbox v1.0 binary.

| | | | | |
|---|---|---|---|---|
| [🟧 01](day01/README.md) | [🟧 02](day02/README.md) | [🟧 03](day03/README.md) | [🟧 04](day04/README.md) | [🟧 05](day05/README.md) |
| [🟧 06](day06/README.md) | [🟧 07](day07/README.md) | [🟧 08](day08/README.md) | [🟧 09](day09/README.md) | [🟧 10](day10/README.md) |
| [🟧 11](day11/README.md) | [🟧 12](day12/README.md) | [🟧 13](day13/README.md) | [🟧 14](day14/README.md) | [🟧 15](day15/README.md) |
| [🟧 16](day16/README.md) | [🟧 17](day17/README.md) | [🟧 18](day18/README.md) | [🟧 19](day19/README.md) | [🟧 20](day20/README.md) |
| [🟧 21](day21/README.md) | [🟧 22](day22/README.md) | [🟧 23](day23/README.md) | [🟧 24](day24/README.md) | [🟧 25](day25/README.md) |
| [🟧 26](day26/README.md) | [🟧 27](day27/README.md) | [🟧 28](day28/README.md) | [🟧 29](day29/README.md) | [🟧 30](day30/README.md) |

### Roadmap, 30 days

**Days 1 to 5: Foundations and basic CLI**

- [x] [Day 1: Hello, Cargo: variables and types](day01/README.md), about 35 min
- [x] [Day 2: Functions, expressions, and control flow](day02/README.md), about 40 min
- [x] [Day 3: Numbers, tuples, arrays, and slices](day03/README.md), about 45 min
- [x] [Day 4: Command line input and parsing](day04/README.md), about 40 min
- [x] [Day 5: Milestone: a working CLI calculator](day05/README.md), about 50 min

**Days 6 to 10: Ownership, borrowing, strings**

- [x] [Day 6: Ownership: move, copy, clone](day06/README.md), about 45 min
- [x] [Day 7: Borrowing and references](day07/README.md), about 45 min
- [x] [Day 8: String, &str, and slices of text](day08/README.md), about 50 min
- [x] [Day 9: Lifetimes without fear](day09/README.md), about 45 min
- [x] [Day 10: Milestone: the text Toolbox](day10/README.md), about 55 min

**Days 11 to 15: Structs, enums, error handling**

- [x] [Day 11: Structs: your own types](day11/README.md), about 45 min
- [x] [Day 12: Methods and associated functions](day12/README.md), about 45 min
- [x] [Day 13: Enums and pattern matching](day13/README.md), about 50 min
- [x] [Day 14: Option and Result in depth](day14/README.md), about 50 min
- [x] [Day 15: Milestone: a task manager core](day15/README.md), about 60 min

**Days 16 to 20: Collections, modules, testing**

- [x] [Day 16: Vec, HashMap, and iterators](day16/README.md), about 50 min
- [x] [Day 17: Modules and project layout](day17/README.md), about 50 min
- [x] [Day 18: Traits: shared behavior](day18/README.md), about 50 min
- [x] [Day 19: Generics without pain](day19/README.md), about 50 min
- [x] [Day 20: Milestone: a tested library](day20/README.md), about 60 min

**Days 21 to 25: Files, config, real CLI**

- [x] [Day 21: Reading and writing files](day21/README.md), about 55 min
- [x] [Day 22: Config files and environment](day22/README.md), about 55 min
- [x] [Day 23: Errors users can understand](day23/README.md), about 55 min
- [x] [Day 24: CLI polish: help, flags, exit codes](day24/README.md), about 55 min
- [x] [Day 25: Milestone: the Toolbox takes shape](day25/README.md), about 55 min

**Days 26 to 30: Polish and release**

- [x] [Day 26: Testing strategy and CI](day26/README.md), about 60 min
- [x] [Day 27: Documentation and examples](day27/README.md), about 60 min
- [x] [Day 28: Packaging and release builds](day28/README.md), about 60 min
- [x] [Day 29: Publish your crate](day29/README.md), about 60 min
- [x] [Day 30: Milestone: ship Toolbox v1.0](day30/README.md), about 60 min

Tick days off in your fork: each checkbox above is your progress tracker.

### Fork to learn

Forking is the intended way to take this course. Your fork is your
workspace, your progress record, and proof of work on your profile.

1. Fork this repo, then clone your fork.
2. Work day by day in your fork. Tick the roadmap checkboxes and log each
   day in [`progress/`](progress/README.md).
3. When new days open here, update your fork:

```bash
git remote add upstream https://github.com/Dongdarealest/rust-30-builds.git
git fetch upstream
git merge upstream/main
```

4. Finished a milestone? Paste its badge into your profile README, see
   [`progress/README.md`](progress/README.md) for ready-made badges.

### How each day works

- Goal, the idea, and a Python/JS contrast table.
- Runnable examples in `src/lib.rs`, covered by tests.
- Three exercises, each graded by at least three test cases.
- Grading criteria, a "Stuck here?" section, two hint tiers.
- Full solutions on the [`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions)
  branch. Try first, peek after both hints.
- Time estimate per day, reading plus exercises.

### Verify everything, one command

```bash
python3 scripts/verify.py
```

Runs formatting, clippy, the full test suite, and lesson structure checks,
exactly what CI runs on Linux, macOS, and Windows.

### Help

- Stuck on a lesson: [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions), Help category, tag the day.
- Found a bug in the course: open an issue, templates guide you.
- Compiler error you cannot read: [Decode the Rust Error](docs/decode-the-rust-error.md).
- Terms in two languages: [Glossary](GLOSSARY.md). Corrections: [Errata](ERRATA.md).

### Contributing

Translations, typo fixes, better exercises, and new test cases are welcome.
See [CONTRIBUTING.md](CONTRIBUTING.md). Be kind: [Code of Conduct](CODE_OF_CONDUCT.md).

### License

MIT. Learn, fork, build your own Toolbox, ship it.

### The 30 Builds series

30 Builds is a series: one language, 30 days, one real tool at the end,
every exercise graded by tests. Rust is the first language in the series.
The structure, identity, and quality gates are built to be reused when the
series grows to more languages. No dates promised; each new language ships
when it meets the same bar as this one.

### Support

30 Builds is free and MIT licensed, and it stays that way. If it helped you
ship your first Rust CLI, you can support the work behind it:

- [GitHub Sponsors](https://github.com/sponsors/Dongdarealest)

Support funds new lesson blocks, translations, and keeping every exercise
tested on three operating systems. Starring the repo and sharing your
Toolbox build help just as much.

---

## Tiếng Việt

**30 ngày xây một CLI Rust thật. Cargo chấm điểm.**

Khóa 30 ngày học Rust cho người đã biết Python hoặc JavaScript. Mỗi ngày làm
một thứ chạy được, Cargo test chấm, các mảnh tích lũy thành công cụ dòng
lệnh thật tên là Toolbox.

### Bắt đầu trong 5 phút

1. Mới tới? Đọc [Day 0](day00/README.md): cài Rust, kiểm tra, chạy lần đầu.
2. Hoặc khỏi cài: bấm huy hiệu Codespaces ở đầu trang, mọi thứ sẵn sàng.
3. Clone và chạy Day 1:

```bash
git clone https://github.com/Dongdarealest/rust-30-builds.git
cd rust-30-builds
cargo test -p day01 -- --ignored
```

Đỏ lúc đầu là đúng: bài tập bắt đầu dạng `todo!()`. Viết code trong
`day01/src/lib.rs`, gỡ từng `#[ignore]`, chạy lại cùng lệnh. Xanh là xong
ngày. Mỗi ngày một lệnh duy nhất.

### Dành cho ai

- Bạn viết Python hoặc JavaScript, muốn học Rust không học lại lập trình.
- Bạn học bằng cách làm: mỗi ngày một mảnh chạy được, Cargo chấm.
- Người mới hoàn toàn: bắt đầu ở [Day 0](day00/README.md), có đường ôn
  nhanh trước, Day 1 giả định bạn biết biến, hàm, vòng lặp cơ bản.

### Bảng tiến độ

🟧 Cả 30 ngày đã mở, trọn khóa Day 0 tới Day 30. Lộ trình đầy đủ ở phần English phía
trên, mỗi ô vuông là một ngày, bấm vào học ngay. Đánh dấu ngày đã xong
bằng hộp kiểm trong fork của bạn.

### Mỗi ngày học thế nào

- Mục tiêu, ý chính, bảng đối chiếu Python/JS.
- Ví dụ chạy được trong `src/lib.rs`, có test phủ.
- Ba bài tập, mỗi bài ít nhất ba ca kiểm chấm.
- Tiêu chí chấm, mục Kẹt ở đây, gợi ý hai tầng.
- Đáp án đầy đủ ở nhánh [`solutions`](https://github.com/Dongdarealest/rust-30-builds/tree/solutions).
  Tự làm trước, xem sau khi đã qua hai tầng gợi ý.
- Thời lượng ước tính từng ngày, gồm đọc và làm bài.

### Kiểm chứng một lệnh

```bash
python3 scripts/verify.py
```

Chạy định dạng, clippy, toàn bộ test và kiểm cấu trúc bài, đúng như CI
chạy trên Linux, macOS, Windows.

### Cần giúp

- Kẹt bài: [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions), mục Help, gắn nhãn ngày.
- Lỗi của khóa học: mở issue, mẫu có sẵn hướng dẫn.
- Lỗi biên dịch khó đọc: [Decode the Rust Error](docs/decode-the-rust-error.md).
- Thuật ngữ song ngữ: [Glossary](GLOSSARY.md). Đính chính: [Errata](ERRATA.md).

### Đóng góp và giấy phép

Dịch thuật, sửa lỗi chữ, bài tập hay hơn, ca kiểm mới đều được chào đón.
Xem [CONTRIBUTING.md](CONTRIBUTING.md) và [Quy tắc ứng xử](CODE_OF_CONDUCT.md).
Giấy phép MIT: học, fork, xây Toolbox của riêng bạn và phát hành.

### Chuỗi 30 Builds

30 Builds là một chuỗi: một ngôn ngữ, 30 ngày, một công cụ thật ở cuối,
mọi bài tập được chấm bằng test. Rust là ngôn ngữ đầu tiên của chuỗi.
Cấu trúc, nhận diện và cổng chất lượng được dựng để dùng lại khi chuỗi mở
rộng sang ngôn ngữ khác. Không hứa ngày; ngôn ngữ mới chỉ ra khi đạt cùng
chuẩn như repo này.

### Ủng hộ

30 Builds miễn phí, giấy phép MIT, và sẽ giữ như vậy. Nếu khóa học giúp bạn
phát hành CLI Rust đầu tiên, bạn có thể ủng hộ công sức phía sau:

- [GitHub Sponsors](https://github.com/sponsors/Dongdarealest)

Ủng hộ nuôi các khối bài mới, bản dịch và việc giữ mọi bài tập được kiểm
trên ba hệ điều hành. Sao repo và chia sẻ Toolbox bạn xây cũng quý như vậy.
