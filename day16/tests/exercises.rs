use day16::{frequencies, group_by_length, most_common};
use std::collections::HashMap;

#[test]
#[ignore = "exercise: implement frequencies, then remove #[ignore]"]
fn exercise_frequencies() {
    let counts = frequencies(&["Rust", "rust", "CLI"]);
    assert_eq!(counts.get("rust"), Some(&2));
    assert_eq!(counts.get("cli"), Some(&1));
    assert_eq!(frequencies(&[]), HashMap::new());
}

#[test]
#[ignore = "exercise: implement most_common, then remove #[ignore]"]
fn exercise_most_common() {
    assert_eq!(
        most_common(&["b", "a", "b", "a", "c"]),
        Some("a".to_string())
    );
    assert_eq!(most_common(&["Rust", "rust", "cli"]), Some("rust".into()));
    assert_eq!(most_common(&[]), None);
}

#[test]
#[ignore = "exercise: implement group_by_length, then remove #[ignore]"]
fn exercise_group_by_length() {
    let groups = group_by_length(&["a", "bb", "c", "dd"]);
    assert_eq!(groups.get(&1), Some(&vec!["a".into(), "c".into()]));
    assert_eq!(groups.get(&2), Some(&vec!["bb".into(), "dd".into()]));
    assert_eq!(groups.get(&3), None);
}
