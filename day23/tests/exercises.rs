use day23::{exit_code, friendly_message, parse_positive, ToolboxError};

fn io_error() -> ToolboxError {
    ToolboxError::Io(std::io::Error::new(std::io::ErrorKind::NotFound, "gone"))
}

#[test]
fn display_is_short_and_clear() {
    assert_eq!(
        ToolboxError::InvalidInput("empty".to_string()).to_string(),
        "invalid input: empty"
    );
}

#[test]
#[ignore = "exercise: implement friendly_message, then remove #[ignore]"]
fn exercise_friendly_message() {
    assert_eq!(
        friendly_message(&ToolboxError::NotFound("ship".to_string())),
        "No task named \"ship\". Run list to see your tasks."
    );
    assert_eq!(
        friendly_message(&ToolboxError::InvalidInput("empty title".to_string())),
        "That input does not work: empty title. Check and retry."
    );
    assert_eq!(
        friendly_message(&io_error()),
        "Could not use the data file. Check the path and permissions."
    );
}

#[test]
#[ignore = "exercise: implement exit_code, then remove #[ignore]"]
fn exercise_exit_code() {
    assert_eq!(exit_code(&ToolboxError::NotFound("x".to_string())), 1);
    assert_eq!(exit_code(&ToolboxError::InvalidInput("x".to_string())), 1);
    assert_eq!(exit_code(&io_error()), 2);
}

#[test]
#[ignore = "exercise: implement parse_positive, then remove #[ignore]"]
fn exercise_parse_positive() {
    assert_eq!(parse_positive("42").unwrap(), 42);
    assert!(matches!(
        parse_positive("0"),
        Err(ToolboxError::InvalidInput(_))
    ));
    assert!(matches!(
        parse_positive("-3"),
        Err(ToolboxError::InvalidInput(_))
    ));
    assert!(matches!(
        parse_positive("abc"),
        Err(ToolboxError::InvalidInput(_))
    ));
}
