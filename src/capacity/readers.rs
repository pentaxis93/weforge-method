//! Provider gauges. Credentials and child-process output never become errors.

use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::{self, Read, Write};
use std::ops::ControlFlow;
use std::os::fd::FromRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;
use serde_json::{Value, json};

use super::Env;
use super::readings::Reading;
use crate::clock::Utc;
use crate::process::{run_bounded, run_lines};

/// Safe failure kinds shared by the meter and model-list reader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Unauthorized,
    Shape,
    Http(u16),
    Unreachable,
    /// The reader did not answer within its bound.
    Timeout,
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
            Self::Timeout => f.write_str("timeout"),
            Self::NoCredentials => f.write_str("no-credentials"),
            Self::NoGauge => f.write_str("no-gauge"),
        }
    }
}

/// Read all the meters of one provider, or record one safe failure for it.
/// `socket` is the gate's, for a `credit-ledger` reader.
pub fn read(
    reader: &str,
    socket: Option<&Path>,
    provider: &str,
    env: &Env,
    now: Utc,
) -> Vec<Reading> {
    read_within(reader, socket, provider, env, now, None)
}

/// As [`read`], for the card, which someone waits for: the reader checks
/// `until` before it asks to start a program, starts none once it has passed
/// (the read is a timeout), and gives each the time left to it where its own
/// bound would run later. Scheduling can delay a start or a stop past `until`,
/// and output a program's children hold after it exits is waited for up to a
/// second longer.
pub fn read_within(
    reader: &str,
    socket: Option<&Path>,
    provider: &str,
    env: &Env,
    now: Utc,
    until: Option<Instant>,
) -> Vec<Reading> {
    let result = match reader {
        "none" => return Vec::new(),
        "claude-oauth-usage" => claude(env, provider, now, until),
        "codex-session-files" => codex(env, provider, now),
        "agy-usage" => gemini(env, provider, now, until),
        "credit-ledger" => credit(socket, env, provider, now, until),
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

/// The longest the reader waits for a credit gate's answer.
const CREDIT_BOUND: Duration = Duration::from_secs(2);
/// The bases a credit gate's `status` names: an estimate from its ledger, no
/// key configured, and the key's pool exhausted (a `402`).
const CREDIT_BASES: [&str; 3] = ["ledger-est", "unconfigured", "exhausted-402"];
/// How long the reader waits before it asks a gate with a full queue again.
const CONNECT_RETRY: Duration = Duration::from_millis(10);
/// A `status` answer is one short line; a longer one is not a gate's.
const CREDIT_ANSWER_LIMIT: usize = 64 * 1024;

/// What a credit gate's `status` answer carries for the reading: the fields
/// of `Reading::Credit` other than the ones the reader fills itself. The rate,
/// the days left and the anchor may be absent, as a gate with no history gives
/// them; the others drive the wake's transitions, so an answer without one is
/// not a status. Any other field of the answer is ignored.
#[derive(Deserialize)]
struct CreditStatus {
    remaining_micros: u64,
    burn_24h_micros: u64,
    burn_7d_micros: u64,
    daily_rate_micros: Option<u64>,
    days_remaining_est: Option<u32>,
    anchored_at: Option<String>,
    basis: String,
    assumed_grants: u32,
    burn_anomaly: bool,
    model_drift: Vec<String>,
}

/// Ask a credit pool's gate for its `status` over its Unix socket. The gate
/// never touches Google or its key to answer, so the answer is a reading of
/// the gate itself: `gauge_at` is the time it answered.
fn credit(
    socket: Option<&Path>,
    env: &Env,
    provider: &str,
    now: Utc,
    until: Option<Instant>,
) -> Result<Vec<Reading>, Failure> {
    in_time(until)?;
    let socket = socket.ok_or(Failure::Unreachable)?;
    // One bound covers the connection and its whole exchange; a socket
    // timeout of zero is invalid, so none is set with no time left.
    let bound = Instant::now() + CREDIT_BOUND;
    let deadline = until.map_or(bound, |until| until.min(bound));
    let mut stream = connect_by(socket, deadline)?;
    stream
        .set_write_timeout(Some(time_to(deadline)?))
        .map_err(|_| Failure::Unreachable)?;
    stream
        .write_all(b"{\"op\":\"status\"}\n")
        .map_err(socket_failure)?;
    let line = read_answer(&mut stream, deadline)?;
    let reply: Value = serde_json::from_slice(&line).map_err(|_| Failure::Shape)?;
    if reply["ok"] != Value::Bool(true) {
        return Err(Failure::Shape);
    }
    let status: CreditStatus =
        serde_json::from_value(reply["data"].clone()).map_err(|_| Failure::Shape)?;
    // The card and the wake read the basis; a value the gate's contract does
    // not name would be taken for an ordinary balance.
    if !CREDIT_BASES.contains(&status.basis.as_str()) {
        return Err(Failure::Shape);
    }
    let anchored_at = status
        .anchored_at
        .map(|at| Utc::parse(&at).map_err(|_| Failure::Shape))
        .transpose()?;
    Ok(vec![Reading::Credit {
        at: now,
        provider: provider.to_owned(),
        meter: provider.to_owned(),
        remaining_micros: status.remaining_micros,
        burn_24h_micros: status.burn_24h_micros,
        burn_7d_micros: status.burn_7d_micros,
        daily_rate_micros: status.daily_rate_micros,
        days_remaining_est: status.days_remaining_est,
        anchored_at,
        basis: status.basis,
        assumed_grants: status.assumed_grants,
        burn_anomaly: status.burn_anomaly,
        model_drift: status.model_drift,
        gauge_at: Some(answered(env, now)),
    }])
}

/// Read a gate's answer line from `stream` by `deadline`: up to the first
/// newline, or to the end of the stream if it closes first. The answer,
/// newline included, may hold `CREDIT_ANSWER_LIMIT` bytes and no more: each
/// read is cut to what is left of that, and a gate that fills it without
/// ending its line is not answering with a status, so that is `shape`.
fn read_answer(stream: &mut UnixStream, deadline: Instant) -> Result<Vec<u8>, Failure> {
    let mut answer = Vec::new();
    let mut chunk = [0u8; 4096];
    while !answer.contains(&b'\n') {
        let room = CREDIT_ANSWER_LIMIT - answer.len();
        if room == 0 {
            return Err(Failure::Shape);
        }
        stream
            .set_read_timeout(Some(time_to(deadline)?))
            .map_err(|_| Failure::Unreachable)?;
        let take = room.min(chunk.len());
        match stream.read(&mut chunk[..take]).map_err(socket_failure)? {
            0 => break,
            n => answer.extend_from_slice(&chunk[..n]),
        }
    }
    answer.truncate(
        answer
            .iter()
            .position(|b| *b == b'\n')
            .unwrap_or(answer.len()),
    );
    Ok(answer)
}

/// Connect to `socket` by `deadline`. The standard library has no connect
/// with a bound, and a gate whose queue of waiting connections is full holds
/// a blocking connect until it takes one. The connect is made nonblocking
/// instead: where the queue is full it answers `EAGAIN` and is made again
/// until the deadline, so no attempt outlives the call, and one that does not
/// succeed in time is a timeout. The deadline is checked before each attempt,
/// the first included, so no connection is begun once it has passed, and a
/// connection made after it is dropped, not returned. An absent or refused
/// socket, or a path no socket address holds, is unreachable.
fn connect_by(socket: &Path, deadline: Instant) -> Result<UnixStream, Failure> {
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let path = socket.as_os_str().as_bytes();
    // The address holds the path and its closing nul.
    if path.is_empty() || path.len() >= address.sun_path.len() || path.contains(&0) {
        return Err(Failure::Unreachable);
    }
    for (slot, byte) in address.sun_path.iter_mut().zip(path) {
        *slot = *byte as libc::c_char;
    }
    loop {
        if Instant::now() >= deadline {
            return Err(Failure::Timeout);
        }
        // SAFETY: a plain socket call; the descriptor is owned at once.
        let fd = unsafe {
            libc::socket(
                libc::AF_UNIX,
                libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
                0,
            )
        };
        if fd < 0 {
            return Err(Failure::Unreachable);
        }
        // SAFETY: `fd` is a socket this call owns and nothing else holds.
        let stream = unsafe { UnixStream::from_raw_fd(fd) };
        // SAFETY: the address is a complete `sockaddr_un` of this size.
        let connected = unsafe {
            libc::connect(
                fd,
                (&raw const address).cast(),
                std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t,
            )
        };
        if connected == 0 {
            if Instant::now() >= deadline {
                return Err(Failure::Timeout);
            }
            stream
                .set_nonblocking(false)
                .map_err(|_| Failure::Unreachable)?;
            return Ok(stream);
        }
        match io::Error::last_os_error().raw_os_error() {
            // The queue is full: this connection would have to wait. A
            // refused attempt leaves nothing behind, so it is made again.
            Some(libc::EAGAIN) | Some(libc::EINTR) => {}
            _ => return Err(Failure::Unreachable),
        }
        drop(stream);
        let left = deadline.saturating_duration_since(Instant::now());
        thread::sleep(left.min(CONNECT_RETRY));
    }
}

/// The time to `deadline`, for a socket timeout, which cannot be zero: where
/// none is left the exchange has timed out.
fn time_to(deadline: Instant) -> Result<Duration, Failure> {
    let left = deadline.saturating_duration_since(Instant::now());
    if left.is_zero() {
        Err(Failure::Timeout)
    } else {
        Ok(left)
    }
}

/// A socket that did not answer in time is a timeout; any other failure of it
/// leaves its gate unreachable.
fn socket_failure(error: io::Error) -> Failure {
    match error.kind() {
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut => Failure::Timeout,
        _ => Failure::Unreachable,
    }
}

/// Make one authenticated GET. This is the sole reader of Claude's token.
/// HTTP failures have safe kinds; a successful body is for the caller to parse,
/// never to print or include in an error.
pub fn claude_get(path: &str, env: &Env) -> Result<(u16, String), Failure> {
    claude_get_within(path, env, None)
}

/// The time left before `until`, which is no limit where there is none.
fn left(until: Option<Instant>) -> Duration {
    until.map_or(Duration::MAX, |until| {
        until.saturating_duration_since(Instant::now())
    })
}

/// A program is not started once `until` has passed: its read is a timeout.
fn in_time(until: Option<Instant>) -> Result<(), Failure> {
    match until {
        Some(until) if Instant::now() >= until => Err(Failure::Timeout),
        _ => Ok(()),
    }
}

/// The time a provider answered, for a gauge that answers for the moment it
/// is read: the run's time, or later where the clock has moved on since.
fn answered(env: &Env, now: Utc) -> Utc {
    Utc::now(env).map_or(now, |then| then.max(now))
}

fn claude_get_within(
    path: &str,
    env: &Env,
    until: Option<Instant>,
) -> Result<(u16, String), Failure> {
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
        .min(Duration::from_secs(35))
        .min(left(until));
    in_time(until)?;
    let output = run_bounded(
        OsStr::new("curl"),
        &args,
        Path::new("/"),
        env,
        &[22],
        Some(config.as_bytes()),
        bound,
    )
    .map_err(failed)?;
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

/// A program that ran out of its bound timed out, as did curl stopped at its
/// own `--max-time` (its status 28); any other failure to run it leaves its
/// provider unreachable. Its output is never kept.
fn failed(error: crate::process::CommandError) -> Failure {
    let curl_timeout = error.program == "curl" && error.status == 28;
    if curl_timeout || (error.status == -1 && error.output.starts_with("timed out after")) {
        Failure::Timeout
    } else {
        Failure::Unreachable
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

fn claude(
    env: &Env,
    provider: &str,
    now: Utc,
    until: Option<Instant>,
) -> Result<Vec<Reading>, Failure> {
    let (_, body) = claude_get_within("/api/oauth/usage", env, until)?;
    let answered = answered(env, now);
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
        .unwrap_or(answered);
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
            None => Utc(resets_at
                .0
                .checked_sub(7 * 24 * 60 * 60)
                .ok_or(Failure::Shape)?),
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

/// Codex's allowance is used up, and a run would be paid from the account's
/// credits, until the reset its answer gives.
pub struct CodexUsedUp {
    pub until: Option<Utc>,
}

/// Ask Codex itself, which runs no agent and spends nothing, whether its
/// account still allows ordinary use. No answer is `None`, as one that allows
/// it is.
pub fn codex_used_up(env: &Env) -> Option<CodexUsedUp> {
    let asked = [
        json!({"id": 1, "method": "initialize", "params": {
            "clientInfo": {"name": "weforge-method", "version": env!("CARGO_PKG_VERSION")}
        }}),
        json!({"method": "initialized"}),
        json!({"id": 2, "method": "account/rateLimits/read"}),
    ]
    .map(|line| format!("{line}\n"))
    .concat();
    let mut answer = None;
    // It answers only while its input stays open, and never ends by itself.
    run_lines(
        OsStr::new("codex"),
        &[OsString::from("app-server")],
        Path::new("/"),
        env,
        asked.as_bytes(),
        Duration::from_secs(10),
        |line| match serde_json::from_str::<Value>(line) {
            Ok(value) if value["id"] == 2 => {
                answer = Some(value);
                ControlFlow::Break(())
            }
            _ => ControlFlow::Continue(()),
        },
    )
    .ok()?;
    let result = &answer?["result"];
    if result["ordinaryUsageAllowed"] != false {
        return None;
    }
    let until = ["primary", "secondary"]
        .iter()
        .map(|window| &result["rateLimits"][window])
        .filter(|window| window["usedPercent"].as_u64() >= Some(100))
        .filter_map(|window| window["resetsAt"].as_u64())
        .max()
        .map(Utc);
    Some(CodexUsedUp { until })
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
            // A window that has reset since the report was empty at its
            // reset, and that is the time its zero is from.
            gauge_at: if reset <= now { Some(reset) } else { gauge_at },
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
/// The meter runs this once a run, hourly, as it reads the other providers,
/// and the card once each time it is read: a reading costs no quota, but each
/// is a second agy process signed in to the operator's account beside any
/// session of theirs, so nothing else runs it. agy answers from one of two
/// snapshots of the quota, which can differ by about half a point, so one
/// reading is exact to about a point. It is made with the sign-in kept in agy's file
/// (`AGY_CLI_FORCE_FILE_TOKEN_STORAGE`), the form in which a reading was seen
/// to leave the stored sign-in as it was and a session beside it signed in,
/// and with agy's log sent nowhere, so that an hourly reading neither leaves a
/// log behind nor moves `cli.log` away from the last real run.
fn gemini(
    env: &Env,
    provider: &str,
    now: Utc,
    until: Option<Instant>,
) -> Result<Vec<Reading>, Failure> {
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
        .min(Duration::from_secs(30))
        .min(left(until));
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
    // reads as a timeout.
    in_time(until)?;
    let output = run_bounded(
        OsStr::new("agy"),
        &args,
        Path::new("/"),
        &env,
        &[],
        None,
        bound,
    )
    .map_err(failed)?;
    let answered = answered(&env, now);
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
        answered,
    )?];
    // agy has shown the five-hour window disabled while the weekly is spent,
    // in a shape not yet recorded: the weekly is the meter that matters then,
    // so a five-hour window that cannot be read is left out, not a failure.
    if let Some(Ok(reading)) = bucket("gemini-5h").map(|five| {
        quota(
            five,
            format!("{provider}:Five-hour"),
            provider,
            now,
            answered,
        )
    }) {
        readings.push(reading);
    }
    Ok(readings)
}

/// One window of agy's quota as a reading, taken by the run at `now` and
/// answered at `answered`: the share used is what does not remain. A reset at
/// or before the run, as the epoch agy gives a window not yet begun, is no
/// reset; the card judges a reset that passed before the answer itself.
fn quota(
    bucket: &Value,
    meter: String,
    provider: &str,
    now: Utc,
    answered: Utc,
) -> Result<Reading, Failure> {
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
        gauge_at: Some(answered),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agy_s_reading_keeps_the_run_s_reset_and_the_answer_s_time() {
        // The hourly meter's record judges a reset by its run, as before;
        // the gauge is from when agy answered, past that reset.
        let now = Utc::parse("2026-11-12T11:59:59Z").unwrap();
        let answered = Utc::parse("2026-11-12T12:00:02Z").unwrap();
        let bucket = serde_json::json!({
            "remaining_fraction": 0.01,
            "window": "weekly",
            "reset_time": "2026-11-12T12:00:00Z",
        });
        let reading = quota(&bucket, "gemini".into(), "gemini", now, answered).unwrap();
        let Reading::Meter {
            at,
            percent,
            resets_at,
            gauge_at,
            ..
        } = reading
        else {
            panic!("a meter reading");
        };
        assert_eq!(at, now);
        assert_eq!(percent, 99);
        assert_eq!(resets_at, Utc::parse("2026-11-12T12:00:00Z").ok());
        assert_eq!(gauge_at, Some(answered));
    }

    /// A listener whose backlog is zero and whose queue of waiting
    /// connections is full, as a gate that never takes one: the fillers are
    /// the connections held in the queue, which the test holds to its end.
    fn full_gate(socket: &Path) -> (std::os::unix::net::UnixListener, Vec<std::os::fd::OwnedFd>) {
        use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
        let listener = std::os::unix::net::UnixListener::bind(socket).unwrap();
        // SAFETY: the descriptor is the listener's own, which stays open.
        assert_eq!(unsafe { libc::listen(listener.as_raw_fd(), 0) }, 0);
        let address = address(socket);
        let mut fillers = Vec::new();
        loop {
            // SAFETY: plain socket calls; the descriptor is owned at once.
            let fd =
                unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_NONBLOCK, 0) };
            assert!(fd >= 0);
            let fd = unsafe { OwnedFd::from_raw_fd(fd) };
            let connected = unsafe {
                libc::connect(
                    fd.as_raw_fd(),
                    (&raw const address).cast(),
                    std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t,
                )
            };
            if connected != 0 {
                break;
            }
            fillers.push(fd);
            assert!(fillers.len() < 1024, "the queue never filled");
        }
        (listener, fillers)
    }

    /// The socket address of `socket`, a path short enough to hold one.
    fn address(socket: &Path) -> libc::sockaddr_un {
        let path = socket.as_os_str().as_encoded_bytes();
        // SAFETY: a `sockaddr_un` of zeroes is a valid value.
        let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
        address.sun_family = libc::AF_UNIX as libc::sa_family_t;
        // The address holds the path and its closing nul.
        assert!(
            path.len() < address.sun_path.len(),
            "{socket:?} is too long"
        );
        for (slot, byte) in address.sun_path.iter_mut().zip(path) {
            *slot = *byte as libc::c_char;
        }
        address
    }

    /// Leave at `socket` the file of a socket that never listened. A dropped
    /// `UnixListener` would not do: a child that another test forks holds a
    /// copy of its descriptor until it execs, and the listener answers
    /// meanwhile.
    fn unheard(socket: &Path) {
        use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
        // SAFETY: plain socket calls; the descriptor is owned at once.
        let fd = unsafe { libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_CLOEXEC, 0) };
        assert!(fd >= 0);
        let fd = unsafe { OwnedFd::from_raw_fd(fd) };
        let address = address(socket);
        let bound = unsafe {
            libc::bind(
                fd.as_raw_fd(),
                (&raw const address).cast(),
                std::mem::size_of::<libc::sockaddr_un>() as libc::socklen_t,
            )
        };
        assert_eq!(bound, 0);
    }

    #[test]
    fn a_connection_not_made_by_the_deadline_is_abandoned_and_never_completes() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("gate.sock");
        let (listener, fillers) = full_gate(&socket);
        let held = fillers.len();
        let deadline = Instant::now() + Duration::from_millis(300);
        let tried = connect_by(&socket, deadline);
        assert_eq!(tried.err(), Some(Failure::Timeout));
        assert!(Instant::now() >= deadline);
        // The gate takes the queued connections now. An attempt still pending
        // would complete into the room this makes and be taken as one more.
        listener.set_nonblocking(true).unwrap();
        let mut taken = 0;
        while listener.accept().is_ok() {
            taken += 1;
        }
        assert_eq!(taken, held);
        std::thread::sleep(Duration::from_millis(300));
        assert!(
            listener.accept().is_err(),
            "the abandoned attempt connected after its deadline"
        );
    }

    /// A gate that answers with `bytes` and holds the connection open, and
    /// the reader's end of it. The first byte goes alone, so that the reader's
    /// reads are not aligned to the bound.
    fn answering(bytes: Vec<u8>) -> (UnixStream, thread::JoinHandle<UnixStream>) {
        let (reader, mut gate) = UnixStream::pair().unwrap();
        let writer = thread::spawn(move || {
            gate.write_all(&bytes[..1]).unwrap();
            thread::sleep(Duration::from_millis(50));
            gate.write_all(&bytes[1..]).unwrap();
            gate
        });
        (reader, writer)
    }

    #[test]
    fn an_answer_line_may_fill_the_bound_and_no_more() {
        let deadline = Instant::now() + Duration::from_secs(5);
        // The longest answer the bound allows: the line and its newline hold
        // exactly the bound.
        let mut longest = vec![b' '; CREDIT_ANSWER_LIMIT - 1];
        longest.push(b'\n');
        let (mut reader, gate) = answering(longest);
        let line = read_answer(&mut reader, deadline).unwrap();
        assert_eq!(line.len(), CREDIT_ANSWER_LIMIT - 1);
        drop(gate.join().unwrap());
        // One byte more, and the reader has the bound's worth with no end of
        // line: it takes no more than the bound and calls the answer no status.
        let mut over = vec![b' '; CREDIT_ANSWER_LIMIT];
        over.push(b'\n');
        let (mut reader, gate) = answering(over);
        assert_eq!(read_answer(&mut reader, deadline), Err(Failure::Shape));
        let gate = gate.join().unwrap();
        gate.shutdown(std::net::Shutdown::Write).unwrap();
        let mut rest = Vec::new();
        reader.read_to_end(&mut rest).unwrap();
        assert_eq!(rest, b"\n", "the reader took bytes past the bound");
    }

    #[test]
    fn an_answer_that_ends_with_the_stream_is_read_to_its_end() {
        let deadline = Instant::now() + Duration::from_secs(5);
        let (mut reader, gate) = answering(b"{\"ok\":true}".to_vec());
        drop(gate.join().unwrap());
        assert_eq!(
            read_answer(&mut reader, deadline).unwrap(),
            b"{\"ok\":true}"
        );
    }

    #[test]
    fn no_connection_is_begun_once_the_deadline_has_passed() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("gate.sock");
        // A gate that takes connections, with room in its queue.
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        listener.set_nonblocking(true).unwrap();
        let expired = Instant::now();
        assert_eq!(connect_by(&socket, expired).err(), Some(Failure::Timeout));
        assert!(
            listener.accept().is_err(),
            "a connection was made after the deadline"
        );
        // A listener that has gone is still a timeout, not unreachable.
        drop(listener);
        assert_eq!(connect_by(&socket, expired).err(), Some(Failure::Timeout));
    }

    #[test]
    fn a_socket_that_is_absent_or_refuses_is_unreachable_not_a_timeout() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("gate.sock");
        let deadline = Instant::now() + Duration::from_secs(2);
        assert_eq!(
            connect_by(&socket, deadline).err(),
            Some(Failure::Unreachable)
        );
        // A socket file with no listener refuses.
        unheard(&socket);
        assert!(socket.exists());
        assert_eq!(
            connect_by(&socket, deadline).err(),
            Some(Failure::Unreachable)
        );
        // A path too long for a socket address is no gate's.
        let long = dir.path().join("x".repeat(200));
        assert_eq!(
            connect_by(&long, deadline).err(),
            Some(Failure::Unreachable)
        );
    }

    #[test]
    fn no_program_is_started_once_the_card_s_deadline_has_passed() {
        assert_eq!(in_time(None), Ok(()));
        let passed = Instant::now();
        assert_eq!(in_time(Some(passed)), Err(Failure::Timeout));
        assert_eq!(in_time(Some(passed + Duration::from_secs(60))), Ok(()));
        // Each reader, signed in, with curl and agy that leave a mark.
        let home = tempfile::tempdir().unwrap();
        let bin = home.path().join("bin");
        let marks = home.path().join("marks");
        fs::create_dir_all(home.path().join(".claude")).unwrap();
        fs::create_dir_all(home.path().join(".gemini/antigravity-cli")).unwrap();
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&marks).unwrap();
        fs::write(
            home.path().join(".claude/.credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"token"}}"#,
        )
        .unwrap();
        fs::write(
            home.path()
                .join(".gemini/antigravity-cli/antigravity-oauth-token"),
            "",
        )
        .unwrap();
        for program in ["curl", "agy"] {
            crate::stand_in::stand_in(
                &bin.join(program),
                &format!("#!/bin/sh\n: > '{}/{program}'\n", marks.display()),
            );
        }
        let env: Env = [
            ("HOME".into(), home.path().into()),
            ("PATH".into(), bin.clone().into()),
        ]
        .into_iter()
        .collect();
        let now = Utc::parse("2026-11-12T12:00:00Z").unwrap();
        for (reader, provider) in [("claude-oauth-usage", "claude"), ("agy-usage", "gemini")] {
            let readings = read_within(reader, None, provider, &env, now, Some(passed));
            assert_eq!(
                readings,
                vec![Reading::Failure {
                    at: now,
                    provider: provider.into(),
                    failure: "timeout".into(),
                }]
            );
        }
        assert_eq!(fs::read_dir(&marks).unwrap().count(), 0);
        // Given time, each does start its program.
        for (reader, provider) in [("claude-oauth-usage", "claude"), ("agy-usage", "gemini")] {
            read_within(reader, None, provider, &env, now, None);
        }
        assert_eq!(fs::read_dir(&marks).unwrap().count(), 2);
    }
}
