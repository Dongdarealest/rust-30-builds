//! Day 16: Vec, HashMap, and iterators.

use std::collections::HashMap;

/// Count tags, the entry API way: one lookup per tag.
pub fn count_tags(tags: &[&str]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for tag in tags {
        *counts.entry(tag.to_string()).or_insert(0) += 1;
    }
    counts
}

/// Sorted, de-duplicated copy. Display order is a choice, make it stable.
pub fn sorted_unique(values: &[i32]) -> Vec<i32> {
    let mut out = values.to_vec();
    out.sort_unstable();
    out.dedup();
    out
}

/// Total characters across words, as an iterator pipeline.
pub fn total_len(words: &[&str]) -> usize {
    words.iter().map(|word| word.chars().count()).sum()
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day16 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: word frequencies, case-insensitive keys.
pub fn frequencies(_words: &[&str]) -> HashMap<String, usize> {
    todo!("lowercase each word, count with entry")
}

/// Exercise 2: most frequent word, ties go to the alphabetically
/// first word. `None` for an empty slice. Case-insensitive.
pub fn most_common(_words: &[&str]) -> Option<String> {
    todo!("reuse frequencies, scan for the best")
}

/// Exercise 3: group words by character length, keeping the order
/// words appear inside each group.
pub fn group_by_length(_words: &[&str]) -> HashMap<usize, Vec<String>> {
    todo!("entry(len).or_default().push(...)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_tags() {
        let counts = count_tags(&["rust", "cli", "rust"]);
        assert_eq!(counts.get("rust"), Some(&2));
        assert_eq!(counts.get("cli"), Some(&1));
        assert_eq!(counts.get("go"), None);
    }

    #[test]
    fn sorted_unique_is_stable() {
        assert_eq!(sorted_unique(&[3, 1, 3, 2, 1]), vec![1, 2, 3]);
        assert_eq!(sorted_unique(&[]), Vec::<i32>::new());
    }

    #[test]
    fn total_len_counts_chars() {
        assert_eq!(total_len(&["rust", "cli"]), 7);
        assert_eq!(total_len(&[]), 0);
    }
}
