//! `weforge-benchmark counts`: how many times each measured `gc` command loads
//! the city's config.
//!
//! Each measured command runs once with `GC_LOAD_COUNT=1`, which makes a `gc`
//! built with the carried series write one line to standard error as it
//! exits, `gc: config loads: <n>`. The count is that `<n>`; a command that
//! exited without writing such a line (a `gc` without the switch, or a command
//! that stopped before it could) is `unknown`, never zero. A command that could
//! not be started, or was killed by a signal, stops the run: exit 1.
//!
//! With `--ticks <n>`, the supervisor's `bd` children are counted too, over `n`
//! patrol intervals, by the process ledger (`ledger`): the city's
//! `[daemon] patrol_interval` (30 s when it names none) times `n`. It is for a
//! scratch city whose ticks finish within their patrol, so that `n` intervals
//! are `n` ticks. A `bd` that lived less than one poll of the ledger is missed,
//! so the count is a lower bound; the same method on each side of a bump makes
//! the two comparable.
//!
//! With `--hook`, the hook pair runs once under the benchmark's session
//! (`session`): `gc hook run --timeout 15s --timeout-exit-code 0 -- mail check
//! --inject` and the same with `nudge drain --inject`, started together as a
//! provider starts them, with `GC_SESSION_ID`, `GC_ALIAS` and `GC_SESSION_NAME`
//! set as `session env` prints them. The process ledger watches while they run,
//! and each hook's count is the `bd` processes in its tree by ancestry, a lower
//! bound for the reason above. A hook that wrote "no mail identity resolved"
//! ran under no identity, and its count is a different command's: that stops
//! the run, exit 1. The session must be made (`session create`) and still be
//! the benchmark's, or the run is refused.
//!
//! One line on standard output for each count, `<what> <n>`.
//!
//! Exit 0 counted; 1 a command could not run, or no supervisor was running; 2
//! refused, before any call.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::benchmark::ledger::Ledger;
use crate::benchmark::session;
use crate::close::{Env, call, real, say};
use crate::hand::Stop;
use crate::process;

/// The variable that points the ledger at another `/proc`, for a test.
const PROC: &str = "WEFORGE_BENCHMARK_PROC";

/// Gas City's patrol interval when the city names none.
const PATROL: Duration = Duration::from_secs(30);

/// The switch that makes `gc` report its config loads when it exits.
const SWITCH: &str = "GC_LOAD_COUNT";

/// The prefix of the line `gc` writes to standard error under the switch.
const LINE: &str = "gc: config loads: ";

/// The longest a hook pair is watched: its own timeout, 15 s, and a margin.
const HOOK_LIMIT: Duration = Duration::from_secs(25);

/// What `gc mail check` writes when it finds no session for the identity it ran under.
const NO_IDENTITY: &str = "no mail identity resolved";

/// The two hooks of the pair, as the name each count is printed under and the
/// words they run after `gc hook run`.
const HOOKS: [(&str, [&str; 3]); 2] = [
    ("hook-mail-check-bd", ["mail", "check", "--inject"]),
    ("hook-nudge-drain-bd", ["nudge", "drain", "--inject"]),
];

/// What the command was asked for.
pub struct Args {
    pub city: PathBuf,
    /// The bead `gc bd show` reads.
    pub bead: Option<String>,
    /// Count the bd processes each hook's tree starts.
    pub hook: bool,
    /// Count the supervisor's bd children over this many ticks.
    pub ticks: Option<u32>,
    /// Poll the ledger alone for this many minutes.
    pub minutes: Option<f64>,
}

/// The measured commands, as the name each count is printed under and the
/// arguments after `gc --city <city>`.
fn measured(bead: &str) -> Vec<(&'static str, Vec<String>)> {
    let words = |words: &[&str]| words.iter().map(|word| word.to_string()).collect();
    vec![
        ("bd-show", words(&["bd", "show", bead])),
        ("mail-check", words(&["mail", "check"])),
        ("nudge-drain", words(&["nudge", "drain"])),
        ("events", words(&["events", "--seq"])),
    ]
}

