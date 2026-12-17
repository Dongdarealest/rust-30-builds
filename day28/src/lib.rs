//! Day 28: packaging and release builds.
//!
//! One optimized binary, a version number with meaning, asset
//! names that say which machine each file is for.

/// A semantic version: major, minor, patch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

/// Render as `1.2.3`.
///
/// ```
/// use day28::Version;
/// let v = Version { major: 1, minor: 0, patch: 0 };
/// assert_eq!(v.to_string(), "1.0.0");
/// ```
impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// Is this version still pre-1.0, where anything may change?
pub fn is_prerelease(version: &Version) -> bool {
    version.major == 0
}

// ---------------------------------------------------------------------
// Exercises. Replace each `todo!()` with your code, then run:
//   cargo test -p day28 -- --ignored
// ---------------------------------------------------------------------

/// Exercise 1: parse `1.2.3` into a Version. Anything else,
/// wrong part count or non-numbers, is `None`.
pub fn parse_version(text: &str) -> Option<Version> {
    let parts: Vec<&str> = text.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    Some(Version {
        major: parts[0].parse().ok()?,
        minor: parts[1].parse().ok()?,
        patch: parts[2].parse().ok()?,
    })
}

/// Exercise 2: bump one level: "major" resets minor and patch,
/// "minor" resets patch, "patch" adds one. Unknown level is
/// `None`.
pub fn bump(version: &Version, level: &str) -> Option<Version> {
    match level {
        "major" => Some(Version {
            major: version.major + 1,
            minor: 0,
            patch: 0,
        }),
        "minor" => Some(Version {
            major: version.major,
            minor: version.minor + 1,
            patch: 0,
        }),
        "patch" => Some(Version {
            major: version.major,
            minor: version.minor,
            patch: version.patch + 1,
        }),
        _ => None,
    }
}

/// Exercise 3: release asset name, for example
/// `toolbox-1.0.0-linux-x86_64`, with `.exe` only on Windows.
pub fn asset_name(tool: &str, version: &Version, os: &str, arch: &str) -> String {
    let suffix = if os == "windows" { ".exe" } else { "" };
    format!("{tool}-{version}-{os}-{arch}{suffix}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_renders() {
        let v = Version {
            major: 0,
            minor: 4,
            patch: 0,
        };
        assert_eq!(v.to_string(), "0.4.0");
        assert!(is_prerelease(&v));
    }

    #[test]
    fn one_zero_is_not_prerelease() {
        let v = Version {
            major: 1,
            minor: 0,
            patch: 0,
        };
        assert!(!is_prerelease(&v));
    }
}
