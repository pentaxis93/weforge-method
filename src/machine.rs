//! The host's reading for the Mayor: its load against its cores, its available
//! memory, and whether a Nix build is running in its store.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::process::Env;

/// The variable that names another process filesystem; it is for tests.
const PROC_VARIABLE: &str = "WEFORGE_PROC";

/// What the host shows when it is read; a fact it would not give is
/// `None`.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Machine {
    /// The one-minute load average.
    pub load: Option<f64>,
    pub cores: Option<usize>,
    /// Bytes, as the kernel's `MemAvailable` and `MemTotal` give them.
    pub available: Option<u64>,
    pub total: Option<u64>,
    pub nix_build: Option<bool>,
}

impl Machine {
    pub fn complete(&self) -> bool {
        self.load.is_some()
            && self.cores.is_some()
            && self.available.is_some()
            && self.total.is_some()
            && self.nix_build.is_some()
    }

    pub fn json(&self) -> Value {
        json!({
            "load": self.load,
            "cores": self.cores,
            "memory_available": self.available,
            "memory_total": self.total,
            "nix_build": self.nix_build
        })
    }

    /// The host in one line.
    pub fn text(&self) -> String {
        let gib = |bytes: u64| format!("{:.1}", bytes as f64 / f64::from(1u32 << 30));
        let load = match (self.load, self.cores) {
            (Some(load), Some(1)) => format!("load {load:.1} of 1 core"),
            (Some(load), Some(cores)) => format!("load {load:.1} of {cores} cores"),
            (Some(load), None) => format!("load {load:.1}"),
            (None, _) => "load unknown".into(),
        };
        let memory = match (self.available, self.total) {
            (Some(available), Some(total)) => {
                format!("{} of {} GiB available", gib(available), gib(total))
            }
            (Some(available), None) => format!("{} GiB available", gib(available)),
            (None, _) => "memory unknown".into(),
        };
        let nix = match self.nix_build {
            Some(true) => "a Nix build running",
            Some(false) => "no Nix build",
            None => "Nix unknown",
        };
        format!("{load} · {memory} · {nix}")
    }
}

/// The process filesystem: `WEFORGE_PROC` when it is set, else `/proc`.
pub fn root(env: &Env) -> PathBuf {
    env.get(&OsString::from(PROC_VARIABLE))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/proc"))
}

/// Read the host from its process filesystem, writing nothing.
pub fn read(proc: &Path) -> Machine {
    let file = |name: &str| fs::read_to_string(proc.join(name)).ok();
    let meminfo = file("meminfo");
    let memory = |key: &str| meminfo.as_deref().and_then(|text| kilobytes(text, key));
    Machine {
        load: file("loadavg").and_then(|text| text.split_whitespace().next()?.parse().ok()),
        cores: file("cpuinfo").and_then(|text| {
            let count = text
                .lines()
                .filter(|line| line.split(':').next().map(str::trim) == Some("processor"))
                .count();
            (count > 0).then_some(count)
        }),
        available: memory("MemAvailable").map(|kb| kb * 1024),
        total: memory("MemTotal").map(|kb| kb * 1024),
        nix_build: processes(proc).map(|table| nix_build(&table)),
    }
}

fn kilobytes(meminfo: &str, key: &str) -> Option<u64> {
    meminfo.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name == key).then(|| value.split_whitespace().next()?.parse().ok())?
    })
}

/// A process's id, its parent's and its command name.
struct Process {
    pid: u32,
    ppid: u32,
    comm: String,
}

