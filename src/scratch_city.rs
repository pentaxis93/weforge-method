//! A scratch copy of a city, in which a version of the factory that the city
//! does not yet run is checked: a detached worktree and its removal, the
//! environment of a call in the copy, the copy's rigs bound to empty
//! directories, and the stopping of the processes a check started there.
//! `weforge-pin` and `weforge-upgrade` share this and nothing else.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use crate::close::git;
use crate::hand::Stop;

pub type Env = crate::close::Env;

/// The variables a call in the scratch copy must not inherit, so that nothing
/// but `--city` names a city or a store.
const COPY_DROPS: [&str; 9] = [
    "GC_CITY",
    "GC_CITY_PATH",
    "GC_CITY_RUNTIME_DIR",
    "GC_PACK_STATE_DIR",
    "GC_RIG",
    "GC_DIR",
    "GC_SESSION_ID",
    "GC_ALIAS",
    "GC_STORE_SCOPE",
];
const COPY_DROP_PREFIXES: [&str; 2] = ["BEADS_", "GC_DOLT_"];

/// The environment of a call in the copy: nothing that names a city or a
/// store, and the machine's `HOME`, `PATH` and `GC_HOME`.
pub fn copy_env(env: &Env) -> Env {
    env.iter()
        .filter(|(key, _)| {
            let key = key.to_string_lossy();
            !COPY_DROPS.contains(&key.as_ref())
                && !COPY_DROP_PREFIXES
                    .iter()
                    .any(|prefix| key.starts_with(prefix))
        })
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect()
}

pub fn read_toml(path: &Path) -> Result<toml::Table, Stop> {
    let text = fs::read_to_string(path)
        .map_err(|error| Stop::Refused(format!("{}: {error}", path.display())))?;
    text.parse::<toml::Table>()
        .map_err(|error| Stop::Refused(format!("{}: {error}", path.display())))
}

/// A detached worktree of `repo` at `commit`, at `copy`.
pub fn add_worktree(env: &Env, repo: &Path, copy: &Path, commit: &str) -> Result<(), Stop> {
    git(
        env,
        repo,
        &[
            OsStr::new("worktree"),
            OsStr::new("add"),
            OsStr::new("--detach"),
            copy.as_os_str(),
            OsStr::new(commit),
        ],
        &[],
    )?;
    Ok(())
}

/// Remove the copy, a worktree of `repo`, and the directory.
pub fn remove_worktree(env: &Env, repo: &Path, copy: &Path) {
    let _ = git(
        env,
        repo,
        &[
            OsStr::new("worktree"),
            OsStr::new("remove"),
            OsStr::new("--force"),
            copy.as_os_str(),
        ],
        &[],
    );
    if fs::symlink_metadata(copy).is_ok() {
        let _ = fs::remove_dir_all(copy);
    }
    let _ = git(
        env,
        repo,
        &[OsStr::new("worktree"), OsStr::new("prune")],
        &[],
    );
}

/// The copy's `.gc/site.toml`: the running city's, each rig's path an empty
/// directory inside the copy, under `.gc/<rigs>/`.
pub fn write_site(city: &Path, copy: &Path, rigs_dir: &str) -> Result<(), Stop> {
    let source = city.join(".gc/site.toml");
    let mut site = read_toml(&source)?;
    let failed =
        |path: &Path, error: std::io::Error| Stop::Failed(format!("{}: {error}", path.display()));
    if let Some(rigs) = site.get_mut("rig").and_then(toml::Value::as_array_mut) {
        for rig in rigs {
            let name = rig
                .get("name")
                .and_then(toml::Value::as_str)
                .unwrap_or("rig")
                .to_string();
            let empty = copy.join(".gc").join(rigs_dir).join(&name);
            fs::create_dir_all(&empty).map_err(|error| failed(&empty, error))?;
            if let Some(table) = rig.as_table_mut() {
                table.insert(
                    "path".into(),
                    toml::Value::String(empty.to_string_lossy().into_owned()),
                );
            }
        }
    }
    let target = copy.join(".gc/site.toml");
    fs::create_dir_all(copy.join(".gc")).map_err(|error| failed(copy, error))?;
    fs::write(&target, site.to_string()).map_err(|error| failed(&target, error))
}

/// Stop the copy's own store processes, the managed scope's watchdog first and
/// then the Dolt server under the copy, with `SIGTERM`, and nothing else. The
/// process table is `/proc`, unless the variable `proc_var` names another
/// directory laid out the same way (the tests fill it).
pub fn stop_processes(env: &Env, proc_var: &str, copy: &Path) {
    let proc = env
        .get(OsStr::new(proc_var))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/proc"));
    let copy = copy.to_string_lossy().into_owned();
    let under = |arg: &str, root: &str| arg == root || arg.starts_with(&format!("{root}/"));
    let server_config = format!("{copy}/.gc/runtime/packs/dolt/");
    let mut watchdogs = Vec::new();
    let mut servers = Vec::new();
    let Ok(entries) = fs::read_dir(&proc) else {
        return;
    };
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|name| name.parse::<i32>().ok())
        else {
            continue;
        };
        let Ok(bytes) = fs::read(entry.path().join("cmdline")) else {
            continue;
        };
        let argv: Vec<String> = bytes
            .split(|byte| *byte == 0)
            .filter(|arg| !arg.is_empty())
            .map(|arg| String::from_utf8_lossy(arg).into_owned())
            .collect();
        if argv
            .iter()
            .any(|arg| arg == "__gc-managed-dolt-scope-watchdog")
            && argv.iter().any(|arg| under(arg, &copy))
        {
            watchdogs.push(pid);
        } else if argv.iter().any(|arg| arg == "sql-server")
            && argv.iter().any(|arg| {
                arg.strip_prefix("--config=")
                    .unwrap_or(arg)
                    .starts_with(&server_config)
            })
        {
            servers.push(pid);
        }
    }
    for pid in watchdogs.into_iter().chain(servers) {
        // SAFETY: a signal to a process ID read from the table; a process that
        // has gone is reported by `ESRCH` and needs nothing.
        unsafe {
            libc::kill(pid, libc::SIGTERM);
        }
    }
}
