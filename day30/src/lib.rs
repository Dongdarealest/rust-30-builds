//! Day 30: milestone, ship Toolbox v1.0.
//!
//! The complete Toolbox core: pure functions, arguments and
//! tasks in, text or friendly error out. `src/main.rs` is the
//! thin shell: load file, run, print, save, exit code.

use std::fs;
use std::io;
use std::path::Path;

/// Toolbox version shipped on Day 30.
pub const VERSION: &str = "1.0.0";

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
///
/// ```
/// use day30::{serialize_tasks, Task};
/// assert_eq!(serialize_tasks(&[Task::new("ship")]), "[ ] ship\n");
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

/// Load tasks; a missing file is an empty list, first run is
/// a normal state.
pub fn load_tasks(path: &Path) -> io::Result<Vec<Task>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(parse_tasks(&text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// Save tasks, replacing any old file.
pub fn save_tasks(path: &Path, tasks: &[Task]) -> io::Result<()> {
    fs::write(path, serialize_tasks(tasks))
}

/// Add a task. Trim the title; empty is an error.
pub fn add_task(tasks: &mut Vec<Task>, title: &str) -> Result<String, String> {
    let title = title.trim();
    if title.is_empty() {
        return Err("task title is empty".to_string());
    }
    tasks.push(Task::new(title));
    Ok(format!("added: {title}"))
}

/// List tasks numbered from 1. Empty store: `no tasks yet`.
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

/// Complete task number `n`, counting from 1.
pub fn complete_task(tasks: &mut [Task], n: usize) -> Result<String, String> {
    if n == 0 || n > tasks.len() {
        return Err(format!("no task number {n}"));
    }
    tasks[n - 1].done = true;
    Ok(format!("done: {}", tasks[n - 1].title))
}

/// Help text: every command, one screen.
pub fn help_text() -> String {
    "Usage: toolbox <command>\nCommands:\n  add <title>   add a task\n  list          list tasks\n  done <n>      complete task n\n  stats         done, open, total\n  export        markdown checklist\n  version       print version\n  help          this text".to_string()
}

/// Run one command against the store.
pub fn run(tasks: &mut Vec<Task>, args: &[&str]) -> Result<String, String> {
    match args {
        ["add", title] => add_task(tasks, title),
        ["list"] => Ok(list_tasks(tasks)),
        ["done", number] => match number.parse::<usize>() {
            Ok(n) => complete_task(tasks, n),
            Err(_) => Err(format!("\"{number}\" is not a task number")),
        },
        ["version"] => Ok(format!("toolbox {VERSION}")),
        ["help"] => Ok(help_text()),
        [] => Err("missing command, try: toolbox help".to_string()),
        [other, ..] => Err(format!("unknown command: {other}, try: toolbox help")),
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day30 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: statistics line, for example
/// `1 done, 2 open, 3 total`.
pub fn toolbox_stats(tasks: &[Task]) -> String {
    let done = tasks.iter().filter(|task| task.done).count();
    let open = tasks.len() - done;
    format!("{done} done, {open} open, {} total", tasks.len())
}

/// Exercise 2: markdown export. First line `# Tasks`, then one
/// `- [x] title` or `- [ ] title` line per task.
pub fn export_markdown(tasks: &[Task]) -> String {
    let mut out = String::from("# Tasks");
    for task in tasks {
        out.push_str(if task.done { "\n- [x] " } else { "\n- [ ] " });
        out.push_str(&task.title);
    }
    out
}

/// Exercise 3: release notes. Heading `## Toolbox VERSION`,
/// blank line, one `- highlight` bullet per highlight.
pub fn release_notes(version: &str, highlights: &[&str]) -> String {
    let mut out = format!("## Toolbox {version}");
    if !highlights.is_empty() {
        out.push('\n');
        for highlight in highlights {
            out.push_str(&format!("\n- {highlight}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_journey_end_to_end() {
        let mut tasks = Vec::new();
        assert_eq!(run(&mut tasks, &["add", "write"]).unwrap(), "added: write");
        assert_eq!(run(&mut tasks, &["add", "ship"]).unwrap(), "added: ship");
        assert_eq!(
            run(&mut tasks, &["list"]).unwrap(),
            "1. [ ] write\n2. [ ] ship"
        );
        assert_eq!(run(&mut tasks, &["done", "1"]).unwrap(), "done: write");
        assert_eq!(
            run(&mut tasks, &["list"]).unwrap(),
            "1. [x] write\n2. [ ] ship"
        );
        assert_eq!(parse_tasks(&serialize_tasks(&tasks)), tasks);
    }

    #[test]
    fn version_and_help_ship() {
        let mut tasks = Vec::new();
        assert_eq!(run(&mut tasks, &["version"]).unwrap(), "toolbox 1.0.0");
        assert!(run(&mut tasks, &["help"]).unwrap().contains("Usage:"));
        assert!(run(&mut tasks, &[]).is_err());
        assert!(run(&mut tasks, &["bogus"]).is_err());
    }
}
