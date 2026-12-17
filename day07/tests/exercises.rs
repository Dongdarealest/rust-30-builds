use day07::{add_in_place, clear_text, contains_word};

#[test]
fn exercise_contains_word() {
    assert!(contains_word("learn rust daily", "rust"));
    assert!(!contains_word("learn rust daily", "python"));
    assert!(contains_word("anything", ""));
}

#[test]
fn exercise_clear_text() {
    let mut text = String::from("gone soon");
    clear_text(&mut text);
    assert_eq!(text, "");
    clear_text(&mut text);
    assert_eq!(text, "");
    assert!(text.is_empty());
}

#[test]
fn exercise_add_in_place() {
    let mut value = 10;
    add_in_place(&mut value, 5);
    assert_eq!(value, 15);
    add_in_place(&mut value, -15);
    assert_eq!(value, 0);
    add_in_place(&mut value, 0);
    assert_eq!(value, 0);
}
