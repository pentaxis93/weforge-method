//! The harness a provider's sessions run on: its command and the command's
//! version, read now or from a proof's record.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;

use super::Env;
use super::table::Table;
use crate::process;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Harness {
    pub command: String,
    pub version: String,
}

/// The provider's command: `command` in `city.toml`, else the name after
/// `builtin:` in its `base`, else the provider's own name.
pub fn command(city: &Path, provider: &str) -> Result<String, String> {
    let config: toml::Value = match fs::read_to_string(city.join("city.toml")) {
        Ok(text) => toml::from_str(&text).map_err(|_| "cannot parse city.toml")?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            toml::Value::Table(Default::default())
        }
        Err(_) => return Err("cannot read city.toml".into()),
    };
    let entry = config.get("providers").and_then(|p| p.get(provider));
    let field = |key: &str| entry.and_then(|e| e.get(key)).and_then(toml::Value::as_str);
    let named = field("command")
        .or_else(|| field("base").and_then(|b| b.strip_prefix("builtin:")))
        .unwrap_or(provider);
    if named.is_empty() || named.contains(|c: char| c.is_whitespace() || c == '=' || c == '@') {
        return Err(format!("{provider}'s command cannot be recorded"));
    }
    Ok(named.to_owned())
}

/// The first word that begins with an ASCII digit, on the first line that
/// holds one, without trailing characters that are not ASCII letters or
/// digits.
pub fn version_of(text: &str) -> Option<String> {
    text.lines()
        .find_map(|line| {
            line.split_whitespace()
                .find(|word| word.starts_with(|c: char| c.is_ascii_digit()))
        })
        .map(|word| {
            word.trim_end_matches(|c: char| !c.is_ascii_alphanumeric())
                .to_owned()
        })
}

/// The provider's harness now, by its command's `--version`.
pub fn read(city: &Path, env: &Env, provider: &str) -> Result<Harness, String> {
    let command = command(city, provider)?;
    let unread = || format!("cannot read {provider}'s harness version");
    let output = process::run_bounded(
        command.as_ref(),
        &[OsString::from("--version")],
        city,
        env,
        &[],
        None,
        Duration::from_secs(10),
    )
    .map_err(|_| unread())?;
    let version = version_of(&output.stdout).ok_or_else(unread)?;
    Ok(Harness { command, version })
}

/// The harness of every provider in the table that holds a model, and the
/// warning for each that cannot be read. A provider with no model has no pair
/// to prove, so its harness is not read.
pub fn current(table: &Table, city: &Path, env: &Env) -> (BTreeMap<String, Harness>, Vec<String>) {
    let mut found = BTreeMap::new();
    let mut warnings = Vec::new();
    for provider in table.providers.keys() {
        if !table.has_models(provider) {
            continue;
        }
        match read(city, env, provider) {
            Ok(harness) => {
                found.insert(provider.clone(), harness);
            }
            Err(_) => warnings.push(format!(
                "cannot read {provider}'s harness version; its pairs are read by effort alone"
            )),
        }
    }
    (found, warnings)
}

/// One provider's token in `weforge.capacity.proof.harness`.
pub fn token(provider: &str, harness: &Harness) -> String {
    format!("{provider}={}@{}", harness.command, harness.version)
}

/// A proof's record, by provider; a malformed token is skipped.
pub fn parse(record: &str) -> BTreeMap<String, Harness> {
    record
        .split_whitespace()
        .filter_map(|token| {
            let (provider, rest) = token.split_once('=')?;
            let (command, version) = rest.rsplit_once('@')?;
            (!provider.is_empty() && !command.is_empty() && !version.is_empty()).then(|| {
                (
                    provider.to_owned(),
                    Harness {
                        command: command.to_owned(),
                        version: version.to_owned(),
                    },
                )
            })
        })
        .collect()
}
