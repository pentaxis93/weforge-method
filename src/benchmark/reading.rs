//! `weforge-benchmark reading`: the reading, which checks normal load, times the
//! set measures under the sampling rule, runs the process ledger beside them,
//! judges the result against the figures and keeps it (Decisions 16, 18, 19, 20).
//!
//! **Lock.** One reading runs at a time: it takes a lock file in the pack's
//! state, and one that finds it held by a live process exits at once and says
//! so. A lock left by a process that is gone is taken over.
//!
//! **Session.** The reading runs its hook pair under the benchmark's session
//! (`session`), never a real one's, and refuses when that bead is gone.
//!
//! **Load.** Normal load is read from the city's session beads by `bd` (the
//! wisp-plane rows included) and the claimed beads of the city's store and each
//! rig's, and from
//! `tmux -L <socket> list-sessions`, never through `gc`, which is what is being
//! measured: the Mayor's and the liaison's sessions alive, at least one pool
//! worker with a claimed bead, and two or three hands with claimed beads. The
//! quiet run is the Mayor and the liaison alive and no worker or hand holding a
//! claim. A run off its load is written as not judged, with nothing timed.
//!
//! **Schedule.** At least `--minutes` (60 or more), and until every measure has
//! its count, to the ceiling. Rounds are evenly spaced; a round is the five cheap
//! calls, and every third round also the capacity card and the hook pair. Within
//! a round, a measure that has its count is passed over, the rest run with the
//! least active time spent first, and the round ends at the first call whose
//! last duration would pass the reading's share of the elapsed run.
//!
//! The time and the calls come through [`World`], so that a test runs the whole
//! schedule on a clock of its own.
//!
//! Exit 0 a result was written (judged or not); 1 a command could not run; 2
//! refused, before any call.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::benchmark::figures::{Figures, Sampling, Verdict};
use crate::benchmark::ledger::{self, Claim, Ledger, median, nearest_rank};
use crate::benchmark::result::{
    self, Context, CyclePhase, FigureResult, LedgerFigures, Measure, Reading,
};
use crate::benchmark::session;
use crate::benchmark::trace;
use crate::clock::Utc;
use crate::close::{Env, call, real, say};
use crate::hand::Stop;
use crate::process;
use crate::state;

/// The figures, compiled in: the file is the pack's data, read here once.
const FIGURES: &str = include_str!("../../assets/benchmark/figures.toml");

/// The variable that points the program at another `/proc`, for a test.
const PROC: &str = "WEFORGE_BENCHMARK_PROC";

/// The longest the hook pair is watched: the hooks' own timeout.
const HOOK_BOUND: Duration = Duration::from_secs(15);

/// A call that answers in no time at all is never longer than this.
const CALL_BOUND: Duration = Duration::from_secs(300);

// The handler only sets a flag. Scheduling, child cleanup and result writes
// happen in normal code, outside signal context.
static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" fn request_stop(_: libc::c_int) {
    STOP_REQUESTED.store(true, Ordering::Relaxed);
}

struct TermHandler(libc::sigaction);

impl TermHandler {
    fn install() -> Result<Self, Stop> {
        STOP_REQUESTED.store(false, Ordering::Relaxed);
        // SAFETY: both sigactions are initialized before use; the handler has
        // C signal-handler ABI and only stores a lock-free atomic flag.
        unsafe {
            let mut action: libc::sigaction = std::mem::zeroed();
            let mut previous: libc::sigaction = std::mem::zeroed();
            action.sa_sigaction = request_stop as *const () as usize;
            libc::sigemptyset(&mut action.sa_mask);
            if libc::sigaction(libc::SIGTERM, &action, &mut previous) == -1 {
                return Err(Stop::Failed(format!(
                    "cannot handle SIGTERM: {}",
                    std::io::Error::last_os_error()
                )));
            }
            Ok(Self(previous))
        }
    }
}

impl Drop for TermHandler {
    fn drop(&mut self) {
        // SAFETY: this restores the action returned by sigaction at install.
        unsafe {
            libc::sigaction(libc::SIGTERM, &self.0, std::ptr::null_mut());
        }
    }
}

/// Who started the reading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Starter {
    Person,
    Order,
}

impl Starter {
    fn name(self) -> &'static str {
        match self {
            Starter::Person => "person",
            Starter::Order => "order",
        }
    }
}

pub struct Args {
    pub city: PathBuf,
    pub minutes: u64,
    pub quiet: bool,
    pub by: Starter,
}

/// What is timed, in the order a round takes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Probe {
    GcVersion,
    GcBdShow,
    BdShow,
    GcEventsSeq,
    GcEventsSince,
    CapacityCard,
    HookPair,
}

impl Probe {
    /// The five cheap calls, then the two taken every third round.
    pub const CHEAP: [Probe; 5] = [
        Probe::GcVersion,
        Probe::GcBdShow,
        Probe::BdShow,
        Probe::GcEventsSeq,
        Probe::GcEventsSince,
    ];
    pub const EVERY_THIRD: [Probe; 2] = [Probe::CapacityCard, Probe::HookPair];

    /// The measure's name in the result and in the figures.
    pub fn name(self) -> &'static str {
        match self {
            Probe::GcVersion => "gc_version",
            Probe::GcBdShow => "gc_bd_show",
            Probe::BdShow => "bd_show",
            Probe::GcEventsSeq => "gc_events_seq",
            Probe::GcEventsSince => "gc_events_since",
            Probe::CapacityCard => "capacity_card",
            Probe::HookPair => "hook_pair",
        }
    }
}

/// How a timed call came out.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Timed {
    /// Wall seconds, from the start of the call to its answer.
    pub seconds: f64,
    /// Whether it answered (exit 0); a call that did not is not sampled.
    pub answered: bool,
    /// Hook timeouts the call saw.
    pub timeouts: u64,
}

/// The clock and the calls of a reading.
pub trait World {
    /// Whether a stop request should end the schedule and retain its samples.
    fn stopped(&self) -> bool {
        false
    }
    /// Seconds since the run began.
    fn elapsed(&mut self) -> f64;
    /// Wait until `seconds` into the run.
    fn wait_until(&mut self, seconds: f64);
    /// Make the call and time it.
    fn time(&mut self, probe: Probe) -> Timed;
}

