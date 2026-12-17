use day02::{countdown_steps, fahrenheit_to_celsius, larger};

#[test]
#[ignore = "exercise: implement fahrenheit_to_celsius, then remove #[ignore]"]
fn exercise_fahrenheit_to_celsius() {
    assert_eq!(fahrenheit_to_celsius(32.0), 0.0);
    assert_eq!(fahrenheit_to_celsius(212.0), 100.0);
    assert_eq!(fahrenheit_to_celsius(77.0), 25.0);
}

#[test]
#[ignore = "exercise: implement larger, then remove #[ignore]"]
fn exercise_larger() {
    assert_eq!(larger(3, 7), 7);
    assert_eq!(larger(9, 2), 9);
    assert_eq!(larger(4, 4), 4);
}

#[test]
#[ignore = "exercise: implement countdown_steps, then remove #[ignore]"]
fn exercise_countdown_steps() {
    assert_eq!(countdown_steps(0), 0);
    assert_eq!(countdown_steps(5), 5);
    assert_eq!(countdown_steps(1), 1);
}
