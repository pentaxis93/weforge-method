//! JSON-lines readings, serialized under a lock that survives file replacement.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::clock::Utc;

pub(crate) const RETENTION_SECONDS: u64 = 56 * 86_400;
// The wake uses the same bounded wait and polling interval for local flock.
const LOCK_WAIT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Reading {
    Meter {
        #[serde(with = "utc")]
        at: Utc,
        provider: String,
        meter: String,
        percent: u32,
        #[serde(
            default,
            with = "optional_utc",
            skip_serializing_if = "Option::is_none"
        )]
        resets_at: Option<Utc>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        window_seconds: Option<u64>,
        #[serde(
            default,
            with = "optional_utc",
            skip_serializing_if = "Option::is_none"
        )]
        gauge_at: Option<Utc>,
    },
    Failure {
        #[serde(with = "utc")]
        at: Utc,
        provider: String,
        failure: String,
    },
    /// A prepaid credit pool read from a ledger, in millionths of a dollar.
    /// Last, so that `Meter` and `Failure` are tried first; its own required
    /// fields, `remaining_micros` and `basis`, keep the three apart.
    Credit {
        #[serde(with = "utc")]
        at: Utc,
        provider: String,
        meter: String,
        remaining_micros: u64,
        burn_24h_micros: u64,
        burn_7d_micros: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        daily_rate_micros: Option<u64>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        days_remaining_est: Option<u32>,
        #[serde(
            default,
            with = "optional_utc",
            skip_serializing_if = "Option::is_none"
        )]
        anchored_at: Option<Utc>,
        /// `"ledger-est"`, `"unconfigured"` or `"exhausted-402"`.
        basis: String,
        #[serde(default)]
        assumed_grants: u32,
        #[serde(default)]
        burn_anomaly: bool,
        #[serde(default)]
        model_drift: Vec<String>,
        #[serde(
            default,
            with = "optional_utc",
            skip_serializing_if = "Option::is_none"
        )]
        gauge_at: Option<Utc>,
    },
}

impl Reading {
    pub fn at(&self) -> Utc {
        match self {
            Self::Meter { at, .. } | Self::Failure { at, .. } | Self::Credit { at, .. } => *at,
        }
    }
}

pub(crate) mod utc {
    use super::*;

    pub fn serialize<S: Serializer>(value: &Utc, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&value.to_string())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Utc, D::Error> {
        Utc::parse(&String::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

mod optional_utc {
    use super::*;

    pub fn serialize<S: Serializer>(value: &Option<Utc>, serializer: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(value) => serializer.serialize_some(&value.to_string()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Utc>, D::Error> {
        Option::<String>::deserialize(deserializer)?
            .map(|value| Utc::parse(&value).map_err(serde::de::Error::custom))
            .transpose()
    }
}

/// A missing file is empty; malformed lines are skipped, while I/O errors propagate.
pub fn load(dir: &Path) -> io::Result<Vec<Reading>> {
    load_lines(&dir.join("readings.jsonl"))
}

/// Read complete JSON values, skipping malformed lines as readings do.
pub(crate) fn load_lines<T: serde::de::DeserializeOwned>(path: &Path) -> io::Result<Vec<T>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut readings = Vec::new();
    for line in BufReader::new(file).split(b'\n') {
        if let Ok(reading) = serde_json::from_slice(&line?) {
            readings.push(reading);
        }
    }
    Ok(readings)
}

/// Append and prune by rename while keeping the separate lock descriptor open.
pub fn append(dir: &Path, readings: &[Reading], now: Utc) -> io::Result<()> {
    locked(dir, "readings.jsonl", |path| {
        append_lines(path, readings)?;
        let cutoff = Utc(now.0.saturating_sub(RETENTION_SECONDS));
        let kept: Vec<_> = load(dir)?
            .into_iter()
            .filter(|reading| reading.at() >= cutoff)
            .collect();
        replace_lines(path, &kept)
    })
}

/// Keep a separate lock open across a complete read/append/replace operation.
pub(crate) fn locked<T>(
    dir: &Path,
    name: &str,
    action: impl FnOnce(&Path) -> io::Result<T>,
) -> io::Result<T> {
    DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    let _lock = lock(&dir.join(format!("{name}.lock")), LOCK_WAIT)?;
    action(&dir.join(name))
}

/// The error of [`locked_within`] whose lock was still held when its wait
/// ran out, told apart from any error of the action by [`Busy::is`].
#[derive(Debug)]
pub(crate) struct Busy(PathBuf);

impl std::fmt::Display for Busy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} is busy", self.0.display())
    }
}

impl std::error::Error for Busy {}

impl Busy {
    /// The error for `path`'s lock, held or no longer to be waited for.
    pub(crate) fn error(path: &Path) -> io::Error {
        io::Error::new(io::ErrorKind::WouldBlock, Busy(path.to_owned()))
    }

