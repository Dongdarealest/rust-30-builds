//! Day 10: milestone, the text Toolbox.

/// URL slug for a title. Same rules as Day 8, now a Toolbox command.
pub fn slug_command(title: &str) -> String {
    let mut slug = String::new();
    for ch in title.chars() {
        if ch.is_alphanumeric() {
            slug.extend(ch.to_lowercase());
        } else if ch.is_whitespace() && !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_string()
}

/// Word and character counts for a text, borrowed inspection.
pub fn text_stats(text: &str) -> (usize, usize) {
    (text.split_whitespace().count(), text.chars().count())
}

/// The longest line in a text, borrowed with zero copying.
pub fn longest_line(text: &str) -> &str {
    let mut longest = "";
    for line in text.lines() {
        if line.len() > longest.len() {
            longest = line;
        }
    }
    longest
}

/// Run one text command by name, like the final CLI dispatch.
///
/// Commands: `slug`, `words`, `longest`. Unknown commands
/// return `None` so the caller can print a helpful error.
pub fn run_text_command(command: &str, input: &str) -> Option<String> {
    match command {
        "slug" => Some(slug_command(input)),
        "words" => Some(text_stats(input).0.to_string()),
        "longest" => Some(longest_line(input).to_string()),
        _ => None,
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day10 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: add a `shout` command to the dispatch:
/// uppercase the input and append `!`.
///
/// Implement it standalone here; Day 11 wires it into the CLI.
pub fn shout_command(input: &str) -> String {
    format!("{}!", input.to_uppercase())
}

/// Exercise 2: count lines that contain `needle`, borrowing throughout.
pub fn count_lines_with(text: &str, needle: &str) -> usize {
    text.lines().filter(|line| line.contains(needle)).count()
}

/// Exercise 3: a one-line summary: `"{words} words, {chars} chars"`.
///
/// Reuse `text_stats`.
pub fn summarize(text: &str) -> String {
    let (words, chars) = text_stats(text);
    format!("{words} words, {chars} chars")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_command_works() {
        assert_eq!(slug_command("Ownership Is Fun"), "ownership-is-fun");
    }

    #[test]
    fn stats_count_words_and_chars() {
        assert_eq!(text_stats("hello rust"), (2, 10));
    }

    #[test]
    fn longest_line_borrows() {
        assert_eq!(longest_line("a\nlonger line\nbb"), "longer line");
    }

    #[test]
    fn dispatch_runs_commands() {
        assert_eq!(
            run_text_command("slug", "Hello World"),
            Some("hello-world".to_string())
        );
        assert_eq!(
            run_text_command("words", "one two three"),
            Some("3".to_string())
        );
        assert_eq!(run_text_command("nope", "x"), None);
    }
}
