//! The process ledger: what the city's processes cost it, read from `/proc`.
//!
//! The method is the investigation's `bin/ledger.py`: a poll of the `/proc`
//! root keeps, for each process, its class, its first and last sighting and its
//! CPU. A process that lived less than one poll is missed, and one seen at a
//! single poll counts for no time; a number read from the ledger is therefore a
//! lower bound on the wait and on the processes started, and says so
//! ([`CAVEATS`]).
//!
//! The root is a parameter, so a test points it at a recorded tree.
//!
//! **Attribution.** A process belongs to the tmux session whose pane's shell is
//! its nearest ancestor that is such a shell (or is itself that shell). The
//! panes come from `tmux -L <socket> list-panes -a -F '#{pane_pid}
//! #{session_name}'` ([`parse_panes`]).
//!
//! **Classes.** `gc`, `bd`, `dolt`, the supervisor (`gc supervisor run`), the
//! pack's programs (`weforge-*`), and other. The first five are the
//! coordination classes.
//!
//! **The coordination wait share** is, over the active sessions, the summed
//! union of the intervals in which the session's agent was waiting on `gc`,
//! `bd` or a hook, over the summed wall time of those sessions. A process is
//! the agent's wait when it is a `gc` or `bd`, or a pack program run by a
//! `gc hook`, and the first ancestor that is neither of those nor a wrapper
//! (`sh`, `bash`, `timeout`, `env` and the like) is the agent. The agent is
//! read from the pane: the process the pane runs, or, when that is a shell, the
//! first process under it that is not a wrapper. A `gc` or `bd` that a tool
//! the agent runs (`cargo`, `make`, `python3`) started is that tool's, not the
//! agent's wait. A `gc` that a `gc` started lies inside its parent's interval,
//! and the union counts it once.
//!
//! **Coordination's CPU** is the CPU of the five coordination classes over the
//! run, in cores.
//!
//! **The latency from assignment to claim** is read after the run, from Dolt's
//! `dolt_history_issues` table through `bd sql`, per store ([`claim_latency`]).

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::clock::Utc;
use crate::close::{Env, call};
use crate::hand::Stop;

/// The interval between polls.
pub const POLL: Duration = Duration::from_millis(100);

/// What a reading of the ledger cannot see, to be stated with its numbers.
pub const CAVEATS: [&str; 3] = [
    "a process that lived less than one poll (100 ms) is missed, and one seen at a single poll counts for no time",
    "the latency from assignment to claim is a lower bound: Dolt batches commits in proxied-server mode, which can merge versions",
    "a claim of an ephemeral bead is not read: dolt_history_issues holds the main tier only",
];

/// Clock ticks to the second in `/proc/<pid>/stat`: `sysconf(_SC_CLK_TCK)`.
fn ticks_per_second() -> f64 {
    // SAFETY: sysconf has no preconditions.
    let ticks = unsafe { libc::sysconf(libc::_SC_CLK_TCK) };
    if ticks > 0 { ticks as f64 } else { 100.0 }
}

/// What a process is, for what it costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Class {
    Gc,
    Bd,
    Dolt,
    /// `gc supervisor run`.
    Supervisor,
    /// The pack's programs, `weforge-*`.
    Pack,
    Other,
}

impl Class {
    /// One of the five classes whose CPU is coordination's.
    pub fn is_coordination(self) -> bool {
        self != Class::Other
    }
}

/// Where a supervisor's `GC_HOME` points, read from its environment. A host
/// runs the live city's supervisor and a scratch city's side by side; this is
/// what tells them apart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Home {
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

/// Direct bd children counted once per process identity. Show/query is a subset of reads.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BdKinds {
    pub reads: usize,
    pub writes: usize,
    pub sql: usize,
    pub show_query: usize,
}

/// The observed bd counts per minute over the ledger's span.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BdRates {
    pub reads: f64,
    pub writes: f64,
    pub sql: f64,
    pub show_query: f64,
}

