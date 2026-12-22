//! The city's settings file, `<city>/weforge.toml`: the owner's choices for
//! the pack's integrations and for what the factory does without its owner.
//!
//! An absent file is every setting absent. A table or a key the installed
//! factory does not know, a value of the wrong type, a `proposal_deadline`
//! under 24 hours or a file that does not parse is an error, and under it no
//! autonomy setting is on and no integration is read from the file.
//!
//! An integration has an environment variable that wins over the file
//! ([`integration`]). An autonomy setting is read from the file alone.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use toml::{Table, Value};

/// The file's name at the city's root.
pub const FILE: &str = "weforge.toml";

/// Every table and key the factory knows, in the order it shows them.
pub const KEYS: [(&str, &[&str]); 4] = [
    (
        "autonomy",
        &["merge", "proposal_deadline", "publish_stores"],
    ),
    ("watchdog", &["city_ping", "liaison_bound"]),
    ("channel", &["escalation_ping"]),
    ("wake", &["quiet", "checks_key"]),
];

/// The only value `merge` takes: the factory merges its own reviewed proposal.
const FACTORY: &str = "factory";

/// The least a `proposal_deadline` may be.
const DEADLINE_FLOOR_SECS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    pub autonomy: Autonomy,
    pub watchdog: Watchdog,
    pub channel: Channel,
    pub wake: Wake,
}

/// What the factory does without its owner; each off without its line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Autonomy {
    /// The factory merges its own reviewed proposal.
    pub merge: bool,
    /// How long a proposal waits before silence passes it.
    pub proposal_deadline: Option<Span>,
    /// The scopes whose stores the bridge publishes to their forge.
    pub publish_stores: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watchdog {
    pub city_ping: Option<PathBuf>,
    pub liaison_bound: Option<Span>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Channel {
    pub escalation_ping: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Wake {
    pub quiet: Option<Span>,
    pub checks_key: Option<PathBuf>,
}

/// A duration as the file writes it: a whole number and `m`, `h` or `d`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub secs: u64,
}

impl Span {
    fn parse(text: &str) -> Option<Span> {
        let scale = match text.chars().next_back()? {
            'm' => 60,
            'h' => 60 * 60,
            'd' => 24 * 60 * 60,
            _ => return None,
        };
        // The unit is one ASCII byte.
        let digits = &text[..text.len() - 1];
        if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        // Bounded so that no sum with a time of day can overflow.
        let secs = digits.parse::<u32>().ok()?.checked_mul(scale)?;
        Some(Span {
            text: text.to_string(),
            secs: u64::from(secs),
        })
    }

    /// The span in the form the integrations' variables take: seconds, `<n>s`.
    pub fn variable(&self) -> OsString {
        format!("{}s", self.secs).into()
    }
}

/// Why the file holds no settings: the file and each of its errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError {
    pub path: PathBuf,
    /// One line each, naming the table and the key where there is one.
    pub errors: Vec<String>,
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.errors.join("; "))
    }
}

impl std::error::Error for SettingsError {}

/// Read the city's settings file.
pub fn load(city: &Path) -> Result<Settings, SettingsError> {
    let path = city.join(FILE);
    let failed = |errors| SettingsError {
        path: path.clone(),
        errors,
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Settings::default()),
        Err(error) => return Err(failed(vec![format!("cannot be read: {error}")])),
    };
    parse(&text).map_err(failed)
}

/// [`load`] for a program that goes on without the file: under an invalid one
/// it says so on standard error, once per run, and holds no setting.
pub fn load_or_report(city: &Path) -> Settings {
    static REPORTED: AtomicBool = AtomicBool::new(false);
    load(city).unwrap_or_else(|error| {
        if !REPORTED.swap(true, Ordering::Relaxed) {
            eprintln!("the settings file is invalid, so no setting in it holds: {error}");
        }
        Settings::default()
    })
}

/// An integration's setting: `variable` where it is set and not empty, else
/// the file's value.
pub fn integration<T: Clone + From<OsString>>(
    env: &HashMap<OsString, OsString>,
    variable: &str,
    from_file: Option<&T>,
) -> Option<T> {
    env.get(OsStr::new(variable))
        .filter(|value| !value.is_empty())
        .map(|value| T::from(value.clone()))
        .or_else(|| from_file.cloned())
}

fn parse(text: &str) -> Result<Settings, Vec<String>> {
    let file: Table = text.parse().map_err(|error: toml::de::Error| {
        let line = error
            .span()
            .map(|span| text[..span.start].matches('\n').count() + 1);
        let message = error.message().replace('\n', " ");
        vec![match line {
            Some(line) => format!("line {line}: {message}"),
            None => message,
        }]
    })?;
    let mut settings = Settings::default();
    let mut errors = Vec::new();
    for (table, value) in &file {
        let Some((_, keys)) = KEYS.iter().find(|(known, _)| known == table) else {
            errors.push(if value.is_table() {
                format!("[{table}]: unknown table")
            } else {
                format!("{table}: unknown key outside any table")
            });
            continue;
        };
        let Some(entries) = value.as_table() else {
            errors.push(format!("[{table}]: must be a table"));
            continue;
        };
        for (key, value) in entries {
            let read = if keys.contains(&key.as_str()) {
                set(&mut settings, table, key, value)
            } else {
                Err("unknown key".to_string())
            };
            if let Err(why) = read {
                errors.push(format!("[{table}] {key}: {why}"));
            }
        }
    }
    if errors.is_empty() {
        Ok(settings)
    } else {
        Err(errors)
    }
}

/// Read one known key into `settings`.
fn set(settings: &mut Settings, table: &str, key: &str, value: &Value) -> Result<(), String> {
    let path = || text(value).map(PathBuf::from).map(Some);
    let span = || {
        let text = text(value)?;
        Span::parse(text)
            .map(Some)
            .ok_or_else(|| "must be a whole number followed by m, h or d".to_string())
    };
    match (table, key) {
        ("autonomy", "merge") => {
            if value.as_str() != Some(FACTORY) {
                return Err(format!("must be \"{FACTORY}\", its only value"));
            }
            settings.autonomy.merge = true;
        }
        ("autonomy", "proposal_deadline") => {
            let deadline = span()?;
            if deadline
                .as_ref()
                .is_some_and(|span| span.secs < DEADLINE_FLOOR_SECS)
            {
                return Err("must be 24h or more".to_string());
            }
            settings.autonomy.proposal_deadline = deadline;
        }
        ("autonomy", "publish_stores") => {
            let wrong = || "must be an array of scope names".to_string();
            settings.autonomy.publish_stores = value
                .as_array()
                .ok_or_else(wrong)?
                .iter()
                .map(|scope| text(scope).map(str::to_string).map_err(|_| wrong()))
                .collect::<Result<_, _>>()?;
        }
        ("watchdog", "city_ping") => settings.watchdog.city_ping = path()?,
        ("watchdog", "liaison_bound") => settings.watchdog.liaison_bound = span()?,
        ("channel", "escalation_ping") => settings.channel.escalation_ping = path()?,
        ("wake", "quiet") => settings.wake.quiet = span()?,
        ("wake", "checks_key") => settings.wake.checks_key = path()?,
        _ => return Err("unknown key".to_string()),
    }
    Ok(())
}

/// A string that says something.
fn text(value: &Value) -> Result<&str, String> {
    value
        .as_str()
        .filter(|text| !text.is_empty())
        .ok_or_else(|| "must be a string that is not empty".to_string())
}
