//! Text helpers. Private helper below, public surface on top.

fn normalize(input: &str) -> String {
    input
        .chars()
        .map(|c| {
            if c.is_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect()
}

/// URL-style slug: lowercase words joined by single dashes.
pub fn slug(input: &str) -> String {
    normalize(input)
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_joins_words() {
        assert_eq!(slug("Hello Rust World"), "hello-rust-world");
        assert_eq!(slug("Day 17!"), "day-17");
        assert_eq!(slug("  spaces  "), "spaces");
    }
}
