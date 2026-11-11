//! The operator's channel: one interface the rest of the pack uses, and the
//! only code that knows Healthchecks.
//!
//! A ping URL is a secret. It is read from the file an environment variable
//! names, given to `curl` on standard input and never in an argument, and no
//! error, log line or message carries it, or `curl`'s own words.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use super::RAN_OUT;
use crate::process::run_bounded;

/// How long one `curl` may take, retries included.
const PING_TIMEOUT: Duration = Duration::from_secs(45);

/// The pause between a proposal's success ping and its `/fail` ping, so that
/// Healthchecks sees two transitions.
pub const PAUSE: Duration = Duration::from_secs(1);

/// The ways to tell the operator that something stands or that nothing does.
pub trait Carrier {
    /// Raise an alert that carries `message`.
    fn send(&self, message: &str) -> Result<(), CarrierError>;
    /// Tell the carrier that no proposal stands.
    fn clear(&self) -> Result<(), CarrierError>;
}

/// The two pings of a check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ping {
    /// `POST <url>`: the check is up.
    Success,
    /// `POST <url>/fail`: the check is down, with a body.
    Fail,
}

impl fmt::Display for Ping {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Ping::Success => "success",
            Ping::Fail => "fail",
        })
    }
}

/// A ping that did not go through: which, and how `curl` ended. Never the URL
/// or `curl`'s output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarrierError {
    pub ping: Ping,
    /// `curl`'s exit status; -1 when it could not run or ran out of time.
    pub status: i32,
    /// Why, in this program's words, when `curl` did not get to answer.
    pub reason: String,
}

impl CarrierError {
    fn new(ping: Ping, status: i32, reason: impl Into<String>) -> CarrierError {
        CarrierError {
            ping,
            status,
            reason: reason.into(),
        }
    }
}

impl fmt::Display for CarrierError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.reason.is_empty() {
            write!(
                f,
                "the {} ping failed: curl exited {}",
                self.ping, self.status
            )
        } else {
            write!(f, "the {} ping failed: {}", self.ping, self.reason)
        }
    }
}

impl std::error::Error for CarrierError {}

/// Why the ping file could not give a URL. It names the path and says nothing
/// of what the file holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PingFileError {
    pub path: PathBuf,
    pub problem: PingFileProblem,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PingFileProblem {
    Missing,
    /// It exists and could not be read (the kind of the I/O error).
    Unreadable(String),
    Empty,
    /// It holds more than one word, or something that is not text.
    NotOneUrl,
}

impl fmt::Display for PingFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path.display();
        match &self.problem {
            PingFileProblem::Missing => write!(f, "the ping file {path} is missing"),
            PingFileProblem::Unreadable(kind) => {
                write!(f, "the ping file {path} cannot be read ({kind})")
            }
            PingFileProblem::Empty => write!(f, "the ping file {path} is empty"),
            PingFileProblem::NotOneUrl => {
                write!(f, "the ping file {path} does not hold a single URL")
            }
        }
    }
}

impl std::error::Error for PingFileError {}

/// The ping URL in the file at `path`, trimmed.
pub fn read_ping_file(path: &Path) -> Result<String, PingFileError> {
    let error = |problem| PingFileError {
        path: path.to_path_buf(),
        problem,
    };
    let bytes = fs::read(path).map_err(|failure| {
        error(match failure.kind() {
            io::ErrorKind::NotFound => PingFileProblem::Missing,
            kind => PingFileProblem::Unreadable(kind.to_string()),
        })
    })?;
    let text = String::from_utf8(bytes).map_err(|_| error(PingFileProblem::NotOneUrl))?;
    let url = text.trim();
    if url.is_empty() {
        Err(error(PingFileProblem::Empty))
    } else if url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        Err(error(PingFileProblem::NotOneUrl))
    } else {
        Ok(url.to_string())
    }
}

/// A check's public state, without any credential or API response details.
#[derive(Debug, serde::Deserialize)]
pub struct Check {
    pub name: String,
    pub status: String,
}

/// Read the check list with a key confined to curl's stdin configuration.
/// Failures use our own words: curl's output may contain the credential.
pub fn read_checks(
    key_file: &Path,
    env: &HashMap<OsString, OsString>,
    deadline: Instant,
) -> Result<Vec<Check>, String> {
    let key = read_ping_file(key_file).map_err(|error| match error.problem {
        PingFileProblem::Missing => "checks key file is missing".to_owned(),
        PingFileProblem::Unreadable(_) => "checks key file cannot be read".to_owned(),
        PingFileProblem::Empty => "checks key file is empty".to_owned(),
        PingFileProblem::NotOneUrl => "checks key file must hold a single token".to_owned(),
    })?;
    let bound = deadline
        .saturating_duration_since(Instant::now())
        .min(Duration::from_secs(35));
    if bound.is_zero() {
        return Err("checks read ran out of time".into());
    }
    let args = [
        "--silent",
        "--show-error",
        "--fail",
        "--max-time",
        "30",
        "--config",
        "-",
        "https://healthchecks.io/api/v3/checks/",
    ]
    .map(OsString::from);
    let config = format!("header = \"X-Api-Key: {}\"\n", escape(&key));
    let output = run_bounded(
        OsStr::new("curl"),
        &args,
        Path::new("/"),
        env,
        &[],
        Some(config.as_bytes()),
        bound,
    )
    .map_err(|error| format!("checks read failed: curl exited {}", error.status))?;
    #[derive(serde::Deserialize)]
    struct Checks {
        checks: Vec<Check>,
    }
    serde_json::from_str::<Checks>(&output.stdout)
        .map(|response| response.checks)
        .map_err(|_| "checks read returned an invalid check list".into())
}

