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
//! One line on standard output for each count, `<what> <n>`.
//!
//! Exit 0 counted; 1 a command could not run, or no supervisor was running; 2
//! refused, before any call.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::benchmark::ledger::Ledger;
use crate::close::{Env, call, real, say};
use crate::hand::Stop;

/// The variable that points the ledger at another `/proc`, for a test.
const PROC: &str = "WEFORGE_BENCHMARK_PROC";

/// Gas City's patrol interval when the city names none.
const PATROL: Duration = Duration::from_secs(30);

/// The switch that makes `gc` report its config loads when it exits.
const SWITCH: &str = "GC_LOAD_COUNT";

/// The prefix of the line `gc` writes to standard error under the switch.
const LINE: &str = "gc: config loads: ";

/// What the command was asked for.
pub struct Args {
    pub city: PathBuf,
    /// The bead `gc bd show` reads.
    pub bead: String,
    /// Count the bd processes each hook's tree starts.
    pub hook: bool,
    /// Count the supervisor's bd children over this many ticks.
    pub ticks: Option<u32>,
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
fn patrol(city: &Path) -> Result<Duration, Stop> {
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
    if args.bead.trim().is_empty() {
        return Err(Stop::Refused("the bead is blank".into()));
    }
    if args.hook {
        return Err(Stop::Refused(
            "--hook needs the process ledger and the benchmark's session, which are not built yet"
                .into(),
        ));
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
    let mut env = env.clone();
    env.insert(SWITCH.into(), "1".into());
    // A command that exits non-zero has still written its line.
    let any_status: Vec<i32> = (1..=255).collect();
    for (what, rest) in measured(&args.bead) {
        let mut argv: Vec<OsString> = vec!["--city".into(), city.as_os_str().to_owned()];
        argv.extend(rest.iter().map(OsString::from));
        let output = call(&env, &city, "gc", &argv, &any_status)?;
        match load_count(&output.stderr) {
            Some(n) => say(&format!("{what} {n}")),
            None => say(&format!("{what} unknown")),
        }
    }
    if let Some((ticks, span)) = window {
        supervisor_children(&env, ticks, span)?;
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
    if !ledger.saw_supervisor() {
        return Err(Stop::Failed(
            "no supervisor process was running over the ticks: there is nothing to count".into(),
        ));
    }
    let children = ledger.supervisor_bd_children();
    say(&format!("supervisor-bd {children}"));
    say(&format!(
        "supervisor-bd-per-tick {:.1}",
        children as f64 / f64::from(ticks)
    ));
    Ok(())
}
