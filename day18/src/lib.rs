//! Day 18: traits, shared behavior.

/// Anything that can label itself. `shout` comes for free.
pub trait Label {
    fn label(&self) -> String;

    fn shout(&self) -> String {
        self.label().to_uppercase()
    }
}

/// A task from the Day 15 core, now with a label.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

impl Label for Task {
    fn label(&self) -> String {
        let mark = if self.done { "x" } else { " " };
        format!("[{mark}] {}", self.title)
    }
}

/// A free-form note.
#[derive(Debug, Clone, PartialEq)]
pub struct Note {
    pub text: String,
}

/// Accept any labeled thing, mixed types included.
pub fn announce(item: &dyn Label) -> String {
    format!(">> {}", item.label())
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day18 -- --ignored
// ---------------------------------------------------------------------

impl Label for Note {
    /// Exercise 1: `"note: buy milk"`.
    fn label(&self) -> String {
        format!("note: {}", self.text)
    }
}

/// Exercise 2: labels of every item, in order.
pub fn labels_of<T: Label>(items: &[T]) -> Vec<String> {
    items.iter().map(|item| item.label()).collect()
}

/// Exercise 3: the longest label; ties keep the first. `None` if empty.
pub fn longest_label<T: Label>(items: &[T]) -> Option<String> {
    let mut best: Option<String> = None;
    for item in items {
        let label = item.label();
        if best
            .as_ref()
            .is_none_or(|current| label.len() > current.len())
        {
            best = Some(label);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(title: &str, done: bool) -> Task {
        Task {
            title: title.to_string(),
            done,
        }
    }

    #[test]
    fn task_labels() {
        assert_eq!(task("write", false).label(), "[ ] write");
        assert_eq!(task("write", true).label(), "[x] write");
    }

    #[test]
    fn default_method_shouts() {
        assert_eq!(task("write", false).shout(), "[ ] WRITE");
    }

    #[test]
    fn announce_takes_dyn() {
        assert_eq!(announce(&task("ship", true)), ">> [x] ship");
    }
}
