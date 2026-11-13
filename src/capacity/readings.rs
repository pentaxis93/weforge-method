//! JSON-lines readings, serialized under a lock that survives file replacement.

use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::clock::Utc;

const RETENTION_SECONDS: u64 = 56 * 86_400;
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
}

impl Reading {
    pub fn at(&self) -> Utc {
        match self {
            Self::Meter { at, .. } | Self::Failure { at, .. } => *at,
        }
    }
}

mod utc {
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
    let file = match File::open(dir.join("readings.jsonl")) {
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
    DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
    let _lock = lock(&dir.join("readings.jsonl.lock"))?;
    let path = dir.join("readings.jsonl");
    let mut file = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(&path)?;
    // Separate an unfinished final line from the next append, even if malformed.
    if file.metadata()?.len() > 0 {
        file.seek(SeekFrom::End(-1))?;
        let mut last = [0];
        file.read_exact(&mut last)?;
        if last[0] != b'\n' {
            file.write_all(b"\n")?;
        }
    }
    write_readings(&mut file, readings)?;
    file.flush()?;
    let cutoff = Utc(now.0.saturating_sub(RETENTION_SECONDS));
    let kept: Vec<_> = load(dir)?
        .into_iter()
        .filter(|reading| reading.at() >= cutoff)
        .collect();
    let staged = dir.join("readings.jsonl.tmp");
    let result = (|| {
        let mut replacement = File::create(&staged)?;
        write_readings(&mut replacement, &kept)?;
        replacement.flush()?;
        fs::rename(&staged, &path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result
}

fn write_readings(file: &mut File, readings: &[Reading]) -> io::Result<()> {
    for reading in readings {
        serde_json::to_writer(&mut *file, reading).map_err(io::Error::other)?;
        file.write_all(b"\n")?;
    }
    Ok(())
}

fn lock(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let deadline = Instant::now() + LOCK_WAIT;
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
