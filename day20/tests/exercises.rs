use day20::{completion_percent, Summary, TaskList};

fn sample() -> TaskList {
    let mut list = TaskList::new();
    list.add("write", &["rust", "cli"]);
    list.add("ship", &["rust"]);
    list.add("rest", &[]);
    list
}

#[test]
fn public_api_like_a_user() {
    let mut list = sample();
    assert_eq!(list.summary(), "3 open, 0 done");
    assert!(list.complete("ship"));
    assert_eq!(list.tag_counts().get("rust"), Some(&2));
}

#[test]
#[ignore = "exercise: implement remove_done, then remove #[ignore]"]
fn exercise_remove_done() {
    let mut list = sample();
    list.complete("write");
    list.complete("rest");
    assert_eq!(list.remove_done(), 2);
    assert_eq!(list.summary(), "1 open, 0 done");
    assert_eq!(list.remove_done(), 0);
}

#[test]
#[ignore = "exercise: implement tasks_with_tag, then remove #[ignore]"]
fn exercise_tasks_with_tag() {
    let list = sample();
    assert_eq!(list.tasks_with_tag("rust"), vec!["write", "ship"]);
    assert_eq!(list.tasks_with_tag("cli"), vec!["write"]);
    assert!(list.tasks_with_tag("go").is_empty());
}

#[test]
#[ignore = "exercise: implement completion_percent, then remove #[ignore]"]
fn exercise_completion_percent() {
    let mut list = sample();
    assert_eq!(completion_percent(&list), 0);
    list.complete("write");
    assert_eq!(completion_percent(&list), 33);
    assert_eq!(completion_percent(&TaskList::new()), 0);
}
