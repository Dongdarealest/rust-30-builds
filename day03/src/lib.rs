//! Day 3: numbers, tuples, arrays, and slices.

/// Smallest and largest value in a slice, as a tuple.
///
/// Returns `None` for an empty slice instead of crashing.
/// `Option` gets its full day later; for now read it as "maybe a value".
pub fn min_max(values: &[i32]) -> Option<(i32, i32)> {
    let first = *values.first()?;
    let mut min = first;
    let mut max = first;
    for &value in values {
        if value < min {
            min = value;
        }
        if value > max {
            max = value;
        }
    }
    Some((min, max))
}

/// Average of a slice as `f64`, or `None` when empty.
pub fn average(values: &[i32]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    let sum: i64 = values.iter().map(|&v| i64::from(v)).sum();
    Some(sum as f64 / values.len() as f64)
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day03 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: count how many values in the slice are positive.
pub fn count_positive(values: &[i32]) -> usize {
    let mut count = 0;
    for &value in values {
        if value > 0 {
            count += 1;
        }
    }
    count
}

/// Exercise 2: return the first and last value as a tuple,
/// or `None` when the slice is empty.
///
/// Hint: `values.first()` and `values.last()` return `Option<&i32>`.
pub fn first_last(values: &[i32]) -> Option<(i32, i32)> {
    match (values.first(), values.last()) {
        (Some(&first), Some(&last)) => Some((first, last)),
        _ => None,
    }
}

/// Exercise 3: double every value into a new `Vec<i32>`.
///
/// Hint: `values.iter().map(|&v| v * 2).collect()`.
pub fn doubled(values: &[i32]) -> Vec<i32> {
    values.iter().map(|&v| v * 2).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn min_max_finds_extremes() {
        assert_eq!(min_max(&[3, 1, 4, 1, 5]), Some((1, 5)));
        assert_eq!(min_max(&[]), None);
        assert_eq!(min_max(&[7]), Some((7, 7)));
    }

    #[test]
    fn average_handles_empty() {
        assert_eq!(average(&[2, 4, 6]), Some(4.0));
        assert_eq!(average(&[]), None);
    }
}
