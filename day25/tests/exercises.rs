use day25::{add_task, complete_task, list_tasks, parse_tasks, run, serialize_tasks, Task};

fn sample() -> Vec<Task> {
    vec![
        Task::new("write"),
        Task {
            title: "ship".to_string(),
            done: true,
        },
    ]
}

#[test]
fn format_round_trips() {
    assert_eq!(parse_tasks(&serialize_tasks(&sample())), sample());
}

#[test]
#[ignore = "exercise: implement add_task, then remove #[ignore]"]
fn exercise_add_task() {
    let mut tasks = Vec::new();
    assert_eq!(add_task(&mut tasks, "  write  ").unwrap(), "added: write");
    assert_eq!(tasks, vec![Task::new("write")]);
    assert!(add_task(&mut tasks, "   ").is_err());
    assert_eq!(tasks.len(), 1);
}

#[test]
#[ignore = "exercise: implement list_tasks, then remove #[ignore]"]
fn exercise_list_tasks() {
    assert_eq!(list_tasks(&sample()), "1. [ ] write\n2. [x] ship");
    assert_eq!(list_tasks(&[]), "no tasks yet");
    assert_eq!(list_tasks(&[Task::new("rest")]), "1. [ ] rest");
}

#[test]
#[ignore = "exercise: implement complete_task, then remove #[ignore]"]
fn exercise_complete_task() {
    let mut tasks = sample();
    assert_eq!(complete_task(&mut tasks, 1).unwrap(), "done: write");
    assert!(tasks[0].done);
    assert!(complete_task(&mut tasks, 0).is_err());
    assert!(complete_task(&mut tasks, 9).is_err());
    assert_eq!(
        run(&mut tasks, &["list"]).unwrap(),
        "1. [x] write\n2. [x] ship"
    );
}
