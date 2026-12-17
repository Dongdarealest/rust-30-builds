//! Day 9: lifetimes without fear.

/// The longer of two texts, borrowed from whichever wins.
///
/// `'a` says: the returned borrow lives no longer than both inputs.
pub fn pick_longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

/// Strip a prefix if present, borrowing the remainder.
///
/// The output borrows from `text`, never from `prefix`,
/// so only `text` carries the lifetime that matters.
pub fn strip_prefix<'a>(text: &'a str, prefix: &str) -> &'a str {
    match text.strip_prefix(prefix) {
        Some(rest) => rest,
        None => text,
    }
}

/// First line of a multi-line text, borrowed.
pub fn first_line(text: &str) -> &str {
    match text.find('\n') {
        Some(index) => &text[..index],
        None => text,
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day09 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: the shorter of two texts, borrowed.
pub fn pick_shorter<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() <= b.len() {
        a
    } else {
        b
    }
}

/// Exercise 2: the longest word in a text, borrowed.
/// Return an empty slice for empty input.
///
/// Hint: iterate `split_whitespace`, keep the longest so far.
pub fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.len() > longest.len() {
            longest = word;
        }
    }
    longest
}

/// Exercise 3: everything after the first `:` in `text`, borrowed,
/// or the whole text when there is no colon.
///
/// `after_colon("key: value")` returns `" value"`.
pub fn after_colon(text: &str) -> &str {
    match text.find(':') {
        Some(index) => &text[index + 1..],
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_longer_borrow() {
        assert_eq!(pick_longer("rust", "cargo"), "cargo");
    }

    #[test]
    fn strips_prefix_borrowed() {
        assert_eq!(strip_prefix("cmd:greet", "cmd:"), "greet");
        assert_eq!(strip_prefix("greet", "cmd:"), "greet");
    }

    #[test]
    fn first_line_borrows() {
        assert_eq!(first_line("one\ntwo"), "one");
        assert_eq!(first_line("only"), "only");
    }
}