fn processes(proc: &Path) -> Option<Vec<Process>> {
    let mut table = Vec::new();
    for entry in fs::read_dir(proc).ok()?.flatten() {
        let Some(pid) = entry.file_name().to_str().and_then(|n| n.parse().ok()) else {
            continue;
        };
        // A process that exits while the table is read is simply not in it.
        let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        // `pid (comm) state ppid ...`, where comm may itself hold spaces and
        // parentheses, so it ends at the last `)`.
        let (Some(open), Some(close)) = (stat.find('('), stat.rfind(')')) else {
            continue;
        };
        let Some(ppid) = stat[close + 1..]
            .split_whitespace()
            .nth(1)
            .and_then(|field| field.parse().ok())
        else {
            continue;
        };
        table.push(Process {
            pid,
            ppid,
            comm: stat[open + 1..close].to_owned(),
        });
    }
    Some(table)
}

/// A build runs in the store while a child of the Nix daemon is not itself
/// the daemon. The daemon forks a worker for each client; a worker forks a
/// builder for a local build, and a build hook, with its `ssh` to the remote
/// builder, for a remote one. A worker that only evaluates or substitutes
/// forks nothing.
fn nix_build(table: &[Process]) -> bool {
    let daemon = |pid: u32| {
        table
            .iter()
            .any(|process| process.pid == pid && process.comm == "nix-daemon")
    };
    table
        .iter()
        .any(|process| process.comm != "nix-daemon" && daemon(process.ppid))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn host(processes: &[(u32, u32, &str)]) -> tempfile::TempDir {
        let proc = tempfile::tempdir().unwrap();
        let root = proc.path();
        fs::write(root.join("loadavg"), "2.47 1.90 1.12 3/512 4242\n").unwrap();
        fs::write(
            root.join("cpuinfo"),
            "processor\t: 0\nmodel name\t: a core\n\nprocessor\t: 1\nmodel name\t: a core\n",
        )
        .unwrap();
        fs::write(
            root.join("meminfo"),
            "MemTotal:       16379660 kB\nMemFree:         1186668 kB\nMemAvailable:   11745752 kB\n",
        )
        .unwrap();
        fs::create_dir(root.join("self")).unwrap();
        for (pid, ppid, comm) in processes {
            let dir = root.join(pid.to_string());
            fs::create_dir(&dir).unwrap();
            fs::write(
                dir.join("stat"),
                format!("{pid} ({comm}) S {ppid} 1 1 0 -1\n"),
            )
            .unwrap();
        }
        proc
    }

    #[test]
    fn the_host_gives_its_load_cores_and_memory() {
        let proc = host(&[(1, 0, "systemd")]);
        let machine = read(proc.path());
        assert_eq!(machine.load, Some(2.47));
        assert_eq!(machine.cores, Some(2));
        assert_eq!(machine.available, Some(11_745_752 * 1024));
        assert_eq!(machine.total, Some(16_379_660 * 1024));
        assert_eq!(machine.nix_build, Some(false));
        assert!(machine.complete());
    }

    #[test]
    fn a_daemon_with_only_its_workers_runs_no_build() {
        let proc = host(&[
            (1, 0, "systemd"),
            (524, 1, "nix-daemon"),
            (900, 524, "nix-daemon"),
        ]);
        assert_eq!(read(proc.path()).nix_build, Some(false));
    }

    #[test]
    fn a_worker_s_build_hook_or_builder_is_a_build() {
        for comm in ["nix", "ssh", "bash"] {
            let proc = host(&[
                (1, 0, "systemd"),
                (524, 1, "nix-daemon"),
                (900, 524, "nix-daemon"),
                (901, 900, comm),
            ]);
            assert_eq!(read(proc.path()).nix_build, Some(true), "{comm}");
        }
    }

    #[test]
    fn a_command_name_with_parentheses_keeps_its_parent() {
        let proc = host(&[
            (524, 1, "nix-daemon"),
            (900, 524, "nix-daemon"),
            (901, 900, "a (b) c"),
        ]);
        assert_eq!(read(proc.path()).nix_build, Some(true));
    }

    #[test]
    fn a_host_without_a_process_filesystem_gives_nothing() {
        let machine = read(Path::new("/nonexistent/proc"));
        assert_eq!(machine, Machine::default());
        assert!(!machine.complete());
    }
}
