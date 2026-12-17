//! Day 29: publish your crate.
//!
//! Metadata honest, package verified with a dry run, then
//! publish once. Published versions are forever.

/// Metadata fields crates.io and users look for.
pub const REQUIRED_METADATA: [&str; 5] =
    ["name", "description", "license", "repository", "keywords"];

/// At most five keywords, each short enough to be a search term.
///
/// ```
/// use day29::keywords_ok;
/// assert!(keywords_ok(&["cli", "tasks"]));
/// assert!(!keywords_ok(&["a", "b", "c", "d", "e", "f"]));
/// ```
pub fn keywords_ok(keywords: &[&str]) -> bool {
    !keywords.is_empty()
        && keywords.len() <= 5
        && keywords.iter().all(|k| !k.is_empty() && k.len() <= 20)
}

/// A description that fits a search result: present, one line,
/// at most 120 characters.
pub fn description_ok(description: &str) -> bool {
    !description.trim().is_empty()
        && !description.contains('\n')
        && description.chars().count() <= 120
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day29 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: crate name rules. Length 2 to 64, starts with a
/// letter, then letters, digits, dashes, or underscores.
pub fn valid_crate_name(name: &str) -> bool {
    let mut chars = name.chars();
    (2..=64).contains(&name.len())
        && chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Exercise 2: which required metadata fields are missing or
/// empty in `fields` (name, value) pairs, in required order.
pub fn missing_metadata(fields: &[(&str, &str)]) -> Vec<&'static str> {
    REQUIRED_METADATA
        .iter()
        .copied()
        .filter(|required| {
            !fields
                .iter()
                .any(|(name, value)| name == required && !value.trim().is_empty())
        })
        .collect()
}

/// Exercise 3: ready to publish when the name is valid and no
/// required metadata is missing.
pub fn publish_ready(name: &str, fields: &[(&str, &str)]) -> bool {
    valid_crate_name(name) && missing_metadata(fields).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyword_rules() {
        assert!(keywords_ok(&["cli"]));
        assert!(!keywords_ok(&[]));
        assert!(!keywords_ok(&["this-keyword-is-far-too-long"]));
    }

    #[test]
    fn description_rules() {
        assert!(description_ok("Build 1 real Rust CLI in 30 days."));
        assert!(!description_ok(""));
        assert!(!description_ok("two\nlines"));
    }
}
