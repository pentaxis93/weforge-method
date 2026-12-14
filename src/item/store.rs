use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::item::ItemError;
use crate::{process, rigs};

pub const PREFIX: &str = "lia";
const LOCK_WAIT: Duration = Duration::from_secs(5);

type Env = HashMap<OsString, OsString>;

pub struct Store {
    root: PathBuf,
}

/// The kernel releases the lock when the guard closes its file.
pub struct StoreLock {
    _file: File,
}

impl Store {
    pub fn at(city: &Path) -> Self {
        Self {
            root: city.join(".gc/weforge-liaison"),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn exists(&self) -> bool {
        self.root.join(".beads").is_dir()
    }

    pub fn bd(&self, env: &Env, args: &[&str], bound: Duration) -> Result<Value, String> {
        let root = self.bd_root()?;
        rigs::bd_json(&root, &store_env(env), args, bound)
    }

    pub fn bd_plain(&self, env: &Env, args: &[&str], bound: Duration) -> Result<(), String> {
        let root = self.bd_root()?;
        let mut env = store_env(env);
        env.insert("BEADS_DIR".into(), root.join(".beads").into_os_string());
        let named = args.first().copied().unwrap_or("");
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        process::run_bounded(OsStr::new("bd"), &args, &root, &env, &[], None, bound)
            .map(|_| ())
            .map_err(|error| {
                if error.status == -1 {
                    format!("bd {named}: {}", error.output.trim())
                } else {
                    format!("bd {named} exited {}", error.status)
                }
            })
    }

    fn bd_root(&self) -> Result<PathBuf, String> {
        std::path::absolute(&self.root)
            .map_err(|error| format!("liaison store path {}: {error}", self.root.display()))
    }

    pub fn init(&self, city: &Path, env: &Env) -> Result<(), ItemError> {
        if city_routes_prefix(city)? {
            return Err(ItemError::Refused(format!(
                "the city already routes the {PREFIX} prefix"
            )));
        }
        let _lock = self.lock()?;
        self.bd_plain(
            env,
            &[
                "init",
                "--prefix",
                PREFIX,
                "--proxied-server",
                "--non-interactive",
                "--skip-agents",
                "--skip-hooks",
                "--init-if-missing",
                "--quiet",
            ],
            Duration::from_secs(120),
        )
        .map_err(ItemError::Failed)
    }

    pub fn lock(&self) -> Result<StoreLock, ItemError> {
        let path = self.root.join("lock");
        let failed =
            |error| ItemError::Failed(format!("liaison store lock {}: {error}", path.display()));
        fs::create_dir_all(&self.root).map_err(failed)?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .map_err(failed)?;
        let deadline = Instant::now() + LOCK_WAIT;
        loop {
            // SAFETY: the file owns a live descriptor retained by the guard.
            if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
                return Ok(StoreLock { _file: file });
            }
            let error = io::Error::last_os_error();
            if !matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::Interrupted) {
                return Err(failed(error));
            }
            let left = deadline.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return Err(failed(io::Error::new(ErrorKind::TimedOut, "wait expired")));
            }
            thread::sleep(left.min(Duration::from_millis(50)));
        }
    }
}

fn store_env(env: &Env) -> Env {
    let mut scoped = env.clone();
    // Beads gives these two database overrides precedence over BEADS_DIR.
    scoped.remove(OsStr::new("BEADS_DB"));
    scoped.remove(OsStr::new("BD_DB"));
    scoped
}

fn city_routes_prefix(city: &Path) -> Result<bool, ItemError> {
    let path = city.join(".beads/routes.jsonl");
    let routes = match fs::read_to_string(&path) {
        Ok(routes) => routes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(ItemError::Failed(format!("{}: {error}", path.display()))),
    };
    for (index, line) in routes.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let route: Value = serde_json::from_str(line).map_err(|error| {
            ItemError::Failed(format!("{} line {}: {error}", path.display(), index + 1))
        })?;
        if route["prefix"].as_str() == Some(PREFIX) {
            return Ok(true);
        }
    }
    Ok(false)
}
