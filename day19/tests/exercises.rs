use day19::{count_matching, swap, Stack};

#[test]
#[ignore = "exercise: implement swap, then remove #[ignore]"]
fn exercise_swap() {
    assert_eq!(swap((1, 2)), (2, 1));
    assert_eq!(swap(("a", "b")), ("b", "a"));
    assert_eq!(swap((true, true)), (true, true));
}

#[test]
#[ignore = "exercise: implement Stack::pop, then remove #[ignore]"]
fn exercise_stack_pop() {
    let mut stack = Stack::new();
    stack.push("first");
    stack.push("second");
    assert_eq!(stack.pop(), Some("second"));
    assert_eq!(stack.pop(), Some("first"));
    assert_eq!(stack.pop(), None);
}

#[test]
#[ignore = "exercise: implement count_matching, then remove #[ignore]"]
fn exercise_count_matching() {
    assert_eq!(count_matching(&[1, 2, 2, 3], &2), 2);
    assert_eq!(count_matching(&["a", "b"], &"z"), 0);
    assert_eq!(count_matching::<i32>(&[], &1), 0);
}
