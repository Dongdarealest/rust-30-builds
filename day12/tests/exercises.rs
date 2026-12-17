use day12::Task;

#[test]
#[ignore = "exercise: implement toggle, then remove #[ignore]"]
fn exercise_toggle() {
    let mut task = Task::new("a", 2);
    assert!(task.toggle());
    assert!(!task.toggle());
    assert!(task.is_open());
}

#[test]
#[ignore = "exercise: implement rename, then remove #[ignore]"]
fn exercise_rename() {
    let mut task = Task::new("old", 2);
    assert!(task.rename("  new name  "));
    assert_eq!(task.title, "new name");
    assert!(!task.rename("   "));
    assert_eq!(task.title, "new name");
}

#[test]
#[ignore = "exercise: implement label, then remove #[ignore]"]
fn exercise_label() {
    let mut task = Task::new("write", 1);
    assert_eq!(task.label(), "[ ] write (P1)");
    task.complete();
    assert_eq!(task.label(), "[x] write (P1)");
    assert_eq!(Task::new("", 3).label(), "[ ]  (P3)");
}