/// A duration as Go writes it: one or more numbers, each with `ms`, `s`, `m` or
/// `h`, such as `60s` or `1m30s`.
fn duration(text: &str) -> Option<Duration> {
    let mut rest = text.trim();
    let mut total = 0.0;
    if rest.is_empty() {
        return None;
    }
    while !rest.is_empty() {
        let digits = rest
            .find(|c: char| !(c.is_ascii_digit() || c == '.'))
            .unwrap_or(rest.len());
        let number: f64 = rest[..digits].parse().ok()?;
        rest = &rest[digits..];
        let (unit, seconds) = [("ms", 0.001), ("s", 1.0), ("m", 60.0), ("h", 3600.0)]
            .into_iter()
            .find(|(unit, _)| rest.starts_with(unit))?;
        total += number * seconds;
        rest = &rest[unit.len()..];
    }
    Duration::try_from_secs_f64(total).ok()
}

/// The city's patrol interval: `[daemon] patrol_interval` in its `city.toml`.
pub(crate) fn patrol(city: &Path) -> Result<Duration, Stop> {
    let named = fs::read_to_string(city.join("city.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|config| {
            config
                .get("daemon")?
                .get("patrol_interval")?
                .as_str()
                .map(str::to_string)
        });
    match named {
        None => Ok(PATROL),
        Some(text) => duration(&text)
            .filter(|interval| !interval.is_zero())
            .ok_or_else(|| {
                Stop::Refused(format!(
                    "the city's patrol_interval is not a duration: {text}"
                ))
            }),
    }
}

/// The count in a command's standard error: the last load line it wrote.
fn load_count(stderr: &str) -> Option<u64> {
    stderr
        .lines()
        .rev()
        .find_map(|line| line.strip_prefix(LINE))
        .and_then(|n| n.trim().parse().ok())
}

pub fn run(args: Args, env: &Env) -> i32 {
    match count(&args, env) {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("counts: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("counts: {message}");
            1
        }
    }
}

fn count(args: &Args, env: &Env) -> Result<(), Stop> {
    // Every refusal comes before the first call.
    if let Some(minutes) = args.minutes {
        if args.hook || args.ticks.is_some() {
            return Err(Stop::Refused(
                "--minutes conflicts with --hook and --ticks".into(),
            ));
        }
        let span = Duration::try_from_secs_f64(minutes * 60.0)
            .ok()
            .filter(|span| !span.is_zero())
            .ok_or_else(|| {
                Stop::Refused("--minutes must be finite and greater than zero".into())
            })?;
        return supervisor_rates(env, span);
    }
    let bead = args.bead.as_deref().unwrap_or_default();
    if bead.trim().is_empty() {
        return Err(Stop::Refused("the bead is blank".into()));
    }
    if args.ticks == Some(0) {
        return Err(Stop::Refused("--ticks must be at least 1".into()));
    }
    // `gc` runs in the city, so a relative path would be resolved from inside it.
    let city = real(&std::path::absolute(&args.city).unwrap_or_else(|_| args.city.clone()));
    let window = match args.ticks {
        Some(ticks) => Some((ticks, patrol(&city)? * ticks)),
        None => None,
    };
    // The benchmark's session is the hooks' identity: it must be made and still
    // its own, which refuses before the first `gc` call.
    let session = if args.hook {
        Some(session::check(&city, env)?)
    } else {
        None
    };
    let base = env.clone();
    let mut env = env.clone();
    env.insert(SWITCH.into(), "1".into());
    // A command that exits non-zero has still written its line.
    let any_status: Vec<i32> = (1..=255).collect();
    for (what, rest) in measured(bead) {
        let mut argv: Vec<OsString> = vec!["--city".into(), city.as_os_str().to_owned()];
        argv.extend(rest.iter().map(OsString::from));
        let output = call(&env, &city, "gc", &argv, &any_status)?;
        match load_count(&output.stderr) {
            Some(n) => say(&format!("{what} {n}")),
            None => say(&format!("{what} unknown")),
        }
    }
    if let Some(id) = session {
        hook_pair(&base, &city, &id)?;
    }
    if let Some((ticks, span)) = window {
        supervisor_children(&env, ticks, span)?;
    }
    Ok(())
}

