//! Where the environment keeps scratch, from its workspace configuration.
//!
//! [ADR 0012](../docs/adr/0012-an-environment-configures-where-scratch-and-worktrees-go.md)
//! defines `~/.config/weforge/workspace.toml`, format version 1, with the
//! optional keys `scratch` and `worktrees`, each an absolute path or one
//! beginning `~/`. The environment writes it and the pack ships none. The file
//! is the one `WEFORGE_WORKSPACE_SETTINGS` names, an absolute path, where it is
//! set, which a test's environment alone does; otherwise
//! `.config/weforge/workspace.toml` under the home that the running account's
//! passwd entry names, never `HOME`, which an order's or a check's environment
//! replaces with the city. An absent file, or one without `scratch`, is no
//! scratch directory; a file that cannot be read or breaks the format is an
//! error.
//!
//! [ADR 0039](../docs/adr/0039-a-closed-change-s-scratch-is-removed-and-a-filling-share-is-told.md)
//! gives the directory its readers: the close's sweep, which removes a closed
//! change's scratch, and the wake's doctor run, which tells the Mayor when the
//! share fills.

use std::collections::HashMap;
use std::ffi::{CString, OsStr, OsString};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The variable that names the configuration in place of the account's.
pub const VARIABLE: &str = "WEFORGE_WORKSPACE_SETTINGS";

/// The one format version ADR 0012 defines.
const FORMAT_VERSION: i64 = 1;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Workspace {
    format_version: i64,
    scratch: Option<String>,
    #[allow(dead_code)]
    worktrees: Option<String>,
}

/// The scratch directory the environment configures, by the variable in `env`
/// and the running account's passwd entry.
pub fn scratch(env: &HashMap<OsString, OsString>) -> Result<Option<PathBuf>, String> {
    let variable = env
        .get(OsStr::new(VARIABLE))
        .filter(|value| !value.is_empty())
        .map(Path::new);
    scratch_of(variable, crate::forge::passwd().map(|(home, _)| home))
}

/// The scratch directory, where `variable` is `WEFORGE_WORKSPACE_SETTINGS`'s
/// value where it is set and `home` the passwd entry's home.
pub fn scratch_of(
    variable: Option<&Path>,
    home: Option<String>,
) -> Result<Option<PathBuf>, String> {
    let file = match variable {
        Some(named) if !named.is_absolute() => {
            return Err(format!(
                "{VARIABLE} must name an absolute path, not {}",
                named.display()
            ));
        }
        Some(named) => named.to_path_buf(),
        None => match &home {
            Some(home) => Path::new(home).join(".config/weforge/workspace.toml"),
            None => return Ok(None),
        },
    };
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("{}: {error}", file.display())),
    };
    let workspace: Workspace = toml::from_str(&text)
        .map_err(|error| format!("{}: {}", file.display(), error.message()))?;
    if workspace.format_version != FORMAT_VERSION {
        return Err(format!(
            "{}: format_version is {}, and only {FORMAT_VERSION} is known",
            file.display(),
            workspace.format_version
        ));
    }
    let Some(scratch) = workspace.scratch else {
        return Ok(None);
    };
    let path = if let Some(rest) = scratch.strip_prefix("~/") {
        let Some(home) = &home else {
            return Err(format!(
                "{}: scratch begins ~/ and the running account has no passwd entry",
                file.display()
            ));
        };
        Path::new(home).join(rest)
    } else {
        PathBuf::from(&scratch)
    };
    if !path.is_absolute() {
        return Err(format!(
            "{}: scratch is {scratch:?}, neither an absolute path nor one beginning ~/",
            file.display()
        ));
    }
    // The root or the home is no scratch directory: what lies at its top is
    // not work's to leave there.
    let bare = |path: &Path| path.components().collect::<PathBuf>();
    if bare(&path) == Path::new("/")
        || home
            .as_deref()
            .is_some_and(|home| bare(&path) == bare(Path::new(home)))
    {
        return Err(format!(
            "{}: scratch is {scratch:?}, the root or the home, which is no scratch directory",
            file.display()
        ));
    }
    Ok(Some(path))
}

