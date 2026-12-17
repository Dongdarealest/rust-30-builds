//! Day 13: enums and pattern matching.

/// Task priority as a type, not a bare number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

/// Task status as a type, not a string.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Open,
    Doing,
    Done,
}

/// A task with typed priority and status.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub priority: Priority,
    pub status: Status,
}

/// Label for display, one arm per variant.
pub fn priority_label(priority: Priority) -> &'static str {
    match priority {
        Priority::Low => "low",
        Priority::Medium => "medium",
        Priority::High => "high",
    }
}

/// Status label for display.
pub fn status_label(status: Status) -> &'static str {
    match status {
        Status::Open => "open",
        Status::Doing => "doing",
        Status::Done => "done",
    }
}

/// One-line display using both labels.
pub fn display(task: &Task) -> String {
    format!(
        "{} [{}] ({})",
        task.title,
        status_label(task.status),
        priority_label(task.priority)
    )
}

/// Is this task finished?
pub fn is_done(task: &Task) -> bool {
    task.status == Status::Done
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day13 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: sort weight, High 3, Medium 2, Low 1.
pub fn priority_weight(priority: Priority) -> u8 {
    match priority {
        Priority::Low => 1,
        Priority::Medium => 2,
        Priority::High => 3,
    }
}

/// Exercise 2: advance status, Open to Doing to Done,
/// Done stays Done.
pub fn advance(status: Status) -> Status {
    match status {
        Status::Open => Status::Doing,
        Status::Doing => Status::Done,
        Status::Done => Status::Done,
    }
}

/// Exercise 3: urgent means High priority and not Done.
pub fn is_urgent(task: &Task) -> bool {
    task.priority == Priority::High && task.status != Status::Done
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_cover_variants() {
        assert_eq!(priority_label(Priority::High), "high");
        assert_eq!(status_label(Status::Doing), "doing");
    }

    #[test]
    fn display_uses_labels() {
        let task = Task {
            title: "ship".to_string(),
            priority: Priority::High,
            status: Status::Open,
        };
        assert_eq!(display(&task), "ship [open] (high)");
        assert!(!is_done(&task));
    }
}