/// Run the hook pair under the session `id`, and say how many `bd` each hook's
/// tree started.
fn hook_pair(env: &Env, city: &Path, id: &str) -> Result<(), Stop> {
    let mut env = env.clone();
    for (name, value) in session::variables(id) {
        env.insert(name.into(), value.into());
    }
    let root = env
        .get(OsStr::new(PROC))
        .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
    let mut started = Vec::new();
    for (what, words) in HOOKS {
        let mut argv: Vec<OsString> = ["--city"].iter().map(OsString::from).collect();
        argv.push(city.as_os_str().to_owned());
        argv.extend(
            [
                "hook",
                "run",
                "--timeout",
                "15s",
                "--timeout-exit-code",
                "0",
                "--",
            ]
            .iter()
            .chain(words.iter())
            .map(OsString::from),
        );
        match process::start(OsStr::new("gc"), &argv, city, &env) {
            Ok(hook) => started.push((what, hook, None::<i32>)),
            Err(error) => {
                for (_, hook, _) in &mut started {
                    hook.kill();
                }
                return Err(Stop::Failed(error.to_string()));
            }
        }
    }
    let mut ledger = Ledger::new(root);
    let finished = ledger.run_while(HOOK_LIMIT, || {
        for (_, hook, status) in &mut started {
            if status.is_none() {
                *status = hook.finished()?;
            }
        }
        Ok(started.iter().any(|(_, _, status)| status.is_none()))
    });
    // Stop every hook still running before any result is read, so that an
    // early return below leaves none behind.
    for (_, hook, status) in &mut started {
        if status.is_none() {
            hook.kill();
        }
    }
    let mut counts = Vec::new();
    for (what, hook, _) in started {
        let pid = hook.id();
        let stderr = hook.stderr();
        if stderr.contains(NO_IDENTITY) {
            return Err(Stop::Failed(format!(
                "{what}: the hook ran under no identity (it wrote \"{NO_IDENTITY}\"), so its count is not the hook's"
            )));
        }
        counts.push((what, ledger.bd_in_tree(pid)));
    }
    if !finished
        .map_err(|error| Stop::Failed(format!("the process table could not be read: {error}")))?
    {
        return Err(Stop::Failed(format!(
            "the hook pair had not finished in {} s: its counts are not read",
            HOOK_LIMIT.as_secs()
        )));
    }
    for (what, n) in counts {
        say(&format!("{what} {n}"));
    }
    Ok(())
}

/// Watch the supervisor's `bd` children for `span`, and say how many started.
fn supervisor_children(env: &Env, ticks: u32, span: Duration) -> Result<(), Stop> {
    let root = env
        .get(OsStr::new(PROC))
        .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
    let mut ledger = Ledger::new(root);
    ledger
        .run_for(span)
        .map_err(|error| Stop::Failed(format!("the process table could not be read: {error}")))?;
    // The host may run another city's supervisor beside this one's, the live
    // one among them; only the one that runs in this `GC_HOME` is counted.
    let home = env
        .get(OsStr::new("GC_HOME"))
        .map(|home| home.to_string_lossy());
    let home = home.as_deref();
    if ledger.saw_supervisor_of_unknown_home() {
        return Err(Stop::Refused(
            "a supervisor's environment could not be read, so this city's cannot be told from another's: nothing is counted"
                .into(),
        ));
    }
    if !ledger.saw_supervisor(home) {
        return Err(Stop::Failed(
            "no supervisor process of this GC_HOME was running over the ticks: there is nothing to count"
                .into(),
        ));
    }
    let children = ledger.supervisor_bd_children(home);
    say(&format!("supervisor-bd {children}"));
    say(&format!(
        "supervisor-bd-per-tick {:.1}",
        children as f64 / f64::from(ticks)
    ));
    Ok(())
}

/// Passive sampling shares the ledger's attribution and elapsed-span rates with readings.
fn supervisor_rates(env: &Env, span: Duration) -> Result<(), Stop> {
    let root = env
        .get(OsStr::new(PROC))
        .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
    let mut ledger = Ledger::new(root);
    ledger
        .run_for(span)
        .map_err(|error| Stop::Failed(format!("the process table could not be read: {error}")))?;
    let home = env
        .get(OsStr::new("GC_HOME"))
        .map(|home| home.to_string_lossy());
    if ledger.saw_supervisor_of_unknown_home() {
        return Err(Stop::Refused(
            "a supervisor's environment could not be read, so this city's cannot be told from another's: nothing is counted".into(),
        ));
    }
    let rates = ledger.supervisor_bd_per_minute(home.as_deref()).ok_or_else(|| Stop::Failed(
        "no supervisor process of this GC_HOME was running over the span: there is nothing to count".into(),
    ))?;
    for (kind, rate) in [
        ("reads", rates.reads),
        ("writes", rates.writes),
        ("sql", rates.sql),
        ("show-query", rates.show_query),
    ] {
        say(&format!("supervisor-bd-{kind}-per-minute {rate:.1}"));
    }
    Ok(())
}