/// One process, as the ledger saw it.
#[derive(Debug, Clone)]
pub struct Process {
    pub pid: u32,
    pub ppid: u32,
    pub class: Class,
    /// The bd verb, including the subcommand for dep and config.
    pub verb: Option<String>,
    /// A `gc hook ...`.
    pub hook: bool,
    /// A shell or another program that only starts a program.
    wrapper: bool,
    /// For a supervisor, the home it runs in; the default for any other process.
    home: Home,
    /// The start time, in clock ticks since boot: with the pid it names the process.
    start: u64,
    /// The first and last poll that saw it, in seconds.
    pub first: f64,
    pub last: f64,
    /// CPU, in seconds, at the first sighting and at the last.
    cpu_first: f64,
    cpu_last: f64,
    /// Seen at the first poll: its CPU before the run is not the run's.
    at_start: bool,
}

impl Process {
    /// The CPU it used during the run, in seconds.
    pub fn cpu(&self) -> f64 {
        let before = if self.at_start { self.cpu_first } else { 0.0 };
        self.cpu_last - before
    }
}

/// The class of a command line, and whether it is a `gc hook` and a wrapper.
fn classify(args: &[String]) -> (Class, bool, bool) {
    let program = Path::new(&args[0])
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    // The words after the program: its subcommands, not its flags or values.
    let words: Vec<&str> = args[1..]
        .iter()
        .map(String::as_str)
        .filter(|word| !word.starts_with('-') && !word.contains('=') && !word.contains('/'))
        .collect();
    match program.as_str() {
        "gc" if words.starts_with(&["supervisor", "run"]) => (Class::Supervisor, false, false),
        "gc" => (Class::Gc, words.first() == Some(&"hook"), false),
        "bd" => (Class::Bd, false, false),
        "dolt" => (Class::Dolt, false, false),
        name if name.starts_with("weforge-") => (Class::Pack, false, false),
        "sh" | "bash" | "dash" | "zsh" | "timeout" | "env" | "nice" | "setsid" | "stdbuf" => {
            (Class::Other, false, true)
        }
        _ => (Class::Other, false, false),
    }
}

/// The bd command words, without global flags, their values or paths.
fn bd_verb(args: &[String]) -> Option<String> {
    let mut args = args.iter().skip(1);
    let mut words = Vec::new();
    while let Some(arg) = args.next() {
        if matches!(arg.as_str(), "--db" | "--actor" | "--lock-timeout") {
            args.next();
            continue;
        }
        if arg.starts_with('-') || arg.contains('=') || arg.contains('/') {
            continue;
        }
        words.push(arg.as_str());
        if words.len() == 2 || !matches!(words[0], "dep" | "config") {
            break;
        }
    }
    (!words.is_empty()).then(|| words.join(" "))
}

/// The `GC_HOME` of the process whose environment is the file `environ`.
fn home_of(environ: &Path) -> Home {
    match variable_of(environ, "GC_HOME") {
        Ok(Some(home)) => Home::At(home),
        Ok(None) => Home::Unset,
        Err(_) => Home::Unreadable,
    }
}

/// One variable from a process's NUL-delimited environment; absence differs
/// from an unreadable environment.
pub(crate) fn variable_of(environ: &Path, name: &str) -> io::Result<Option<String>> {
    let raw = fs::read(environ)?;
    let prefix = format!("{name}=");
    Ok(raw
        .split(|&byte| byte == 0)
        .find_map(|entry| entry.strip_prefix(prefix.as_bytes()))
        .map(|value| String::from_utf8_lossy(value).into_owned()))
}

/// The pid and start time of the supervisor whose environment names `home`.
/// A fresh ledger keeps this a snapshot, rather than a history of old pids.
pub(crate) fn supervisor_in(root: &Path, home: Option<&str>) -> Option<(u32, u64)> {
    let mut ledger = Ledger::new(root);
    ledger.poll(0.0).ok()?;
    let process = ledger.supervisor(home)?;
    Some((process.pid, process.start))
}

