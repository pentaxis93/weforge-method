//! The factory's settings for GitHub, one file to an account.
//!
//! `github.toml` names the App the factory acts as and where its key and its
//! token are. None of it is a secret. Every program finds it in one place,
//! `.config/weforge/github.toml` under the home that the running account's
//! passwd entry names, never `HOME`, which a session's environment may
//! replace, and never a file of the machine's, so that an account without its
//! own file has no App. `WEFORGE_GITHUB_SETTINGS`, an absolute path, names
//! another file for tests alone.
//!
//! The owner writes it, by hand, beside an App made at GitHub. A file is
//! whole or an error. No file is an error too, except to the minter, which a
//! machine runs before it has an App.

use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The variable that names the settings file for the tests.
pub const VARIABLE: &str = "WEFORGE_GITHUB_SETTINGS";

/// Where a reader learns what the file holds.
const GUIDE: &str = "\"A machine that works on GitHub\" in weforge-method's docs/delivery.md";

/// Why the settings could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError(pub String);

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SettingsError {}

/// What a settings file holds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub client_id: String,
    pub installation_id: u64,
    pub slug: String,
    pub bot_login: String,
    pub bot_id: u64,
    pub owner_id: u64,
    pub owner_login: String,
    pub key_path: PathBuf,
    pub token_file: PathBuf,
}

impl Settings {
    /// The name and address the factory's commits carry: the App's bot.
    pub fn identity(&self) -> (String, String) {
        let login = &self.bot_login;
        (
            login.clone(),
            format!("{}+{login}@users.noreply.github.com", self.bot_id),
        )
    }

    /// `text` as the settings in `file`.
    pub fn parse(file: &Path, text: &str) -> Result<Settings, SettingsError> {
        toml::from_str(text).map_err(|error| refuse(file, error.message()))
    }

    /// The settings in `file`, or `None` where there is no such file.
    pub fn find(file: &Path) -> Result<Option<Settings>, SettingsError> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(refuse(file, error)),
        };
        Settings::parse(file, &text).map(Some)
    }

    /// Where `file` says the sessions' token is, whether or not the rest of it
    /// can be used. Never a private key, however it is named, since what stands
    /// there is taken away.
    pub fn token_file(file: &Path) -> Option<PathBuf> {
        let table: toml::Table = toml::from_str(&fs::read_to_string(file).ok()?).ok()?;
        let path = PathBuf::from(table.get("token_file")?.as_str()?);
        let key = fs::read_to_string(&path).is_ok_and(|text| text.contains("PRIVATE KEY"));
        (!key).then_some(path)
    }

    /// The settings in `file`, which must be there.
    pub fn read(file: &Path) -> Result<Settings, SettingsError> {
        Settings::find(file)?.ok_or_else(|| refuse(file, "there are no settings for GitHub"))
    }
}

/// An error that names the file and the guide to it.
fn refuse(file: &Path, why: impl fmt::Display) -> SettingsError {
    // One line, whatever the parser's message spans.
    let why = why.to_string();
    let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
    SettingsError(format!("{}: {why}; see {GUIDE}", file.display()))
}

/// Where the settings are: the file `variable` names, else the one under the
/// home of `passwd`, the running account's entry (its home and its name).
pub fn settings_file(
    passwd: Option<(String, String)>,
    variable: Option<&Path>,
) -> Result<PathBuf, SettingsError> {
    if let Some(named) = variable {
        if !named.is_absolute() {
            return Err(SettingsError(format!(
                "{VARIABLE} must name an absolute path, not {}",
                named.display()
            )));
        }
        return Ok(named.to_path_buf());
    }
    let Some((home, _)) = passwd else {
        return Err(SettingsError(
            "getpwuid(): the running account has no passwd entry".into(),
        ));
    };
    Ok(Path::new(&home).join(".config/weforge/github.toml"))
}

