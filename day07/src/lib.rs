//! Day 7: borrowing and references.

/// Count words by borrowing the text. The caller keeps the string.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

/// Append a tag to a string in place through a mutable borrow.
///
/// After the call, the caller still owns the string and sees the tag.
pub fn append_tag(text: &mut String, tag: &str) {
    text.push(' ');
    text.push_str(tag);
}

/// The longer of two borrowed strings, returned as a borrow.
///
/// Day 9 explains the lifetime annotation this signature needs.
pub fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.len() >= b.len() {
        a
    } else {
        b
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day07 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: return `true` when the borrowed text contains `needle`.
pub fn contains_word(_text: &str, _needle: &str) -> bool {
    todo!("use contains")
}

/// Exercise 2: clear a string in place through `&mut`,
/// leaving it empty but still owned by the caller.
pub fn clear_text(_text: &mut String) {
    todo!("call clear")
}

/// Exercise 3: add `amount` to a borrowed mutable number in place.
pub fn add_in_place(_value: &mut i32, _amount: i32) {
    todo!("dereference with *")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_without_taking() {
        let text = String::from("borrow me please");
        assert_eq!(word_count(&text), 3);
        assert_eq!(text, "borrow me please");
    }

    #[test]
    fn appends_through_mut_borrow() {
        let mut text = String::from("task");
        append_tag(&mut text, "#rust");
        assert_eq!(text, "task #rust");
    }

    #[test]
    fn longer_returns_a_borrow() {
        assert_eq!(longer("short", "longer"), "longer");
    }
}