/// What the schedule took.
pub struct Run {
    pub stopped: bool,
    pub samples: BTreeMap<Probe, Vec<f64>>,
    pub failed: BTreeMap<Probe, u64>,
    /// Measures held back by the active-time share during the run.
    pub capped: BTreeSet<Probe>,
    pub timeouts: u64,
    /// Seconds the reading spent in its own calls.
    pub active: f64,
    /// Seconds the run lasted.
    pub elapsed: f64,
}

/// Take the samples: rounds spaced evenly over `minutes`, each call gated by
/// the active-time cap, until every measure has its count after the minimum
/// time, or the ceiling.
pub fn schedule(world: &mut dyn World, sampling: &Sampling, minutes: u64) -> Run {
    let need = |probe: Probe| match probe {
        Probe::CapacityCard => sampling.card_samples,
        Probe::HookPair => sampling.hook_samples,
        _ => sampling.cheap_samples,
    };
    let minimum = minutes as f64 * 60.0;
    let ceiling = sampling.ceiling_minutes.max(minutes) as f64 * 60.0;
    let spacing = minimum / sampling.cheap_samples as f64;
    let mut run = Run {
        stopped: false,
        samples: BTreeMap::new(),
        failed: BTreeMap::new(),
        capped: BTreeSet::new(),
        timeouts: 0,
        active: 0.0,
        elapsed: 0.0,
    };
    let mut last: HashMap<Probe, f64> = HashMap::new();
    let mut spent: HashMap<Probe, f64> = HashMap::new();
    let mut round: u64 = 0;
    loop {
        if world.stopped() {
            break;
        }
        let samples = |run: &Run, probe: Probe| run.samples.get(&probe).map_or(0, Vec::len) as u64;
        let counted = |run: &Run| {
            Probe::CHEAP
                .iter()
                .chain(&Probe::EVERY_THIRD)
                .all(|&probe| samples(run, probe) >= need(probe))
        };
        let start = (round + 1) as f64 * spacing;
        if (world.elapsed() >= minimum && counted(&run)) || start > ceiling {
            break;
        }
        world.wait_until(start);
        if world.stopped() {
            break;
        }
        let mut probes: Vec<Probe> = if round.is_multiple_of(3) {
            Probe::CHEAP
                .iter()
                .chain(&Probe::EVERY_THIRD)
                .copied()
                .collect()
        } else {
            Probe::CHEAP.to_vec()
        };
        // Pass over measures already at their count and take the least active
        // time spent first so cheap or finished measures cannot starve slower ones.
        probes.retain(|&probe| samples(&run, probe) < need(probe));
        probes.sort_by(|a, b| {
            spent
                .get(a)
                .copied()
                .unwrap_or(0.0)
                .total_cmp(&spent.get(b).copied().unwrap_or(0.0))
        });
        for (index, &probe) in probes.iter().enumerate() {
            if world.stopped() {
                break;
            }
            let elapsed = world.elapsed();
            // End the round at the first call that would pass the share so what
            // waits is not overtaken by what is cheap.
            if run.active + last.get(&probe).copied().unwrap_or(0.0)
                > sampling.active_share * elapsed
            {
                run.capped.extend(&probes[index..]);
                break;
            }
            let timed = world.time(probe);
            run.active += timed.seconds;
            *spent.entry(probe).or_default() += timed.seconds;
            last.insert(probe, timed.seconds);
            run.timeouts += timed.timeouts;
            if timed.answered {
                run.samples.entry(probe).or_default().push(timed.seconds);
            } else {
                *run.failed.entry(probe).or_default() += 1;
            }
        }
        round += 1;
    }
    run.elapsed = world.elapsed();
    run.stopped = world.stopped();
    run
}

/// One session of the city's, as the load check reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct SessionRow {
    pub name: String,
    pub kind: Kind,
    pub alive: bool,
    pub claimed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Mayor,
    Liaison,
    Hand,
    Worker,
}

/// The sessions of a city and whether each is alive and holds a claim.
///
/// `sessions` is `bd list --json -t session --include-ephemeral` and `claimed`
/// is `bd list --json --status in_progress` over the city's store and each
/// rig's, as lists of beads; `alive` is the names `tmux
/// list-sessions` gave. A session is the Mayor or the liaison when its alias is
/// that name, or its template's last dot-separated element is; a hand when the
/// template identifies it as a hand; any other open session, other than the
/// benchmark's own, a pool worker. It holds a claim when an in-progress bead's
/// assignee is its bead, its session name or its alias.
pub fn session_rows(sessions: &Value, claimed: &Value, alive: &[String]) -> Vec<SessionRow> {
    let assignees: Vec<&str> = claimed
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|bead| bead.get("assignee")?.as_str())
        .filter(|assignee| !assignee.is_empty())
        .collect();
    let mut rows = Vec::new();
    for bead in sessions.as_array().into_iter().flatten() {
        let text =
            |value: &Value, key: &str| value.get(key).and_then(Value::as_str).map(str::to_string);
        let meta = bead.get("metadata").cloned().unwrap_or(Value::Null);
        if text(bead, "status").as_deref() != Some("open") {
            continue;
        }
        let alias = text(&meta, "alias").unwrap_or_default();
        if alias == session::ALIAS {
            continue;
        }
        let name = text(&meta, "session_name").unwrap_or_else(|| alias.clone());
        let template = text(&meta, "template").unwrap_or_default();
        let last = template.rsplit('.').next().unwrap_or("");
        let is = |what: &str| alias == what || last == what;
        let kind = if is("mayor") {
            Kind::Mayor
        } else if is("liaison") {
            Kind::Liaison
        } else if is("hand") || crate::policy::is_hand_template(&template) {
            Kind::Hand
        } else {
            Kind::Worker
        };
        let id = text(bead, "id").unwrap_or_default();
        let holds = assignees.iter().any(|a| {
            *a == id || (!name.is_empty() && *a == name) || (!alias.is_empty() && *a == alias)
        });
        rows.push(SessionRow {
            alive: alive.contains(&name),
            claimed: holds,
            name,
            kind,
        });
    }
    rows
}

