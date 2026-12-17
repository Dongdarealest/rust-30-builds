//! Day 20: milestone, a tested library.
//!
//! The Toolbox core after stage 4: tasks with tags, counted with a
//! `HashMap`, summarized through a trait, guarded by unit,
//! integration, and doc tests.

use std::collections::HashMap;

/// One task with its tags.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
    pub tags: Vec<String>,
}

/// Anything that can summarize itself in one line.
pub trait Summary {
    fn summary(&self) -> String;
}

/// The library core: one owner for every task.
///
/// ```
/// use day20::{Summary, TaskList};
/// let mut list = TaskList::new();
/// list.add("write", &["rust"]);
/// assert_eq!(list.summary(), "1 open, 0 done");
/// ```
#[derive(Debug, Default)]
pub struct TaskList {
    pub tasks: Vec<Task>,
}

impl TaskList {
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    /// Add a task with tags. Titles may repeat; tags are owned copies.
    pub fn add(&mut self, title: &str, tags: &[&str]) {
        self.tasks.push(Task {
            title: title.to_string(),
            done: false,
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
        });
    }

    /// Complete the first task with this title. `false` if none.
    pub fn complete(&mut self, title: &str) -> bool {
        match self.tasks.iter_mut().find(|task| task.title == title) {
            Some(task) => {
                task.done = true;
                true
            }
            None => false,
        }
    }

    /// How often each tag appears across all tasks.
    pub fn tag_counts(&self) -> HashMap<String, usize> {
        let mut counts = HashMap::new();
        for task in &self.tasks {
            for tag in &task.tags {
                *counts.entry(tag.clone()).or_insert(0) += 1;
            }
        }
        counts
    }
}

impl Summary for TaskList {
    fn summary(&self) -> String {
        let done = self.tasks.iter().filter(|task| task.done).count();
        let open = self.tasks.len() - done;
        format!("{open} open, {done} done")
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day20 -- --ignored
// ---------------------------------------------------------------------

impl TaskList {
    /// Exercise 1: remove every done task, return how many were removed.
    pub fn remove_done(&mut self) -> usize {
        let before = self.tasks.len();
        self.tasks.retain(|task| !task.done);
        before - self.tasks.len()
    }

    /// Exercise 2: titles of tasks carrying this tag, insertion order.
    pub fn tasks_with_tag(&self, tag: &str) -> Vec<&str> {
        self.tasks
            .iter()
            .filter(|task| task.tags.iter().any(|t| t == tag))
            .map(|task| task.title.as_str())
            .collect()
    }
}

/// Exercise 3: percent done as a whole number, `0` for an empty list.
pub fn completion_percent(list: &TaskList) -> u32 {
    if list.tasks.is_empty() {
        return 0;
    }
    let done = list.tasks.iter().filter(|task| task.done).count();
    (done * 100 / list.tasks.len()) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TaskList {
        let mut list = TaskList::new();
        list.add("write", &["rust", "cli"]);
        list.add("ship", &["rust"]);
        list
    }

    #[test]
    fn summary_counts_open_and_done() {
        let mut list = sample();
        assert_eq!(list.summary(), "2 open, 0 done");
        assert!(list.complete("write"));
        assert_eq!(list.summary(), "1 open, 1 done");
        assert!(!list.complete("nope"));
    }

    #[test]
    fn tag_counts_aggregate() {
        let counts = sample().tag_counts();
        assert_eq!(counts.get("rust"), Some(&2));
        assert_eq!(counts.get("cli"), Some(&1));
        assert_eq!(counts.get("go"), None);
    }
}
