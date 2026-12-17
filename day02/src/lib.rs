//! Day 2: functions, expressions, and control flow.

/// Convert Celsius to Fahrenheit.
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

/// Describe a temperature with an `if` expression.
pub fn describe_temperature(celsius: f64) -> &'static str {
    if celsius >= 30.0 {
        "hot"
    } else if celsius >= 20.0 {
        "warm"
    } else if celsius >= 10.0 {
        "cool"
    } else {
        "cold"
    }
}

/// Sum every integer from 1 to `n` with a `for` loop.
pub fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 1..=n {
        total += i;
    }
    total
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day02 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: convert Fahrenheit back to Celsius.
///
/// Formula: `(fahrenheit - 32.0) * 5.0 / 9.0`.
pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

/// Exercise 2: return the larger of two numbers using an `if` expression.
pub fn larger(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

/// Exercise 3: count down from `n` to 1 and return how many steps that is,
/// using a `loop` with `break`.
///
/// `countdown_steps(5)` returns 5. `countdown_steps(0)` returns 0.
pub fn countdown_steps(n: u32) -> u32 {
    let mut remaining = n;
    let mut steps = 0;
    loop {
        if remaining == 0 {
            break;
        }
        remaining -= 1;
        steps += 1;
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_known_points() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn describes_bands() {
        assert_eq!(describe_temperature(35.0), "hot");
        assert_eq!(describe_temperature(25.0), "warm");
        assert_eq!(describe_temperature(15.0), "cool");
        assert_eq!(describe_temperature(5.0), "cold");
    }

    #[test]
    fn sums_ranges() {
        assert_eq!(sum_to(0), 0);
        assert_eq!(sum_to(5), 15);
        assert_eq!(sum_to(100), 5050);
    }
}
