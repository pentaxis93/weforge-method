//! Provider gauges. Credentials and child-process output never become errors.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use super::Env;
use super::readings::Reading;
use crate::clock::Utc;
use crate::process::run_bounded;

/// Safe failure kinds shared by the meter and model-list reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Unauthorized,
    Shape,
    Http(u16),
    Unreachable,
    NoCredentials,
    NoGauge,
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unauthorized => f.write_str("unauthorized"),
            Self::Shape => f.write_str("shape"),
            Self::Http(status) => write!(f, "http-{status}"),
            Self::Unreachable => f.write_str("unreachable"),
            Self::NoCredentials => f.write_str("no-credentials"),
            Self::NoGauge => f.write_str("no-gauge"),
        }
    }
}

/// Read all the meters of one provider, or record one safe failure for it.
pub fn read(reader: &str, provider: &str, env: &Env, now: Utc) -> Vec<Reading> {
    let result = match reader {
        "none" => return Vec::new(),
        "claude-oauth-usage" => claude(env, provider, now),
        "codex-session-files" => codex(env, provider, now),
        "agy-usage" => gemini(env, provider, now),
        _ => Err(Failure::Shape),
    };
    result.unwrap_or_else(|failure| {
        vec![Reading::Failure {
            at: now,
            provider: provider.to_owned(),
            failure: failure.to_string(),
        }]
    })
}

