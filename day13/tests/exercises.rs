use day13::{advance, is_urgent, priority_weight, Priority, Status, Task};

#[test]
#[ignore = "exercise: implement priority_weight, then remove #[ignore]"]
fn exercise_priority_weight() {
    assert_eq!(priority_weight(Priority::High), 3);
    assert_eq!(priority_weight(Priority::Medium), 2);
    assert_eq!(priority_weight(Priority::Low), 1);
}

#[test]
#[ignore = "exercise: implement advance, then remove #[ignore]"]
fn exercise_advance() {
    assert_eq!(advance(Status::Open), Status::Doing);
    assert_eq!(advance(Status::Doing), Status::Done);
    assert_eq!(advance(Status::Done), Status::Done);
}

#[test]
#[ignore = "exercise: implement is_urgent, then remove #[ignore]"]
fn exercise_is_urgent() {
    let hot = Task {
        title: "a".to_string(),
        priority: Priority::High,
        status: Status::Doing,
    };
    assert!(is_urgent(&hot));
    let done = Task {
        status: Status::Done,
        ..hot.clone()
    };
    assert!(!is_urgent(&done));
    let calm = Task {
        priority: Priority::Low,
        ..hot
    };
    assert!(!is_urgent(&calm));
}
