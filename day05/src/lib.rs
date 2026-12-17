//! Day 5: milestone, a working CLI calculator.

/// Apply one operator to two numbers.
///
/// Supports `+`, `-`, `*`, `/`. Division by zero and unknown
/// operators return `None`.
pub fn apply(op: &str, left: f64, right: f64) -> Option<f64> {
    match op {
        "+" => Some(left + right),
        "-" => Some(left - right),
        "*" => Some(left * right),
        "/" => {
            if right == 0.0 {
                None
            } else {
                Some(left / right)
            }
        }
        _ => None,
    }
}

/// Evaluate an expression like `"3 + 4"` or `"10 / 4"`.
///
/// Exactly three whitespace separated tokens are accepted:
/// number, operator, number. Anything else returns `None`.
pub fn evaluate(expression: &str) -> Option<f64> {
    let parts: Vec<&str> = expression.split_whitespace().collect();
    if parts.len() != 3 {
        return None;
    }
    let left: f64 = parts[0].parse().ok()?;
    let right: f64 = parts[2].parse().ok()?;
    apply(parts[1], left, right)
}

/// Format a result for display, trimming a trailing `.0`.
pub fn format_result(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day05 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: extend the calculator with `%`, remainder.
///
/// `apply_mod(10.0, 3.0)` returns `Some(1.0)`.
/// A zero divisor returns `None`.
pub fn apply_mod(left: f64, right: f64) -> Option<f64> {
    if right == 0.0 {
        None
    } else {
        Some(left % right)
    }
}

/// Exercise 2: evaluate a chained expression left to right,
/// like `"2 + 3 * 4"` meaning `((2 + 3) * 4)` = 20.
///
/// Tokens alternate number, operator, number, operator, number.
/// Return `None` for any malformed input. Reuse `apply`.
pub fn evaluate_chain(expression: &str) -> Option<f64> {
    let parts: Vec<&str> = expression.split_whitespace().collect();
    if parts.len() < 3 || parts.len().is_multiple_of(2) {
        return None;
    }
    let mut acc: f64 = parts[0].parse().ok()?;
    let mut i = 1;
    while i < parts.len() {
        let next: f64 = parts[i + 1].parse().ok()?;
        acc = apply(parts[i], acc, next)?;
        i += 2;
    }
    Some(acc)
}

/// Exercise 3: render a full calculator line: `"3 + 4 = 7"`.
///
/// Return `None` when the expression cannot be evaluated.
/// Reuse `evaluate` and `format_result`.
pub fn render_line(expression: &str) -> Option<String> {
    let value = evaluate(expression)?;
    Some(format!("{} = {}", expression.trim(), format_result(value)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_operators() {
        assert_eq!(apply("+", 3.0, 4.0), Some(7.0));
        assert_eq!(apply("/", 1.0, 0.0), None);
        assert_eq!(apply("^", 2.0, 3.0), None);
    }

    #[test]
    fn evaluates_expressions() {
        assert_eq!(evaluate("3 + 4"), Some(7.0));
        assert_eq!(evaluate("10 / 4"), Some(2.5));
        assert_eq!(evaluate("3 +"), None);
        assert_eq!(evaluate("a + b"), None);
    }

    #[test]
    fn formats_results() {
        assert_eq!(format_result(7.0), "7");
        assert_eq!(format_result(2.5), "2.5");
    }
}