/// Why the load is not the one asked for, or nothing when it is.
pub fn load_problems(rows: &[SessionRow], quiet: bool) -> Vec<String> {
    let alive = |kind: Kind| rows.iter().any(|row| row.kind == kind && row.alive);
    let holding = |kind: Kind| {
        rows.iter()
            .filter(|row| row.kind == kind && row.alive && row.claimed)
            .count()
    };
    let mut problems = Vec::new();
    if !alive(Kind::Mayor) {
        problems.push("the Mayor's session is not alive".to_string());
    }
    if !alive(Kind::Liaison) {
        problems.push("the liaison's session is not alive".to_string());
    }
    let (workers, hands) = (holding(Kind::Worker), holding(Kind::Hand));
    if quiet {
        if workers + hands > 0 {
            problems.push(format!(
                "{workers} worker and {hands} hand sessions hold claimed work, and a quiet run has none"
            ));
        }
    } else {
        if workers == 0 {
            problems.push("no pool worker session holds a claimed bead".to_string());
        }
        if !(2..=3).contains(&hands) {
            problems.push(format!(
                "{hands} hand sessions hold claimed beads, and normal load is two or three"
            ));
        }
    }
    problems
}

/// The stores the city's beads are in: the city's own, then each rig's, read
/// from the city's `.gc/site.toml` and never through `gc`. A rig's path that is
/// relative is the city's.
pub fn stores(city: &Path) -> Vec<PathBuf> {
    let mut stores = vec![city.to_path_buf()];
    let rigs = fs::read_to_string(city.join(".gc/site.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|site| site.get("rig").and_then(toml::Value::as_array).cloned())
        .unwrap_or_default();
    for rig in &rigs {
        if let Some(path) = rig.get("path").and_then(toml::Value::as_str) {
            let path = city.join(path);
            if !stores.contains(&path) {
                stores.push(path);
            }
        }
    }
    stores
}

/// `bd` run in `store` on that store's own beads, as JSON. `BEADS_DIR` names
/// the store, so that one the caller's environment names does not answer for it.
fn list_in(env: &Env, store: &Path, args: &[&str]) -> Result<Value, Stop> {
    let env = super::in_store(env, store);
    let argv: Vec<OsString> = args.iter().map(OsString::from).collect();
    let output = call(&env, store, "bd", &argv, &[])?;
    serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("bd {}: {error}", args[0])))
}

/// Read the sessions from the city's store and tmux.
///
/// The session beads are wisp-plane rows, which `bd list` hides unless it is
/// told to include them. The claimed beads are read from the city's store and
/// from each rig's, since a worker or a hand claims in the store its work is in.
fn read_load(env: &Env, city: &Path, socket: &str) -> Result<Vec<SessionRow>, Stop> {
    let sessions = list_in(
        env,
        city,
        &[
            "list",
            "--json",
            "-t",
            "session",
            "--include-ephemeral",
            "-n",
            "0",
        ],
    )?;
    let mut claimed = Vec::new();
    for store in stores(city) {
        let beads = list_in(
            env,
            &store,
            &["list", "--json", "--status", "in_progress", "-n", "0"],
        )?;
        claimed.extend(beads.as_array().cloned().unwrap_or_default());
    }
    let claimed = Value::Array(claimed);
    let argv: Vec<OsString> = ["-L", socket, "list-sessions", "-F", "#{session_name}"]
        .iter()
        .map(OsString::from)
        .collect();
    let any_status: Vec<i32> = (1..=255).collect();
    let output = call(env, city, "tmux", &argv, &any_status)?;
    let alive: Vec<String> = if output.status == 0 {
        output
            .stdout
            .lines()
            .map(|line| line.trim().to_string())
            .collect()
    } else {
        Vec::new()
    };
    Ok(session_rows(&sessions, &claimed, &alive))
}

/// A lock held for as long as the reading runs.
struct Lock(PathBuf);

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

fn alive(pid: i32) -> bool {
    // kill(2) reads a pid of 0 or below as a group, so a corrupt lock file must
    // not name one.
    if pid <= 0 {
        return false;
    }
    // SAFETY: kill(2) with signal 0 only tests that the process exists.
    let found = unsafe { libc::kill(pid, 0) } == 0;
    found || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Ask the running reading to retain its samples and stop. A missing, stale
/// or invalid lock names no running reading; never signal a process group.
pub fn stop(city: &Path) -> i32 {
    let path = state::city_dir(city).join("benchmark").join("lock");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return 0,
        Err(error) => {
            eprintln!("reading: cannot read {}: {error}", path.display());
            return 1;
        }
    };
    let Some(pid) = text.trim().parse::<i32>().ok().filter(|pid| *pid > 0) else {
        return 0;
    };
    // SAFETY: a positive pid names one process, and SIGTERM is handled by
    // the reading in normal code after the atomic stop flag is set.
    if unsafe { libc::kill(pid, libc::SIGTERM) } == 0 {
        return 0;
    }
    let error = std::io::Error::last_os_error();
    if error.raw_os_error() == Some(libc::ESRCH) {
        return 0;
    }
    eprintln!("reading: cannot stop process {pid}: {error}");
    1
}

/// Whether a reading is running: its lock names a process that is alive. A lock
/// left by a process that is gone, or not yet written, is not a running reading.
pub(crate) fn running(city: &Path) -> bool {
    let path = state::city_dir(city).join("benchmark").join("lock");
    fs::read_to_string(path)
        .ok()
        .and_then(|text| text.trim().parse::<i32>().ok())
        .is_some_and(alive)
}

fn take_lock(city: &Path) -> Result<Lock, Stop> {
    let path = state::city_dir(city).join("benchmark").join("lock");
    let fail = |error: std::io::Error| Stop::Failed(format!("{}: {error}", path.display()));
    fs::create_dir_all(path.parent().expect("a file in a directory")).map_err(fail)?;
    for _ in 0..2 {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                use std::io::Write;
                writeln!(file, "{}", std::process::id()).map_err(fail)?;
                return Ok(Lock(path));
            }
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                let holder = fs::read_to_string(&path)
                    .ok()
                    .and_then(|text| text.trim().parse::<i32>().ok());
                if holder.is_some_and(alive) {
                    return Err(Stop::Refused(format!(
                        "another reading is running (the lock {} is held by process {})",
                        path.display(),
                        holder.unwrap_or(0)
                    )));
                }
                // Left by a process that is gone: take it over.
                fs::remove_file(&path).map_err(fail)?;
            }
            Err(error) => return Err(fail(error)),
        }
    }
    Err(Stop::Refused(
        "the reading's lock could not be taken".into(),
    ))
}

