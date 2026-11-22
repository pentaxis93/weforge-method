//! The watch: it reads the files the city writes, and tells the Mayor when the
//! city's tick or its hooks have slowed, and when they have recovered
//! (Decisions 21 to 23).
//!
//! A breach is a tick p95 over the last hour above 75% of the patrol, any hook
//! timeout since the last run, a trace that cannot be read or holds no cycle
//! record in the hour, or events lost between the last run and the oldest the
//! log keeps. It is an episode: its mail goes to the Mayor at each run while it
//! holds, under one key that gc's dedup suppresses while the mail is open, and
//! its clear goes once, after an hour with no breach, with the count of runs that
//! found it. The watch sends nothing to the operator.
//!
//! The watch makes no `gc` or `bd` call but the send. Its state, the event
//! cursor and the breach it is holding, is `<pack state>/benchmark/watch.json`.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::benchmark::counts::patrol;
use crate::benchmark::ledger::nearest_rank;
use crate::benchmark::trace::{self, HOUR};
use crate::benchmark::trigger;
use crate::clock::Utc;
use crate::events::{self, Cursor};
use crate::outcome::{self, Outcome};
use crate::state;
use crate::wake::{self, Wake};

type Env = HashMap<OsString, OsString>;

/// The key of a breach's mail, the same while the breach holds.
pub const BREACH_KEY: &str = "weforge.benchmark.breach";
/// The type of the event a hook's timeout records (city-performance's
/// Decision 14).
const TIMED_OUT: &str = "hook.timed_out";
/// The share of the patrol interval a tick's p95 may take.
const LINE: f64 = 0.75;
/// The run's budget for the send and its nudge, inside the order's timeout.
const BUDGET: Duration = Duration::from_secs(100);
const LOCK_WAIT: Duration = Duration::from_secs(5);

/// What the run is for.
pub struct Args {
    pub city: PathBuf,
    /// Run as the order does: only where the city's override turns the benchmark
    /// on, and with the reading's trigger after the watch.
    pub order: bool,
}

/// The variable the city's override sets to turn the order on.
pub const SWITCH: &str = "WEFORGE_BENCHMARK";

/// Why a run found a breach.
#[derive(Clone, Debug, PartialEq)]
pub enum Reason {
    /// The last hour's tick p95 and the line, in seconds.
    TickOverLine {
        p95: f64,
        line: f64,
    },
    TraceUnreadable,
    TraceEmpty,
    HookTimeouts(u64),
    EventLogUnreadable,
    EventGap,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reason::TickOverLine { p95, line } => write!(
                f,
                "the tick's p95 over the last hour is {p95:.1} s, over the line of {line:.1} s, \
                 which is {:.0}% of the patrol",
                LINE * 100.0
            ),
            Reason::TraceUnreadable => write!(
                f,
                "the controller's trace cannot be read, so the tick cannot be judged"
            ),
            Reason::TraceEmpty => write!(
                f,
                "the controller's trace holds no cycle record in the last hour"
            ),
            Reason::HookTimeouts(count) => {
                write!(f, "{count} hook timeout(s) since the last run")
            }
            Reason::EventLogUnreadable => write!(
                f,
                "the event log cannot be read, so hook timeouts cannot be counted"
            ),
            Reason::EventGap => write!(
                f,
                "events were lost between the last run and the oldest the log keeps, so hook \
                 timeouts in between cannot be counted"
            ),
        }
    }
}

/// A mail to the Mayor: its dedup key, subject and body.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Mail {
    pub dedup: String,
    pub subject: String,
    pub body: String,
}

/// The mail of a breach that holds, naming every reason this run found.
pub fn breach_mail(reasons: &[Reason]) -> Mail {
    let list: Vec<String> = reasons.iter().map(|reason| format!("- {reason}")).collect();
    Mail {
        dedup: BREACH_KEY.into(),
        subject: "city-performance: the benchmark's watch found a breach".into(),
        body: format!(
            "The benchmark's watch found:\n{}\nIt tells again at each run while the breach holds, \
             and once when an hour has passed with none.",
            list.join("\n")
        ),
    }
}

/// The mail of a breach that has cleared, keyed by when the breach began.
pub fn clear_mail(since: &str, runs: u64) -> Mail {
    Mail {
        dedup: format!("weforge.benchmark.clear.{since}"),
        subject: "city-performance: the benchmark's watch has cleared".into(),
        body: format!(
            "The breach the benchmark's watch told from {since} has cleared, after {runs} runs \
             that found it. An hour has passed with no hook timeout and the tick's p95 at or \
             under the line."
        ),
    }
}

/// What the watch keeps between runs.
#[derive(Default, Deserialize, Serialize)]
struct State {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cursor: Option<Cursor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    holding: Option<Holding>,
}

/// A breach that holds.
#[derive(Deserialize, Serialize)]
struct Holding {
    since: String,
    /// The runs that found the breach, the run that began it among them.
    runs: u64,
    /// The last run that found a breach, which the clear's hour counts from.
    last_bad: String,
    /// The mail not yet sent: the breach's, until a send has gone through.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pending: Option<Mail>,
}

