use day14::{divide, find_task, parse_yes_no, Task};

fn sample() -> Vec<Task> {
    vec![
        Task {
            title: "write".to_string(),
            done: true,
        },
        Task {
            title: "ship".to_string(),
            done: false,
        },
    ]
}

#[test]
#[ignore = "exercise: implement find_task, then remove #[ignore]"]
fn exercise_find_task() {
    let tasks = sample();
    assert_eq!(find_task(&tasks, "ship").map(|t| t.done), Some(false));
    assert_eq!(find_task(&tasks, "write").map(|t| t.done), Some(true));
    assert!(find_task(&tasks, "missing").is_none());
}

#[test]
#[ignore = "exercise: implement divide, then remove #[ignore]"]
fn exercise_divide() {
    assert_eq!(divide(10, 2), Ok(5));
    assert_eq!(divide(7, 2), Ok(3));
    assert_eq!(divide(1, 0), Err("cannot divide by zero".to_string()));
}

#[test]
#[ignore = "exercise: implement parse_yes_no, then remove #[ignore]"]
fn exercise_parse_yes_no() {
    assert_eq!(parse_yes_no("yes"), Ok(true));
    assert_eq!(parse_yes_no("no"), Ok(false));
    assert_eq!(
        parse_yes_no("maybe"),
        Err("unknown answer: maybe".to_string())
    );
}
