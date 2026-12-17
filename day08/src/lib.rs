//! Day 8: String, &str, and slices of text.

/// Turn a title into a URL slug: lowercase, spaces become dashes,
/// anything that is not alphanumeric or a dash is dropped.
pub fn slugify(title: &str) -> String {
    let mut slug = String::new();
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            slug.extend(ch.to_lowercase());
        } else if ch.is_whitespace() && !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

/// The first word of a text, borrowed from the original.
///
/// No allocation: the returned slice points into `text`.
pub fn first_word(text: &str) -> &str {
    match text.find(' ') {
        Some(index) => &text[..index],
        None => text,
    }
}

/// Count characters, not bytes. `"Xin chào"` has 8 characters
/// but more than 8 bytes, because `à` takes two bytes in UTF-8.
pub fn char_count(text: &str) -> usize {
    text.chars().count()
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day08 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: return the last word of a text as a borrowed slice.
///
/// Hint: `text.rfind(' ')` finds the last space.
pub fn last_word(text: &str) -> &str {
    match text.rfind(' ') {
        Some(index) => &text[index + 1..],
        None => text,
    }
}

/// Exercise 2: count how many times `needle` appears in `text`.
///
/// Hint: `text.matches(needle).count()`.
pub fn count_occurrences(text: &str, needle: &str) -> usize {
    text.matches(needle).count()
}

/// Exercise 3: return the text trimmed and lowercased as a new `String`.
pub fn normalize(text: &str) -> String {
    text.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugifies_titles() {
        assert_eq!(slugify("Hello Rust World"), "hello-rust-world");
        assert_eq!(slugify("  Day 8: Strings!  "), "day-8-strings");
    }

    #[test]
    fn first_word_borrows() {
        assert_eq!(first_word("borrow this"), "borrow");
        assert_eq!(first_word("single"), "single");
    }

    #[test]
    fn counts_characters_not_bytes() {
        assert_eq!(char_count("Xin chào"), 8);
        assert!("Xin chào".len() > 8);
    }
}
