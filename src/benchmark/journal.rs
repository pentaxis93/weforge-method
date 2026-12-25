//! The supervisor's journal: exits, lane fallbacks and named order failures.
//! A fatal line describes an exit; it is not another exit.
use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::clock::Utc;
use crate::close::Env;
use crate::process;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Exit {
    #[serde(with = "utc")]
    pub at: Utc,
    pub status: String,
    pub fatal: Option<String>,
}

mod utc {
    use super::*;
    pub fn serialize<S: serde::Serializer>(at: &Utc, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&at.to_string())
    }
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Utc, D::Error> {
        Utc::parse(&String::deserialize(d)?).map_err(serde::de::Error::custom)
    }
}

#[derive(Default, Debug)]
pub struct Journal {
    pub exits: Vec<Exit>,
    pub fallbacks: Vec<Utc>,
    pub order_failures: Vec<(Utc, String)>,
    /// Reread from an unmatched fatal so an exit in the next batch can carry it.
    pub incomplete_since: Option<Utc>,
}

fn unit(env: &Env) -> &str {
    env.get(OsStr::new("GC_SUPERVISOR_SYSTEMD_UNIT"))
        .and_then(|value| value.to_str())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("gascity")
}

pub fn read(env: &Env, since: Utc) -> Result<Journal, String> {
    let unit = unit(env);
    let args = [
        "--user",
        "-u",
        unit,
        "-o",
        "json",
        "--since",
        &since.to_string(),
        "--no-pager",
        // Otherwise journalctl emits null for fields longer than 4096 bytes.
        "--all",
    ]
    .map(Into::into);
    let output = process::run(OsStr::new("journalctl"), &args, Path::new("."), env, &[])
        .map_err(|error| error.to_string())?;
    parse(&output.stdout, unit)
}

/// Parse complete journalctl JSON records for `unit`. A changed record is an
/// error so it cannot silently turn a broken observation into an empty healthy
/// journal.
pub fn parse(text: &str, unit: &str) -> Result<Journal, String> {
    let exited = format!(
        "{}.service: Main process exited",
        unit.strip_suffix(".service").unwrap_or(unit)
    );
    let mut journal = Journal::default();
    let mut fatals = HashMap::new();
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let record: Value =
            serde_json::from_str(line).map_err(|error| format!("journal JSON: {error}"))?;
        let message = record["MESSAGE"]
            .as_str()
            .ok_or("journal record has no text MESSAGE")?;
        let relevant = message.contains("fatal error:")
            || message.contains("Main process exited")
            || message.contains("proxied_native_head_moved")
            || message.contains("proxied_native_post_open_unobserved")
            || message.starts_with("gc: order exec ");
        if !relevant {
            continue;
        }
        let micros = record["__REALTIME_TIMESTAMP"]
            .as_str()
            .and_then(|s| s.parse::<u64>().ok())
            .ok_or("journal record has no readable timestamp")?;
        let at = Utc(micros / 1_000_000);
        let identity = [
            "OBJECT_SYSTEMD_INVOCATION_ID",
            "INVOCATION_ID",
            "USER_INVOCATION_ID",
            "_SYSTEMD_INVOCATION_ID",
            "OBJECT_PID",
            "_PID",
        ]
        .into_iter()
        .find_map(|key| record[key].as_str())
        .unwrap_or("")
        .to_string();
        if let Some(pos) = message.find("fatal error:") {
            fatals.insert(identity.clone(), (at, message[pos..].to_string()));
        }
        if message.contains(&exited) {
            let fatal = fatals.remove(&identity).or_else(|| {
                // Manager records on older systemd lack the application's pid.
                // Only one candidate can be correlated without an identity.
                let identifies_process = [
                    "OBJECT_SYSTEMD_INVOCATION_ID",
                    "INVOCATION_ID",
                    "USER_INVOCATION_ID",
                    "_SYSTEMD_INVOCATION_ID",
                    "OBJECT_PID",
                ]
                .iter()
                .any(|key| record[*key].as_str().is_some());
                if !identifies_process && fatals.len() == 1 {
                    let key = fatals.keys().next().cloned()?;
                    fatals.remove(&key)
                } else {
                    None
                }
            });
            let code = message
                .split("code=")
                .nth(1)
                .and_then(|s| s.split([',', ' ']).next())
                .ok_or("journal exit has no code")?;
            let status = message
                .split("status=")
                .nth(1)
                .and_then(|s| s.split_whitespace().next())
                .ok_or("journal exit has no status")?
                .trim_end_matches([',', '.']);
            if code != "exited" || status.split('/').next() != Some("0") {
                journal.exits.push(Exit {
                    at,
                    status: status.into(),
                    fatal: fatal.map(|(_, text)| text),
                });
            }
        }
        if message.contains("proxied_native_head_moved")
            || message.contains("proxied_native_post_open_unobserved")
        {
            journal.fallbacks.push(at);
        }
        // The supervisor writes each order failure twice, once with Go's log
        // date in front; count only the bare record.
        if let Some(rest) = message.strip_prefix("gc: order exec ")
            && let Some((name, _)) = rest.split_once(" failed")
            && !name.is_empty()
            && !name.contains(char::is_whitespace)
        {
            journal.order_failures.push((at, name.into()));
        }
    }
    journal.incomplete_since = fatals.values().map(|(at, _)| *at).min();
    Ok(journal)
}
