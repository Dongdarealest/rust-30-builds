//! Day 15: milestone, a task manager core.

/// Task priority, from Day 13.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Priority {
    Low,
    Medium,
    High,
}

/// One task.
#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub title: String,
    pub done: bool,
    pub priority: Priority,
}

/// The task manager core: one owner for every task.
#[derive(Debug, Default)]
pub struct TaskList {
    pub tasks: Vec<Task>,
}

impl TaskList {
    /// Empty list, ready for the CLI.
    pub fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    /// Add a task. Duplicate titles are an error.
    pub fn add(&mut self, title: &str, priority: Priority) -> Result<(), String> {
        if self.tasks.iter().any(|task| task.title == title) {
            return Err(format!("duplicate task: {title}"));
        }
        self.tasks.push(Task {
            title: title.to_string(),
            done: false,
            priority,
        });
        Ok(())
    }

    /// Complete by title. Missing titles are an error.
    pub fn complete(&mut self, title: &str) -> Result<(), String> {
        match self.tasks.iter_mut().find(|task| task.title == title) {
            Some(task) => {
                task.done = true;
                Ok(())
            }
            None => Err(format!("no such task: {title}")),
        }
    }

    /// Titles still open, in insertion order.
    pub fn open_titles(&self) -> Vec<&str> {
        self.tasks
            .iter()
            .filter(|task| !task.done)
            .map(|task| task.title.as_str())
            .collect()
    }

    /// `"2 open, 1 done"` summary line.
    pub fn summary(&self) -> String {
        let done = self.tasks.iter().filter(|task| task.done).count();
        let open = self.tasks.len() - done;
        format!("{open} open, {done} done")
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day15 -- --ignored
// ---------------------------------------------------------------------

impl TaskList {
    /// Exercise 1: remove by title, `true` if one was removed.
    pub fn remove(&mut self, title: &str) -> bool {
        match self.tasks.iter().position(|task| task.title == title) {
            Some(index) => {
                self.tasks.remove(index);
                true
            }
            None => false,
        }
    }

    /// Exercise 2: how many tasks are done.
    pub fn count_done(&self) -> usize {
        self.tasks.iter().filter(|task| task.done).count()
    }

    /// Exercise 3: titles at one priority, insertion order.
    pub fn titles_with(&self, priority: Priority) -> Vec<&str> {
        self.tasks
            .iter()
            .filter(|task| task.priority == priority)
            .map(|task| task.title.as_str())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TaskList {
        let mut list = TaskList::new();
        list.add("write", Priority::High).unwrap();
        list.add("ship", Priority::Low).unwrap();
        list
    }

    #[test]
    fn add_rejects_duplicates() {
        let mut list = sample();
        assert_eq!(
            list.add("write", Priority::Low),
            Err("duplicate task: write".to_string())
        );
    }

    #[test]
    fn complete_and_summary() {
        let mut list = sample();
        list.complete("write").unwrap();
        assert_eq!(list.open_titles(), vec!["ship"]);
        assert_eq!(list.summary(), "1 open, 1 done");
    }

    #[test]
    fn complete_missing_is_an_error() {
        let mut list = sample();
        assert_eq!(list.complete("nope"), Err("no such task: nope".to_string()));
    }
}
