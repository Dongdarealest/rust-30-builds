use day05::{apply_mod, evaluate_chain, render_line};

#[test]
#[ignore = "exercise: implement apply_mod, then remove #[ignore]"]
fn exercise_apply_mod() {
    assert_eq!(apply_mod(10.0, 3.0), Some(1.0));
    assert_eq!(apply_mod(10.0, 0.0), None);
    assert_eq!(apply_mod(9.0, 3.0), Some(0.0));
}

#[test]
#[ignore = "exercise: implement evaluate_chain, then remove #[ignore]"]
fn exercise_evaluate_chain() {
    assert_eq!(evaluate_chain("2 + 3 * 4"), Some(20.0));
    assert_eq!(evaluate_chain("10 - 2 - 3"), Some(5.0));
    assert_eq!(evaluate_chain("2 +"), None);
}

#[test]
#[ignore = "exercise: implement render_line, then remove #[ignore]"]
fn exercise_render_line() {
    assert_eq!(render_line("3 + 4"), Some("3 + 4 = 7".to_string()));
    assert_eq!(render_line("3 / 0"), None);
    assert_eq!(render_line("10 / 4"), Some("10 / 4 = 2.5".to_string()));
}
