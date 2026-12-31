//! What the harnesses say of each of their sessions. Claude Code writes a file
//! for each process, at `sessions/<pid>.json` in its configuration directory,
//! with the process's state, when that last changed and the terminal it runs
//! in. Codex's word is read in [`codex`].

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::codex;

type Env = HashMap<OsString, OsString>;

/// `busy` in a turn, `shell` when the turn is over and a command it started
/// still runs, `idle` when the turn is over and nothing runs, `waiting` at a
/// prompt, which the supervisor tells of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Status {
    Busy,
    Shell,
    Idle,
    Waiting,
}

impl Status {
    pub(super) fn word(self) -> &'static str {
        match self {
            Status::Busy => "busy",
            Status::Shell => "shell",
            Status::Idle => "idle",
            Status::Waiting => "waiting",
        }
    }
}

#[derive(Debug)]
pub(super) struct Process {
    /// Its state and since when, in seconds; none where the file gives it in a
    /// form that is not known.
    pub(super) status: Option<(Status, u64)>,
    started: u64,
    pub(super) alive: bool,
}

pub(super) struct Harness {
    /// Each process by its terminal's session name.
    processes: HashMap<String, Process>,
    /// Why a file could not be read, if one could not: whatever is known here
    /// of a session, that file may hold a newer process of it.
    pub(super) unread: Option<String>,
    /// Why a live Codex session's state is not known, if one's is not.
    pub(super) codex: Option<String>,
}

impl Harness {
    pub(super) fn get(&self, name: &str) -> Option<&Process> {
        self.processes.get(name)
    }
}

/// Read what each harness says. A Codex process in the terminal of a session on
/// Claude Code is a command of that session's.
pub(super) fn read(env: &Env) -> Result<Harness, String> {
    let set = |name: &str| env.get(OsStr::new(name)).filter(|value| !value.is_empty());
    let config = match (set("CLAUDE_CONFIG_DIR"), set("HOME")) {
        (Some(dir), _) => PathBuf::from(dir),
        (None, Some(home)) => PathBuf::from(home).join(".claude"),
        (None, None) => return Err("neither CLAUDE_CONFIG_DIR nor HOME is set".into()),
    };
    let proc = set("WEFORGE_WATCH_PROC").map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
    let (mut processes, unread) = claude(&config.join("sessions"), &proc)?;
    let mut codex = None;
    for session in codex::sessions(&proc) {
        if session.status.is_none() {
            codex = Some("a Codex session's record says of no turn that it began or ended".into());
        }
        processes.entry(session.name).or_insert(Process {
            status: session.status,
            started: 0,
            alive: true,
        });
    }
    Ok(Harness {
        processes,
        unread,
        codex,
    })
}

/// Read every state file of Claude Code's in `dir`: the processes, and why a
/// file could not be read, if one could not. Where two name one terminal, the
/// live process is kept, the youngest of those that live.
fn claude(dir: &Path, proc: &Path) -> Result<(HashMap<String, Process>, Option<String>), String> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok((HashMap::new(), None)),
        Err(error) => return Err(format!("{}: {error}", dir.display())),
    };
    let (mut processes, mut unread) = (HashMap::<String, Process>::new(), None);
    let reason = |path: &Path| Some(format!("{} cannot be read", path.display()));
    let (mut files, mut known) = (0, 0);
    for path in entries.filter_map(|entry| Some(entry.ok()?.path())) {
        // The directory also holds each session's key, which is not read.
        if path.extension() != Some(OsStr::new("json")) {
            continue;
        }
        files += 1;
        let Some(file) = fs::read(&path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        else {
            unread = reason(&path);
            continue;
        };
        // A session outside tmux is none of the city's.
        let Some(tmux) = file["tmux"].as_str() else {
            continue;
        };
        let (Some(pid), Some(procstart)) = (file["pid"].as_u64(), file["procStart"].as_str())
        else {
            unread = reason(&path);
            continue;
        };
        let status = match file["status"].as_str() {
            Some("busy") => Some(Status::Busy),
            Some("shell") => Some(Status::Shell),
            Some("idle") => Some(Status::Idle),
            Some("waiting") => Some(Status::Waiting),
            _ => None,
        };
        let status = status.zip(file["statusUpdatedAt"].as_u64().map(|at| at / 1000));
        known += usize::from(status.is_some());
        // The process is the one the file was written by only where it began
        // when the file says.
        let stat = proc.join(format!("{pid}/stat"));
        let stat = match fs::read_to_string(&stat) {
            Ok(stat) => stat,
            Err(error) if error.kind() == ErrorKind::NotFound => String::new(),
            // One that cannot be read is not called gone.
            Err(_) => {
                unread = reason(&stat);
                continue;
            }
        };
        let began = stat
            .rsplit_once(')')
            .and_then(|(_, fields)| fields.split_whitespace().nth(19));
        let process = Process {
            status,
            started: file["startedAt"].as_u64().unwrap_or(0),
            alive: began == Some(procstart),
        };
        let name = tmux.split_once(':').map_or(tmux, |(name, _)| name);
        if processes
            .get(name)
            .is_none_or(|held| (held.alive, held.started) < (process.alive, process.started))
        {
            processes.insert(name.to_owned(), process);
        }
    }
    match files > 0 && known == 0 {
        true => Err("the harness's state files are in a form that is not known".into()),
        false => Ok((processes, unread)),
    }
}
