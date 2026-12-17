use day04::{count_numbers, join_args, parse_float};

fn owned(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn exercise_parse_float() {
    assert_eq!(parse_float("2.5"), Some(2.5));
    assert_eq!(parse_float("nope"), None);
    assert_eq!(parse_float(" -1.5 "), Some(-1.5));
}

#[test]
fn exercise_count_numbers() {
    assert_eq!(count_numbers(&owned(&["1", "x", "2"])), 2);
    assert_eq!(count_numbers(&owned(&[])), 0);
    assert_eq!(count_numbers(&owned(&["a", "b"])), 0);
}

#[test]
fn exercise_join_args() {
    assert_eq!(join_args(&owned(&["tool", "a", "b"])), "a b");
    assert_eq!(join_args(&owned(&["tool"])), "");
    assert_eq!(join_args(&owned(&["tool", "only"])), "only");
}
