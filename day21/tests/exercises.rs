use day21::{count_open, load_tasks, parse_tasks, save_tasks, serialize_tasks, Task};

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
fn missing_file_loads_empty() {
    let path = std::env::temp_dir().join("day21-test-missing.txt");
    let _ = std::fs::remove_file(&path);
    assert!(load_tasks(&path).unwrap().is_empty());
}

#[test]
#[ignore = "exercise: implement serialize_tasks, then remove #[ignore]"]
fn exercise_serialize_tasks() {
    assert_eq!(serialize_tasks(&sample()), "[ ] write\n[x] ship\n");
    assert_eq!(serialize_tasks(&[]), "");
    assert_eq!(serialize_tasks(&[Task::new("rest")]), "[ ] rest\n");
}

#[test]
#[ignore = "exercise: implement parse_tasks, then remove #[ignore]"]
fn exercise_parse_tasks() {
    assert_eq!(parse_tasks("[ ] write\n[x] ship\n"), sample());
    assert!(parse_tasks("").is_empty());
    assert_eq!(
        parse_tasks("\nnot a task\n[ ] rest\n"),
        vec![Task::new("rest")]
    );
}

#[test]
#[ignore = "exercise: implement save_tasks, then remove #[ignore]"]
fn exercise_save_tasks() {
    let path = std::env::temp_dir().join(format!("day21-save-{}.txt", std::process::id()));
    save_tasks(&path, &sample()).unwrap();
    assert_eq!(load_tasks(&path).unwrap(), sample());
    save_tasks(&path, &[]).unwrap();
    assert!(load_tasks(&path).unwrap().is_empty());
    assert_eq!(count_open(&sample()), 1);
    let _ = std::fs::remove_file(&path);
}
