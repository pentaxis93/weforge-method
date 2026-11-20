//! Keep a scope's Dolt directory from growing without bound.
//!
//! Dolt's push to a git remote leaves its `nbs-spool-*` temp files in
//! `.dolt/tmp`, and never removes them; a store's proxy and server append to
//! `proxy.log` and `server.log` for as long as they live, and nothing rotates
//! either. `tidy_scope` removes the spool files no process holds, and rotates
//! each log that has outgrown [`LOG_LIMIT`]. It runs after the bridge's push,
//! which is what leaves the spools, and `weforge-bridge --tidy-only` runs it
//! alone, so a push that moves elsewhere calls the same cleanup after itself.
//!
//! A spool file goes only when no process holds it open or maps it, and when it
//! is older than [`SPOOL_MIN_AGE`], so a file a push has just made is never a
//! candidate. Where the table of held files cannot be read, nothing is removed.
//! A log is rotated by copying its tail aside and truncating it in place:
//! the proxy and the server open their logs for append, so each goes on writing
//! at the new end, and the few lines written between the copy and the
//! truncate are lost.

use std::collections::HashSet;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A log longer than this is rotated; the tail kept aside is no longer.
pub const LOG_LIMIT: u64 = 32 * 1024 * 1024;
/// A spool file younger than this is not a candidate, held or not.
pub const SPOOL_MIN_AGE: Duration = Duration::from_secs(10 * 60);
const SPOOL_PREFIX: &str = "nbs-spool-";
const LOGS: [&str; 2] = ["proxy.log", "server.log"];

/// What one scope's tidy did.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Tidied {
    /// Spool files removed, and the disk they held, in bytes.
    pub removed: usize,
    pub freed: u64,
    /// Spool files left because a process holds them, or because they are new.
    pub held: usize,
    pub young: usize,
    /// The logs rotated.
    pub rotated: Vec<PathBuf>,
}

impl Tidied {
    /// One line for the run's output, or `None` when nothing was done.
    pub fn line(&self, name: &str) -> Option<String> {
        if self.removed == 0 && self.rotated.is_empty() {
            return None;
        }
        let mut parts = Vec::new();
        if self.removed > 0 {
            parts.push(format!(
                "removed {} idle spool files ({} MiB), kept {} held",
                self.removed,
                self.freed >> 20,
                self.held
            ));
        }
        if !self.rotated.is_empty() {
            let names: Vec<_> = self
                .rotated
                .iter()
                .filter_map(|path| path.file_name())
                .map(|name| name.to_string_lossy().into_owned())
                .collect();
            parts.push(format!("rotated {}", names.join(", ")));
        }
        Some(format!("{name}: tidy {}", parts.join("; ")))
    }
}

/// The directories whose `.dolt/tmp` a scope's Dolt server spools into: the
/// store's own, and one level below it for a server that keeps a database per
/// directory.
fn spool_directories(root: &Path) -> Vec<PathBuf> {
    let dolt = root.join(".beads").join("dolt");
    let mut found = vec![dolt.join(".dolt").join("tmp")];
    if let Ok(entries) = fs::read_dir(&dolt) {
        let mut below: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|entry| entry.path().join(".dolt").join("tmp"))
            .collect();
        below.sort();
        found.extend(below);
    }
    found.retain(|directory| directory.is_dir());
    found
}

