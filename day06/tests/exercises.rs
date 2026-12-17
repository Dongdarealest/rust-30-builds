use day06::{mark_done, original_and_shout, wrap};

#[test]
#[ignore = "exercise: implement wrap, then remove #[ignore]"]
fn exercise_wrap() {
    assert_eq!(wrap(String::from("hi")), "[hi]");
    assert_eq!(wrap(String::new()), "[]");
    assert_eq!(wrap(String::from("rust")), "[rust]");
}

#[test]
#[ignore = "exercise: implement original_and_shout, then remove #[ignore]"]
fn exercise_original_and_shout() {
    let (original, shouted) = original_and_shout(String::from("go"));
    assert_eq!(original, "go");
    assert_eq!(shouted, "GO");
    assert_eq!(
        original_and_shout(String::new()),
        (String::new(), String::new())
    );
}

#[test]
#[ignore = "exercise: implement mark_done, then remove #[ignore]"]
fn exercise_mark_done() {
    assert_eq!(mark_done(String::from("task")), "task (done)");
    assert_eq!(mark_done(String::new()), " (done)");
    assert_eq!(mark_done(String::from("x y")), "x y (done)");
}
