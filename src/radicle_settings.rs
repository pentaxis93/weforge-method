//! The owner's identities on Radicle, from the factory's settings for Radicle.
//!
//! `radicle.toml` holds one key, `owner_dids`, a list of `did:key:` values: the
//! DID of each of the owner's devices, since a Radicle key is a device's. The
//! file is found where every program of the pack finds its settings: the file
//! `WEFORGE_RADICLE_SETTINGS` names, an absolute path, where it is set, which a
//! scratch city's environment alone does; otherwise `/etc/weforge/radicle.toml`
//! where it exists; otherwise `.config/weforge/radicle.toml` under the home
//! that the running account's passwd entry names, never `HOME` or
//! `XDG_CONFIG_HOME`, which a session's environment may replace. An absent file
//! is an empty list, and an unknown key is an error.

use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The variable that names the settings file in place of the usual two.
pub const VARIABLE: &str = "WEFORGE_RADICLE_SETTINGS";

/// Why the settings could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError(pub String);

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SettingsError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    #[serde(default)]
    owner_dids: Vec<String>,
}

/// The owner's DIDs, from the settings found by the running process: the
/// variable in its environment, the root `/` and the running account's passwd
/// entry.
pub fn read_owner_dids() -> Result<Vec<String>, SettingsError> {
    let variable = std::env::var_os(VARIABLE).filter(|value| !value.is_empty());
    owner_dids(
        Path::new("/"),
        crate::forge::passwd(),
        variable.as_deref().map(OsStr::as_ref),
    )
}

/// The owner's DIDs. `root` stands for `/`, `passwd` is the running account's
/// entry (its home and its name, as `Radicle::with_passwd` takes it), and
/// `variable` is the value of `WEFORGE_RADICLE_SETTINGS` where it is set.
pub fn owner_dids(
    root: &Path,
    passwd: Option<(String, String)>,
    variable: Option<&Path>,
) -> Result<Vec<String>, SettingsError> {
    let Some(file) = settings_file(root, passwd, variable)? else {
        return Ok(Vec::new());
    };
    let text = match fs::read_to_string(&file) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(SettingsError(format!("{}: {error}", file.display())));
        }
    };
    let settings: Settings = toml::from_str(&text)
        .map_err(|error| SettingsError(format!("{}: {}", file.display(), error.message())))?;
    if let Some(bad) = settings
        .owner_dids
        .iter()
        .find(|did| !did.starts_with("did:key:"))
    {
        return Err(SettingsError(format!(
            "{}: owner_dids holds {bad:?}, which is not a did:key: value",
            file.display()
        )));
    }
    Ok(settings.owner_dids)
}

/// Where the settings are: `None` where no passwd entry names a home and
/// nothing earlier was found.
fn settings_file(
    root: &Path,
    passwd: Option<(String, String)>,
    variable: Option<&Path>,
) -> Result<Option<PathBuf>, SettingsError> {
    if let Some(named) = variable {
        if !named.is_absolute() {
            return Err(SettingsError(format!(
                "{VARIABLE} must name an absolute path, not {}",
                named.display()
            )));
        }
        return Ok(Some(named.to_path_buf()));
    }
    let etc = root.join("etc/weforge/radicle.toml");
    // Only absence lets the home's file stand in: a path that exists but
    // cannot be read as a file, or cannot be searched, is an error to report.
    match fs::metadata(&etc) {
        Ok(_) => return Ok(Some(etc)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(SettingsError(format!("{}: {error}", etc.display()))),
    }
    let Some((home, _)) = passwd else {
        return Err(SettingsError(
            "getpwuid(): the running account has no passwd entry".into(),
        ));
    };
    Ok(Some(Path::new(&home).join(".config/weforge/radicle.toml")))
}
