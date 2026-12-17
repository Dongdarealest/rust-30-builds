//! Day 24: CLI polish, help, flags, exit codes.
//!
//! Manners at the boundary: `--help` succeeds, unknown flags fail
//! fast by name, every error ends with the line that unblocks you.

/// Parsed command line: one command, its arguments, global flags.
#[derive(Debug, Clone, PartialEq)]
pub struct Cli {
    pub command: String,
    pub args: Vec<String>,
    pub verbose: bool,
}

/// Commands the Toolbox understands.
pub const COMMANDS: [&str; 4] = ["add", "list", "done", "help"];

/// Is this a command the Toolbox knows?
pub fn is_known_command(command: &str) -> bool {
    COMMANDS.contains(&command)
}

/// Exit code for a finished run: 0 success, 1 user mistake.
pub fn run_exit_code(ok: bool) -> i32 {
    if ok {
        0
    } else {
        1
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day24 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: parse arguments (without the program name).
/// `-v` and `--verbose` set the flag anywhere. `-h` and `--help`
/// mean command `help`. Any other word starting with `-` is an
/// error naming it. First plain word is the command, the rest are
/// its arguments. No command is an error.
pub fn parse_cli(args: &[String]) -> Result<Cli, String> {
    let mut cli = Cli {
        command: String::new(),
        args: Vec::new(),
        verbose: false,
    };
    for arg in args {
        match arg.as_str() {
            "-v" | "--verbose" => cli.verbose = true,
            "-h" | "--help" => {
                if cli.command.is_empty() {
                    cli.command = "help".to_string();
                } else {
                    cli.args.push(arg.clone());
                }
            }
            flag if flag.starts_with('-') && cli.command.is_empty() => {
                return Err(format!("unknown flag: {flag}"));
            }
            word => {
                if cli.command.is_empty() {
                    cli.command = word.to_string();
                } else {
                    cli.args.push(word.to_string());
                }
            }
        }
    }
    if cli.command.is_empty() {
        return Err("missing command".to_string());
    }
    Ok(cli)
}

/// Exercise 2: help text. Must contain `Usage: toolbox <command>`,
/// every command name, and `--verbose`.
pub fn help_text() -> String {
    "Usage: toolbox <command> [args] [--verbose]\n\nCommands:\n  add <title>   Add a task\n  list          List tasks\n  done <n>      Complete task number n\n  help          Show this help\n\nFlags:\n  -v, --verbose   Print extra detail\n  -h, --help      Show this help"
        .to_string()
}

/// Exercise 3: format an error for stderr, exactly:
/// `error: MESSAGE` then `Try 'toolbox --help'.` on its own line.
pub fn format_error(message: &str) -> String {
    format!("error: {message}\nTry 'toolbox --help'.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_commands_are_fixed() {
        assert!(is_known_command("add"));
        assert!(!is_known_command("delete"));
        assert_eq!(run_exit_code(true), 0);
        assert_eq!(run_exit_code(false), 1);
    }
}
