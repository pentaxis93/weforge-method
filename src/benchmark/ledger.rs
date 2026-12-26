//! The process ledger: the `bd` processes the counts see, read from a `/proc`
//! root. The ledger polls the root and keeps each process and its parent, so
//! that a `bd` is counted as the supervisor's or as a hook's by ancestry. A
//! process that lived less than one poll is missed, so a count is a lower bound.
//!
//! The root is a parameter, so a test points it at a recorded tree.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// The interval between polls.
pub const POLL: Duration = Duration::from_millis(100);

/// What a process is to the counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Bd,
    /// `gc supervisor run`.
    Supervisor,
    Other,
}

/// Where a supervisor's `GC_HOME` points, read from its environment. A host
/// runs the live city's supervisor and a scratch city's side by side; this is
/// what tells them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Home {
    /// The environment could not be read, so the supervisor is no one's.
    Unreadable,
    /// `GC_HOME` is not set: the default home.
    Unset,
    At(String),
}

impl Home {
    /// Whether this is the home `own` names (none for the default).
    fn is(&self, own: Option<&str>) -> bool {
        match (self, own) {
            (Home::Unset, None) => true,
            (Home::At(home), Some(own)) => home == own,
            _ => false,
        }
    }
}

/// One process, as the ledger saw it.
#[derive(Debug)]
struct Process {
    pid: u32,
    ppid: u32,
    kind: Kind,
    /// For a supervisor, the home it runs in; the default for any other process.
    home: Home,
    /// The start time, in clock ticks since boot: with the pid it names the process.
    start: u64,
}

/// The kind of a command line.
fn classify(args: &[String]) -> Kind {
    let program = Path::new(&args[0]).file_name().unwrap_or_default();
    // The words after the program: its subcommands, not its flags or values.
    let words: Vec<&str> = args[1..]
        .iter()
        .map(String::as_str)
        .filter(|word| !word.starts_with('-') && !word.contains('=') && !word.contains('/'))
        .collect();
    match program.to_str() {
        Some("gc") if words.starts_with(&["supervisor", "run"]) => Kind::Supervisor,
        Some("bd") => Kind::Bd,
        _ => Kind::Other,
    }
}

/// The `GC_HOME` of the process whose NUL-delimited environment is the file
/// `environ`.
fn home_of(environ: &Path) -> Home {
    let Ok(raw) = fs::read(environ) else {
        return Home::Unreadable;
    };
    raw.split(|&byte| byte == 0)
        .find_map(|entry| entry.strip_prefix(b"GC_HOME="))
        .map_or(Home::Unset, |home| {
            Home::At(String::from_utf8_lossy(home).into_owned())
        })
}

/// `(parent, start)` from a `stat` line. The command name sits in parentheses
/// and may hold anything, so the fields begin after the last closing one.
fn parse_stat(stat: &str) -> Option<(u32, u64)> {
    let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    let ppid = fields.get(1)?.parse().ok()?;
    let start = fields.get(19)?.parse().ok()?;
    Some((ppid, start))
}

/// The processes of a `/proc` root as a series of polls saw them.
pub struct Ledger {
    root: PathBuf,
    processes: Vec<Process>,
    /// Every process already kept, by pid and start time.
    seen: HashSet<(u32, u64)>,
    /// Every process of a pid, in order of sighting (a pid is reused).
    by_pid: HashMap<u32, Vec<usize>>,
}

impl Ledger {
    pub fn new(root: impl Into<PathBuf>) -> Ledger {
        Ledger {
            root: root.into(),
            processes: Vec::new(),
            seen: HashSet::new(),
            by_pid: HashMap::new(),
        }
    }

    /// Look at every process once.
    fn poll(&mut self) -> io::Result<()> {
        for entry in fs::read_dir(&self.root)? {
            let Ok(entry) = entry else { continue };
            let Some(pid) = entry
                .file_name()
                .to_str()
                .and_then(|n| n.parse::<u32>().ok())
            else {
                continue;
            };
            // A process that exits between the listing and the read is gone.
            let Ok(stat) = fs::read_to_string(entry.path().join("stat")) else {
                continue;
            };
            let Some((ppid, start)) = parse_stat(&stat) else {
                continue;
            };
            if self.seen.contains(&(pid, start)) {
                continue;
            }
            let Ok(raw) = fs::read(entry.path().join("cmdline")) else {
                continue;
            };
            let args: Vec<String> = raw
                .split(|&byte| byte == 0)
                .filter(|part| !part.is_empty())
                .map(|part| String::from_utf8_lossy(part).into_owned())
                .collect();
            // A kernel thread has no command line.
            if args.is_empty() {
                continue;
            }
            let kind = classify(&args);
            let home = if kind == Kind::Supervisor {
                home_of(&entry.path().join("environ"))
            } else {
                Home::Unset
            };
            let at = self.processes.len();
            self.processes.push(Process {
                pid,
                ppid,
                kind,
                home,
                start,
            });
            self.seen.insert((pid, start));
            self.by_pid.entry(pid).or_default().push(at);
        }
        Ok(())
    }

