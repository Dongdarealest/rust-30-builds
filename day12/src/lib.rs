//! Day 12: methods and associated functions.

/// One Toolbox task, now with behavior.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
    pub priority: u8,
}

impl Task {
    /// Associated function: the constructor convention.
    pub fn new(title: &str, priority: u8) -> Self {
        Self {
            title: title.to_string(),
            done: false,
            priority,
        }
    }

    /// Mark done. `&mut self` says mutation out loud.
    pub fn complete(&mut self) {
        self.done = true;
    }

    /// Read-only method: borrows, changes nothing.
    pub fn is_open(&self) -> bool {
        !self.done
    }

    /// Urgent means priority 1 and still open.
    pub fn is_urgent(&self) -> bool {
        self.priority == 1 && self.is_open()
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day12 -- --ignored
// ---------------------------------------------------------------------

impl Task {
    /// Exercise 1: flip done, return the new value.
    pub fn toggle(&mut self) -> bool {
        self.done = !self.done;
        self.done
    }

    /// Exercise 2: rename to the trimmed title. Empty after
    /// trimming is rejected: keep the old title, return `false`.
    pub fn rename(&mut self, title: &str) -> bool {
        let title = title.trim();
        if title.is_empty() {
            return false;
        }
        self.title = title.to_string();
        true
    }

    /// Exercise 3: `"[x] title (P1)"` style label, like Day 11.
    pub fn label(&self) -> String {
        let mark = if self.done { "[x]" } else { "[ ]" };
        format!("{mark} {} (P{})", self.title, self.priority)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_builds_an_open_task() {
        let task = Task::new("ship", 1);
        assert!(task.is_open());
        assert_eq!(task.priority, 1);
    }

    #[test]
    fn complete_marks_done() {
        let mut task = Task::new("ship", 2);
        task.complete();
        assert!(!task.is_open());
    }

    #[test]
    fn urgent_needs_priority_one_and_open() {
        let mut task = Task::new("now", 1);
        assert!(task.is_urgent());
        task.complete();
        assert!(!task.is_urgent());
    }
}
