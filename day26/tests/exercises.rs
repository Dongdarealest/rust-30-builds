use day26::{blocks_merge, ci_summary, classify_test, is_flaky, TestLevel};

#[test]
fn gate_is_documented() {
    assert!(blocks_merge("structure"));
    assert!(!blocks_merge("opinion"));
}

#[test]
#[ignore = "exercise: implement classify_test, then remove #[ignore]"]
fn exercise_classify_test() {
    assert_eq!(classify_test("tests/exercises.rs"), TestLevel::Integration);
    assert_eq!(classify_test("src/lib.rs /// example"), TestLevel::Doc);
    assert_eq!(classify_test("src/lib.rs"), TestLevel::Unit);
}

#[test]
#[ignore = "exercise: implement ci_summary, then remove #[ignore]"]
fn exercise_ci_summary() {
    assert_eq!(ci_summary(48, 50), "CI: 48/50 passed (96%)");
    assert_eq!(ci_summary(0, 0), "CI: no tests ran");
    assert_eq!(ci_summary(3, 3), "CI: 3/3 passed (100%)");
}

#[test]
#[ignore = "exercise: implement is_flaky, then remove #[ignore]"]
fn exercise_is_flaky() {
    assert!(is_flaky(2, 10));
    assert!(!is_flaky(0, 10));
    assert!(!is_flaky(10, 10));
    assert!(!is_flaky(0, 0));
}
