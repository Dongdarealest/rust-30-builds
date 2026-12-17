//! Day 22: config files and environment.
//!
//! Settings in layers: defaults, then a `key = value` config file,
//! then environment variables for this run only.

/// Toolbox settings.
#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub data_file: String,
    pub page_size: usize,
    pub verbose: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            data_file: "tasks.txt".to_string(),
            page_size: 20,
            verbose: false,
        }
    }
}

/// Read one setting from the real environment, with a fallback.
/// `env::var` fails when the variable is unset; that is normal.
pub fn env_or(name: &str, fallback: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| fallback.to_string())
}

pub fn parse_bool(value: &str) -> Option<bool> {
    match value {
        "true" | "yes" | "1" => Some(true),
        "false" | "no" | "0" => Some(false),
        _ => None,
    }
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day22 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: parse `key = value` lines over the defaults.
/// Keys: `data_file`, `page_size`, `verbose`. Skip blank lines,
/// `#` comments, unknown keys, and invalid values.
pub fn parse_config(text: &str) -> Config {
    let mut config = Config::default();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match (key.trim(), value.trim()) {
            ("data_file", value) if !value.is_empty() => {
                config.data_file = value.to_string();
            }
            ("page_size", value) => {
                if let Ok(size) = value.parse::<usize>() {
                    if size > 0 {
                        config.page_size = size;
                    }
                }
            }
            ("verbose", value) => {
                if let Some(flag) = parse_bool(value) {
                    config.verbose = flag;
                }
            }
            _ => {}
        }
    }
    config
}

/// Exercise 2: apply environment pairs over a config.
/// Names: `TOOLBOX_FILE`, `TOOLBOX_PAGE_SIZE`, `TOOLBOX_VERBOSE`.
/// Invalid values keep the current setting.
pub fn apply_env(mut config: Config, pairs: &[(String, String)]) -> Config {
    for (name, value) in pairs {
        match (name.as_str(), value.trim()) {
            ("TOOLBOX_FILE", value) if !value.is_empty() => {
                config.data_file = value.to_string();
            }
            ("TOOLBOX_PAGE_SIZE", value) => {
                if let Ok(size) = value.parse::<usize>() {
                    if size > 0 {
                        config.page_size = size;
                    }
                }
            }
            ("TOOLBOX_VERBOSE", value) => {
                if let Some(flag) = parse_bool(value) {
                    config.verbose = flag;
                }
            }
            _ => {}
        }
    }
    config
}

/// Exercise 3: one line summary, exactly:
/// `file=tasks.txt page_size=20 verbose=false`
pub fn config_summary(config: &Config) -> String {
    format!(
        "file={} page_size={} verbose={}",
        config.data_file, config.page_size, config.verbose
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_sane() {
        let config = Config::default();
        assert_eq!(config.data_file, "tasks.txt");
        assert_eq!(config.page_size, 20);
        assert!(!config.verbose);
    }

    #[test]
    fn env_or_falls_back_when_unset() {
        assert_eq!(env_or("TOOLBOX_DAY22_UNSET", "fallback"), "fallback");
    }
}
