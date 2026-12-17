//! Day 26: testing strategy and CI.
//!
//! Unit tests for pure logic, integration tests for the public
//! API, doc tests for examples. CI runs the same commands you
//! run locally, on three operating systems, every push.

/// The three test levels used in this course.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TestLevel {
    Unit,
    Integration,
    Doc,
}

/// Should this check block a merge? Format, clippy, tests, and
/// structure block; style opinions do not.
///
/// ```
/// use day26::blocks_merge;
/// assert!(blocks_merge("clippy"));
/// assert!(!blocks_merge("opinion"));
/// ```
pub fn blocks_merge(check: &str) -> bool {
    matches!(check, "format" | "clippy" | "tests" | "structure")
}

/// Pass rate as a whole percent. Zero runs means 0, not a crash.
pub fn pass_rate(passed: usize, total: usize) -> usize {
    (passed * 100).checked_div(total).unwrap_or(0)
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day26 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: classify a test by where it lives. Paths under
/// `tests/` are integration, sources containing `///` doc
/// examples are doc tests, everything else is a unit test.
pub fn classify_test(path: &str) -> TestLevel {
    if path.starts_with("tests/") {
        TestLevel::Integration
    } else if path.contains("///") {
        TestLevel::Doc
    } else {
        TestLevel::Unit
    }
}

/// Exercise 2: one-line CI summary, for example
/// `CI: 48/50 passed (96%)`. Zero total reads `CI: no tests ran`.
pub fn ci_summary(passed: usize, total: usize) -> String {
    if total == 0 {
        "CI: no tests ran".to_string()
    } else {
        format!(
            "CI: {passed}/{total} passed ({}%)",
            pass_rate(passed, total)
        )
    }
}

/// Exercise 3: a test is flaky when it failed at least once and
/// passed at least once in `runs` runs. Always green or always
/// red is not flaky, it is information.
pub fn is_flaky(failures: usize, runs: usize) -> bool {
    failures > 0 && failures < runs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_checks_block_merge() {
        assert!(blocks_merge("tests"));
        assert!(blocks_merge("format"));
        assert!(!blocks_merge("coverage"));
    }

    #[test]
    fn pass_rate_handles_zero() {
        assert_eq!(pass_rate(0, 0), 0);
        assert_eq!(pass_rate(1, 4), 25);
        assert_eq!(pass_rate(4, 4), 100);
    }
}
