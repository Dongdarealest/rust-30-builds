use day08::{count_occurrences, last_word, normalize};

#[test]
fn exercise_last_word() {
    assert_eq!(last_word("borrow this now"), "now");
    assert_eq!(last_word("single"), "single");
    assert_eq!(last_word(""), "");
}

#[test]
fn exercise_count_occurrences() {
    assert_eq!(count_occurrences("rust rust rust", "rust"), 3);
    assert_eq!(count_occurrences("hello", "z"), 0);
    assert_eq!(count_occurrences("aaa", "a"), 3);
}

#[test]
fn exercise_normalize() {
    assert_eq!(normalize("  Hello Rust  "), "hello rust");
    assert_eq!(normalize("RUST"), "rust");
    assert_eq!(normalize("  a B "), "a b");
}
