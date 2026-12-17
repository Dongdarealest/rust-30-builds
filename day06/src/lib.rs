//! Day 6: ownership, move, copy, clone.

/// Take ownership of a string and return a shouted version.
///
/// The caller gives the string away; to keep using it afterwards
/// the caller must clone before calling, or borrow instead (Day 7).
pub fn shout(mut text: String) -> String {
    text.push('!');
    text.to_uppercase()
}

/// Duplicate a string with an explicit clone.
///
/// Cheap types like `i32` copy automatically. `String` does not,
/// because copying its heap buffer costs real work.
pub fn duplicate(text: &str) -> (String, String) {
    let owned = text.to_string();
    let copy = owned.clone();
    (owned, copy)
}

/// Length of a string, taking ownership and giving it back.
///
/// This awkward shape is exactly what borrowing fixes tomorrow.
pub fn length_and_back(text: String) -> (String, usize) {
    let len = text.len();
    (text, len)
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day06 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: take ownership and return the string wrapped in brackets.
///
/// `wrap(String::from("hi"))` returns `"[hi]"`.
pub fn wrap(text: String) -> String {
    format!("[{text}]")
}

/// Exercise 2: return two independent copies of the input,
/// the second one uppercased.
///
/// Hint: clone first, then transform the clone.
pub fn original_and_shout(text: String) -> (String, String) {
    let shouted = text.to_uppercase();
    (text, shouted)
}

/// Exercise 3: append `" (done)"` to the owned string and return it,
/// mutating in place with `push_str` instead of building a new string.
pub fn mark_done(mut text: String) -> String {
    text.push_str(" (done)");
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shout_moves_and_transforms() {
        assert_eq!(shout(String::from("hello")), "HELLO!");
    }

    #[test]
    fn duplicate_makes_two_owners() {
        let (a, b) = duplicate("rust");
        assert_eq!(a, "rust");
        assert_eq!(b, "rust");
    }

    #[test]
    fn length_and_back_returns_ownership() {
        let (text, len) = length_and_back(String::from("cargo"));
        assert_eq!(text, "cargo");
        assert_eq!(len, 5);
    }
}
