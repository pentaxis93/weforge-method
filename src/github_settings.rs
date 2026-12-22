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
//! A file is absent, partial (without `installation_id` or `bot_id`, as the
//! registration leaves it until the App is installed) or active. Each reader
//! says which it takes: [`Settings::partial`] for the registration and the
//! minter, [`Settings::active`] for every other.

use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// The variable that names the settings file for the tests.
pub const VARIABLE: &str = "WEFORGE_GITHUB_SETTINGS";

/// The command that writes the settings.
const REGISTER: &str = "weforge-github-register";

/// Why the settings could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError(pub String);

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SettingsError {}

/// What a settings file holds, whether or not the App is installed yet.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub client_id: String,
    pub installation_id: Option<u64>,
    pub slug: String,
    pub bot_login: String,
    pub bot_id: Option<u64>,
    pub owner_id: u64,
    pub owner_login: String,
    pub key_path: PathBuf,
    pub token_file: PathBuf,
}

/// The settings of an App that is installed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Active {
    pub settings: Settings,
    pub installation_id: u64,
    pub bot_id: u64,
}

impl Active {
    /// The name and address the factory's commits carry: the App's bot.
    pub fn identity(&self) -> (String, String) {
        let login = &self.settings.bot_login;
        (
            login.clone(),
            format!("{}+{login}@users.noreply.github.com", self.bot_id),
        )
    }
}

impl Settings {
    /// `text` as the settings in `file`.
    pub fn parse(file: &Path, text: &str) -> Result<Settings, SettingsError> {
        toml::from_str(text).map_err(|error| refuse(file, error.message()))
    }

    /// The file's text of these settings.
    pub fn to_toml(&self) -> String {
        let text = |value: &str| toml::Value::String(value.into()).to_string();
        let path = |value: &Path| text(&value.to_string_lossy());
        let mut file = format!("client_id = {}\n", text(&self.client_id));
        if let Some(id) = self.installation_id {
            file.push_str(&format!("installation_id = {id}\n"));
        }
        file.push_str(&format!(
            "slug = {}\nbot_login = {}\n",
            text(&self.slug),
            text(&self.bot_login)
        ));
        if let Some(id) = self.bot_id {
            file.push_str(&format!("bot_id = {id}\n"));
        }
        file.push_str(&format!(
            "owner_id = {}\nowner_login = {}\nkey_path = {}\ntoken_file = {}\n",
            self.owner_id,
            text(&self.owner_login),
            path(&self.key_path),
            path(&self.token_file)
        ));
        file
    }

    /// The settings in `file`, finished or not, or `None` where there is no
    /// such file.
    pub fn partial(file: &Path) -> Result<Option<Settings>, SettingsError> {
        let text = match fs::read_to_string(file) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(refuse(file, error)),
        };
        Settings::parse(file, &text).map(Some)
    }

    /// The settings in `file` of an App that is registered and installed.
    pub fn active(file: &Path) -> Result<Active, SettingsError> {
        let Some(settings) = Settings::partial(file)? else {
            return Err(refuse(file, "there are no settings for GitHub"));
        };
        let unfinished = |name: &str| {
            refuse(
                file,
                format!("the registration is not finished, {name} is missing"),
            )
        };
        let installation_id = settings
            .installation_id
            .ok_or_else(|| unfinished("installation_id"))?;
        let bot_id = settings.bot_id.ok_or_else(|| unfinished("bot_id"))?;
        Ok(Active {
            settings,
            installation_id,
            bot_id,
        })
    }
}

/// An error that names the file and the command that writes it.
fn refuse(file: &Path, why: impl fmt::Display) -> SettingsError {
    // One line, whatever the parser's message spans.
    let why = why.to_string();
    let why = why.split_whitespace().collect::<Vec<_>>().join(" ");
    SettingsError(format!("{}: {why}; run {REGISTER}", file.display()))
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

    fn read(passwd: Option<(String, String)>) -> Result<Active, SettingsError> {
        Settings::active(&settings_file(passwd, None)?)
    }

    #[test]
    fn the_settings_are_found_under_the_gate() {
        // The gate replaces HOME; only the passwd entry's home is read.
        let tmp = tempfile::tempdir().unwrap();
        let settings = read(account(tmp.path(), Some(FILE))).unwrap();
        assert_eq!(settings.installation_id, 880001);
        assert_eq!(settings.bot_id, 990001);
        assert_eq!(settings.settings.key_path, Path::new("/k"));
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
        assert!(error.ends_with("; run weforge-github-register"), "{error}");
        assert_eq!(
            Settings::partial(&home.join(".config/weforge/github.toml")),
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
        ]
        .iter()
        .enumerate()
        {
            let home = tmp.path().join(n.to_string());
            let error = read(account(&home, Some(text))).unwrap_err().0;
            assert!(error.contains("github.toml: "), "{error}");
            assert!(error.ends_with("; run weforge-github-register"), "{error}");
        }
        // A directory where the file should be cannot be read.
        let home = tmp.path().join("dir");
        fs::create_dir_all(home.join(".config/weforge/github.toml")).unwrap();
        assert!(read(account(&home, None)).is_err());
    }

    #[test]
    fn what_is_written_is_read_back() {
        let file = Path::new("/settings");
        let mut settings = Settings::parse(file, FILE).unwrap();
        settings.owner_login = "a \"quoted\" \\ one".into();
        for installed in [true, false] {
            if !installed {
                settings.installation_id = None;
                settings.bot_id = None;
            }
            assert_eq!(
                Settings::parse(file, &settings.to_toml()),
                Ok(settings.clone())
            );
        }
    }

    #[test]
    fn a_partial_file_is_read_only_as_partial() {
        let tmp = tempfile::tempdir().unwrap();
        for missing in ["installation_id = 880001\n", "bot_id = 990001\n"] {
            let text = FILE.replace(missing, "");
            let home = tmp.path().join(&missing[..3]);
            let passwd = account(&home, Some(&text));
            let file = settings_file(passwd.clone(), None).unwrap();
            assert!(Settings::partial(&file).unwrap().is_some());
            let error = read(passwd).unwrap_err().0;
            assert!(
                error.contains("the registration is not finished"),
                "{error}"
            );
        }
    }
}