pub fn run(args: Args, env: &Env) -> i32 {
    if args.order
        && env
            .get(OsStr::new(SWITCH))
            .is_none_or(|value| value != "on")
    {
        println!("off: {SWITCH} is not on in this city");
        return match outcome::declare(
            env,
            Outcome::Skipped,
            "the benchmark is off in this city",
            &[],
        ) {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("watch: cannot declare the skipped run: {error}");
                1
            }
        };
    }
    let mut status = match watch(&args, env) {
        Ok(()) => 0,
        Err(message) => {
            eprintln!("watch: {message}");
            1
        }
    };
    // The trigger follows whatever the watch found: a breach it could not tell
    // does not stop a reading that is due.
    if args.order {
        match trigger::run(&args.city, env) {
            Ok(decision) => println!("{decision}"),
            Err(message) => {
                eprintln!("trigger: {message}");
                status = 1;
            }
        }
    }
    status
}

fn watch(args: &Args, env: &Env) -> Result<(), String> {
    let city = &args.city;
    let dir = state::city_dir(city).join("benchmark");
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let Some(_lock) = wake::lock(&dir.join("watch.lock"), LOCK_WAIT)? else {
        println!("busy: another watch holds the state lock");
        return outcome::declare(env, Outcome::Skipped, "another watch was running", &[])
            .map_err(|error| format!("cannot declare the skipped run: {error}"));
    };
    let path = dir.join("watch.json");
    let mut state: State = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let line = patrol(city)
        .map_err(|error| format!("the city's patrol_interval: {error}"))?
        .as_secs_f64()
        * LINE;

    let reasons = reasons(city, now, line, &mut state);
    let breach = !reasons.is_empty();
    if breach {
        let holding = state.holding.get_or_insert_with(|| Holding {
            since: now.to_string(),
            runs: 0,
            last_bad: now.to_string(),
            pending: None,
        });
        holding.runs += 1;
        holding.last_bad = now.to_string();
        holding.pending = Some(breach_mail(&reasons));
        println!(
            "breach: {}",
            reasons
                .iter()
                .map(Reason::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        );
    }

    let wake = Wake {
        city,
        env,
        deadline: Instant::now() + BUDGET,
    };
    let mut failed = None;
    let mut cleared = false;
    if let Some(holding) = state.holding.as_mut() {
        if let Some(mail) = holding.pending.clone() {
            match tell(&wake, &mail) {
                Ok(()) => holding.pending = None,
                Err(error) => failed = Some(error),
            }
        } else if !breach && quiet_for_an_hour(holding, now) {
            match tell(&wake, &clear_mail(&holding.since, holding.runs)) {
                Ok(()) => {
                    println!("clear: held {} runs since {}", holding.runs, holding.since);
                    cleared = true;
                }
                Err(error) => failed = Some(error),
            }
        }
    }
    if cleared {
        state.holding = None;
    }
    // The state is kept whether or not a send went through: a breach not yet
    // told is sent at the next run.
    save(&path, &state)?;
    failed.map_or(Ok(()), |error| {
        Err(format!("cannot tell the Mayor: {error}"))
    })
}

/// What this run found wrong, and the cursor moved on where the log was read.
fn reasons(city: &Path, now: Utc, line: f64, state: &mut State) -> Vec<Reason> {
    let gc = city.join(".gc");
    let mut reasons = Vec::new();
    match trace::cycles(&gc.join(trace::ROOT), now) {
        Err(error) => {
            eprintln!("watch: the trace: {error}");
            reasons.push(Reason::TraceUnreadable);
        }
        Ok(cycles) if cycles.is_empty() => reasons.push(Reason::TraceEmpty),
        Ok(mut cycles) => {
            cycles.sort_by(f64::total_cmp);
            if let Some(p95) = nearest_rank(&cycles, 0.95)
                && p95 > line
            {
                reasons.push(Reason::TickOverLine { p95, line });
            }
        }
    }
    match events::read(&gc, state.cursor.as_ref(), &[TIMED_OUT]) {
        Err(error) => {
            eprintln!("watch: the event log: {error}");
            reasons.push(Reason::EventLogUnreadable);
        }
        Ok(tail) => {
            state.cursor = Some(tail.cursor);
            if !tail.events.is_empty() {
                reasons.push(Reason::HookTimeouts(tail.events.len() as u64));
            }
            if tail.gap {
                reasons.push(Reason::EventGap);
            }
        }
    }
    reasons
}

/// Whether an hour has passed since the last run that found a breach.
fn quiet_for_an_hour(holding: &Holding, now: Utc) -> bool {
    Utc::parse(&holding.last_bad).is_ok_and(|last| now.since(last) >= HOUR as i64)
}

/// Mail the Mayor. A send gc suppressed as a duplicate of an open mail needs
/// nothing more; one gc did not nudge for is nudged.
fn tell(wake: &Wake, mail: &Mail) -> Result<(), String> {
    let sent = wake.send(&mail.dedup, &mail.subject, &mail.body)?;
    if sent["already_done"] == true {
        return Ok(());
    }
    if sent["notified"] != true {
        wake.nudge("the benchmark's watch")?;
    }
    Ok(())
}

fn save(path: &Path, state: &State) -> Result<(), String> {
    let staged = path.with_extension("json.tmp");
    fs::write(
        &staged,
        serde_json::to_vec(state).expect("state serializes"),
    )
    .and_then(|()| fs::rename(&staged, path))
    .map_err(|error| format!("cannot save the watch's state: {error}"))
}
