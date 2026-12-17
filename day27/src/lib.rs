//! Day 27: documentation and examples.
//!
//! Summary line, runnable example, edge cases in one sentence.
//! Doc examples compile and run under `cargo test`.

/// Add two numbers. The example is a doc test: it runs in CI.
///
/// ```
/// use day27::add;
/// assert_eq!(add(2, 3), 5);
/// ```
pub fn add(a: i64, b: i64) -> i64 {
    a + b
}

/// Sections every product README in this course must answer.
pub const REQUIRED_SECTIONS: [&str; 4] = ["Install", "Usage", "Help", "License"];

/// Count words in a summary line. Summaries stay under 15 words.
pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day27 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: the summary is the first non-empty line, trimmed.
/// Empty input gives an empty summary.
pub fn doc_summary(_doc: &str) -> &str {
    todo!("first non-empty line, trimmed")
}

/// Exercise 2: heading slug for markdown anchors. Lowercase,
/// letters and digits stay, everything else becomes one dash,
/// no leading or trailing dash. `Stuck here?` -> `stuck-here`.
pub fn heading_slug(_heading: &str) -> String {
    todo!("map chars, collapse dashes, trim dashes")
}

/// Exercise 3: which required sections are missing from a README
/// text, in required order. A section counts when its name
/// appears anywhere in the text.
pub fn missing_sections(_readme: &str) -> Vec<&'static str> {
    todo!("filter REQUIRED_SECTIONS by contains")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_example_is_true() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn word_count_counts_words() {
        assert_eq!(word_count("one two three"), 3);
        assert_eq!(word_count(""), 0);
    }
}
