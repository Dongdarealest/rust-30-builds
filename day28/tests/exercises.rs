use day28::{asset_name, bump, parse_version, Version};

fn v(major: u32, minor: u32, patch: u32) -> Version {
    Version {
        major,
        minor,
        patch,
    }
}

#[test]
fn version_one_is_the_goal() {
    assert_eq!(v(1, 0, 0).to_string(), "1.0.0");
}

#[test]
#[ignore = "exercise: implement parse_version, then remove #[ignore]"]
fn exercise_parse_version() {
    assert_eq!(parse_version("1.2.3"), Some(v(1, 2, 3)));
    assert_eq!(parse_version("0.4.0"), Some(v(0, 4, 0)));
    assert_eq!(parse_version("1.2"), None);
    assert_eq!(parse_version("a.b.c"), None);
}

#[test]
#[ignore = "exercise: implement bump, then remove #[ignore]"]
fn exercise_bump() {
    assert_eq!(bump(&v(1, 2, 3), "major"), Some(v(2, 0, 0)));
    assert_eq!(bump(&v(1, 2, 3), "minor"), Some(v(1, 3, 0)));
    assert_eq!(bump(&v(1, 2, 3), "patch"), Some(v(1, 2, 4)));
    assert_eq!(bump(&v(1, 2, 3), "huge"), None);
}

#[test]
#[ignore = "exercise: implement asset_name, then remove #[ignore]"]
fn exercise_asset_name() {
    assert_eq!(
        asset_name("toolbox", &v(1, 0, 0), "linux", "x86_64"),
        "toolbox-1.0.0-linux-x86_64"
    );
    assert_eq!(
        asset_name("toolbox", &v(1, 0, 0), "windows", "x86_64"),
        "toolbox-1.0.0-windows-x86_64.exe"
    );
    assert_eq!(
        asset_name("toolbox", &v(1, 0, 0), "macos", "aarch64"),
        "toolbox-1.0.0-macos-aarch64"
    );
}
