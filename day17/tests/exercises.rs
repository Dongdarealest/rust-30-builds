use day17::{headline, report, shout_slug};

#[test]
#[ignore = "exercise: implement headline, then remove #[ignore]"]
fn exercise_headline() {
    assert_eq!(headline("Hello Rust"), "Hello Rust [hello-rust]");
    assert_eq!(headline("Day 17!"), "Day 17! [day-17]");
    assert_eq!(headline(""), " []");
}

#[test]
#[ignore = "exercise: implement report, then remove #[ignore]"]
fn exercise_report() {
    assert_eq!(report(&[1.0, 2.0, 3.0]), "mean: 2.00");
    assert_eq!(report(&[2.5]), "mean: 2.50");
    assert_eq!(report(&[]), "mean: n/a");
}

#[test]
#[ignore = "exercise: implement shout_slug, then remove #[ignore]"]
fn exercise_shout_slug() {
    assert_eq!(shout_slug("Hello Rust"), "HELLO-RUST");
    assert_eq!(shout_slug("a b c"), "A-B-C");
    assert_eq!(shout_slug(""), "");
}
