use day24::{format_error, help_text, is_known_command, parse_cli};

fn args(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| word.to_string()).collect()
}

#[test]
fn commands_are_known() {
    assert!(is_known_command("list"));
    assert!(!is_known_command("rm"));
}

#[test]
#[ignore = "exercise: implement parse_cli, then remove #[ignore]"]
fn exercise_parse_cli() {
    let cli = parse_cli(&args(&["--verbose", "add", "write tests"])).unwrap();
    assert_eq!(cli.command, "add");
    assert_eq!(cli.args, vec!["write tests".to_string()]);
    assert!(cli.verbose);
    assert_eq!(parse_cli(&args(&["--help"])).unwrap().command, "help");
    assert!(parse_cli(&args(&["--bogus", "list"])).is_err());
    assert!(parse_cli(&[]).is_err());
}

#[test]
#[ignore = "exercise: implement help_text, then remove #[ignore]"]
fn exercise_help_text() {
    let help = help_text();
    assert!(help.contains("Usage: toolbox <command>"));
    assert!(help.contains("add") && help.contains("list") && help.contains("done"));
    assert!(help.contains("--verbose"));
}

#[test]
#[ignore = "exercise: implement format_error, then remove #[ignore]"]
fn exercise_format_error() {
    assert_eq!(
        format_error("unknown flag: --bogus"),
        "error: unknown flag: --bogus\nTry 'toolbox --help'."
    );
    assert!(format_error("missing command").starts_with("error: "));
    assert!(format_error("x").ends_with("Try 'toolbox --help'."));
}
