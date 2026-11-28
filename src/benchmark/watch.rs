//! The watch reports performance breaches and independently tracks the move's
//! stop rules. Performance mail repeats under one key until an hour of quiet;
//! each stop mails once on entry and once on clear under its own episode key.
//! It reads trace, events, journal, metrics spool and one minute of /proc. Its
//! only gc calls send or nudge mail. Locked state retains cursors, histories,
//! planned restart windows and unsent notifications across runs.

use std::collections::{BTreeMap, BTreeSet, HashMap};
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
use crate::benchmark::{figures::Figures, journal, ledger::Ledger};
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
    #[serde(default)]
    exits: Vec<journal::Exit>,
    #[serde(default)]
    fallbacks: Vec<String>,
    #[serde(default)]
    planned: Vec<Window>,
    #[serde(default)]
    stops: BTreeMap<String, Holding>,
    #[serde(default)]
    journal_since: Option<String>,
    #[serde(default)]
    last_run: Option<String>,
    #[serde(default)]
    reports: BTreeMap<String, Mail>,
    #[serde(default)]
    reported: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cursor: Option<Cursor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    holding: Option<Holding>,
}

#[derive(Deserialize, Serialize)]
struct Window {
    from: String,
    to: String,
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
    let figures = Figures::from_toml(include_str!("../../assets/benchmark/figures.toml"))
        .map_err(|error| format!("the figures file does not parse: {error}"))?;
    let dir = state::city_dir(city).join("benchmark");
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    let Some(_lock) = wake::lock(&dir.join("watch.lock"), LOCK_WAIT)? else {
        println!("busy: another watch holds the state lock");
        return outcome::declare(env, Outcome::Skipped, "another watch was running", &[])
            .map_err(|error| format!("cannot declare the skipped run: {error}"));
    };
    let path = dir.join("watch.json");
    let mut state: State = match fs::read(&path) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes).map_err(|e| format!("cannot read watch state: {e}"))?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => State::default(),
        Err(error) => return Err(format!("cannot read watch state: {error}")),
    };
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let interval = patrol(city).map_err(|error| format!("the city's patrol_interval: {error}"))?;
    let line = interval.as_secs_f64() * LINE;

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

    let deadline = Instant::now() + BUDGET;
    let (rules, unknown_rules) = stop_rules(
        city,
        env,
        now,
        interval,
        figures.lane_bd_reads_per_minute,
        &mut state,
    );
    for (rule, reason) in &rules {
        let holding = state.stops.entry(rule.clone()).or_insert_with(|| Holding {
            since: now.to_string(),
            runs: 0,
            last_bad: now.to_string(),
            pending: None,
        });
        if holding
            .pending
            .as_ref()
            .is_some_and(|mail| mail.dedup.ends_with(".clear"))
        {
            holding.pending = None;
        }
        holding.runs += 1;
        holding.last_bad = now.to_string();
        // A stop mails once on entry, unlike the performance reminder.
        if holding.runs == 1 {
            holding.pending = Some(stop_mail(rule, &holding.since, reason, false));
        }
        println!("stop: {rule}: {reason}");
    }
    let wake = Wake {
        city,
        env,
        deadline,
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
    let mut cleared_rules = Vec::new();
    for (rule, holding) in &mut state.stops {
        // Missing observations cannot create or deliver a recovery notice.
        let unknown = unknown_rules.contains(rule.as_str());
        if !rules.contains_key(rule) && !unknown && holding.pending.is_none() {
            holding.pending = Some(stop_mail(
                rule,
                &holding.since,
                "the rule no longer holds",
                true,
            ));
        }
        if let Some(mail) = &holding.pending {
            if unknown && mail.dedup.ends_with(".clear") {
                continue;
            }
            match tell(&wake, mail) {
                Ok(()) => {
                    if mail.dedup.ends_with(".clear") {
                        cleared_rules.push(rule.clone());
                    }
                    holding.pending = None;
                }
                Err(error) => failed = Some(error),
            }
        }
    }
    for rule in cleared_rules {
        state.stops.remove(&rule);
    }
    let mut reported = Vec::new();
    for (key, mail) in &state.reports {
        match tell(&wake, mail) {
            Ok(()) => reported.push(key.clone()),
            Err(error) => failed = Some(error),
        }
    }
    for key in reported {
        state.reports.remove(&key);
        state.reported.push(key);
    }
    state.last_run = Some(now.to_string());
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
    let sent = wake.send("mayor", &mail.dedup, &mail.subject, &mail.body)?;
    if sent["already_done"] == true {
        return Ok(());
    }
    if sent["notified"] != true {
        wake.nudge("mayor", "the benchmark's watch")?;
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

/// Each stop's key belongs to one rule and one episode. Clear uses another key
/// so the open stop mail cannot suppress its recovery.
pub fn stop_mail(rule: &str, since: &str, reason: &str, clear: bool) -> Mail {
    Mail {
        dedup: format!(
            "weforge.benchmark.stop.{rule}.{since}{}",
            if clear { ".clear" } else { "" }
        ),
        subject: format!(
            "city-performance: {rule} {}",
            if clear { "cleared" } else { "stop rule" }
        ),
        body: reason.into(),
    }
}

/// A missing rate or unset line supplies no judgment. A measured excess or
/// more than ten logged fallbacks is enough to stop, independently.
pub fn lane_fallback_reason(count: usize, reads: Option<f64>, line: Option<f64>) -> Option<String> {
    let rate = reads.zip(line).filter(|(r, l)| r > l);
    (count > 10 || rate.is_some()).then(|| {
        let mut reason = format!("{count} lane fallback lines in the last hour");
        if let Some((reads, line)) = rate {
            reason.push_str(&format!(
                "; supervisor bd reads {reads:.1} per minute exceed {line:.1}"
            ));
        }
        reason
    })
}

fn stop_rules(
    city: &Path,
    env: &Env,
    now: Utc,
    interval: Duration,
    line: Option<f64>,
    state: &mut State,
) -> (BTreeMap<String, String>, BTreeSet<&'static str>) {
    const WEEK: u64 = 7 * 86_400;
    let mut rules = BTreeMap::new();
    let mut unknown = BTreeSet::new();
    let since = state
        .journal_since
        .as_deref()
        .and_then(|s| Utc::parse(s).ok())
        .unwrap_or(Utc(now.0.saturating_sub(WEEK)));
    match journal::read(env, since) {
        Err(error) => {
            rules.insert("journal-unreadable".into(), error);
            unknown.extend(["supervisor-exits", "lane-fallbacks"]);
        }
        Ok(journal) => {
            // --since is inclusive. Merge multiplicities rather than dropping
            // equal timestamps: several fallbacks can be logged in one second.
            let mut seen: Vec<journal::Exit> = Vec::new();
            for exit in journal.exits.into_iter().filter(|e| e.at <= now) {
                seen.push(exit.clone());
                // The fatal annotation can be absent on a boundary reread.
                // Match each occurrence by the exit itself and keep its text.
                let incoming = seen
                    .iter()
                    .filter(|e| e.at == exit.at && e.status == exit.status)
                    .count();
                match state
                    .exits
                    .iter_mut()
                    .filter(|e| e.at == exit.at && e.status == exit.status)
                    .nth(incoming - 1)
                {
                    Some(kept) if kept.fatal.is_none() => kept.fatal = exit.fatal,
                    Some(_) => {}
                    None => state.exits.push(exit),
                }
            }
            let mut seen = BTreeMap::new();
            for at in journal.fallbacks.into_iter().filter(|at| *at <= now) {
                let key = at.to_string();
                let incoming = seen.entry(key.clone()).or_insert(0usize);
                *incoming += 1;
                if *incoming > state.fallbacks.iter().filter(|at| **at == key).count() {
                    state.fallbacks.push(key);
                }
            }
            state.journal_since = Some(journal.incomplete_since.unwrap_or(now).to_string());
        }
    }
    state.exits.retain(|e| {
        e.at.0 >= now.0.saturating_sub(WEEK)
            && !state.planned.iter().any(|w| {
                Utc::parse(&w.from)
                    .ok()
                    .zip(Utc::parse(&w.to).ok())
                    .is_some_and(|(from, to)| e.at >= from && e.at <= to)
            })
    });
    state
        .fallbacks
        .retain(|s| Utc::parse(s).is_ok_and(|at| at.0 >= now.0.saturating_sub(HOUR)));
    state
        .planned
        .retain(|w| Utc::parse(&w.to).is_ok_and(|to| to.0 >= now.0.saturating_sub(WEEK)));
    let day = state
        .exits
        .iter()
        .filter(|e| e.at.0 >= now.0.saturating_sub(86_400))
        .count();
    let heap = state.exits.iter().any(|e| {
        e.fatal
            .as_deref()
            .is_some_and(|s| s.contains("found pointer to free object"))
    });
    let reason = format!(
        "{day} supervisor exits in 24 hours, {} in seven days{}",
        state.exits.len(),
        if heap { "; heap fault #9156" } else { "" }
    );
    if day >= 2 || state.exits.len() >= 3 {
        rules.insert("supervisor-exits".into(), reason);
    } else {
        for exit in &state.exits {
            let key = format!(
                "weforge.benchmark.report.supervisor-exits.{}.{}",
                exit.at, exit.status
            );
            if !state.reported.contains(&key) && !state.reports.contains_key(&key) {
                println!("report: supervisor-exits: {reason}");
                state.reports.insert(
                    key.clone(),
                    Mail {
                        dedup: key,
                        subject: "city-performance: supervisor exit report".into(),
                        body: format!(
                            "{reason}; exit at {} with status {}{}",
                            exit.at,
                            exit.status,
                            exit.fatal
                                .as_deref()
                                .map_or(String::new(), |text| format!("; {text}"))
                        ),
                    },
                );
            }
        }
    }
    match trace::cycles_between(
        &city.join(".gc").join(trace::ROOT),
        Utc(now.0.saturating_sub(interval.as_secs().saturating_mul(3))),
        now,
    ) {
        Ok(cycles) if cycles.tick.is_empty() => {
            rules.insert(
                "tick-stalled".into(),
                "no tick cycle in three patrol intervals".into(),
            );
        }
        Err(_) => {
            unknown.insert("tick-stalled");
        }
        _ => {}
    }
    // Production observes one minute even before the Mayor sets a line. Tests
    // pair a recorded /proc tree with an explicit short sampling window.
    let sample = env
        .get(OsStr::new("WEFORGE_BENCHMARK_WATCH_SAMPLE_SECONDS"))
        .filter(|_| env.contains_key(OsStr::new("WEFORGE_BENCHMARK_PROC")))
        .and_then(|s| s.to_str())
        .and_then(|s| s.parse::<f64>().ok())
        .and_then(|s| Duration::try_from_secs_f64(s).ok())
        .filter(|s| !s.is_zero())
        .unwrap_or(Duration::from_secs(60));
    let reads = {
        let root = env
            .get(OsStr::new("WEFORGE_BENCHMARK_PROC"))
            .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
        let mut ledger = Ledger::new(root);
        match ledger.run_for(sample) {
            Ok(()) => {
                let home = env.get(OsStr::new("GC_HOME")).map(|s| s.to_string_lossy());
                ledger
                    .supervisor_bd_per_minute(home.as_deref())
                    .map(|r| r.reads)
            }
            Err(error) => {
                eprintln!("watch: cannot sample bd reads: {error}");
                None
            }
        }
    };
    if let Some(reason) = lane_fallback_reason(state.fallbacks.len(), reads, line) {
        rules.insert("lane-fallbacks".into(), reason);
    }
    if line.is_none() {
        println!("not judged: lane bd reads line is unset");
    } else if reads.is_none() {
        println!("not judged: supervisor bd reads unavailable");
    }
    if let Some(home) = env.get(OsStr::new("HOME")) {
        let from = state
            .last_run
            .as_deref()
            .and_then(|s| Utc::parse(s).ok())
            .unwrap_or(since);
        for name in ["queue", "inflight"] {
            let dir = Path::new(home).join(".gc/product-usage").join(name);
            match fs::read_dir(&dir) {
                Ok(entries) => {
                    for entry in entries.flatten() {
                        if let Ok(meta) = entry.metadata()
                            && meta.is_file()
                            && let Ok(modified) = meta.modified()
                            && let Ok(elapsed) = modified.duration_since(std::time::UNIX_EPOCH)
                            && elapsed.as_secs() >= from.0
                        {
                            rules.insert(
                                "metrics-spooled".into(),
                                format!("a metrics file was modified in {name} since the last run"),
                            );
                        }
                    }
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    rules.insert(
                        "metrics-spooled".into(),
                        format!("the metrics spool cannot be read: {error}"),
                    );
                }
            }
        }
    }
    if line.is_some() && reads.is_none() {
        unknown.insert("lane-fallbacks");
    }
    (rules, unknown)
}

/// Register the Mayor's planned interval under the same lock as observations.
/// Registration makes no observation and starts no reading.
pub fn planned_restart(city: &Path, env: &Env, minutes: u64) -> Result<(), String> {
    if minutes == 0 {
        return Err("--planned-restart must be greater than zero".into());
    }
    let now = Utc::now(env).map_err(|e| e.to_string())?;
    let seconds = minutes
        .checked_mul(60)
        .ok_or("planned restart window is too long")?;
    let dir = state::city_dir(city).join("benchmark");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let _lock = wake::lock(&dir.join("watch.lock"), LOCK_WAIT)?
        .ok_or("another watch holds the state lock")?;
    let path = dir.join("watch.json");
    let mut state: State = match fs::read(&path) {
        Ok(bytes) => {
            serde_json::from_slice(&bytes).map_err(|e| format!("cannot read watch state: {e}"))?
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => State::default(),
        Err(e) => return Err(e.to_string()),
    };
    state.planned.push(Window {
        from: now.to_string(),
        to: now.plus(seconds).to_string(),
    });
    save(&path, &state)
}
