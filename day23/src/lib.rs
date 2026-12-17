//! Day 23: errors users can understand.
//!
//! One error type for the whole Toolbox: typed inside the program,
//! one friendly sentence and a meaningful exit code outside it.

use std::fmt;

/// Everything that can go wrong in the Toolbox.
#[derive(Debug)]
pub enum ToolboxError {
    /// The user named something that does not exist.
    NotFound(String),
    /// The user typed something we cannot accept.
    InvalidInput(String),
    /// The environment failed us: disk, permissions, missing file.
    Io(std::io::Error),
}

impl fmt::Display for ToolboxError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolboxError::NotFound(name) => write!(f, "not found: {name}"),
            ToolboxError::InvalidInput(why) => write!(f, "invalid input: {why}"),
            ToolboxError::Io(error) => write!(f, "file problem: {error}"),
        }
    }
}

impl std::error::Error for ToolboxError {}

impl From<std::io::Error> for ToolboxError {
    fn from(error: std::io::Error) -> Self {
        ToolboxError::Io(error)
    }
}

/// Read a whole file, with IO errors converted by `?`.
pub fn read_text(path: &std::path::Path) -> Result<String, ToolboxError> {
    Ok(std::fs::read_to_string(path)?)
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day23 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: one friendly sentence with a next step, exactly:
/// NotFound: `No task named "x". Run list to see your tasks.`
/// InvalidInput: `That input does not work: why. Check and retry.`
/// Io: `Could not use the data file. Check the path and permissions.`
pub fn friendly_message(error: &ToolboxError) -> String {
    match error {
        ToolboxError::NotFound(name) => {
            format!("No task named \"{name}\". Run list to see your tasks.")
        }
        ToolboxError::InvalidInput(why) => {
            format!("That input does not work: {why}. Check and retry.")
        }
        ToolboxError::Io(_) => {
            "Could not use the data file. Check the path and permissions.".to_string()
        }
    }
}

/// Exercise 2: exit code by kind. User mistakes are 1,
/// environment problems are 2.
pub fn exit_code(error: &ToolboxError) -> i32 {
    match error {
        ToolboxError::NotFound(_) | ToolboxError::InvalidInput(_) => 1,
        ToolboxError::Io(_) => 2,
    }
}

/// Exercise 3: parse a positive whole number. Zero, negatives,
/// and non-numbers are `InvalidInput` naming the bad text.
pub fn parse_positive(text: &str) -> Result<u32, ToolboxError> {
    match text.trim().parse::<i64>() {
        Ok(value) if value > 0 => Ok(value as u32),
        _ => Err(ToolboxError::InvalidInput(format!(
            "\"{text}\" is not a positive number"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_names_the_problem() {
        let error = ToolboxError::NotFound("ship".to_string());
        assert_eq!(error.to_string(), "not found: ship");
    }

    #[test]
    fn io_errors_convert_with_question_mark() {
        let path = std::env::temp_dir().join("day23-missing.txt");
        let _ = std::fs::remove_file(&path);
        assert!(matches!(read_text(&path), Err(ToolboxError::Io(_))));
    }
}
