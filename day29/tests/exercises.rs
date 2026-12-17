use day29::{description_ok, missing_metadata, publish_ready, valid_crate_name};

fn full_fields() -> Vec<(&'static str, &'static str)> {
    vec![
        ("name", "toolbox"),
        ("description", "A small task Toolbox CLI."),
        ("license", "MIT"),
        (
            "repository",
            "https://github.com/Dongdarealest/rust-30-builds",
        ),
        ("keywords", "cli, tasks"),
    ]
}

#[test]
fn description_fits_search() {
    assert!(description_ok("Build 1 real Rust CLI in 30 days."));
}

#[test]
#[ignore = "exercise: implement valid_crate_name, then remove #[ignore]"]
fn exercise_valid_crate_name() {
    assert!(valid_crate_name("rust-30-builds"));
    assert!(valid_crate_name("toolbox_2"));
    assert!(!valid_crate_name("2fast"));
    assert!(!valid_crate_name("x"));
    assert!(!valid_crate_name("has space"));
}

#[test]
#[ignore = "exercise: implement missing_metadata, then remove #[ignore]"]
fn exercise_missing_metadata() {
    assert_eq!(missing_metadata(&full_fields()), Vec::<&str>::new());
    assert_eq!(
        missing_metadata(&[("name", "toolbox")]),
        vec!["description", "license", "repository", "keywords"]
    );
    assert_eq!(
        missing_metadata(&[("name", "  ")]),
        vec!["name", "description", "license", "repository", "keywords"]
    );
}

#[test]
#[ignore = "exercise: implement publish_ready, then remove #[ignore]"]
fn exercise_publish_ready() {
    assert!(publish_ready("toolbox", &full_fields()));
    assert!(!publish_ready("2bad", &full_fields()));
    assert!(!publish_ready("toolbox", &[("name", "toolbox")]));
}
