//! Day 4: command line input and parsing.

/// Parse one argument as an `i32`, returning `None` on bad input.
pub fn parse_number(text: &str) -> Option<i32> {
    text.trim().parse::<i32>().ok()
}

/// Sum every argument that parses as a number, skipping the rest.
///
/// This mirrors a CLI that tolerates flags mixed with values.
pub fn sum_args(args: &[String]) -> i32 {
    let mut total = 0;
    for arg in args {
        if let Some(value) = parse_number(arg) {
            total += value;
        }
    }
    total
}

/// The command name from raw CLI arguments, skipping the program name.
///
/// `args` here includes the program name at index 0, exactly like
/// `std::env::args().collect::<Vec<_>>()`.
pub fn command_name(args: &[String]) -> Option<&str> {
    args.get(1).map(String::as_str)
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day04 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: parse a float argument, `None` on bad input.
pub fn parse_float(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok()
}

/// Exercise 2: count how many arguments parse as numbers.
pub fn count_numbers(args: &[String]) -> usize {
    args.iter().filter(|a| parse_number(a).is_some()).count()
}

/// Exercise 3: join arguments after the program name with single spaces.
///
/// `join_args(&["tool".into(), "a".into(), "b".into()])` returns `"a b"`.
/// With only a program name it returns an empty string.
pub fn join_args(args: &[String]) -> String {
    args.iter().skip(1).cloned().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn owned(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn parses_and_rejects() {
        assert_eq!(parse_number("42"), Some(42));
        assert_eq!(parse_number("  -7 "), Some(-7));
        assert_eq!(parse_number("four"), None);
    }

    #[test]
    fn sums_only_numbers() {
        assert_eq!(sum_args(&owned(&["1", "x", "2", "--fast", "3"])), 6);
    }

    #[test]
    fn reads_command_name() {
        assert_eq!(command_name(&owned(&["toolbox", "greet"])), Some("greet"));
        assert_eq!(command_name(&owned(&["toolbox"])), None);
    }
}