/// The files, by device and inode, that some process holds open or maps, among
/// those whose inodes `wanted` names. `proc` is the process table's mount.
///
/// A process whose descriptors or maps cannot be read is skipped when it has
/// gone or is not ours to read; any other failure is an error, since a table
/// that cannot be read is not evidence that nothing is held.
pub fn held_files(proc: &Path, wanted: &HashSet<(u64, u64)>) -> io::Result<HashSet<(u64, u64)>> {
    let inodes: HashSet<u64> = wanted.iter().map(|&(_, inode)| inode).collect();
    let mut held = HashSet::new();
    let mut seen = 0usize;
    for entry in fs::read_dir(proc)?.filter_map(Result::ok) {
        let name = entry.file_name();
        if !name
            .to_string_lossy()
            .bytes()
            .all(|byte| byte.is_ascii_digit())
        {
            continue;
        }
        let pid = entry.path();
        match descriptors_of(&pid) {
            Ok(descriptors) => {
                seen += 1;
                for descriptor in descriptors.filter_map(Result::ok) {
                    // The metadata of the link's target: the file itself.
                    if let Ok(meta) = fs::metadata(descriptor.path()) {
                        let key = (meta.dev(), meta.ino());
                        if wanted.contains(&key) {
                            held.insert(key);
                        }
                    }
                }
            }
            // A process whose descriptors are not ours to read may still be the
            // one that holds a spool: refuse when it is Dolt or beads.
            Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                let comm = fs::read_to_string(pid.join("comm")).unwrap_or_default();
                if comm.starts_with("dolt") || comm.trim() == "bd" {
                    return Err(io::Error::other(format!(
                        "the descriptors of {} {} cannot be read",
                        comm.trim(),
                        name.to_string_lossy()
                    )));
                }
                continue;
            }
            Err(error) if skippable(&error) => continue,
            Err(error) => return Err(error),
        }
        match fs::read_to_string(pid.join("maps")) {
            Ok(maps) => {
                for line in maps.lines().filter(|line| line.contains(SPOOL_PREFIX)) {
                    // address perms offset dev inode path
                    let mut fields = line.split_whitespace().skip(4);
                    if let Some(inode) = fields.next().and_then(|text| text.parse::<u64>().ok())
                        && inodes.contains(&inode)
                    {
                        // The map names no filesystem we can compare cheaply, so
                        // every candidate with this inode counts as held.
                        held.extend(wanted.iter().copied().filter(|&(_, i)| i == inode));
                    }
                }
            }
            Err(error) if skippable(&error) => {}
            Err(error) => return Err(error),
        }
    }
    if seen == 0 {
        return Err(io::Error::other("no process's descriptors could be read"));
    }
    Ok(held)
}

/// A process's descriptor directory. One of ours that is executing a program is
/// unreadable for a moment, so its refusal is tried again before it counts; a
/// process of another user stays unreadable and is not waited for.
fn descriptors_of(pid: &Path) -> io::Result<fs::ReadDir> {
    // SAFETY: geteuid has no preconditions and cannot fail.
    let ours = fs::metadata(pid).is_ok_and(|meta| meta.uid() == unsafe { libc::geteuid() });
    let mut tries = 0;
    loop {
        match fs::read_dir(pid.join("fd")) {
            Err(error) if ours && error.kind() == io::ErrorKind::PermissionDenied && tries < 5 => {
                tries += 1;
                std::thread::sleep(Duration::from_millis(20));
            }
            other => return other,
        }
    }
}

fn skippable(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::PermissionDenied
    ) || error.raw_os_error() == Some(libc::ESRCH)
}