/// `/proc/stat`'s first line as `(steal, total)` jiffies.
fn cpu_times(root: &Path) -> Option<(u64, u64)> {
    let text = fs::read_to_string(root.join("stat")).ok()?;
    let fields: Vec<u64> = text
        .lines()
        .next()?
        .split_whitespace()
        .skip(1)
        .filter_map(|field| field.parse().ok())
        .collect();
    // user nice system idle iowait irq softirq steal; guest time is in user's.
    let total: u64 = fields.iter().take(8).sum();
    Some((*fields.get(7)?, total))
}

fn load_average(root: &Path) -> Vec<f64> {
    fs::read_to_string(root.join("loadavg"))
        .map(|text| {
            text.split_whitespace()
                .take(3)
                .filter_map(|field| field.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

/// The real clock and calls.
pub struct RealWorld {
    env: Env,
    city: PathBuf,
    bead: String,
    root: PathBuf,
    began: Instant,
    steal: (u64, u64),
    stop: Arc<AtomicBool>,
    ledger: Arc<Mutex<Ledger>>,
    poller: Option<thread::JoinHandle<()>>,
}

impl RealWorld {
    pub fn new(env: &Env, city: &Path, bead: &str, panes: HashMap<u32, String>) -> RealWorld {
        let root = env
            .get(OsStr::new(PROC))
            .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
        let began = Instant::now();
        let ledger = Arc::new(Mutex::new(
            Ledger::new(root.clone())
                .with_panes(panes)
                .excluding(std::process::id()),
        ));
        let stop = Arc::new(AtomicBool::new(false));
        let poller = {
            let (ledger, stop) = (Arc::clone(&ledger), Arc::clone(&stop));
            thread::spawn(move || {
                while !stop.load(Ordering::Relaxed) {
                    let at = began.elapsed().as_secs_f64();
                    if let Ok(mut ledger) = ledger.lock() {
                        let _ = ledger.poll(at);
                    }
                    thread::sleep(ledger::POLL);
                }
            })
        };
        RealWorld {
            env: env.clone(),
            city: city.to_path_buf(),
            bead: bead.to_string(),
            root,
            began,
            steal: (0, 0),
            stop,
            ledger,
            poller: Some(poller),
        }
    }

    /// Steal over the sampled windows, as a percentage of CPU time.
    pub fn steal_percent(&self) -> Option<f64> {
        (self.steal.1 > 0).then(|| 100.0 * self.steal.0 as f64 / self.steal.1 as f64)
    }

    /// Stop the poller and give the ledger.
    pub fn finish(&mut self) -> Ledger {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(poller) = self.poller.take() {
            let _ = poller.join();
        }
        let mut guard = self.ledger.lock().expect("the ledger is not poisoned");
        std::mem::replace(
            &mut *guard,
            Ledger::new(self.root.clone()).excluding(std::process::id()),
        )
    }

    fn argv(&self, rest: &[&str]) -> Vec<OsString> {
        let mut argv: Vec<OsString> = vec!["--city".into(), self.city.as_os_str().to_owned()];
        argv.extend(rest.iter().map(OsString::from));
        argv
    }

    fn run_one(&self, program: &str, argv: &[OsString]) -> Timed {
        self.run_one_in(program, argv, &self.env)
    }

    fn run_one_in(&self, program: &str, argv: &[OsString], env: &Env) -> Timed {
        let began = Instant::now();
        let answered = match process::start(OsStr::new(program), argv, &self.city, env) {
            Ok(mut child) => loop {
                match child.finished() {
                    Ok(Some(status)) => break status == 0,
                    Ok(None)
                        if !STOP_REQUESTED.load(Ordering::Relaxed)
                            && began.elapsed() < CALL_BOUND =>
                    {
                        thread::sleep(Duration::from_millis(10));
                    }
                    _ => {
                        child.kill();
                        break false;
                    }
                }
            },
            Err(_) => false,
        };
        Timed {
            seconds: began.elapsed().as_secs_f64(),
            answered,
            timeouts: 0,
        }
    }

    fn hook_pair(&self, id: &str) -> Timed {
        let mut env = self.env.clone();
        for (name, value) in session::variables(id) {
            env.insert(name.into(), value.into());
        }
        let began = Instant::now();
        let mut started = Vec::new();
        for words in [
            ["mail", "check", "--inject"],
            ["nudge", "drain", "--inject"],
        ] {
            let mut argv = self.argv(&[
                "hook",
                "run",
                "--timeout",
                "15s",
                "--timeout-exit-code",
                "0",
                "--",
            ]);
            argv.extend(words.iter().map(OsString::from));
            match process::start(OsStr::new("gc"), &argv, &self.city, &env) {
                Ok(hook) => started.push((hook, None::<i32>)),
                Err(_) => {
                    for (hook, _) in &mut started {
                        hook.kill();
                    }
                    return Timed {
                        seconds: began.elapsed().as_secs_f64(),
                        answered: false,
                        timeouts: 0,
                    };
                }
            }
        }
        // Timed from the first start to the later finish; a hook still running
        // when the wall reaches its own timeout counts as a timeout.
        let mut timeouts = 0;
        while started.iter().any(|(_, status)| status.is_none()) {
            if STOP_REQUESTED.load(Ordering::Relaxed) {
                for (hook, status) in &mut started {
                    if status.is_none() {
                        hook.kill();
                        *status = Some(-1);
                    }
                }
                break;
            }
            if began.elapsed() >= HOOK_BOUND + Duration::from_secs(1) {
                for (hook, status) in &mut started {
                    if status.is_none() {
                        hook.kill();
                        *status = Some(-1);
                        timeouts += 1;
                    }
                }
                break;
            }
            for (hook, status) in &mut started {
                if status.is_none() {
                    *status = hook.finished().ok().flatten();
                }
            }
            thread::sleep(Duration::from_millis(50));
        }
        let seconds = began.elapsed().as_secs_f64();
        let mut answered = true;
        for (hook, status) in started {
            answered &= status == Some(0);
            if hook.stderr().contains("timed out after") {
                timeouts += 1;
            }
        }
        if seconds >= HOOK_BOUND.as_secs_f64() && timeouts == 0 {
            timeouts = 1;
        }
        Timed {
            seconds,
            answered,
            timeouts,
        }
    }
}

impl World for RealWorld {
    fn stopped(&self) -> bool {
        STOP_REQUESTED.load(Ordering::Relaxed)
    }
    fn elapsed(&mut self) -> f64 {
        self.began.elapsed().as_secs_f64()
    }

    fn wait_until(&mut self, seconds: f64) {
        while !self.stopped() {
            let wait = seconds - self.elapsed();
            if wait <= 0.0 {
                break;
            }
            thread::sleep(Duration::from_secs_f64(wait).min(Duration::from_millis(50)));
        }
    }

    fn time(&mut self, probe: Probe) -> Timed {
        let before = cpu_times(&self.root);
        let bead = self.bead.clone();
        let timed = match probe {
            Probe::GcVersion => self.run_one("gc", &self.argv(&["version"])),
            Probe::GcBdShow => self.run_one("gc", &self.argv(&["bd", "show", &bead, "--json"])),
            Probe::BdShow => {
                let argv: Vec<OsString> = ["show", &bead, "--json"]
                    .iter()
                    .map(OsString::from)
                    .collect();
                self.run_one_in("bd", &argv, &super::in_store(&self.env, &self.city))
            }
            Probe::GcEventsSeq => self.run_one("gc", &self.argv(&["events", "--seq"])),
            Probe::GcEventsSince => self.run_one(
                "gc",
                &self.argv(&["events", "--type", "bead.updated", "--since", "2m"]),
            ),
            Probe::CapacityCard => self.run_one("gc", &self.argv(&["weforge-method", "capacity"])),
            Probe::HookPair => {
                let id = self.bead.clone();
                self.hook_pair(&id)
            }
        };
        if let (Some(before), Some(after)) = (before, cpu_times(&self.root)) {
            self.steal.0 += after.0.saturating_sub(before.0);
            self.steal.1 += after.1.saturating_sub(before.1);
        }
        timed
    }
}

/// The quantile of unsorted samples, by the nearest rank.
fn percentile(samples: &[f64], quantile: f64) -> Option<f64> {
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite times"));
    nearest_rank(&sorted, quantile)
}

fn median_of(samples: &[f64]) -> Option<f64> {
    let mut sorted = samples.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).expect("finite times"));
    median(&sorted)
}

fn verdict_word(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Holds => "holds",
        Verdict::Fails => "fails",
    }
}

/// What a finished run is written as, before the figures judge it.
pub struct Outcome {
    pub started: Utc,
    pub context: Context,
    pub quiet: bool,
    pub run: Run,
    pub ledger: LedgerFigures,
    /// The cycles the run spanned, from the trace; why not, when
    /// it could not be read.
    pub ticks: Result<trace::Cycles, String>,
    /// What else the run could not read, to be kept with the ledger's limits.
    pub notes: Vec<String>,
}

/// The result of a run: each measure's count, median and p95, and the verdicts.
///
/// A measure short of its count is recorded with the count it reached and is
/// not judged, and so is one no figure names. A quiet run is not judged: it
/// gives the medians the no-collapse figure compares with. A normal run is
/// judged unless its own active time passed its share of the run.
pub fn assemble(figures: &Figures, outcome: Outcome, quiet_run: Option<&Reading>) -> Reading {
    let Outcome {
        started,
        context,
        quiet,
        run,
        ledger,
        ticks,
        mut notes,
    } = outcome;
    notes.splice(
        0..0,
        ledger::CAVEATS.iter().map(|caveat| caveat.to_string()),
    );
    let mut measures = BTreeMap::new();
    for probe in Probe::CHEAP.iter().chain(&Probe::EVERY_THIRD) {
        let samples = run.samples.get(probe).map(Vec::as_slice).unwrap_or(&[]);
        if !run.stopped
            && let Some(need) = figures.required(probe.name())
            && (samples.len() as u64) < need
        {
            let failed = run.failed.get(probe).copied().unwrap_or(0);
            let reason = match (failed > 0, run.capped.contains(probe)) {
                (true, true) => format!(
                    "{failed} call(s) did not answer; held back by the active time share before the ceiling"
                ),
                (true, false) => format!("{failed} call(s) did not answer"),
                (false, true) => "held back by the active time share before the ceiling".into(),
                (false, false) => "the run ended before the count was reached".into(),
            };
            notes.push(format!(
                "{} reached {} of {need} samples: {reason}",
                probe.name(),
                samples.len()
            ));
        }
        let Some(median) = median_of(samples) else {
            continue;
        };
        measures.insert(
            probe.name().to_string(),
            Measure {
                count: samples.len() as u64,
                median,
                p95: percentile(samples, 0.95),
                timeouts: (*probe == Probe::HookPair).then_some(run.timeouts),
                failed: run.failed.get(probe).copied(),
                verdict: None,
            },
        );
    }
    let mut tick_patrol_median = None;
    let mut tick_patrol_count = 0;
    let mut cycle_mix = BTreeMap::new();
    // All tick triggers enter the figure; patrol and other phases are reported
    // beside it. An unreadable trace or absent tick leaves the tick unjudged.
    match ticks {
        Ok(cycles) => {
            tick_patrol_median = median_of(&cycles.patrol);
            tick_patrol_count = cycles.patrol.len() as u64;
            for (name, phase) in cycles.mix {
                if let Some(median) = median_of(&phase.durations) {
                    cycle_mix.insert(
                        name,
                        CyclePhase {
                            count: phase.count,
                            seconds: phase.seconds,
                            median,
                        },
                    );
                }
            }
            if let Some(median) = median_of(&cycles.tick) {
                measures.insert(
                    "tick".to_string(),
                    Measure {
                        count: cycles.tick.len() as u64,
                        median,
                        p95: percentile(&cycles.tick, 0.95),
                        timeouts: None,
                        failed: None,
                        verdict: None,
                    },
                );
            } else {
                notes.push("the tick was not judged: the trace holds no cycle in the run".into());
            }
        }
        Err(why) => notes.push(format!(
            "the tick was not judged: the trace was not read: {why}"
        )),
    }
    let mut reading = Reading {
        order_failures: BTreeMap::new(),
        wake_order_failures: BTreeMap::new(),
        started: started.to_string(),
        judged: false,
        not_judged_because: None,
        quiet,
        no_collapse: None,
        context,
        measures,
        tick_patrol_median,
        tick_patrol_count,
        cycle_mix,
        figures: BTreeMap::new(),
        ledger,
        notes,
        active_seconds: Some(run.active),
    };
    let over = run.active > figures.sampling.active_share * run.elapsed;
    if run.stopped {
        reading.not_judged_because = Some("stopped".into());
    } else if reading
        .context
        .deploy_side_end
        .as_ref()
        .is_some_and(|end| end != &reading.context.deploy_side)
    {
        reading.not_judged_because = Some("the deploy side changed during the run".into());
    } else if quiet {
        reading.not_judged_because = Some(QUIET_REASON.into());
    } else if over {
        reading.not_judged_because =
            Some("the reading's own active time passed its share of the run".into());
    } else {
        reading.judged = true;
    }
    if reading.judged {
        let names: Vec<String> = reading.measures.keys().cloned().collect();
        for name in names {
            let short = figures
                .required(&name)
                .is_some_and(|need| reading.measures[&name].count < need);
            let verdict = if short {
                None
            } else {
                figures.measure_verdict(&name, &reading)
            };
            reading.measures.get_mut(&name).expect("a measure").verdict =
                Some(verdict.map_or("not judged", verdict_word).to_string());
        }
        // A figure is judged on the samples that reached their count: a measure
        // short of it is left out, as it is from the measures' own verdicts.
        let mut counted = reading.clone();
        counted.measures.retain(|name, measure| {
            figures
                .required(name)
                .is_none_or(|need| measure.count >= need)
        });
        reading.figures = figures
            .judge(&counted)
            .into_iter()
            .map(|judged| {
                (
                    judged.name,
                    FigureResult {
                        verdict: verdict_word(judged.verdict).to_string(),
                        provisional: judged.provisional,
                    },
                )
            })
            .collect();
        reading.no_collapse = Some(match quiet_run {
            Some(quiet) => match figures.collapse(&reading, quiet) {
                Some(verdict) => verdict_word(verdict).to_string(),
                None => "not judged: no measure was taken to its count in both runs".into(),
            },
            None => "not judged: no quiet run on this machine and side".into(),
        });
    }
    reading
}

/// A reading that timed nothing, written as not judged with the reason.
pub fn not_judged(started: Utc, context: Context, quiet: bool, why: String) -> Reading {
    Reading {
        order_failures: BTreeMap::new(),
        wake_order_failures: BTreeMap::new(),
        started: started.to_string(),
        judged: false,
        not_judged_because: Some(why),
        quiet,
        no_collapse: None,
        context,
        measures: BTreeMap::new(),
        tick_patrol_median: None,
        tick_patrol_count: 0,
        cycle_mix: BTreeMap::new(),
        figures: BTreeMap::new(),
        ledger: LedgerFigures::default(),
        notes: Vec::new(),
        active_seconds: None,
    }
}

/// The pack's pin: the revision of the factory a city's link names, else the
/// commit `packs.lock` holds for the city's import of the pack, or `unknown`.
pub(crate) fn pack_pin(city: &Path) -> String {
    // A city of the factory's has no `packs.lock`.
    let factory = city.join("factory");
    if fs::symlink_metadata(&factory).is_ok() {
        return crate::upgrade::release(&factory)
            .ok()
            .and_then(|release| release.get("revision")?.as_str().map(str::to_string))
            .unwrap_or_else(|| "unknown".into());
    }
    let read = |name: &str| {
        fs::read_to_string(city.join(name))
            .ok()
            .and_then(|text| text.parse::<toml::Table>().ok())
    };
    let pin = (|| {
        let source = read("pack.toml")?
            .get("imports")?
            .get("weforge-method")?
            .get("source")?
            .as_str()?
            .to_string();
        read("packs.lock")?
            .get("packs")?
            .get(source.as_str())?
            .get("commit")?
            .as_str()
            .map(str::to_string)
    })();
    pin.unwrap_or_else(|| "unknown".into())
}

/// `gc version`'s first line, which the deploy side is made of.
fn gc_version(env: &Env, city: &Path) -> Result<String, Stop> {
    let argv: Vec<OsString> = ["--city"]
        .iter()
        .map(OsString::from)
        .chain([city.as_os_str().to_owned()])
        .chain([OsString::from("version")])
        .collect();
    let output = call(env, city, "gc", &argv, &[])?;
    Ok(output
        .stdout
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .to_string())
}

/// The deploy side: version, pack pin and the supervisor's own lane.
/// The reading records it, and the trigger asks it, so both make it here.
pub(crate) fn deploy_side(env: &Env, city: &Path, root: &Path) -> Result<String, Stop> {
    Ok(side_of(
        &gc_version(env, city)?,
        &pack_pin(city),
        &lane(env, root),
    ))
}

fn side_of(gc_version: &str, pack_pin: &str, lane: &str) -> String {
    format!("{gc_version} | {pack_pin} | lane={lane}")
}

fn lane(env: &Env, root: &Path) -> String {
    let home = env
        .get(OsStr::new("GC_HOME"))
        .map(|home| home.to_string_lossy());
    let value = ledger::supervisor_in(root, home.as_deref()).and_then(|(pid, _)| {
        ledger::variable_of(
            &root.join(pid.to_string()).join("environ"),
            "GC_BEADS_PROXIED_NATIVE",
        )
        .ok()
    });
    match value {
        Some(Some(value)) if value == "1" => "on",
        Some(_) => "off",
        None => "unknown",
    }
    .into()
}

/// The context a run starts with, including the side it will be judged on.
fn start_context(env: &Env, city: &Path, root: &Path, by: Starter) -> Result<Context, Stop> {
    let gc_version = gc_version(env, city)?;
    let pack_pin = pack_pin(city);
    let lane = lane(env, root);
    let machine = fs::read_to_string(root.join("sys/kernel/hostname"))
        .map(|name| name.trim().to_lowercase())
        .ok()
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| "unknown".into());
    Ok(Context {
        load_average: load_average(root),
        steal_percent: None,
        event_log_bytes: fs::metadata(city.join(".gc/events.jsonl"))
            .ok()
            .map(|m| m.len()),
        deploy_side: side_of(&gc_version, &pack_pin, &lane),
        deploy_side_end: None,
        lane,
        gc_version,
        pack_pin,
        machine,
        patrol_seconds: crate::benchmark::counts::patrol(city)
            .ok()
            .map(|interval| interval.as_secs_f64()),
        started_by: by.name().to_string(),
    })
}

