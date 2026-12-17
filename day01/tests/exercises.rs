use day01::{add_bonus, challenge_complete, day_label};

#[test]
#[ignore = "exercise: implement day_label, then remove #[ignore]"]
fn exercise_day_label() {
    assert_eq!(day_label(1), "Day 1 of 30");
    assert_eq!(day_label(30), "Day 30 of 30");
    assert_eq!(day_label(7), "Day 7 of 30");
}

#[test]
#[ignore = "exercise: implement challenge_complete, then remove #[ignore]"]
fn exercise_challenge_complete() {
    assert!(!challenge_complete(29));
    assert!(challenge_complete(30));
    assert!(challenge_complete(31));
}

#[test]
#[ignore = "exercise: implement add_bonus, then remove #[ignore]"]
fn exercise_add_bonus() {
    assert_eq!(add_bonus(100, 25), 125);
    assert_eq!(add_bonus(0, 0), 0);
    assert_eq!(add_bonus(50, 0), 50);
}
