//! The build commit and definition version that `--version` prints.
//!
//! The flake hands the build `WEFORGE_BUILD_COMMIT`; a build without it, or
//! with anything but a full lowercase SHA, is `unknown`.

use std::sync::LazyLock;

/// What a build that was not given a commit says.
const UNKNOWN: &str = "unknown";

/// The commit this build was made from, or `unknown`.
pub const COMMIT: &str = commit_from(option_env!("WEFORGE_BUILD_COMMIT"));

/// The definition's version, read from the root Cargo manifest at build time.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The version field for clap, which adds the program's name itself.
pub fn commit_and_version() -> &'static str {
    static VALUE: LazyLock<String> = LazyLock::new(|| format!("{COMMIT} {VERSION}"));
    &VALUE
}

/// `value` when it is a full lowercase SHA, and `unknown` otherwise.
pub const fn commit_from(value: Option<&str>) -> &str {
    let Some(value) = value else {
        return UNKNOWN;
    };
    let digits = value.as_bytes();
    if digits.len() != 40 {
        return UNKNOWN;
    }
    let mut at = 0;
    while at < digits.len() {
        if !matches!(digits[at], b'0'..=b'9' | b'a'..=b'f') {
            return UNKNOWN;
        }
        at += 1;
    }
    value
}

/// The line `--version` prints: `<program> <commit> <version>`.
pub fn line(program: &str) -> String {
    format!("{program} {}", commit_and_version())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789abcdef0123456789abcdef01234567";

    #[test]
    fn commit_from_takes_forty_hex_digits_alone() {
        assert_eq!(commit_from(None), "unknown");
        assert_eq!(commit_from(Some("")), "unknown");
        assert_eq!(commit_from(Some(&SHA[..39])), "unknown");
        assert_eq!(commit_from(Some(&format!("{SHA}0"))), "unknown");
        assert_eq!(
            commit_from(Some("g123456789abcdef0123456789abcdef01234567")),
            "unknown"
        );
        assert_eq!(
            commit_from(Some("0123456789ABCDEF0123456789ABCDEF01234567")),
            "unknown"
        );
        assert_eq!(
            commit_from(Some("0123456789abcdef0123456789abcdef01234567-dirty")),
            "unknown"
        );
        assert_eq!(commit_from(Some(SHA)), SHA);
    }
}
