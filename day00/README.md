# Day 0: Start here in 5 minutes

[English](#english) · [Tiếng Việt](#tiếng-việt) · [Back to README](../README.md)

## English

Day 0 is the front door, not a Rust lesson. In about 5 minutes you will
have Rust installed, verified, and Day 1 running.

### 1. Which learner are you?

- **You know Python or JavaScript:** go straight to step 2.
- **Complete beginner:** this course assumes variables, functions, and loops
  in some language. Spend a few days with a beginner Python or JavaScript
  course first, then come back. Rust is a hard first language and we would
  rather tell you now than lose you at ownership on Day 6.

### 2. Install Rust

Fastest path, nothing to install: open this repo in
[GitHub Codespaces](https://github.com/codespaces/new?hide_repo_select=true&ref=main&repo=Dongdarealest/rust-30-builds).
The devcontainer ships the pinned toolchain, clippy, and rustfmt.

On your own machine, install rustup:

- Linux and macOS: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- Windows: download and run [rustup-init.exe](https://rustup.rs), accept defaults.
  If it asks about Visual Studio build tools, install them; Rust needs a linker.

### 3. Verify

```bash
cargo --version
rustc --version
```

Both must print a version. If `cargo: command not found`, close and reopen
your terminal; rustup adds `~/.cargo/bin` to your PATH for new terminals.

### 4. First run

```bash
git clone https://github.com/Dongdarealest/rust-30-builds.git
cd rust-30-builds
cargo test -p day01
```

Green: examples pass. Now the exercises:

```bash
cargo test -p day01 -- --ignored
```

Red with `not implemented` panics: correct. That is Day 1 waiting for you.
Open [Day 1](../day01/README.md) and build.

### Readiness check

You are ready when all three are true:

- [ ] `cargo --version` prints a version, or Codespaces opened the repo.
- [ ] `cargo test -p day01` is green.
- [ ] You know where solutions live and promise to try hints first.

### Troubleshooting

- **Windows linker error:** install Visual Studio Build Tools with the
  "Desktop development with C++" workload, then rerun.
- **macOS linker error:** run `xcode-select --install`.
- **Linux linker error:** install a C compiler, for example
  `sudo apt install build-essential` on Debian or Ubuntu.
- **Slow first build:** normal, the toolchain is warming up. Later runs are fast.
- **Still stuck:** ask in [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions),
  Help category, paste the full error.


---

## Tiếng Việt

Day 0 là cửa đón, không phải bài học Rust. Khoảng 5 phút là bạn cài xong
Rust, kiểm chứng xong và chạy được Day 1.

### 1. Bạn là người học kiểu nào?

- **Đã biết Python hoặc JavaScript:** đi thẳng bước 2.
- **Người mới hoàn toàn:** khóa này giả định bạn biết biến, hàm, vòng lặp ở
  một ngôn ngữ nào đó. Học vài ngày Python hoặc JavaScript nhập môn trước
  rồi quay lại. Rust khó làm ngôn ngữ đầu tiên, nói trước còn hơn mất bạn ở
  ownership Day 6.

### 2. Cài Rust

Nhanh nhất, không cài gì: mở repo bằng
[GitHub Codespaces](https://github.com/codespaces/new?hide_repo_select=true&ref=main&repo=Dongdarealest/rust-30-builds).
Devcontainer có sẵn toolchain đã ghim, clippy và rustfmt.

Trên máy của bạn, cài rustup:

- Linux và macOS: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`
- Windows: tải và chạy [rustup-init.exe](https://rustup.rs), chấp nhận mặc định.
  Nếu hỏi Visual Studio build tools thì cài, Rust cần linker.

### 3. Kiểm chứng

```bash
cargo --version
rustc --version
```

Cả hai phải in ra phiên bản. Nếu báo `cargo: command not found`, đóng và mở
lại terminal; rustup thêm `~/.cargo/bin` vào PATH cho terminal mới.

### 4. Chạy lần đầu

```bash
git clone https://github.com/Dongdarealest/rust-30-builds.git
cd rust-30-builds
cargo test -p day01
```

Xanh: ví dụ đạt. Giờ tới bài tập:

```bash
cargo test -p day01 -- --ignored
```

Đỏ với panic `not implemented`: đúng. Đó là Day 1 đang chờ bạn.
Mở [Day 1](../day01/README.md) và bắt đầu xây.

### Kiểm tra sẵn sàng

Sẵn sàng khi cả ba đều đúng:

- [ ] `cargo --version` in phiên bản, hoặc Codespaces đã mở repo.
- [ ] `cargo test -p day01` xanh.
- [ ] Bạn biết đáp án ở đâu và hứa thử gợi ý trước.

### Xử lí sự cố

- **Windows lỗi linker:** cài Visual Studio Build Tools với workload
  "Desktop development with C++", chạy lại.
- **macOS lỗi linker:** chạy `xcode-select --install`.
- **Linux lỗi linker:** cài trình biên dịch C, ví dụ
  `sudo apt install build-essential` trên Debian hoặc Ubuntu.
- **Build đầu chậm:** bình thường, toolchain đang khởi động. Lần sau nhanh.
- **Vẫn kẹt:** hỏi ở [Discussions](https://github.com/Dongdarealest/rust-30-builds/discussions),
  mục Help, dán toàn bộ lỗi.
