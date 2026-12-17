use day09::{after_colon, longest_word, pick_shorter};

#[test]
#[ignore = "exercise: implement pick_shorter, then remove #[ignore]"]
fn exercise_pick_shorter() {
    assert_eq!(pick_shorter("rust", "cargo"), "rust");
    assert_eq!(pick_shorter("cargo", "rust"), "rust");
    assert_eq!(pick_shorter("same", "size"), "same");
}

#[test]
#[ignore = "exercise: implement longest_word, then remove #[ignore]"]
fn exercise_longest_word() {
    assert_eq!(longest_word("a bb ccc dd"), "ccc");
    assert_eq!(longest_word(""), "");
    assert_eq!(longest_word("one"), "one");
}

#[test]
#[ignore = "exercise: implement after_colon, then remove #[ignore]"]
fn exercise_after_colon() {
    assert_eq!(after_colon("key: value"), " value");
    assert_eq!(after_colon("plain"), "plain");
    assert_eq!(after_colon("a:b:c"), "b:c");
}
