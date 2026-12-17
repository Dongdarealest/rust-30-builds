//! Day 1: variables, mutability, and your first formatting function.

/// Build a greeting for the Toolbox `greet` command.
///
/// `name` is borrowed as `&str`, so the caller keeps ownership.
/// Day 6 explains why that matters.
pub fn greet(name: &str, excited: bool) -> String {
    if excited {
        format!("Hello, {name}! Ready to build?")
    } else {
        format!("Hello, {name}.")
    }
}

/// Count how many days of the challenge remain after `done` days.
///
/// The return type `u32` is an unsigned 32-bit integer: it can never
/// be negative, so the type itself documents the rule.
pub fn days_remaining(done: u32) -> u32 {
    let total: u32 = 30;
    total.saturating_sub(done)
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day01 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: return `"Day {n} of 30"` for a day number `n`.
///
/// Example: `day_label(1)` returns `"Day 1 of 30"`.
pub fn day_label(_n: u32) -> String {
    todo!("format the day label")
}

/// Exercise 2: return `true` when `done` is at least 30.
///
/// Hint: a comparison is an expression, so it can be the last line
/// of the function with no `return` and no semicolon.
pub fn challenge_complete(_done: u32) -> bool {
    todo!("compare done with 30")
}

/// Exercise 3: add `bonus` points to `score` using a mutable variable.
///
/// Start from `let mut total = score;`, add the bonus, return `total`.
pub fn add_bonus(_score: u32, _bonus: u32) -> u32 {
    todo!("use a mutable variable")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greet_calm() {
        assert_eq!(greet("Ferris", false), "Hello, Ferris.");
    }

    #[test]
    fn greet_excited() {
        assert_eq!(greet("Ferris", true), "Hello, Ferris! Ready to build?");
    }

    #[test]
    fn remaining_counts_down() {
        assert_eq!(days_remaining(0), 30);
        assert_eq!(days_remaining(29), 1);
        assert_eq!(days_remaining(45), 0);
    }
}
