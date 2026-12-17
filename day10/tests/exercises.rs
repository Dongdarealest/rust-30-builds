use day10::{count_lines_with, shout_command, summarize};

#[test]
fn exercise_shout_command() {
    assert_eq!(shout_command("go"), "GO!");
    assert_eq!(shout_command("rust"), "RUST!");
    assert_eq!(shout_command(""), "!");
}

#[test]
fn exercise_count_lines_with() {
    assert_eq!(count_lines_with("rust a\npython\nrust b", "rust"), 2);
    assert_eq!(count_lines_with("", "rust"), 0);
    assert_eq!(count_lines_with("a\nb", "rust"), 0);
}

#[test]
fn exercise_summarize() {
    assert_eq!(summarize("hello rust"), "2 words, 10 chars");
    assert_eq!(summarize(""), "0 words, 0 chars");
    assert_eq!(summarize("one"), "1 words, 3 chars");
}
