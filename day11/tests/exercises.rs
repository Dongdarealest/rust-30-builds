use day11::{describe, new_task, with_priority, Task};

#[test]
fn exercise_new_task() {
    let task = new_task("learn structs");
    assert_eq!(task.title, "learn structs");
    assert!(!task.done);
    assert_eq!(task.priority, 2);
}

#[test]
fn exercise_with_priority() {
    let task = with_priority(new_task("a"), 1);
    assert_eq!(task.priority, 1);
    assert_eq!(task.title, "a");
    assert!(!task.done);
}

#[test]
fn exercise_describe() {
    assert_eq!(describe(&new_task("write")), "open: write");
    let done = Task {
        title: "write".to_string(),
        done: true,
        priority: 2,
    };
    assert_eq!(describe(&done), "done: write");
    assert_eq!(describe(&new_task("")), "open: ");
}
