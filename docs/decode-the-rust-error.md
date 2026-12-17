# Decode the Rust Error

Compiler errors are the curriculum. This page translates the ones you will
meet in Days 1 to 10 into plain language, English and Vietnamese.

## cannot assign twice to immutable variable

**EN:** You reassigned a `let` variable. Add `mut`: `let mut x = 5;`.
**VI:** Bạn gán lại biến `let`. Thêm `mut`: `let mut x = 5;`.

## mismatched types

**EN:** Expected one type, found another. Read the two types in the message;
the fix is usually a cast with `as`, a suffix like `5.0`, or the right variable.
**VI:** Kỳ vọng một kiểu, gặp kiểu khác. Đọc hai kiểu trong thông báo; cách
sửa thường là ép `as`, viết `5.0`, hoặc chọn đúng biến.

## borrow of moved value

**EN:** The value moved to a new owner earlier. Clone before the move, borrow
with `&`, or reorder so the last use comes before the move. Day 6.
**VI:** Giá trị đã chuyển chủ trước đó. Clone trước khi move, mượn bằng `&`,
hoặc sắp xếp lại để lần dùng cuối nằm trước move. Day 6.

## cannot borrow as mutable because it is also borrowed as immutable

**EN:** A reader and a writer overlap. End the read borrow before writing:
scope it in a block or compute the read result into a variable first. Day 7.
**VI:** Người đọc và người sửa chồng nhau. Kết thúc borrow đọc trước khi sửa:
đặt trong khối riêng hoặc tính kết quả đọc vào biến trước. Day 7.

## cannot borrow as mutable more than once at a time

**EN:** Two writers overlap. Rust allows exactly one `&mut` at a time. Day 7.
**VI:** Hai người sửa chồng nhau. Rust cho đúng một `&mut` tại một thời điểm. Day 7.

## cannot return reference to local variable

**EN:** The function creates a `String` and tries to return `&str` pointing
into it; the string dies at return. Return the owned `String`. Day 8.
**VI:** Hàm tạo `String` rồi trả `&str` trỏ vào nó; chuỗi chết khi hàm kết
thúc. Trả `String` sở hữu. Day 8.

## byte index is not a char boundary

**EN:** You sliced inside a multi-byte UTF-8 character. Slice at spaces found
with `find`, or iterate `chars()`. Day 8.
**VI:** Bạn cắt giữa ký tự UTF-8 nhiều byte. Cắt tại khoảng trắng tìm bằng
`find`, hoặc lặp `chars()`. Day 8.

## missing lifetime specifier

**EN:** The function returns a borrow but the compiler cannot tell which input
it comes from. Name it: `fn pick<'a>(a: &'a str, b: &'a str) -> &'a str`. Day 9.
**VI:** Hàm trả borrow nhưng trình biên dịch không biết từ đầu vào nào. Đặt
tên: `fn pick<'a>(a: &'a str, b: &'a str) -> &'a str`. Day 9.

## borrowed value does not live long enough

**EN:** The owner is dropped while a borrow still exists. Move the owner
earlier, widen its scope, or clone the data you need. Day 9.
**VI:** Chủ bị hủy trong khi borrow còn tồn tại. Đưa chủ lên sớm hơn, mở rộng
phạm vi của nó, hoặc clone dữ liệu cần. Day 9.

## non-exhaustive patterns

**EN:** `match` must cover every case. Add the missing arm or a `_` arm. Day 5.
**VI:** `match` phải phủ mọi trường hợp. Thêm nhánh thiếu hoặc nhánh `_`. Day 5.

## called `Option::unwrap()` on a `None` value

**EN:** Bad input reached an `unwrap`. In this course, return `None` or handle
the case; `unwrap` is for values you have proven exist.
**VI:** Dữ liệu sai chạm tới `unwrap`. Trong khóa này, trả `None` hoặc xử lí
trường hợp đó; `unwrap` chỉ cho giá trị đã chứng minh tồn tại.

## not implemented

**EN:** A `todo!()` exercise is still empty. That panic is your starting
signal, not a bug.
**VI:** Bài tập `todo!()` còn trống. Panic đó là tín hiệu bắt đầu, không phải lỗi.