/// Remove the spool files in `directories` that no process holds and that are
/// older than `min_age`; `proc` is the process table's mount.
pub fn remove_idle_spools(
    directories: &[PathBuf],
    proc: &Path,
    min_age: Duration,
    now: SystemTime,
) -> io::Result<Tidied> {
    let mut candidates = Vec::new();
    let mut young = 0;
    for directory in directories {
        for entry in fs::read_dir(directory)?.filter_map(Result::ok) {
            if !entry
                .file_name()
                .to_string_lossy()
                .starts_with(SPOOL_PREFIX)
            {
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if !meta.file_type().is_file() {
                continue;
            }
            let age = meta
                .modified()
                .ok()
                .and_then(|modified| now.duration_since(modified).ok())
                .unwrap_or_default();
            if age < min_age {
                young += 1;
                continue;
            }
            candidates.push((entry.path(), meta));
        }
    }
    let mut tidied = Tidied {
        young,
        ..Tidied::default()
    };
    if candidates.is_empty() {
        return Ok(tidied);
    }
    let wanted: HashSet<(u64, u64)> = candidates
        .iter()
        .map(|(_, meta)| (meta.dev(), meta.ino()))
        .collect();
    // Read after the candidates are listed: a file made since is young.
    let held = held_files(proc, &wanted)?;
    for (path, meta) in candidates {
        if held.contains(&(meta.dev(), meta.ino())) {
            tidied.held += 1;
            continue;
        }
        match fs::remove_file(&path) {
            Ok(()) => {
                tidied.removed += 1;
                tidied.freed += meta.blocks() * 512;
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(tidied)
}

/// Rotate `log` when it is longer than `limit`: its last `limit` bytes go to
/// `<log>.1`, replacing the one before, and the log is truncated in place.
/// Returns whether it was rotated.
pub fn rotate_log(log: &Path, limit: u64) -> io::Result<bool> {
    let length = match fs::metadata(log) {
        Ok(meta) if meta.is_file() => meta.len(),
        Ok(_) => return Ok(false),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    if length <= limit {
        return Ok(false);
    }
    let mut source = File::open(log)?;
    source.seek(SeekFrom::Start(length - limit))?;
    let mut aside = log.as_os_str().to_owned();
    aside.push(".1");
    let aside = PathBuf::from(aside);
    let partial = aside.with_extension("1.partial");
    // As private as the log itself.
    let mut target = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&partial)?;
    io::copy(&mut source.by_ref().take(limit), &mut target)?;
    target.sync_all()?;
    fs::rename(&partial, &aside)?;
    // Without `append` this truncates; the writers' own descriptors append.
    OpenOptions::new().write(true).truncate(true).open(log)?;
    Ok(true)
}

/// Tidy one scope's Dolt directory. Rotation failures and spool failures are
/// separate: a failure of one does not stop the other, and the first error is
/// the one returned with what was done.
pub fn tidy_scope(root: &Path) -> (Tidied, Option<io::Error>) {
    tidy_scope_with(
        root,
        Path::new("/proc"),
        SPOOL_MIN_AGE,
        LOG_LIMIT,
        SystemTime::now(),
    )
}

pub fn tidy_scope_with(
    root: &Path,
    proc: &Path,
    min_age: Duration,
    limit: u64,
    now: SystemTime,
) -> (Tidied, Option<io::Error>) {
    let mut first = None;
    let mut tidied = match remove_idle_spools(&spool_directories(root), proc, min_age, now) {
        Ok(tidied) => tidied,
        Err(error) => {
            first = Some(io::Error::new(
                error.kind(),
                format!("spool files: {error}"),
            ));
            Tidied::default()
        }
    };
    let dolt = root.join(".beads").join("dolt");
    for name in LOGS {
        let log = dolt.join(name);
        match rotate_log(&log, limit) {
            Ok(true) => tidied.rotated.push(log),
            Ok(false) => {}
            Err(error) => {
                first.get_or_insert(io::Error::new(
                    error.kind(),
                    format!("{}: {error}", log.display()),
                ));
            }
        }
    }
    (tidied, first)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn spool(directory: &Path, name: &str, bytes: usize) -> PathBuf {
        fs::create_dir_all(directory).unwrap();
        let path = directory.join(name);
        fs::write(&path, vec![7u8; bytes]).unwrap();
        path
    }

    fn later() -> SystemTime {
        SystemTime::now() + Duration::from_secs(3600)
    }

    #[test]
    fn a_spool_no_process_holds_is_removed_and_a_held_one_stays() {
        let scratch = tempfile::tempdir().unwrap();
        let tmp = scratch.path().join(".beads/dolt/.dolt/tmp");
        let idle = spool(&tmp, "nbs-spool-1", 8192);
        let held = spool(&tmp, "nbs-spool-2", 8192);
        let other = spool(&tmp, "manifest-3", 8192);
        let _open = File::open(&held).unwrap();
        let (tidied, error) = tidy_scope_with(
            scratch.path(),
            Path::new("/proc"),
            Duration::ZERO,
            LOG_LIMIT,
            later(),
        );
        assert!(error.is_none(), "{error:?}");
        assert!(!idle.exists());
        assert!(held.exists());
        assert!(other.exists(), "only spool files are candidates");
        assert_eq!((tidied.removed, tidied.held), (1, 1));
    }

    #[test]
    fn a_dolt_process_whose_descriptors_cannot_be_read_removes_nothing() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = tempfile::tempdir().unwrap();
        let tmp = scratch.path().join(".beads/dolt/.dolt/tmp");
        let idle = spool(&tmp, "nbs-spool-1", 10);
        // A process table of two: ours to read, and a dolt that is not.
        let proc = scratch.path().join("proc");
        fs::create_dir_all(proc.join("2/fd")).unwrap();
        fs::create_dir_all(proc.join("3/fd")).unwrap();
        fs::write(proc.join("3/comm"), "dolt\n").unwrap();
        fs::set_permissions(proc.join("3/fd"), fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read_dir(proc.join("3/fd")).is_ok() {
            return; // running as a user who reads everything
        }
        let (tidied, error) =
            tidy_scope_with(scratch.path(), &proc, Duration::ZERO, LOG_LIMIT, later());
        fs::set_permissions(proc.join("3/fd"), fs::Permissions::from_mode(0o755)).unwrap();
        assert!(error.is_some());
        assert!(idle.exists());
        assert_eq!(tidied.removed, 0);
    }

    #[test]
    fn a_young_spool_stays() {
        let scratch = tempfile::tempdir().unwrap();
        let tmp = scratch.path().join(".beads/dolt/.dolt/tmp");
        let fresh = spool(&tmp, "nbs-spool-1", 10);
        let (tidied, error) = tidy_scope_with(
            scratch.path(),
            Path::new("/proc"),
            SPOOL_MIN_AGE,
            LOG_LIMIT,
            SystemTime::now(),
        );
        assert!(error.is_none());
        assert!(fresh.exists());
        assert_eq!((tidied.removed, tidied.young), (0, 1));
        assert_eq!(tidied.line("x"), None);
    }

    #[test]
    fn a_process_table_that_cannot_be_read_removes_nothing() {
        let scratch = tempfile::tempdir().unwrap();
        let tmp = scratch.path().join(".beads/dolt/.dolt/tmp");
        let idle = spool(&tmp, "nbs-spool-1", 10);
        let (tidied, error) = tidy_scope_with(
            scratch.path(),
            &scratch.path().join("no-proc"),
            Duration::ZERO,
            LOG_LIMIT,
            later(),
        );
        assert!(error.is_some());
        assert!(idle.exists());
        assert_eq!(tidied.removed, 0);
    }

    #[test]
    fn a_spool_in_a_database_directory_below_the_store_is_found() {
        let scratch = tempfile::tempdir().unwrap();
        let tmp = scratch.path().join(".beads/dolt/wm/.dolt/tmp");
        let idle = spool(&tmp, "nbs-spool-1", 10);
        let (tidied, _) = tidy_scope_with(
            scratch.path(),
            Path::new("/proc"),
            Duration::ZERO,
            LOG_LIMIT,
            later(),
        );
        assert!(!idle.exists());
        assert_eq!(tidied.removed, 1);
    }

    #[test]
    fn a_log_over_the_limit_keeps_its_tail_aside_and_is_emptied_in_place() {
        let scratch = tempfile::tempdir().unwrap();
        let log = scratch.path().join("proxy.log");
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .unwrap();
        file.write_all(b"0123456789abcdef").unwrap();
        assert!(rotate_log(&log, 6).unwrap());
        assert_eq!(
            fs::read(scratch.path().join("proxy.log.1")).unwrap(),
            b"abcdef"
        );
        assert_eq!(fs::metadata(&log).unwrap().len(), 0);
        // The writer that held the log goes on, at the new end.
        file.write_all(b"after").unwrap();
        assert_eq!(fs::read(&log).unwrap(), b"after");
        assert!(!rotate_log(&log, 6).unwrap(), "a short log is left");
        assert!(!rotate_log(&scratch.path().join("none.log"), 6).unwrap());
    }

    #[test]
    fn a_second_rotation_replaces_the_first() {
        let scratch = tempfile::tempdir().unwrap();
        let log = scratch.path().join("server.log");
        fs::write(&log, b"first-first").unwrap();
        assert!(rotate_log(&log, 5).unwrap());
        fs::write(&log, b"second-second").unwrap();
        assert!(rotate_log(&log, 5).unwrap());
        assert_eq!(
            fs::read(scratch.path().join("server.log.1")).unwrap(),
            b"econd"
        );
    }
}