    /// Poll every [`POLL`] for `span`.
    pub fn run_for(&mut self, span: Duration) -> io::Result<()> {
        let began = Instant::now();
        loop {
            let at = began.elapsed();
            self.poll()?;
            if at >= span {
                return Ok(());
            }
            std::thread::sleep(POLL.min(span - at));
        }
    }

    /// Poll every [`POLL`], and ask `running` after each poll whether the
    /// watched programs still run; stop when it says no, or at `limit`. True
    /// when they had finished.
    pub fn run_while(
        &mut self,
        limit: Duration,
        mut running: impl FnMut() -> io::Result<bool>,
    ) -> io::Result<bool> {
        let began = Instant::now();
        loop {
            let at = began.elapsed();
            self.poll()?;
            if !running()? {
                return Ok(true);
            }
            if at >= limit {
                return Ok(false);
            }
            std::thread::sleep(POLL.min(limit - at));
        }
    }

    /// The process of this pid last seen.
    fn process(&self, pid: u32) -> Option<&Process> {
        self.by_pid
            .get(&pid)
            .and_then(|seen| seen.last())
            .map(|&at| &self.processes[at])
    }

    /// The parent of `process`: the process of its `ppid` that began before it.
    fn parent(&self, process: &Process) -> Option<&Process> {
        self.by_pid
            .get(&process.ppid)?
            .iter()
            .map(|&at| &self.processes[at])
            .rfind(|parent| parent.start <= process.start && parent.pid != process.pid)
    }

    /// The ancestors of `process`, nearest first.
    fn ancestors<'a>(&'a self, process: &'a Process) -> impl Iterator<Item = &'a Process> {
        let mut at = self.parent(process);
        let mut steps = 0;
        std::iter::from_fn(move || {
            let this = at?;
            steps += 1;
            // A tree has no cycle; a read that cut one is not followed.
            at = if steps < 256 { self.parent(this) } else { None };
            Some(this)
        })
    }

    /// The `bd` processes the supervisor of `home` started: its direct children
    /// of the class `bd`, each once. `home` is the `GC_HOME` of the city read
    /// (none for the default). Another city's supervisor on the host is not
    /// counted.
    pub fn supervisor_bd_children(&self, home: Option<&str>) -> usize {
        self.processes
            .iter()
            .filter(|process| process.kind == Kind::Bd)
            .filter(|process| {
                self.parent(process)
                    .is_some_and(|parent| parent.kind == Kind::Supervisor && parent.home.is(home))
            })
            .count()
    }

    /// The `bd` processes in the tree of `root`: each `bd` seen with `root`
    /// among its ancestors, at any depth, once. A `root` never seen has none.
    pub fn bd_in_tree(&self, root: u32) -> usize {
        let Some(root) = self.process(root) else {
            return 0;
        };
        let (pid, start) = (root.pid, root.start);
        self.processes
            .iter()
            .filter(|process| process.kind == Kind::Bd)
            .filter(|process| {
                self.ancestors(process)
                    .any(|ancestor| ancestor.pid == pid && ancestor.start == start)
            })
            .count()
    }

    /// Whether the supervisor of `home` was seen.
    pub fn saw_supervisor(&self, home: Option<&str>) -> bool {
        self.processes
            .iter()
            .any(|process| process.kind == Kind::Supervisor && process.home.is(home))
    }

    /// Whether a supervisor was seen whose home could not be read: it may be the
    /// city's or another's, and no count of the supervisor's children is safe.
    pub fn saw_supervisor_of_unknown_home(&self) -> bool {
        self.processes
            .iter()
            .any(|process| process.kind == Kind::Supervisor && process.home == Home::Unreadable)
    }
}
