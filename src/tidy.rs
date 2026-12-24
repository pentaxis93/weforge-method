//! Keep a scope's Dolt directory from growing without bound.
//!
//! Dolt's push to a git remote leaves `nbs-spool-*` files in `.dolt/tmp` and
//! never removes them, and a store's proxy and server append to their logs for
//! as long as they live. A spool goes when it is ten minutes old and no process
//! holds it open or maps it. The last 32 MiB of a log longer than that is kept
//! aside and the log emptied in place: its writers append, so each goes on at
//! the new end, and the lines written between the two are lost.

use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Duration;

const SPOOL_PREFIX: &str = "nbs-spool-";
const SPOOL_MIN_AGE: Duration = Duration::from_secs(10 * 60);
const LOG_LIMIT: u64 = 32 * 1024 * 1024;

fn entries(directory: &Path) -> impl Iterator<Item = PathBuf> + use<> {
    fs::read_dir(directory)
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(entry.ok()?.path()))
}

/// The `.dolt` directories of a scope: its store's, and one for each database
/// its server keeps below that.
fn databases(root: &Path) -> Vec<PathBuf> {
    let dolt = root.join(".beads/dolt");
    std::iter::once(dolt.clone())
        .chain(entries(&dolt))
        .map(|directory| directory.join(".dolt"))
        .filter(|directory| directory.is_dir())
        .collect()
}

/// The git repositories Dolt keeps to reach its git remotes.
pub fn remote_caches(root: &Path) -> Vec<PathBuf> {
    databases(root)
        .iter()
        .flat_map(|dolt| entries(&dolt.join("git-remote-cache")))
        .map(|cache| cache.join("repo.git"))
        .filter(|repo| repo.is_dir())
        .collect()
}

/// The paths some process holds open or maps. A process that is not ours to
/// read is passed over.
fn held() -> io::Result<HashSet<PathBuf>> {
    let mut held = HashSet::new();
    for process in fs::read_dir("/proc")? {
        let process = process?.path();
        held.extend(entries(&process.join("fd")).filter_map(|open| fs::read_link(open).ok()));
        let maps = fs::read_to_string(process.join("maps")).unwrap_or_default();
        held.extend(
            maps.lines()
                .filter(|line| line.contains(SPOOL_PREFIX))
                .filter_map(|line| Some(PathBuf::from(&line[line.find('/')?..]))),
        );
    }
    Ok(held)
}

fn remove_idle_spools(root: &Path) -> io::Result<usize> {
    let idle: Vec<PathBuf> = databases(root)
        .iter()
        // As the process table names them.
        .filter_map(|dolt| fs::canonicalize(dolt.join("tmp")).ok())
        .flat_map(|tmp| entries(&tmp))
        .filter(|path| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            let age = fs::metadata(path)
                .and_then(|file| file.modified())
                .ok()
                .and_then(|modified| modified.elapsed().ok());
            name.starts_with(SPOOL_PREFIX) && age.is_some_and(|age| age >= SPOOL_MIN_AGE)
        })
        .collect();
    if idle.is_empty() {
        return Ok(0);
    }
    // Read after the candidates are listed: a file made since is young.
    let held = held()?;
    let mut removed = 0;
    for path in idle.iter().filter(|path| !held.contains(*path)) {
        match fs::remove_file(path) {
            Ok(()) => removed += 1,
            // Dolt removed it first.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    Ok(removed)
}

fn rotate_logs(root: &Path) -> io::Result<()> {
    for name in ["proxy.log", "server.log"] {
        let log = root.join(".beads/dolt").join(name);
        if fs::metadata(&log).is_ok_and(|log| log.len() > LOG_LIMIT) {
            let mut end = File::open(&log)?;
            end.seek(SeekFrom::End(-(LOG_LIMIT as i64)))?;
            io::copy(&mut end, &mut File::create(log.with_extension("log.1"))?)?;
            // Truncates the file the writers hold, and keeps its mode.
            File::create(&log)?;
        }
    }
    Ok(())
}

/// Remove the scope's idle spools and empty its overgrown logs; the number of
/// spools removed.
pub fn tidy_scope(root: &Path) -> io::Result<usize> {
    let removed = remove_idle_spools(root);
    rotate_logs(root)?;
    removed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn a_log_over_the_limit_is_kept_aside_and_emptied_under_its_writer() {
        let scope = tempfile::tempdir().unwrap();
        let dolt = scope.path().join(".beads/dolt");
        fs::create_dir_all(&dolt).unwrap();
        let log = dolt.join("proxy.log");
        let mut writer = File::options()
            .create(true)
            .append(true)
            .open(&log)
            .unwrap();
        writer.set_len(LOG_LIMIT + 1).unwrap();
        assert_eq!(tidy_scope(scope.path()).unwrap(), 0);
        assert_eq!(
            fs::metadata(dolt.join("proxy.log.1")).unwrap().len(),
            LOG_LIMIT
        );
        writer.write_all(b"after").unwrap();
        assert_eq!(fs::read(&log).unwrap(), b"after");
    }
}