/// Keep the end side where it can be read. Losing that context prevents a
/// verdict, but must not discard measurements already taken, especially on stop.
fn end_context(context: &mut Context, env: &Env, city: &Path, root: &Path) -> Option<String> {
    match deploy_side(env, city, root) {
        Ok(side) => {
            context.deploy_side_end = Some(side);
            None
        }
        Err(Stop::Refused(why) | Stop::Failed(why)) => Some(format!(
            "the deploy side at the end could not be read: {why}"
        )),
    }
}

/// The beads claimed since `since`, from the city's store and each rig's.
fn claims_since(env: &Env, city: &Path, since: Utc) -> Vec<Claim> {
    let mut claims = Vec::new();
    for store in stores(city) {
        let Ok(Value::Array(beads)) = list_in(env, &store, &["list", "--all", "--json", "-n", "0"])
        else {
            continue;
        };
        claims.extend(beads.iter().filter_map(|bead| {
            let at = ledger::instant(bead.get("started_at")?.as_str()?)?;
            let bead = bead.get("id")?.as_str()?.to_string();
            (at >= since.0 as f64).then(|| Claim {
                store: store.clone(),
                bead,
            })
        }));
    }
    claims
}

pub fn run(args: Args, env: &Env) -> i32 {
    match reading(&args, env) {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("reading: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("reading: {message}");
            1
        }
    }
}

