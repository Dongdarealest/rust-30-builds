use day22::{apply_env, config_summary, parse_config, Config};

#[test]
fn defaults_hold_without_config() {
    assert_eq!(Config::default().page_size, 20);
}

#[test]
#[ignore = "exercise: implement parse_config, then remove #[ignore]"]
fn exercise_parse_config() {
    let config = parse_config("# mine\ndata_file = work.txt\npage_size = 5\nverbose = yes\n");
    assert_eq!(config.data_file, "work.txt");
    assert_eq!(config.page_size, 5);
    assert!(config.verbose);
    let kept = parse_config("page_size = abc\nunknown = 1\nno equals here\n");
    assert_eq!(kept, Config::default());
}

#[test]
#[ignore = "exercise: implement apply_env, then remove #[ignore]"]
fn exercise_apply_env() {
    let pairs = vec![
        ("TOOLBOX_FILE".to_string(), "env.txt".to_string()),
        ("TOOLBOX_PAGE_SIZE".to_string(), "7".to_string()),
        ("TOOLBOX_VERBOSE".to_string(), "maybe".to_string()),
    ];
    let config = apply_env(Config::default(), &pairs);
    assert_eq!(config.data_file, "env.txt");
    assert_eq!(config.page_size, 7);
    assert!(!config.verbose);
    assert_eq!(apply_env(Config::default(), &[]), Config::default());
}

#[test]
#[ignore = "exercise: implement config_summary, then remove #[ignore]"]
fn exercise_config_summary() {
    assert_eq!(
        config_summary(&Config::default()),
        "file=tasks.txt page_size=20 verbose=false"
    );
    let config = parse_config("data_file = a.txt\nverbose = true\n");
    assert_eq!(
        config_summary(&config),
        "file=a.txt page_size=20 verbose=true"
    );
    assert!(config_summary(&config).contains("a.txt"));
}
