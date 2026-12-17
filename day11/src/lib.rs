//! Day 11: structs, your own types.

/// One Toolbox task: the first real type of the course.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
    pub priority: u8,
}

/// Build a task with field init shorthand.
pub fn make_task(title: String, priority: u8) -> Task {
    Task {
        title,
        done: false,
        priority,
    }
}

/// Copy a task with a new title, struct update syntax.
pub fn renamed(task: &Task, title: String) -> Task {
    Task {
        title,
        done: task.done,
        priority: task.priority,
    }
}

/// One-line display of a task, borrowing every field.
pub fn display(task: &Task) -> String {
    let mark = if task.done { "[x]" } else { "[ ]" };
    format!("{mark} {} (P{})", task.title, task.priority)
}

/// Is this task still open?
pub fn is_open(task: &Task) -> bool {
    !task.done
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day11 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: a fresh task from a title: not done, priority 2.
pub fn new_task(title: &str) -> Task {
    Task {
        title: title.to_string(),
        done: false,
        priority: 2,
    }
}

/// Exercise 2: same task, new priority, using update syntax.
/// The original is consumed.
pub fn with_priority(task: Task, priority: u8) -> Task {
    Task { priority, ..task }
}

/// Exercise 3: describe a task as `"open: {title}"` or
/// `"done: {title}"`.
pub fn describe(task: &Task) -> String {
    let state = if task.done { "done" } else { "open" };
    format!("{state}: {}", task.title)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn make_task_sets_fields() {
        let task = make_task("ship".to_string(), 1);
        assert_eq!(task.title, "ship");
        assert!(!task.done);
        assert_eq!(task.priority, 1);
    }

    #[test]
    fn renamed_keeps_the_rest() {
        let task = make_task("old".to_string(), 3);
        let task = renamed(&task, "new".to_string());
        assert_eq!(task.title, "new");
        assert_eq!(task.priority, 3);
    }

    #[test]
    fn display_shows_mark_and_priority() {
        let mut task = make_task("write".to_string(), 2);
        assert_eq!(display(&task), "[ ] write (P2)");
        task.done = true;
        assert_eq!(display(&task), "[x] write (P2)");
    }

    #[test]
    fn is_open_reads_the_flag() {
        let task = make_task("x".to_string(), 2);
        assert!(is_open(&task));
    }
}