fn reading(args: &Args, env: &Env) -> Result<(), Stop> {
    // Every refusal comes before the first call.
    let figures = Figures::from_toml(FIGURES)
        .map_err(|error| Stop::Failed(format!("the figures file does not parse: {error}")))?;
    if args.minutes < figures.sampling.minutes {
        return Err(Stop::Refused(format!(
            "--minutes must be at least {}",
            figures.sampling.minutes
        )));
    }
    let city = real(&std::path::absolute(&args.city).unwrap_or_else(|_| args.city.clone()));
    let _signals = TermHandler::install()?;
    let _lock = take_lock(&city)?;
    let bead = session::check(&city, env)?;
    let root = env
        .get(OsStr::new(PROC))
        .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
    let started = Utc::now(env).map_err(|error| Stop::Failed(error.to_string()))?;
    let mut context = start_context(env, &city, &root, args.by)?;
    let socket = ledger::socket_of(&city);
    let rows = read_load(env, &city, &socket)?;
    let problems = load_problems(&rows, args.quiet);
    let dir = result::directory(&city);
    if !problems.is_empty() {
        let end_error = end_context(&mut context, env, &city, &root);
        let kind = if args.quiet { "quiet" } else { "normal" };
        let why = if STOP_REQUESTED.load(Ordering::Relaxed) {
            "stopped".into()
        } else {
            format!("the load is not {kind}: {}", problems.join("; "))
        };
        let mut reading = not_judged(started, context, args.quiet, why.clone());
        reading.notes.extend(end_error);
        let ended = Utc::now(env).map_err(|e| Stop::Failed(e.to_string()))?;
        record_order_failures(&mut reading, env, started, ended);
        let path = keep(&dir, &reading)?;
        say(&format!("not judged: {why}"));
        say(&format!("result {}", path.display()));
        return Ok(());
    }
    let panes = ledger::read_panes(env, &city, &socket)?;
    let mut world = RealWorld::new(env, &city, &bead, panes);
    let mut run = schedule(&mut world, &figures.sampling, args.minutes);
    let ledger = world.finish();
    context.steal_percent = world.steal_percent();
    let active: Vec<&str> = rows
        .iter()
        .filter(|row| row.alive && row.claimed && matches!(row.kind, Kind::Worker | Kind::Hand))
        .map(|row| row.name.as_str())
        .collect();
    let ended = Utc::now(env).map_err(|error| Stop::Failed(error.to_string()))?;
    let end_error = end_context(&mut context, env, &city, &root);
    let ticks = trace::cycles_between(&city.join(".gc").join(trace::ROOT), started, ended);
    let mut notes = Vec::new();
    let latency = match ledger::claim_latency(env, &claims_since(env, &city, started)) {
        Ok(latency) => {
            if latency.unreadable > 0 {
                notes.push(format!(
                    "{} claim(s) in the run could not be read and are not in the latency",
                    latency.unreadable
                ));
            }
            Some(latency)
        }
        Err(Stop::Refused(why) | Stop::Failed(why)) => {
            notes.push(format!("the claim latency was not read: {why}"));
            None
        }
    };
    let home = env
        .get(OsStr::new("GC_HOME"))
        .map(|home| home.to_string_lossy());
    let bd_rates = ledger.supervisor_bd_per_minute(home.as_deref());
    if bd_rates.is_none() {
        notes.push("the supervisor's bd rates could not be read: a positive ledger span and readable matching supervisor are needed".into());
    }
    let figs = LedgerFigures {
        supervisor_bd_reads_per_minute: bd_rates.map(|rates| rates.reads),
        supervisor_bd_writes_per_minute: bd_rates.map(|rates| rates.writes),
        supervisor_bd_sql_per_minute: bd_rates.map(|rates| rates.sql),
        supervisor_bd_show_query_per_minute: bd_rates.map(|rates| rates.show_query),
        coordination_cpu_cores: Some(ledger.coordination_cpu()),
        wait_share: ledger.wait_share(&active).share,
        claims: latency.as_ref().map(|l| l.count as u64),
        claim_latency_median: latency.as_ref().and_then(|l| l.median),
        claim_latency_p95: latency.as_ref().and_then(|l| l.p95),
        claims_unreadable: latency.as_ref().map(|l| l.unreadable as u64),
    };
    let quiet_run = newest_quiet(&dir, &context);
    run.stopped |= STOP_REQUESTED.load(Ordering::Relaxed);
    let mut reading = assemble(
        &figures,
        Outcome {
            started,
            context,
            quiet: args.quiet,
            run,
            ledger: figs,
            ticks,
            notes,
        },
        quiet_run.as_ref(),
    );
    if let Some(why) = end_error {
        reading.notes.push(why.clone());
        reading.judged = false;
        reading.not_judged_because.get_or_insert(why);
        reading.figures.clear();
        reading.no_collapse = None;
        for measure in reading.measures.values_mut() {
            measure.verdict = None;
        }
    }
    record_order_failures(&mut reading, env, started, ended);
    let path = keep(&dir, &reading)?;
    say(&if reading.judged {
        "judged".to_string()
    } else {
        format!(
            "not judged: {}",
            reading.not_judged_because.as_deref().unwrap_or("")
        )
    });
    say(&format!("result {}", path.display()));
    Ok(())
}

