use day19::{count_matching, swap, Stack};

#[test]
fn exercise_swap() {
    assert_eq!(swap((1, 2)), (2, 1));
    assert_eq!(swap(("a", "b")), ("b", "a"));
    assert_eq!(swap((true, true)), (true, true));
}

#[test]
fn exercise_stack_pop() {
    let mut stack = Stack::new();
    stack.push("first");
    stack.push("second");
    assert_eq!(stack.pop(), Some("second"));
    assert_eq!(stack.pop(), Some("first"));
    assert_eq!(stack.pop(), None);
}

#[test]
fn exercise_count_matching() {
    assert_eq!(count_matching(&[1, 2, 2, 3], &2), 2);
    assert_eq!(count_matching(&["a", "b"], &"z"), 0);
    assert_eq!(count_matching::<i32>(&[], &1), 0);
}
