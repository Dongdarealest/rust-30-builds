//! Day 14: Option and Result in depth.

/// Task priority, from Day 13.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

/// A task with a done flag.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

/// Parse a priority word. Failure carries a readable message.
pub fn parse_priority(word: &str) -> Result<Priority, String> {
    match word {
        "low" => Ok(Priority::Low),
        "medium" => Ok(Priority::Medium),
        "high" => Ok(Priority::High),
        other => Err(format!("unknown priority: {other}")),
    }
}

/// First open task, if any. Absence is `None`, not a crash.
pub fn first_open(tasks: &[Task]) -> Option<&Task> {
    tasks.iter().find(|task| !task.done)
}

/// Title of the first open task, or a friendly fallback.
pub fn next_title(tasks: &[Task]) -> String {
    match first_open(tasks) {
        Some(task) => task.title.clone(),
        None => "all done".to_string(),
    }
}

/// Parse a count, propagating the error with a better message.
pub fn parse_count(text: &str) -> Result<u32, String> {
    text.parse::<u32>()
        .map_err(|_| format!("not a count: {text}"))
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day14 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: find a task by exact title.
pub fn find_task<'a>(tasks: &'a [Task], title: &str) -> Option<&'a Task> {
    tasks.iter().find(|task| task.title == title)
}

/// Exercise 2: divide, but zero is an error, not a panic.
/// Error message: `"cannot divide by zero"`.
pub fn divide(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        return Err("cannot divide by zero".to_string());
    }
    Ok(a / b)
}

/// Exercise 3: parse `"yes"` and `"no"` into a bool.
/// Anything else errors with `"unknown answer: {word}"`.
pub fn parse_yes_no(word: &str) -> Result<bool, String> {
    match word {
        "yes" => Ok(true),
        "no" => Ok(false),
        other => Err(format!("unknown answer: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_priority_reads_words() {
        assert_eq!(parse_priority("high"), Ok(Priority::High));
        assert_eq!(
            parse_priority("urgent"),
            Err("unknown priority: urgent".to_string())
        );
    }

    #[test]
    fn first_open_skips_done() {
        let tasks = vec![
            Task {
                title: "a".to_string(),
                done: true,
            },
            Task {
                title: "b".to_string(),
                done: false,
            },
        ];
        assert_eq!(next_title(&tasks), "b");
        assert_eq!(next_title(&[]), "all done");
    }

    #[test]
    fn parse_count_maps_the_error() {
        assert_eq!(parse_count("7"), Ok(7));
        assert_eq!(parse_count("x"), Err("not a count: x".to_string()));
    }
}