const QUIET_REASON: &str = "the quiet run gives the no-collapse medians";

/// The newest completed quiet run on this machine and deploy side. Interrupted
/// runs retain their samples, but cannot supply another reading's verdict.
fn newest_quiet(dir: &Path, context: &Context) -> Option<Reading> {
    result::read_all(dir).ok()?.into_iter().rfind(|reading| {
        reading.quiet
            && reading.not_judged_because.as_deref() == Some(QUIET_REASON)
            && reading.context.deploy_side_end.as_ref().map_or_else(
                // Older results had neither lane nor end side. New results
                // need their end side: its absence means it could not be read.
                || reading.context.lane.is_empty(),
                |end| end == &reading.context.deploy_side,
            )
            && reading.context.machine == context.machine
            && reading.context.deploy_side == context.deploy_side
            && !reading.measures.is_empty()
    })
}

fn keep(dir: &Path, reading: &Reading) -> Result<PathBuf, Stop> {
    result::write(dir, reading).map_err(|error| {
        Stop::Failed(format!(
            "the result could not be kept in {} (a result is never overwritten): {error}",
            dir.display()
        ))
    })
}

fn record_order_failures(reading: &mut Reading, env: &Env, started: Utc, ended: Utc) {
    match crate::benchmark::journal::read(env, started) {
        Ok(journal) => {
            for (at, name) in journal.order_failures {
                if at < started || at > ended {
                    continue;
                }
                *reading.order_failures.entry(name.clone()).or_default() += 1;
                if matches!(name.as_str(), "wake-crashed" | "wake-closed") {
                    *reading.wake_order_failures.entry(name).or_default() += 1;
                }
            }
        }
        Err(error) => reading
            .notes
            .push(format!("order failures were not read: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet_outcome() -> Outcome {
        let mut context = Reading::from_json(include_str!(
            "../../tests/fixtures/benchmark/r0/reading.json"
        ))
        .unwrap()
        .context;
        context.lane = "off".into();
        context.deploy_side = "gc test | test pin | lane=off".into();
        context.deploy_side_end = Some(context.deploy_side.clone());
        Outcome {
            started: Utc::parse("2026-11-21T10:00:00Z").unwrap(),
            context,
            quiet: true,
            run: Run {
                stopped: false,
                samples: BTreeMap::from([(Probe::GcVersion, vec![0.1; 100])]),
                failed: BTreeMap::new(),
                capped: BTreeSet::new(),
                timeouts: 0,
                active: 10.0,
                elapsed: 3700.0,
            },
            ledger: Default::default(),
            ticks: Err("no trace in this test".into()),
            notes: Vec::new(),
        }
    }

    fn after_quiet(quiet: &Reading) -> Reading {
        let dir = tempfile::tempdir().unwrap();
        result::write(dir.path(), quiet).unwrap();
        let kept = result::read_all(dir.path()).unwrap();
        assert_eq!(kept.as_slice(), std::slice::from_ref(quiet));
        let mut normal = quiet_outcome();
        normal.quiet = false;
        normal.context = quiet.context.clone();
        normal.context.deploy_side_end = Some(normal.context.deploy_side.clone());
        let selected = newest_quiet(dir.path(), &normal.context);
        let figures = Figures::from_toml(FIGURES).unwrap();
        let reading = assemble(&figures, normal, selected.as_ref());
        assert!(reading.judged);
        reading
    }

    fn interrupted_quiet_run(interruption: &str) {
        let figures = Figures::from_toml(FIGURES).unwrap();
        let mut quiet = quiet_outcome();
        match interruption {
            "changed" => quiet.context.deploy_side_end = Some("another side".into()),
            "stopped" => quiet.run.stopped = true,
            "unreadable" => quiet.context.deploy_side_end = None,
            _ => unreachable!(),
        }
        let quiet = assemble(&figures, quiet, None);
        let reading = after_quiet(&quiet);
        assert!(
            reading
                .no_collapse
                .as_deref()
                .unwrap()
                .starts_with("not judged"),
            "{interruption}: {:?}",
            reading.no_collapse
        );
    }

    #[test]
    fn a_side_changed_quiet_run_cannot_supply_a_later_verdict() {
        interrupted_quiet_run("changed");
    }

    #[test]
    fn a_stopped_quiet_run_cannot_supply_a_later_verdict() {
        interrupted_quiet_run("stopped");
    }

    #[test]
    fn a_quiet_run_without_its_end_side_cannot_supply_a_later_verdict() {
        interrupted_quiet_run("unreadable");
    }

    #[test]
    fn a_completed_quiet_run_still_supplies_a_later_verdict() {
        let figures = Figures::from_toml(FIGURES).unwrap();
        let quiet = assemble(&figures, quiet_outcome(), None);
        assert_eq!(after_quiet(&quiet).no_collapse.as_deref(), Some("holds"));
        let mut older = quiet;
        older.context.lane.clear();
        older.context.deploy_side = "old side without a lane".into();
        older.context.deploy_side_end = None;
        assert_eq!(after_quiet(&older).no_collapse.as_deref(), Some("holds"));
    }
}
