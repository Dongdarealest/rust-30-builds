//! Day 17: modules and project layout.
//!
//! `lib.rs` stays thin: declare modules, re-export the public surface.

pub mod stats;
pub mod text;

pub use text::slug;

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day17 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: `"Hello Rust [hello-rust]"`, title plus its slug.
pub fn headline(title: &str) -> String {
    format!("{title} [{}]", text::slug(title))
}

/// Exercise 2: `"mean: 2.50"` with two decimals, or `"mean: n/a"`.
pub fn report(values: &[f64]) -> String {
    match stats::mean(values) {
        Some(mean) => format!("mean: {mean:.2}"),
        None => "mean: n/a".to_string(),
    }
}

/// Exercise 3: the slug, shouted: `"HELLO-RUST"`.
pub fn shout_slug(title: &str) -> String {
    text::slug(title).to_uppercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn re_export_works() {
        assert_eq!(slug("Hello Rust"), "hello-rust");
        assert_eq!(text::slug("Hello Rust"), "hello-rust");
    }

    #[test]
    fn modules_are_reachable() {
        assert_eq!(stats::mean(&[2.0, 4.0]), Some(3.0));
        assert_eq!(stats::range_i32(&[5]), Some((5, 5)));
    }
}
