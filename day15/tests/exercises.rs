use day15::{Priority, TaskList};

fn sample() -> TaskList {
    let mut list = TaskList::new();
    list.add("write", Priority::High).unwrap();
    list.add("ship", Priority::Low).unwrap();
    list.add("rest", Priority::High).unwrap();
    list
}

#[test]
fn exercise_remove() {
    let mut list = sample();
    assert!(list.remove("ship"));
    assert_eq!(list.open_titles(), vec!["write", "rest"]);
    assert!(!list.remove("ship"));
}

#[test]
fn exercise_count_done() {
    let mut list = sample();
    assert_eq!(list.count_done(), 0);
    list.complete("write").unwrap();
    assert_eq!(list.count_done(), 1);
    list.complete("rest").unwrap();
    assert_eq!(list.count_done(), 2);
}

#[test]
fn exercise_titles_with() {
    let list = sample();
    assert_eq!(list.titles_with(Priority::High), vec!["write", "rest"]);
    assert_eq!(list.titles_with(Priority::Low), vec!["ship"]);
    assert!(list.titles_with(Priority::Medium).is_empty());
}
