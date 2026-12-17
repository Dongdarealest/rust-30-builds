//! Day 21: reading and writing files.
//!
//! The Toolbox gets a memory: tasks saved as plain lines in a text
//! file, `[x]` done and `[ ]` open, loaded back on the next run.

use std::fs;
use std::io;
use std::path::Path;

/// One task, as saved on one line of the file.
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

/// Load tasks from `path`. A missing file means an empty list,
/// not an error: first run is a normal state.
pub fn load_tasks(path: &Path) -> io::Result<Vec<Task>> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(parse_tasks(&text)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(error),
    }
}

/// How many tasks are still open.
pub fn count_open(tasks: &[Task]) -> usize {
    tasks.iter().filter(|task| !task.done).count()
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day21 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: one line per task, `[x] title` or `[ ] title`,
/// every line ending in a newline. Empty list, empty string.
pub fn serialize_tasks(_tasks: &[Task]) -> String {
    todo!("build one String, one line per task")
}

/// Exercise 2: parse the saved format back. Skip blank lines and
/// lines without a `[x] ` or `[ ] ` prefix.
pub fn parse_tasks(_text: &str) -> Vec<Task> {
    todo!("lines, strip_prefix, skip the rest")
}

/// Exercise 3: save tasks to `path`, replacing any old file.
pub fn save_tasks(_path: &Path, _tasks: &[Task]) -> io::Result<()> {
    todo!("fs::write the serialized tasks")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_missing_file_is_empty() {
        let path = std::env::temp_dir().join("day21-missing-tasks.txt");
        let _ = fs::remove_file(&path);
        assert_eq!(load_tasks(&path).unwrap(), Vec::new());
    }

    #[test]
    fn count_open_counts_only_open() {
        let tasks = vec![
            Task::new("write"),
            Task {
                title: "ship".to_string(),
                done: true,
            },
        ];
        assert_eq!(count_open(&tasks), 1);
        assert_eq!(count_open(&[]), 0);
    }
}