/// The settings file of the running process.
pub fn own_settings_file() -> Result<PathBuf, SettingsError> {
    let variable = std::env::var_os(VARIABLE).filter(|value| !value.is_empty());
    settings_file(
        crate::forge::passwd(),
        variable.as_deref().map(OsStr::as_ref),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "client_id = \"Iv23liSCRATCH\"\ninstallation_id = 880001\n\
        slug = \"a-weforge\"\nbot_login = \"a-weforge[bot]\"\nbot_id = 990001\n\
        owner_id = 770001\nowner_login = \"a\"\nkey_path = \"/k\"\ntoken_file = \"/t\"\n";

    fn account(home: &Path, text: Option<&str>) -> Option<(String, String)> {
        if let Some(text) = text {
            fs::create_dir_all(home.join(".config/weforge")).unwrap();
            fs::write(home.join(".config/weforge/github.toml"), text).unwrap();
        }
        Some((home.display().to_string(), "factory".into()))
    }

    fn read(passwd: Option<(String, String)>) -> Result<Settings, SettingsError> {
        Settings::read(&settings_file(passwd, None)?)
    }

    #[test]
    fn the_settings_are_found_under_the_gate() {
        // The gate replaces HOME; only the passwd entry's home is read.
        let tmp = tempfile::tempdir().unwrap();
        let settings = read(account(tmp.path(), Some(FILE))).unwrap();
        assert_eq!(settings.installation_id, 880001);
        assert_eq!(settings.bot_id, 990001);
        assert_eq!(settings.key_path, Path::new("/k"));
        assert_eq!(
            settings.identity(),
            (
                "a-weforge[bot]".to_string(),
                "990001+a-weforge[bot]@users.noreply.github.com".to_string()
            )
        );
    }

    #[test]
    fn two_accounts_read_each_its_own_settings() {
        let tmp = tempfile::tempdir().unwrap();
        let one = account(&tmp.path().join("one"), Some(FILE));
        let other = FILE.replace("880001", "880002");
        let two = account(&tmp.path().join("two"), Some(&other));
        assert_eq!(read(one).unwrap().installation_id, 880001);
        assert_eq!(read(two).unwrap().installation_id, 880002);
    }

    #[test]
    fn an_account_without_settings_is_an_error_whatever_the_machine_holds() {
        let tmp = tempfile::tempdir().unwrap();
        fs::create_dir_all(tmp.path().join("etc/weforge")).unwrap();
        fs::write(tmp.path().join("etc/weforge/github.toml"), FILE).unwrap();
        let home = tmp.path().join("home");
        let error = read(account(&home, None)).unwrap_err().0;
        assert!(
            error.starts_with(&format!("{}/.config/weforge/github.toml: ", home.display())),
            "{error}"
        );
        assert!(error.ends_with(&format!("; see {GUIDE}")), "{error}");
        assert_eq!(
            Settings::find(&home.join(".config/weforge/github.toml")),
            Ok(None)
        );
        assert!(read(None).is_err());
        assert!(settings_file(None, Some(Path::new("relative"))).is_err());
    }

    #[test]
    fn a_malformed_or_unreadable_file_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        for (n, text) in [
            "client_id = ".to_string(),
            format!("{FILE}extra = 1\n"),
            FILE.replace("owner_id = 770001\n", ""),
            FILE.replace("installation_id = 880001\n", ""),
        ]
        .iter()
        .enumerate()
        {
            let home = tmp.path().join(n.to_string());
            let error = read(account(&home, Some(text))).unwrap_err().0;
            assert!(error.contains("github.toml: "), "{error}");
            assert!(error.ends_with(&format!("; see {GUIDE}")), "{error}");
        }
        // A directory where the file should be cannot be read.
        let home = tmp.path().join("dir");
        fs::create_dir_all(home.join(".config/weforge/github.toml")).unwrap();
        assert!(read(account(&home, None)).is_err());
    }
}