/// The pane shells of a `list-panes` listing: the pid of each and its session.
pub fn parse_panes(listing: &str) -> HashMap<u32, String> {
    listing
        .lines()
        .filter_map(|line| {
            let (pid, session) = line.trim().split_once(' ')?;
            Some((pid.parse().ok()?, session.trim().to_string()))
        })
        .collect()
}

/// The tmux socket of the city, as Gas City names it: `[session] socket` in its
/// `city.toml`, else the workspace name. The workspace name is `workspace_name`
/// in the site binding (`.gc/site.toml`), which Gas City reads first, else
/// `[workspace] name` in `city.toml`, else the name of the city's directory
/// (`cmd/gc/providers.go:87`, `internal/config/site_binding.go`).
pub fn socket_of(city: &Path) -> String {
    let table = |path: PathBuf| {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
    };
    let text = |config: &Option<toml::Table>, table: Option<&str>, key: &str| {
        let config = config.as_ref()?;
        let holder = match table {
            Some(table) => config.get(table)?.as_table()?,
            None => config,
        };
        holder
            .get(key)
            .and_then(toml::Value::as_str)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    };
    let city_toml = table(city.join("city.toml"));
    let site = table(city.join(".gc").join("site.toml"));
    text(&city_toml, Some("session"), "socket")
        .or_else(|| text(&site, None, "workspace_name"))
        .or_else(|| text(&city_toml, Some("workspace"), "name"))
        .or_else(|| {
            city.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .unwrap_or_default()
}

/// The panes of the city's tmux server, by `tmux -L <socket> list-panes`. A
/// server that is not running has no panes.
pub fn read_panes(env: &Env, cwd: &Path, socket: &str) -> Result<HashMap<u32, String>, Stop> {
    let args: Vec<OsString> = [
        "-L",
        socket,
        "list-panes",
        "-a",
        "-F",
        "#{pane_pid} #{session_name}",
    ]
    .iter()
    .map(OsString::from)
    .collect();
    let any_status: Vec<i32> = (1..=255).collect();
    let output = call(env, cwd, "tmux", &args, &any_status)?;
    Ok(if output.status == 0 {
        parse_panes(&output.stdout)
    } else {
        HashMap::new()
    })
}

/// A union of intervals: the time they cover, each moment once.
fn covered(mut intervals: Vec<(f64, f64)>) -> f64 {
    intervals.sort_by(|a, b| a.partial_cmp(b).expect("finite times"));
    let mut total = 0.0;
    let mut reach: Option<(f64, f64)> = None;
    for (from, to) in intervals {
        match reach {
            Some((start, end)) if from <= end => reach = Some((start, end.max(to))),
            Some((start, end)) => {
                total += end - start;
                reach = Some((from, to));
            }
            None => reach = Some((from, to)),
        }
    }
    total + reach.map_or(0.0, |(start, end)| end - start)
}

/// What the wait share is made of.
#[derive(Debug, Clone, PartialEq)]
pub struct Wait {
    /// The summed union of the intervals of waiting, in seconds.
    pub wait: f64,
    /// The summed wall time of the sessions, in seconds.
    pub wall: f64,
    /// `wait` over `wall`; none when no session has any wall time.
    pub share: Option<f64>,
}

/// The processes of a `/proc` root as a series of polls saw them.
pub struct Ledger {
    root: PathBuf,
    ticks: f64,
    panes: HashMap<u32, String>,
    processes: Vec<Process>,
    /// The index of each live process, by pid and start time.
    index: HashMap<(u32, u64), usize>,
    /// Every process of a pid, in order of sighting (a pid is reused).
    by_pid: HashMap<u32, Vec<usize>>,
    first_poll: Option<f64>,
    last_poll: Option<f64>,
    /// The pid of the program reading the ledger: it and what it starts are the
    /// reading's own, not the city's.
    own: Option<u32>,
}

impl Ledger {
    pub fn new(root: impl Into<PathBuf>) -> Ledger {
        Ledger {
            root: root.into(),
            ticks: ticks_per_second(),
            panes: HashMap::new(),
            processes: Vec::new(),
            index: HashMap::new(),
            by_pid: HashMap::new(),
            first_poll: None,
            last_poll: None,
            own: None,
        }
    }

    /// Leave `pid` and every process under it out of [`Ledger::coordination_cpu`]:
    /// the program that reads the ledger polls `/proc` and runs its own probes,
    /// and none of that is the city's.
    pub fn excluding(mut self, pid: u32) -> Ledger {
        self.own = Some(pid);
        self
    }

    /// The panes' shells and their sessions, as [`parse_panes`] has them.
    pub fn with_panes(mut self, panes: HashMap<u32, String>) -> Ledger {
        self.panes = panes;
        self
    }

    /// Look at every process once, at `now` seconds on the caller's clock.
    pub fn poll(&mut self, now: f64) -> io::Result<()> {
        let at_start = self.first_poll.is_none();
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
            let Some((ppid, cpu, start)) = self.parse_stat(&stat) else {
                continue;
            };
            if let Some(&at) = self.index.get(&(pid, start)) {
                let process = &mut self.processes[at];
                process.cpu_last = cpu;
                process.last = now;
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
            let (class, hook, wrapper) = classify(&args);
            let home = if class == Class::Supervisor {
                home_of(&entry.path().join("environ"))
            } else {
                Home::Unset
            };
            let at = self.processes.len();
            self.processes.push(Process {
                pid,
                ppid,
                class,
                verb: (class == Class::Bd).then(|| bd_verb(&args)).flatten(),
                hook,
                wrapper,
                home,
                start,
                first: now,
                last: now,
                cpu_first: cpu,
                cpu_last: cpu,
                at_start,
            });
            self.index.insert((pid, start), at);
            self.by_pid.entry(pid).or_default().push(at);
        }
        self.first_poll.get_or_insert(now);
        self.last_poll = Some(now);
        Ok(())
    }

    /// Poll every [`POLL`] for `span`.
    pub fn run_for(&mut self, span: Duration) -> io::Result<()> {
        let began = Instant::now();
        loop {
            let at = began.elapsed();
            self.poll(at.as_secs_f64())?;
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
            self.poll(at.as_secs_f64())?;
            if !running()? {
                return Ok(true);
            }
            if at >= limit {
                return Ok(false);
            }
            std::thread::sleep(POLL.min(limit - at));
        }
    }

    /// `(parent, CPU in seconds, start)` from a `stat` line. The command name
    /// sits in parentheses and may hold anything, so the fields begin after
    /// the last closing one.
    fn parse_stat(&self, stat: &str) -> Option<(u32, f64, u64)> {
        let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
        let ppid = fields.get(1)?.parse().ok()?;
        let user: f64 = fields.get(11)?.parse().ok()?;
        let system: f64 = fields.get(12)?.parse().ok()?;
        let start = fields.get(19)?.parse().ok()?;
        Some((ppid, (user + system) / self.ticks, start))
    }

    /// Every process seen, in the order first seen.
    pub fn processes(&self) -> &[Process] {
        &self.processes
    }

    /// The process of this pid last seen.
    pub fn process(&self, pid: u32) -> Option<&Process> {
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

    /// The session whose pane's shell is `pid` or its nearest ancestor.
    pub fn session_of(&self, pid: u32) -> Option<&str> {
        let process = self.process(pid)?;
        std::iter::once(process)
            .chain(self.ancestors(process))
            .find_map(|each| self.panes.get(&each.pid))
            .map(String::as_str)
    }

    /// Whether `process` is a session's agent: the process its pane runs, or
    /// the first process under the pane's shell that is not a wrapper.
    fn is_agent(&self, process: &Process) -> bool {
        if self.panes.contains_key(&process.pid) {
            return true;
        }
        for ancestor in self.ancestors(process) {
            if self.panes.contains_key(&ancestor.pid) {
                // The pane's shell hands the agent to what it starts; any
                // other program in the pane is the agent itself.
                return ancestor.wrapper;
            }
            if !ancestor.wrapper {
                return false;
            }
        }
        false
    }

    /// The session whose agent `process` is waiting for, if it is waiting for
    /// one's: a `gc` or `bd`, or a pack program a hook runs, whose first
    /// ancestor that is not a `gc`, a `bd` or a wrapper is the agent.
    fn waited_on_by(&self, process: &Process) -> Option<&str> {
        if !matches!(process.class, Class::Gc | Class::Bd | Class::Pack) {
            return None;
        }
        let mut through_hook = process.hook;
        for ancestor in self.ancestors(process) {
            let pane = self.panes.contains_key(&ancestor.pid);
            match ancestor.class {
                Class::Gc | Class::Bd => through_hook |= ancestor.hook,
                Class::Other if ancestor.wrapper && !pane => {}
                // Not the agent's wait: a pack program no hook runs.
                Class::Other if process.class == Class::Pack && !through_hook => return None,
                // The agent, or a shell a pane holds; any other program is a
                // tool the agent runs, and the wait is that tool's.
                Class::Other if self.is_agent(ancestor) => return self.session_of(ancestor.pid),
                Class::Other => return None,
                // The supervisor, Dolt and the pack's programs wait for
                // themselves, not for the agent.
                _ => return None,
            }
        }
        None
    }

    /// The wait share over the sessions in `active`. Their wall time is the
    /// span from the first sighting of any of their processes to the last.
    pub fn wait_share(&self, active: &[&str]) -> Wait {
        let mut waits: BTreeMap<&str, Vec<(f64, f64)>> = BTreeMap::new();
        let mut spans: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
        for process in &self.processes {
            let Some(session) = self.session_of(process.pid) else {
                continue;
            };
            if !active.contains(&session) {
                continue;
            }
            let span = spans
                .entry(session)
                .or_insert((process.first, process.last));
            span.0 = span.0.min(process.first);
            span.1 = span.1.max(process.last);
            if self.waited_on_by(process) == Some(session) {
                waits
                    .entry(session)
                    .or_default()
                    .push((process.first, process.last));
            }
        }
        let wait = waits.into_values().map(covered).sum();
        let wall: f64 = spans.values().map(|(from, to)| to - from).sum();
        Wait {
            wait,
            wall,
            share: (wall > 0.0).then(|| wait / wall),
        }
    }

    /// The wall time of the run: the first poll to the last.
    pub fn span(&self) -> f64 {
        match (self.first_poll, self.last_poll) {
            (Some(from), Some(to)) => to - from,
            _ => 0.0,
        }
    }

    /// The CPU of the five coordination classes over the run, in cores.
    pub fn coordination_cpu(&self) -> f64 {
        let span = self.span();
        if span <= 0.0 {
            return 0.0;
        }
        let seconds: f64 = self
            .processes
            .iter()
            .filter(|process| process.class.is_coordination())
            .filter(|process| !self.is_own(process))
            .map(Process::cpu)
            .sum();
        seconds / span
    }

    /// Whether `process` is the excluded program or runs under it.
    fn is_own(&self, process: &Process) -> bool {
        let Some(own) = self.own.and_then(|pid| self.process(pid)) else {
            return false;
        };
        let (pid, start) = (own.pid, own.start);
        (process.pid == pid && process.start == start)
            || self
                .ancestors(process)
                .any(|ancestor| ancestor.pid == pid && ancestor.start == start)
    }

    /// The `bd` processes the supervisor of `home` started: its direct children
    /// of the class `bd`, each once. `home` is the `GC_HOME` of the city read
    /// (none for the default). Another city's supervisor on the host is not
    /// counted.
    pub fn supervisor_bd_children(&self, home: Option<&str>) -> usize {
        self.supervisor_bd(home).count()
    }

    fn supervisor_bd<'a>(&'a self, home: Option<&'a str>) -> impl Iterator<Item = &'a Process> {
        self.processes
            .iter()
            .filter(|process| process.class == Class::Bd)
            .filter(move |process| {
                self.parent(process)
                    .is_some_and(|parent| parent.class == Class::Supervisor && parent.home.is(home))
            })
    }

    /// Direct children by verb; SQL can read or write, so it is counted apart.
    pub fn supervisor_bd_by_kind(&self, home: Option<&str>) -> BdKinds {
        let mut counts = BdKinds::default();
        for process in self.supervisor_bd(home) {
            match process.verb.as_deref() {
                Some("sql") => counts.sql += 1,
                Some("show" | "query") => {
                    counts.reads += 1;
                    counts.show_query += 1;
                }
                Some(
                    "list" | "ready" | "search" | "count" | "stats" | "blocked" | "version"
                    | "dep list" | "dep tree" | "config get" | "config list",
                ) => counts.reads += 1,
                _ => counts.writes += 1,
            }
        }
        counts
    }

    /// Rates are unavailable without a positive span and an identifiable supervisor.
    pub fn supervisor_bd_per_minute(&self, home: Option<&str>) -> Option<BdRates> {
        let span = self.span();
        if !span.is_finite()
            || span <= 0.0
            || self.saw_supervisor_of_unknown_home()
            || !self.saw_supervisor(home)
        {
            return None;
        }
        let counts = self.supervisor_bd_by_kind(home);
        let rate = |count| count as f64 * 60.0 / span;
        Some(BdRates {
            reads: rate(counts.reads),
            writes: rate(counts.writes),
            sql: rate(counts.sql),
            show_query: rate(counts.show_query),
        })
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
            .filter(|process| process.class == Class::Bd)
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
            .any(|process| process.class == Class::Supervisor && process.home.is(home))
    }

    /// The supervisor of `home` in this snapshot, if its home was readable.
    pub(crate) fn supervisor(&self, home: Option<&str>) -> Option<&Process> {
        self.processes
            .iter()
            .find(|process| process.class == Class::Supervisor && process.home.is(home))
    }

    /// Whether a supervisor was seen whose home could not be read: it may be the
    /// city's or another's, and no count of the supervisor's children is safe.
    pub fn saw_supervisor_of_unknown_home(&self) -> bool {
        self.processes
            .iter()
            .any(|process| process.class == Class::Supervisor && process.home == Home::Unreadable)
    }
}

/// A bead claimed in the run, and the store that holds it.
#[derive(Debug, Clone)]
pub struct Claim {
    /// The directory `bd` runs in to read the store.
    pub store: PathBuf,
    pub bead: String,
}

/// The latency from assignment to claim, over the claims that could be read.
#[derive(Debug, Clone, PartialEq)]
pub struct Latency {
    pub median: Option<f64>,
    pub p95: Option<f64>,
    /// The claims read.
    pub count: usize,
    /// The claims that could not be read: an ephemeral bead's, or one with no
    /// history or no start time.
    pub unreadable: usize,
}

/// The query for the commits of these beads in `dolt_history_issues`, oldest
/// first.
pub fn history_query(beads: &[&str]) -> String {
    let ids: Vec<String> = beads
        .iter()
        .map(|bead| format!("'{}'", bead.replace('\'', "''")))
        .collect();
    format!(
        "SELECT id, commit_date, status, assignee, metadata FROM dolt_history_issues \
         WHERE id IN ({}) ORDER BY commit_date",
        ids.join(", ")
    )
}

/// An instant in seconds, with the fraction `bd` and Dolt write: `...Z`, with
/// or without fractional seconds, or `+00:00`.
pub fn instant(text: &str) -> Option<f64> {
    let text = text
        .strip_suffix("+00:00")
        .map_or_else(|| text.to_string(), |whole| format!("{whole}Z"));
    let (whole, fraction) = match text.strip_suffix('Z')?.split_once('.') {
        Some((whole, digits)) if digits.bytes().all(|byte| byte.is_ascii_digit()) => {
            (format!("{whole}Z"), format!("0.{digits}").parse().ok()?)
        }
        Some(_) => return None,
        None => (text, 0.0),
    };
    Some(Utc::parse(&whole).ok()?.0 as f64 + fraction)
}

/// Whether a commit's row has the bead open and routed, or assigned.
fn assigned(row: &Value) -> bool {
    let text = |key: &str| row.get(key).and_then(Value::as_str).unwrap_or("");
    let routed = serde_json::from_str::<Value>(text("metadata"))
        .ok()
        .and_then(|metadata| {
            metadata
                .get("gc.routed_to")
                .and_then(Value::as_str)
                .map(|target| !target.is_empty())
        })
        .unwrap_or(false);
    (text("status") == "open" && routed) || !text("assignee").is_empty()
}

/// The `started_at` of `bd show <bead> --json`, an array of one or the bead.
fn started_at(shown: &Value) -> Option<f64> {
    let bead = shown
        .as_array()
        .and_then(|list| list.first())
        .unwrap_or(shown);
    instant(bead.get("started_at")?.as_str()?)
}

/// For each bead claimed in the run, the time from the first commit in which it
/// is open and routed (`gc.routed_to` set) or assigned, to its `started_at`;
/// the median, p95 and count. History is read once for each store, by SQL.
pub fn claim_latency(env: &Env, claims: &[Claim]) -> Result<Latency, Stop> {
    let mut stores: BTreeMap<&Path, Vec<&str>> = BTreeMap::new();
    for claim in claims {
        stores
            .entry(claim.store.as_path())
            .or_default()
            .push(claim.bead.as_str());
    }
    let json_of = |cwd: &Path, args: &[&str]| -> Result<Value, Stop> {
        let argv: Vec<OsString> = args.iter().map(OsString::from).collect();
        let output = call(&super::in_store(env, cwd), cwd, "bd", &argv, &[])?;
        serde_json::from_str(&output.stdout)
            .map_err(|error| Stop::Failed(format!("bd {}: {error}", args[0])))
    };
    let mut latencies = Vec::new();
    let mut unreadable = 0;
    for (store, beads) in stores {
        let rows = json_of(store, &["sql", "--json", &history_query(&beads)])?;
        // The first commit of each bead in which it is assigned.
        let mut first: HashMap<&str, f64> = HashMap::new();
        for row in rows.as_array().into_iter().flatten() {
            let Some(id) = row.get("id").and_then(Value::as_str) else {
                continue;
            };
            let Some(at) = row
                .get("commit_date")
                .and_then(Value::as_str)
                .and_then(instant)
            else {
                continue;
            };
            if assigned(row) {
                let known = first.entry(id).or_insert(at);
                *known = known.min(at);
            }
        }
        for bead in beads {
            let started = json_of(store, &["show", bead, "--json"]).map(|shown| started_at(&shown));
            match (first.get(bead), started) {
                (Some(&assigned), Ok(Some(started))) => {
                    latencies.push((started - assigned).max(0.0))
                }
                _ => unreadable += 1,
            }
        }
    }
    latencies.sort_by(|a, b| a.partial_cmp(b).expect("finite latencies"));
    Ok(Latency {
        median: median(&latencies),
        p95: nearest_rank(&latencies, 0.95),
        count: latencies.len(),
        unreadable,
    })
}

/// The middle of sorted values; the mean of the two middle ones for an even count.
pub fn median(sorted: &[f64]) -> Option<f64> {
    let n = sorted.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(sorted[n / 2]),
        _ => Some((sorted[n / 2 - 1] + sorted[n / 2]) / 2.0),
    }
}

/// The value at the `quantile`, by the nearest rank.
pub fn nearest_rank(sorted: &[f64], quantile: f64) -> Option<f64> {
    let rank = (quantile * sorted.len() as f64).ceil() as usize;
    sorted
        .get(rank.saturating_sub(1).min(sorted.len().saturating_sub(1)))
        .copied()
}
