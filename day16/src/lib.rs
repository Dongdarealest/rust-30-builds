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
pub fn frequencies(words: &[&str]) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in words {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    counts
}

/// Exercise 2: most frequent word, ties go to the alphabetically
/// first word. `None` for an empty slice. Case-insensitive.
pub fn most_common(words: &[&str]) -> Option<String> {
    let mut best: Option<(String, usize)> = None;
    for (word, count) in frequencies(words) {
        let wins = match &best {
            None => true,
            Some((best_word, best_count)) => {
                count > *best_count || (count == *best_count && word < *best_word)
            }
        };
        if wins {
            best = Some((word, count));
        }
    }
    best.map(|(word, _)| word)
}

/// Exercise 3: group words by character length, keeping the order
/// words appear inside each group.
pub fn group_by_length(words: &[&str]) -> HashMap<usize, Vec<String>> {
    let mut groups: HashMap<usize, Vec<String>> = HashMap::new();
    for word in words {
        groups
            .entry(word.chars().count())
            .or_default()
            .push(word.to_string());
    }
    groups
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
