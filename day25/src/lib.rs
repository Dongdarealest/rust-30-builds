//! Day 25: milestone, the Toolbox takes shape.
//!
//! Files, config, friendly errors, and CLI manners wired into one
//! pure core: arguments and tasks in, text or error out.

/// One task in the store.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
}

impl Task {
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            done: false,
        }
    }
}

/// Serialize tasks, one `[x] title` or `[ ] title` line each.
/// ```
/// use day25::{serialize_tasks, Task};
/// assert_eq!(serialize_tasks(&[Task::new("write")]), "[ ] write\n");
/// ```
pub fn serialize_tasks(tasks: &[Task]) -> String {
    let mut out = String::new();
    for task in tasks {
        out.push_str(if task.done { "[x] " } else { "[ ] " });
        out.push_str(&task.title);
        out.push('\n');
    }
    out
}

/// Parse the saved format back, skipping unknown lines.
pub fn parse_tasks(text: &str) -> Vec<Task> {
    let mut tasks = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.strip_prefix("[x] ") {
            tasks.push(Task {
                title: title.to_string(),
                done: true,
            });
        } else if let Some(title) = line.strip_prefix("[ ] ") {
            tasks.push(Task::new(title));
        }
    }
    tasks
}

/// Run one command against the store. The shell prints the text
/// or the friendly error; saving is the shell's job after `Ok`.
pub fn run(tasks: &mut Vec<Task>, args: &[&str]) -> Result<String, String> {
    match args {
        ["add", title] => add_task(tasks, title),
        ["list"] => Ok(list_tasks(tasks)),
        ["done", number] => match number.parse::<usize>() {
            Ok(n) => complete_task(tasks, n),
            Err(_) => Err(format!("\"{number}\" is not a task number")),
        },
        ["help"] => Ok("Usage: toolbox <command>\nCommands: add, list, done, help".to_string()),
        [] => Err("missing command".to_string()),
        [other, ..] => Err(format!("unknown command: {other}")),
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day25 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: add a task. Trim the title; empty is an error.
/// Success text: `added: TITLE`
pub fn add_task(tasks: &mut Vec<Task>, title: &str) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("title must not be empty".to_string());
    }
    tasks.push(Task::new(title));
    Ok(format!("added: {title}"))
}

/// Exercise 2: list tasks numbered from 1, `1. [ ] write` per
/// line. An empty store lists as `no tasks yet`.
pub fn list_tasks(tasks: &[Task]) -> String {
    if tasks.is_empty() {
        return "no tasks yet".to_string();
    }
    tasks
        .iter()
        .enumerate()
        .map(|(i, task)| {
            format!(
                "{}. [{}] {}",
                i + 1,
                if task.done { "x" } else { " " },
                task.title
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Exercise 3: complete task number `n`, counting from 1.
/// Success text: `done: TITLE`. Out of range is an error
/// naming the number.
pub fn complete_task(tasks: &mut [Task], n: usize) -> Result<String, String> {
    if n == 0 || n > tasks.len() {
        return Err(format!("no task number {n}"));
    }
    let task = &mut tasks[n - 1];
    task.done = true;
    Ok(format!("done: {}", task.title))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_format_round_trips() {
        let tasks = vec![
            Task::new("write"),
            Task {
                title: "ship".to_string(),
                done: true,
            },
        ];
        assert_eq!(parse_tasks(&serialize_tasks(&tasks)), tasks);
    }

    #[test]
    fn unknown_command_is_friendly() {
        let mut tasks = Vec::new();
        assert_eq!(
            run(&mut tasks, &["bogus"]),
            Err("unknown command: bogus".to_string())
        );
        assert!(run(&mut tasks, &["help"]).unwrap().contains("Usage:"));
    }
}
