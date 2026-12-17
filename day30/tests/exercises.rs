use day30::{export_markdown, release_notes, run, toolbox_stats, Task};

fn sample() -> Vec<Task> {
    vec![
        Task {
            title: "write".to_string(),
            done: true,
        },
        Task::new("ship"),
    ]
}

#[test]
fn shipped_commands_work() {
    let mut tasks = Vec::new();
    assert_eq!(run(&mut tasks, &["version"]).unwrap(), "toolbox 1.0.0");
    assert!(run(&mut tasks, &["help"]).unwrap().contains("add <title>"));
}

#[test]
#[ignore = "exercise: implement toolbox_stats, then remove #[ignore]"]
fn exercise_toolbox_stats() {
    assert_eq!(toolbox_stats(&sample()), "1 done, 1 open, 2 total");
    assert_eq!(toolbox_stats(&[]), "0 done, 0 open, 0 total");
    assert_eq!(
        toolbox_stats(&[Task::new("rest")]),
        "0 done, 1 open, 1 total"
    );
}

#[test]
#[ignore = "exercise: implement export_markdown, then remove #[ignore]"]
fn exercise_export_markdown() {
    assert_eq!(
        export_markdown(&sample()),
        "# Tasks\n- [x] write\n- [ ] ship"
    );
    assert_eq!(export_markdown(&[]), "# Tasks");
    assert_eq!(export_markdown(&[Task::new("rest")]), "# Tasks\n- [ ] rest");
}

#[test]
#[ignore = "exercise: implement release_notes, then remove #[ignore]"]
fn exercise_release_notes() {
    assert_eq!(
        release_notes("1.0.0", &["add, list, done", "stats and export"]),
        "## Toolbox 1.0.0\n\n- add, list, done\n- stats and export"
    );
    assert_eq!(release_notes("1.0.0", &[]), "## Toolbox 1.0.0");
    assert_eq!(
        release_notes("1.0.1", &["fix"]),
        "## Toolbox 1.0.1\n\n- fix"
    );
}