/// How full the file system holding a directory is, as `df` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fill {
    /// The bytes in use.
    pub used: u64,
    /// The bytes an unprivileged writer may still use.
    pub available: u64,
}

impl Fill {
    /// The share in use, in whole percent rounded up, as `df` prints `Use%`:
    /// what is used over what is used and what is still available, so that a
    /// quota or reserved blocks count as full.
    pub fn percent(&self) -> u64 {
        let total = self.used.saturating_add(self.available);
        if total == 0 {
            return 100;
        }
        (u128::from(self.used) * 100).div_ceil(u128::from(total)) as u64
    }
}

/// The fill of the file system holding `dir`, by `statvfs`.
pub fn fill(dir: &Path) -> Result<Fill, String> {
    let path = CString::new(dir.as_os_str().as_bytes())
        .map_err(|_| format!("{}: the path holds a NUL byte", dir.display()))?;
    // SAFETY: `statvfs` reads the NUL-terminated `path` and fills `stat`, both
    // of which live for the call.
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    let status = unsafe { libc::statvfs(path.as_ptr(), &mut stat) };
    if status != 0 {
        return Err(format!("{}: {}", dir.display(), io::Error::last_os_error()));
    }
    let block = stat.f_frsize as u64;
    Ok(Fill {
        used: (stat.f_blocks as u64).saturating_sub(stat.f_bfree as u64) * block,
        available: stat.f_bavail as u64 * block,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn configured(text: &str, home: Option<&str>) -> Result<Option<PathBuf>, String> {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("workspace.toml");
        fs::write(&file, text).unwrap();
        scratch_of(Some(&file), home.map(String::from))
    }

    #[test]
    fn an_absolute_scratch_is_read() {
        assert_eq!(
            configured("format_version = 1\nscratch = \"/var/scratch\"\n", None),
            Ok(Some(PathBuf::from("/var/scratch")))
        );
    }

    #[test]
    fn a_scratch_under_the_home_is_the_passwd_home_s() {
        assert_eq!(
            configured(
                "format_version = 1\nscratch = \"~/scratch\"\n",
                Some("/home/a")
            ),
            Ok(Some(PathBuf::from("/home/a/scratch")))
        );
        assert!(configured("format_version = 1\nscratch = \"~/scratch\"\n", None).is_err());
    }

    #[test]
    fn no_file_and_no_key_are_no_scratch() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            scratch_of(Some(&dir.path().join("none.toml")), None),
            Ok(None)
        );
        assert_eq!(
            configured("format_version = 1\nworktrees = \"/w\"\n", None),
            Ok(None)
        );
        let home = dir.path().display().to_string();
        assert_eq!(scratch_of(None, Some(home)), Ok(None));
        assert_eq!(scratch_of(None, None), Ok(None));
    }

    #[test]
    fn a_file_that_breaks_the_format_is_an_error() {
        for text in [
            "format_version = 2\nscratch = \"/s\"\n",
            "scratch = \"/s\"\n",
            "format_version = 1\nscratch = \"s\"\n",
            "format_version = 1\nscratch = \"/s\"\nother = 1\n",
            "format_version = 1\nscratch = \"/\"\n",
            "format_version = 1\nscratch = \"~/\"\n",
            "format_version = 1\nscratch = \"/home/a/\"\n",
            "not toml",
        ] {
            assert!(configured(text, Some("/home/a")).is_err(), "{text}");
        }
        assert!(scratch_of(Some(Path::new("relative.toml")), None).is_err());
    }

    #[test]
    fn the_percent_is_df_s() {
        let fill = |used, available| Fill { used, available }.percent();
        assert_eq!(fill(61, 39), 61);
        assert_eq!(fill(1, 199), 1);
        assert_eq!(fill(700, 300), 70);
        assert_eq!(fill(699, 301), 70);
        assert_eq!(fill(0, 10), 0);
        assert_eq!(fill(0, 0), 100);
        assert_eq!(fill(10, 0), 100);
    }

    #[test]
    fn a_directory_s_fill_is_read() {
        let dir = tempfile::tempdir().unwrap();
        let fill = fill(dir.path()).unwrap();
        assert!(fill.percent() <= 100);
        assert!(super::fill(&dir.path().join("none")).is_err());
    }
}