    pub(crate) fn is(error: &io::Error) -> bool {
        error.get_ref().is_some_and(|inner| inner.is::<Busy>())
    }
}

/// As [`locked`], waiting at most `wait` for the lock; a lock still held
/// then is a [`Busy`] error.
pub(crate) fn locked_within<T>(
    dir: &Path,
    name: &str,
    wait: Duration,
    action: impl FnOnce(&Path) -> io::Result<T>,
) -> io::Result<T> {
    DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    let lock_path = dir.join(format!("{name}.lock"));
    let _lock = lock(&lock_path, wait).map_err(|error| match error.kind() {
        io::ErrorKind::TimedOut => Busy::error(&lock_path),
        _ => error,
    })?;
    action(&dir.join(name))
}

pub(crate) fn append_lines<T: Serialize>(path: &Path, entries: &[T]) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(path)?;
    // Separate an unfinished final line from the next append, even if malformed.
    if file.metadata()?.len() > 0 {
        file.seek(SeekFrom::End(-1))?;
        let mut last = [0];
        file.read_exact(&mut last)?;
        if last[0] != b'\n' {
            file.write_all(b"\n")?;
        }
    }
    write_lines(&mut file, entries)?;
    file.flush()
}

pub(crate) fn replace_lines<T: Serialize>(path: &Path, entries: &[T]) -> io::Result<()> {
    let mut staged = path.as_os_str().to_owned();
    staged.push(".tmp");
    let staged = PathBuf::from(staged);
    let result = (|| {
        let mut replacement = File::create(&staged)?;
        write_lines(&mut replacement, entries)?;
        replacement.flush()?;
        fs::rename(&staged, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}

/// Write whole lines through a buffer: serde writes each token on its own,
/// and on the city's file system every write is a round trip to the host.
fn write_lines<T: Serialize, W: Write>(file: W, entries: &[T]) -> io::Result<()> {
    let mut file = io::BufWriter::new(file);
    for entry in entries {
        serde_json::to_writer(&mut file, entry).map_err(io::Error::other)?;
        file.write_all(b"\n")?;
    }
    file.flush()
}

fn lock(path: &Path, wait: Duration) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let deadline = Instant::now() + wait;
    loop {
        // SAFETY: file owns a live descriptor, retained until the append finishes.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(file);
        }
        let error = io::Error::last_os_error();
        if !matches!(
            error.kind(),
            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
        ) {
            return Err(error);
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "readings lock wait expired",
            ));
        }
        thread::sleep(Duration::from_millis(50).min(left));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Counts the writes that reach the file: each is a system call.
    struct Counted(usize, Vec<u8>);

    impl Write for Counted {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0 += 1;
            self.1.extend_from_slice(bytes);
            Ok(bytes.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn lines_reach_the_file_in_a_few_writes_not_one_per_token() {
        // On the city's file system each write is a round trip to the host,
        // and a policy log written token by token took the hook past its bound.
        let entries: Vec<serde_json::Value> = (0..100)
            .map(|n| serde_json::json!({"at": "2026-11-30T00:00:00Z", "door": "agent", "n": n}))
            .collect();
        let mut file = Counted(0, Vec::new());
        write_lines(&mut file, &entries).unwrap();
        let text = String::from_utf8(file.1).unwrap();
        assert_eq!(text.lines().count(), 100);
        assert!(
            file.0 <= text.len().div_ceil(8192),
            "{} writes for {} bytes",
            file.0,
            text.len()
        );
    }

    #[test]
    fn only_a_lock_still_held_is_busy() {
        // take_if tries again on Busy alone: an error of the action itself,
        // even one of kind WouldBlock, must not run the action a second time.
        let dir = tempfile::tempdir().unwrap();
        let wait = Duration::from_millis(50);
        let own = locked_within(dir.path(), "log", wait, |_| -> io::Result<()> {
            Err(io::Error::from(io::ErrorKind::WouldBlock))
        })
        .unwrap_err();
        assert!(!Busy::is(&own), "{own}");
        let held = locked(dir.path(), "log", |_| {
            Ok(locked_within(dir.path(), "log", wait, |_| Ok(())).unwrap_err())
        })
        .unwrap();
        assert!(Busy::is(&held), "{held}");
    }
}