/// Make one authenticated GET. This is the sole reader of Claude's token.
/// HTTP failures have safe kinds; a successful body is for the caller to parse,
/// never to print or include in an error.
pub fn claude_get(path: &str, env: &Env) -> Result<(u16, String), Failure> {
    let credentials = home(env)
        .ok_or(Failure::NoCredentials)?
        .join(".claude/.credentials.json");
    let text = fs::read_to_string(credentials).map_err(|_| Failure::NoCredentials)?;
    let data: Value = serde_json::from_str(&text).map_err(|_| Failure::NoCredentials)?;
    let token = data["claudeAiOauth"]["accessToken"]
        .as_str()
        .filter(|token| {
            !token.is_empty()
                && !token.chars().any(char::is_whitespace)
                && !token.chars().any(char::is_control)
        })
        .ok_or(Failure::NoCredentials)?;
    let config = format!(
        "header = \"Authorization: Bearer {}\"\n",
        token.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let base = env
        .get(OsStr::new("WEFORGE_CAPACITY_CLAUDE_URL"))
        .and_then(|s| s.to_str())
        .unwrap_or("https://api.anthropic.com");
    let url = format!("{}{path}", base.trim_end_matches('/'));
    let mut args: Vec<OsString> = [
        "--silent",
        "--show-error",
        "--fail-with-body",
        "--max-time",
        "30",
        "--config",
        "-",
        "-H",
        "anthropic-beta: oauth-2025-04-20",
        "-w",
        "\\n%{http_code}",
    ]
    .map(OsString::from)
    .into();
    // The models endpoint also requires the API version; usage does not.
    if path.starts_with("/v1/models") {
        args.extend(["-H".into(), "anthropic-version: 2023-06-01".into()]);
    }
    args.push(url.into());
    // A test can shorten the bound, but never lengthen the production budget.
    let bound = env
        .get(OsStr::new("WEFORGE_CAPACITY_CLAUDE_TIMEOUT_MS"))
        .and_then(|s| s.to_str())
        .and_then(|s| s.parse::<u64>().ok())
        .map(Duration::from_millis)
        .unwrap_or(Duration::from_secs(35))
        .min(Duration::from_secs(35));
    let output = run_bounded(
        OsStr::new("curl"),
        &args,
        Path::new("/"),
        env,
        &[22],
        Some(config.as_bytes()),
        bound,
    )
    .map_err(|_| Failure::Unreachable)?;
    let (body, status) = output
        .stdout
        .trim_end()
        .rsplit_once('\n')
        .ok_or(Failure::Unreachable)?;
    let status: u16 = status
        .parse()
        .ok()
        .filter(|s| (100..=599).contains(s))
        .ok_or(Failure::Unreachable)?;
    match status {
        200 if output.status == 0 => Ok((status, body.to_owned())),
        200 => Err(Failure::Unreachable),
        401 | 403 => Err(Failure::Unauthorized),
        _ => Err(Failure::Http(status)),
    }
}

fn home(env: &Env) -> Option<PathBuf> {
    env.get(OsStr::new("HOME")).map(PathBuf::from)
}

/// The endpoint uses both Z and +00:00 for UTC; our clock truncates fractions.
fn timestamp(value: &Value) -> Result<Utc, Failure> {
    let text = value.as_str().ok_or(Failure::Shape)?;
    let normalized = text.strip_suffix("+00:00").map(|s| format!("{s}Z"));
    Utc::parse(normalized.as_deref().unwrap_or(text)).map_err(|_| Failure::Shape)
}

fn claude(env: &Env, provider: &str, now: Utc) -> Result<Vec<Reading>, Failure> {
    let (_, body) = claude_get("/api/oauth/usage", env)?;
    let data: Value = serde_json::from_str(&body).map_err(|_| Failure::Shape)?;
    let limits = data["limits"].as_array().ok_or(Failure::Shape)?;
    let start = data["seven_day_breakdown"]
        .get("window_started_at")
        .filter(|value| !value.is_null())
        .map(timestamp)
        .transpose()?;
    let gauge_at = data["seven_day_breakdown"]
        .get("as_of")
        .filter(|value| !value.is_null())
        .or_else(|| data.get("as_of").filter(|value| !value.is_null()))
        .map(timestamp)
        .transpose()?
        .unwrap_or(now);
    let mut readings = Vec::new();
    for row in limits {
        let meter = match row["kind"].as_str() {
            Some("weekly_all") => provider.to_owned(),
            Some("weekly_scoped") => {
                let name = row["scope"]["model"]["display_name"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty() && !s.chars().any(char::is_control))
                    .ok_or(Failure::Shape)?;
                format!("{provider}:{name}")
            }
            _ => continue,
        };
        let percent = row["percent"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or(Failure::Shape)?;
        let resets_at = timestamp(&row["resets_at"])?;
        let start = match start {
            Some(start) => start,
            None => Utc(resets_at.0.checked_sub(7 * 24 * 60 * 60).ok_or(Failure::Shape)?),
        };
        let window_seconds = resets_at
            .0
            .checked_sub(start.0)
            .filter(|n| *n > 0)
            .ok_or(Failure::Shape)?;
        readings.push(Reading::Meter {
            at: now,
            provider: provider.to_owned(),
            meter,
            percent,
            resets_at: Some(resets_at),
            window_seconds: Some(window_seconds),
            gauge_at: Some(gauge_at),
        });
    }
    if readings.is_empty() {
        Err(Failure::Shape)
    } else {
        Ok(readings)
    }
}

fn codex(env: &Env, provider: &str, now: Utc) -> Result<Vec<Reading>, Failure> {
    let root = env
        .get(OsStr::new("CODEX_HOME"))
        .map(PathBuf::from)
        .or_else(|| home(env).map(|path| path.join(".codex")))
        .ok_or(Failure::NoGauge)?
        .join("sessions");
    let mut paths = vec![root];
    for _ in 0..3 {
        paths = paths
            .iter()
            .flat_map(|path| children(path))
            .filter(|path| path.is_dir())
            .collect();
    }
    let mut files: Vec<_> = paths
        .iter()
        .flat_map(|path| children(path))
        .filter(|path| path.extension().is_some_and(|ext| ext == "jsonl"))
        .filter_map(|path| {
            let metadata = path.metadata().ok()?;
            metadata.is_file().then(|| (metadata.modified().ok(), path))
        })
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    let mut newest = None;
    for (_, path) in files.into_iter().take(10) {
        let Ok(bytes) = fs::read(path) else { continue };
        for line in String::from_utf8_lossy(&bytes).lines().rev() {
            let Ok(event) = serde_json::from_str::<Value>(line) else {
                continue;
            };
            if rate_limits(&event).is_none() {
                continue;
            }
            let gauge_at = event.get("timestamp").map(timestamp).transpose()?;
            // Keep subsecond ordering even though readings store whole seconds.
            let fraction = event["timestamp"]
                .as_str()
                .and_then(|text| text.split_once('.'))
                .map(|(_, fraction)| {
                    fraction
                        .trim_end_matches('Z')
                        .trim_end_matches("+00:00")
                        .trim_end_matches('0')
                })
                .unwrap_or_default()
                .to_owned();
            let order = (gauge_at, fraction);
            if newest.as_ref().is_none_or(|(at, _)| order > *at) {
                newest = Some((order, event));
            }
        }
    }
    let ((gauge_at, _), event) = newest.ok_or(Failure::NoGauge)?;
    let limits = rate_limits(&event).expect("selected gauge");
    let mut readings = Vec::new();
    for (key, meter) in [
        ("primary", provider.to_owned()),
        ("secondary", format!("{provider}:secondary")),
    ] {
        let Some(window) = limits.get(key).filter(|v| !v.is_null()) else {
            continue;
        };
        let percent = window["used_percent"]
            .as_f64()
            .filter(|n| n.is_finite() && *n >= 0.0 && n.round() <= u32::MAX as f64)
            .ok_or(Failure::Shape)?
            .round() as u32;
        let reset = window["resets_at"]
            .as_u64()
            .map(Utc)
            .ok_or(Failure::Shape)?;
        let seconds = window["window_minutes"]
            .as_u64()
            .and_then(|n| n.checked_mul(60))
            .filter(|n| *n > 0)
            .ok_or(Failure::Shape)?;
        readings.push(Reading::Meter {
            at: now,
            provider: provider.to_owned(),
            meter,
            percent: if reset <= now { 0 } else { percent },
            resets_at: (reset > now).then_some(reset),
            window_seconds: Some(seconds),
            gauge_at,
        });
    }
    Ok(readings)
}

/// Gemini's quota, as the Antigravity CLI reports it for the operator's
/// account. `agy -p /usage` answers from the account's quota without starting
/// an agent turn, spending quota or leaving a conversation (`agy usage`, from
/// agy 1.5.22, is the same reading). Its quota has two groups, each with a
/// weekly and a five-hour window: Gemini's models, which the city's Gemini
/// work runs on, and the Claude and GPT models agy also offers. The weekly
/// window of Gemini's group is the provider's meter, and its five-hour window
/// a meter of its own, since it can stop a run on its own; the city runs no
/// work on the other group, so it is not read.
///
/// The meter runs this once a run, hourly, as it reads the other providers:
/// a reading costs no quota, but each is a second agy process signed in to
/// the operator's account beside any session of theirs, so it runs no more
/// often than the card needs. It is made with the sign-in kept in agy's file
/// (`AGY_CLI_FORCE_FILE_TOKEN_STORAGE`), the form in which a reading was seen
/// to leave the stored sign-in as it was and a session beside it signed in,
/// and with agy's log sent nowhere, so that an hourly reading neither leaves a
/// log behind nor moves `cli.log` away from the last real run.
fn gemini(env: &Env, provider: &str, now: Utc) -> Result<Vec<Reading>, Failure> {
    // Without a stored sign-in agy waits for one until it is killed; only
    // the file's presence is looked at, never what it holds.
    if !home(env)
        .ok_or(Failure::NoCredentials)?
        .join(".gemini/antigravity-cli/antigravity-oauth-token")
        .is_file()
    {
        return Err(Failure::NoCredentials);
    }
    let mut env = env.clone();
    env.insert(
        "AGY_CLI_FORCE_FILE_TOKEN_STORAGE".into(),
        OsString::from("true"),
    );
    // A test can shorten the bound, but never lengthen the production budget.
    let bound = env
        .get(OsStr::new("WEFORGE_CAPACITY_AGY_TIMEOUT_MS"))
        .and_then(|s| s.to_str())
        .and_then(|s| s.parse::<u64>().ok())
        .map(Duration::from_millis)
        .unwrap_or(Duration::from_secs(30))
        .min(Duration::from_secs(30));
    // `-p` takes the next word as its prompt, so it comes last.
    let args: Vec<OsString> = [
        "--output-format",
        "json",
        "--log-file",
        "/dev/null",
        "-p",
        "/usage",
    ]
    .map(OsString::from)
    .into();
    // A stored sign-in agy cannot use makes it print its error and then wait
    // for a new one, as it does with none: the bound ends that run, and it
    // reads unreachable.
    let output = run_bounded(
        OsStr::new("agy"),
        &args,
        Path::new("/"),
        &env,
        &[],
        None,
        bound,
    )
    .map_err(|_| Failure::Unreachable)?;
    let data: Value = serde_json::from_str(&output.stdout).map_err(|_| Failure::Shape)?;
    if data["status"] != "SUCCESS" {
        let error = data["error"].as_str().unwrap_or_default();
        return Err(if error.contains("authentication") {
            Failure::Unauthorized
        } else {
            Failure::Unreachable
        });
    }
    let buckets: Vec<&Value> = data["command"]["data"]["groups"]
        .as_array()
        .ok_or(Failure::Shape)?
        .iter()
        .filter_map(|group| group["buckets"].as_array())
        .flatten()
        .collect();
    let bucket = |id: &str| buckets.iter().find(|bucket| bucket["id"] == id);
    let mut readings = vec![quota(
        bucket("gemini-weekly").ok_or(Failure::Shape)?,
        provider.to_owned(),
        provider,
        now,
    )?];
    // agy has shown the five-hour window disabled while the weekly is spent,
    // in a shape not yet recorded: the weekly is the meter that matters then,
    // so a five-hour window that cannot be read is left out, not a failure.
    if let Some(Ok(reading)) =
        bucket("gemini-5h").map(|five| quota(five, format!("{provider}:Five-hour"), provider, now))
    {
        readings.push(reading);
    }
    Ok(readings)
}

/// One window of agy's quota as a reading: the share used is what does not
/// remain. A reset at or before the run, as the epoch agy gives a window not
/// yet begun, is no reset.
fn quota(bucket: &Value, meter: String, provider: &str, now: Utc) -> Result<Reading, Failure> {
    let remaining = bucket["remaining_fraction"]
        .as_f64()
        .filter(|n| (0.0..=1.0).contains(n))
        .ok_or(Failure::Shape)?;
    let window_seconds = match bucket["window"].as_str() {
        Some("weekly") => 7 * 86_400,
        Some("5h") => 5 * 3600,
        _ => return Err(Failure::Shape),
    };
    let reset = timestamp(&bucket["reset_time"])?;
    Ok(Reading::Meter {
        at: now,
        provider: provider.to_owned(),
        meter,
        percent: ((1.0 - remaining) * 100.0).round() as u32,
        resets_at: (reset > now).then_some(reset),
        window_seconds: Some(window_seconds),
        gauge_at: Some(now),
    })
}

fn children(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .collect()
}

fn rate_limits(value: &Value) -> Option<&Value> {
    let fields = value.as_object()?;
    if let Some(limits) = fields.get("rate_limits")
        && limits.is_object()
        && limits.get("primary").is_some_and(|v| v.is_object())
    {
        return Some(limits);
    }
    fields.values().find_map(rate_limits)
}
