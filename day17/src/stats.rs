//! Small statistics helpers.

/// Mean of the values, `None` when empty.
pub fn mean(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

/// Smallest and largest value, `None` when empty.
pub fn range_i32(values: &[i32]) -> Option<(i32, i32)> {
    match (values.iter().min(), values.iter().max()) {
        (Some(&lo), Some(&hi)) => Some((lo, hi)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_and_range() {
        assert_eq!(mean(&[1.0, 2.0, 3.0]), Some(2.0));
        assert_eq!(mean(&[]), None);
        assert_eq!(range_i32(&[3, 1, 2]), Some((1, 3)));
        assert_eq!(range_i32(&[]), None);
    }
}
