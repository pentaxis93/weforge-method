use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use super::{Env, ItemError, store::Store};
use crate::outcome::{self, Outcome};

const BACKUP_BOUND: Duration = Duration::from_secs(240);
const LOCK_WAIT: Duration = Duration::from_secs(5);
const LOCK_RETRY: Duration = Duration::from_millis(50);
const LOCK_HELD: &str = "the dog's backup holds its lock";

pub fn run(store: &Store, city: &Path, env: &Env) -> Result<&'static str, ItemError> {
    let deadline = Instant::now() + BACKUP_BOUND;
    if !store.exists() {
        return Ok("skipped no store");
    }

    let lock_path = env
        .get(OsStr::new("GC_DOLT_BACKUP_LOCK_FILE"))
        .filter(|value| !value.is_empty())
        .map_or_else(
            || city.join(".gc/runtime/packs/dolt/backup-sync.lock"),
            PathBuf::from,
        );
    let Some(_lock) = acquire_lock(&lock_path).map_err(|error| {
        ItemError::Failed(format!("backup lock {}: {error}", lock_path.display()))
    })?
    else {
        outcome::declare(env, Outcome::Skipped, LOCK_HELD, &[])
            .map_err(|error| ItemError::Failed(format!("backup outcome: {error}")))?;
        return Ok("skipped the dog's backup holds its lock");
    };

    let status = backup_step("status", deadline, |bound| {
        store.bd(env, &["backup", "status", "--json"], bound)
    })?;
    if status["dolt"]["configured"].as_bool() != Some(true) {
        let destination = city.join(".dolt-backup/lia");
        let path = destination
            .to_str()
            .ok_or_else(|| ItemError::Failed("backup destination path is not UTF-8".into()))?;
        fs::create_dir_all(&destination).map_err(|error| {
            ItemError::Failed(format!("create backup destination {path}: {error}"))
        })?;
        let url = format!("file://{path}");
        backup_step("init", deadline, |bound| {
            store.bd(env, &["backup", "init", &url, "--json"], bound)
        })?;
    }
    backup_step("sync", deadline, |bound| {
        store.bd_plain(env, &["backup", "sync"], bound)
    })?;
    Ok("synced")
}

fn acquire_lock(path: &Path) -> io::Result<Option<File>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    let deadline = Instant::now() + LOCK_WAIT;
    while Instant::now() < deadline {
        // SAFETY: the file owns a live descriptor for the whole call.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Some(file));
        }
        let error = io::Error::last_os_error();
        if !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) {
            return Err(error);
        }
        let remaining = deadline.saturating_duration_since(Instant::now());
        thread::sleep(remaining.min(LOCK_RETRY));
    }
    Ok(None)
}

fn backup_step<T>(
    step: &str,
    deadline: Instant,
    call: impl FnOnce(Duration) -> Result<T, String>,
) -> Result<T, ItemError> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(ItemError::Failed(format!(
            "bd backup {step}: backup deadline expired"
        )));
    }
    call(remaining).map_err(|error| ItemError::Failed(format!("bd backup {step}: {error}")))
}