/// A Healthchecks check, pinged with `curl`.
#[derive(Debug, Clone)]
pub struct Healthchecks {
    /// The file that holds the check's ping URL.
    pub ping_file: PathBuf,
    /// The environment `curl` runs in (`PATH`, and `TMPDIR` for the body).
    pub env: HashMap<OsString, OsString>,
    /// Between the success ping and the `/fail` ping of a `send`.
    pub pause: Duration,
    /// When the caller's time ends, and the least a ping needs before then;
    /// none for a caller with no limit but the ping's own.
    pub deadline: Option<(Instant, Duration)>,
}

impl Healthchecks {
    /// The check goes up: the success ping alone.
    pub fn up(&self) -> Result<(), CarrierError> {
        self.ping(Ping::Success, "")
    }

    /// The check goes down with `body`: the `/fail` ping alone.
    pub fn down(&self, body: &str) -> Result<(), CarrierError> {
        self.ping(Ping::Fail, body)
    }

    /// What a ping may take: its own bound, or what is left of the caller's
    /// time. None when too little is left to start one.
    fn bound(&self) -> Option<Duration> {
        let Some((deadline, floor)) = self.deadline else {
            return Some(PING_TIMEOUT);
        };
        let left = deadline.saturating_duration_since(Instant::now());
        (left >= floor).then(|| PING_TIMEOUT.min(left))
    }

    fn ping(&self, ping: Ping, body: &str) -> Result<(), CarrierError> {
        let bound = self
            .bound()
            .ok_or_else(|| CarrierError::new(ping, -1, RAN_OUT))?;
        let url = read_ping_file(&self.ping_file)
            .map_err(|error| CarrierError::new(ping, -1, error.to_string()))?;
        let target = match ping {
            Ping::Success => url,
            Ping::Fail => format!("{}/fail", url.trim_end_matches('/')),
        };
        let scratch = Scratch::new(&self.env, body.as_bytes()).map_err(|error| {
            CarrierError::new(ping, -1, format!("no place for the body: {error}"))
        })?;
        let args: Vec<OsString> = [
            "--config",
            "-",
            "--fail",
            "--silent",
            "--show-error",
            "--max-time",
            "30",
            "--retry",
            "2",
            "--request",
            "POST",
        ]
        .iter()
        .map(OsString::from)
        .chain([
            OsString::from("--data-binary"),
            OsString::from(format!("@{}", scratch.body.display())),
            OsString::from("--output"),
            OsString::from("/dev/null"),
        ])
        .collect();
        let config = format!("url = \"{}\"\n", escape(&target));
        run_bounded(
            OsStr::new("curl"),
            &args,
            Path::new("/"),
            &self.env,
            &[],
            Some(config.as_bytes()),
            bound,
        )
        .map(|_| ())
        .map_err(|error| {
            // curl's own words can name the host; only its status is kept, and
            // our own words when it never got to run.
            if error.status == -1 {
                CarrierError::new(
                    ping,
                    -1,
                    format!("curl did not run: {}", error.output.trim()),
                )
            } else {
                CarrierError::new(ping, error.status, "")
            }
        })
    }
}

impl Carrier for Healthchecks {
    /// Success, the pause, then `/fail` with the message: every proposal is a
    /// DOWN transition, whatever the check's state was.
    fn send(&self, message: &str) -> Result<(), CarrierError> {
        // Room for both pings and the pause, or none is sent: the check must
        // not be left up with no proposal on it.
        if let Some((deadline, floor)) = self.deadline
            && deadline.saturating_duration_since(Instant::now()) < floor * 2 + self.pause
        {
            return Err(CarrierError::new(Ping::Success, -1, RAN_OUT));
        }
        self.up()?;
        thread::sleep(self.pause);
        self.down(message)
    }

    /// The success ping alone.
    fn clear(&self) -> Result<(), CarrierError> {
        self.up()
    }
}

/// A quoted string of curl's configuration syntax.
fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('"', "\\\"")
}

/// A private directory (mode 0700) holding the body in a file (mode 0600),
/// removed when this is dropped.
struct Scratch {
    dir: PathBuf,
    body: PathBuf,
}

impl Scratch {
    fn new(env: &HashMap<OsString, OsString>, body: &[u8]) -> io::Result<Scratch> {
        use std::io::Write;
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let base = env
            .get(OsStr::new("TMPDIR"))
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.subsec_nanos())
            .unwrap_or(0);
        for _ in 0..16 {
            let name = format!(
                "weforge-channel-{}-{nanos}-{}",
                process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            );
            let dir = base.join(name);
            match fs::DirBuilder::new().mode(0o700).create(&dir) {
                Ok(()) => {
                    let scratch = Scratch {
                        body: dir.join("body"),
                        dir,
                    };
                    let mut file = fs::OpenOptions::new()
                        .write(true)
                        .create_new(true)
                        .mode(0o600)
                        .open(&scratch.body)?;
                    file.write_all(body)?;
                    return Ok(scratch);
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "no unused directory name",
        ))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
