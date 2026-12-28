//! Where the pack's programs keep what they carry from one run to the next.
//!
//! Gas City names an order's `GC_PACK_STATE_DIR` after the pack's directory.
//! A pack imported by a pinned version lives in a cache directory named by a
//! hash, so each move of the pin gave the programs a new, empty directory. The
//! programs therefore keep their state in the directory Gas City gives a pack
//! imported by its path, which no move of the pin changes: once the city
//! imports the pack by path, it is `GC_PACK_STATE_DIR` itself.

use std::fs::{self, File, OpenOptions};
use std::io::ErrorKind;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// The pack's directory for its programs' state in `city`.
pub fn city_dir(city: &Path) -> PathBuf {
    city.join(".gc/runtime/packs/weforge-method")
}

/// The directory in `city` under which every build's evidence lies.
pub fn evidence_root(city: &Path) -> PathBuf {
    city_dir(city).join("evidence")
}

/// Where the publish helper with root `helper_root` writes the evidence of the
/// change named `slug`.
pub fn evidence_dir(city: &Path, slug: &str, helper_root: &str) -> PathBuf {
    evidence_root(city)
        .join(slug)
        .join(format!("publish-{helper_root}"))
}

/// Bring `file` into the city's directory from the directory an earlier pin
/// gave the pack, once: when the city's directory has no such file, the newest
/// copy among the hash-named directories beside it is copied in. A program
/// whose state is a cursor or a record of what it has mailed keeps its place
/// across the move that first gave it this directory. Nothing is done when no
/// earlier copy exists; a failure is the caller's to report.
pub fn adopt(city: &Path, file: &str) -> std::io::Result<()> {
    let home = city_dir(city);
    if fs::symlink_metadata(home.join(file)).is_ok() {
        return Ok(());
    }
    let Some(packs) = home.parent() else {
        return Ok(());
    };
    let Ok(entries) = fs::read_dir(packs) else {
        return Ok(());
    };
    let newest = entries
        .flatten()
        .filter(|entry| {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            name.len() == 64 && name.bytes().all(|byte| byte.is_ascii_hexdigit())
        })
        .filter_map(|entry| {
            let path = entry.path().join(file);
            let meta = fs::metadata(&path).ok().filter(|meta| meta.is_file())?;
            Some((meta.modified().ok()?, path))
        })
        .max();
    let Some((_, earlier)) = newest else {
        return Ok(());
    };
    fs::create_dir_all(&home)?;
    let staged = home.join(format!("{file}.adopted"));
    fs::copy(&earlier, &staged)?;
    fs::rename(&staged, home.join(file))
}

/// The state kept at `path`, empty where none can be read.
pub(crate) fn load<S: DeserializeOwned + Default>(path: &Path) -> S {
    fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// What was kept at `path`: a new state where none was, or where what is there
/// is in no form this version reads, so that what stands is told once more. A
/// file that cannot be read is no such thing, and is left alone.
pub(crate) fn kept<S: DeserializeOwned + Default>(path: &Path) -> Result<S, String> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes).unwrap_or_default()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(S::default()),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// Atomically replace the file at `path`, under the caller's lock.
pub(crate) fn save(path: &Path, state: &impl Serialize) -> Result<(), String> {
    let staged = path.with_extension("json.tmp");
    fs::write(
        &staged,
        serde_json::to_vec(state).expect("state serializes"),
    )
    .and_then(|()| fs::rename(&staged, path))
    .map_err(|error| format!("cannot save {}: {error}", path.display()))
}

/// Keep the returned descriptor open for the entire read/mail/write operation.
pub(crate) fn lock(path: &Path, wait: Duration) -> Result<Option<File>, String> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|error| error.to_string())?;
    let deadline = Instant::now() + wait;
    loop {
        // SAFETY: file owns a live descriptor; flock only changes its lock.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(Some(file));
        }
        let error = std::io::Error::last_os_error();
        if error.kind() != std::io::ErrorKind::WouldBlock
            && error.kind() != std::io::ErrorKind::Interrupted
        {
            return Err(error.to_string());
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(50).min(left));
    }
}
