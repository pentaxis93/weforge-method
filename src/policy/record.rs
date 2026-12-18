//! Policy events and the Mayor's durable, single-agent moves.

use std::collections::{BTreeMap, HashSet};
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::capacity::Env;
use crate::capacity::readings::{
    Busy, RETENTION_SECONDS, append_lines, load_lines, locked, locked_within, replace_lines, utc,
};
use crate::clock::Utc;

use super::program;
use super::resolve::{Move, Resolved};

/// The allowance a launcher records before handing control to a harness.
pub(crate) fn run_line(
    env: &Env,
    now: Utc,
    resolved: &Resolved,
    moved: Option<Move>,
) -> io::Result<Value> {
    let text = |key| env.get(std::ffi::OsStr::new(key)).and_then(|v| v.to_str());
    let mut line = json!({
        "at": now.to_string(), "door": "run",
        "session": text("GC_SESSION_ID"),
        "alias": text("GC_ALIAS"),
        "template": text("GC_TEMPLATE"),
        "work_dir": std::env::current_dir()?,
        "kind": resolved.kind, "tier": super::tier_name(resolved.tier),
        "provider": resolved.provider, "model": resolved.model, "effort": resolved.effort,
    });
    if let Some(moved) = moved {
        line["moved"] = json!(moved);
    }
    Ok(line)
}

/// A made move keeps its identity across later used or lapsed events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingMove {
    pub id: u64,
    #[serde(with = "utc")]
    pub at: Utc,
    pub kind: String,
    pub direction: Move,
    pub reason: String,
    pub provider: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "lowercase")]
pub enum MoveEvent {
    Made {
        #[serde(flatten)]
        moved: PendingMove,
    },
    Used {
        #[serde(with = "utc")]
        at: Utc,
        id: u64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        call: Option<String>,
    },
    Lapsed {
        #[serde(with = "utc")]
        at: Utc,
        id: u64,
    },
}

impl MoveEvent {
    fn id(&self) -> u64 {
        match self {
            Self::Made { moved } => moved.id,
            Self::Used { id, .. } | Self::Lapsed { id, .. } => *id,
        }
    }
}

/// A missing policy log is empty; malformed JSON lines are skipped.
pub fn read(dir: &Path) -> io::Result<Vec<Value>> {
    load_lines(&dir.join("policy.jsonl"))
}

fn event_time(event: &Value) -> Option<Utc> {
    Utc::parse(event.get("at")?.as_str()?).ok()
}

/// Append policy events and retain the same 56 days as capacity readings.
/// The newest `applied` line older than that is kept as well: it is what the
/// policy stood as for every session that started after it and before the
/// next, and the audit holds a session to nothing else. Without it a policy
/// applied once and left alone would be pruned out of the audit's reach.
pub fn append(dir: &Path, events: &[Value], now: Utc) -> io::Result<()> {
    append_with(dir, events, now, None, true)
}

/// How long a write made under the moves lock waits for the policy log.
const HELD_WAIT: Duration = Duration::from_millis(100);

/// How long a caller with no bound of its own lets [`take_if`] go on trying
/// while the policy log is busy.
pub(crate) const BUSY_WAIT: Duration = Duration::from_secs(30);

/// [`append`] for an action of [`take_if`], which holds the moves lock. It
/// waits for the policy log only briefly, so that no hook's record holds the
/// moves lock, and with it every Mayor's decision; a log still busy is a
/// [`Busy`] error, on which `take_if` tries again and on no other. It appends
/// the lines alone, and leaves the log's pruning, which reads and rewrites it
/// whole, to the next [`append`].
/// It waits no later than `until`, the bound its [`take_if`] was given.
pub(crate) fn append_held(
    dir: &Path,
    events: &[Value],
    now: Utc,
    until: Instant,
) -> io::Result<()> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(Busy::error(&dir.join("policy.jsonl.lock")));
    }
    append_with(dir, events, now, Some(HELD_WAIT.min(left)), false)
}

fn append_with(
    dir: &Path,
    events: &[Value],
    now: Utc,
    wait: Option<Duration>,
    prune: bool,
) -> io::Result<()> {
    if events.iter().any(|event| {
        event_time(event).is_none() || event.get("door").and_then(Value::as_str).is_none()
    }) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "policy records need at and door",
        ));
    }
    let write = |path: &Path| {
        append_lines(path, events)?;
        if !prune {
            return Ok(());
        }
        let cutoff = Utc(now.0.saturating_sub(RETENTION_SECONDS));
        let all: Vec<Value> = load_lines(path)?;
        let old_applied = || {
            all.iter()
                .filter(|event| event.get("door").and_then(Value::as_str) == Some("applied"))
                .filter(|event| event_time(event).is_some_and(|at| at < cutoff))
        };
        // The newest older `applied` line, which later sessions are held to,
        // and the newest older one that wrote a fragment where its window
        // reaches past the cutoff, which a line that wrote none cannot carry
        // on.
        let baseline = old_applied().filter_map(event_time).max();
        let wrote = old_applied()
            .filter(|event| event.get("written").is_some())
            .filter_map(|event| Some((event_time(event)?, event)))
            .max_by_key(|&(at, _)| at)
            .filter(|(_, event)| event.get("loaded").and_then(Value::as_bool) == Some(false))
            .map(|(at, _)| at)
            .filter(|&wrote| {
                // Kept unless a later line that pruning drops closed its
                // window: one that wrote a fragment, or that a reload
                // loaded. A later line that stays closes it in the audit.
                !all.iter()
                    .filter(|event| event.get("door").and_then(Value::as_str) == Some("applied"))
                    .filter(|event| event_time(event).is_some_and(|at| at > wrote && at < cutoff))
                    .any(|event| {
                        event.get("written").is_some()
                            || event.get("loaded").and_then(Value::as_bool) != Some(false)
                    })
            });
        let kept: Vec<Value> = all
            .iter()
            .filter(|event| {
                event_time(event).is_some_and(|at| {
                    at >= cutoff
                        || ((Some(at) == baseline || Some(at) == wrote)
                            && event.get("door").and_then(Value::as_str) == Some("applied"))
                })
            })
            .cloned()
            .collect();
        replace_lines(path, &kept)
    };
    match wait {
        Some(wait) => locked_within(dir, "policy.jsonl", wait, write),
        None => locked(dir, "policy.jsonl", write),
    }
}

/// Record what the fragment just written gives each agent: an `applied` line
/// of the resolver's file, which the audit holds each later session to.
/// `now` is when the reload that brings it into force was answered, or
/// given up where `loaded` is false; `written` is when the fragment was
/// written, where its text changed, and the audit holds no session that
/// started between the two, or after a write no reload loaded, to either
/// policy. `agents` is what `fragment::applied` returns, and `starts` what
/// `fragment::starts` does: each provider's research floor and launch
/// default, which the line holds as `floors` and `launch`.
pub fn applied(
    dir: &Path,
    agents: Vec<Value>,
    starts: Value,
    written: Option<Utc>,
    loaded: bool,
    now: Utc,
) -> io::Result<()> {
    let mut line = serde_json::json!({
        "at": now.to_string(), "door": "applied", "agents": agents, "loaded": loaded,
    });
    for key in ["floors", "launch"] {
        if let Some(value) = starts.get(key) {
            line[key] = value.clone();
        }
    }
    if let Some(written) = written {
        line["written"] = written.to_string().into();
    }
    append(dir, &[line], now)
}

fn pending(events: &[MoveEvent]) -> Vec<&PendingMove> {
    let terminal: HashSet<_> = events
        .iter()
        .filter_map(|event| match event {
            MoveEvent::Made { .. } => None,
            MoveEvent::Used { id, .. } | MoveEvent::Lapsed { id, .. } => Some(*id),
        })
        .collect();
    events
        .iter()
        .filter_map(|event| match event {
            MoveEvent::Made { moved } if !terminal.contains(&moved.id) => Some(moved),
            _ => None,
        })
        .collect()
}

/// Called only while the moves lock is held, so expiry is written once.
fn current(path: &Path, now: Utc) -> io::Result<Vec<MoveEvent>> {
    let mut events: Vec<MoveEvent> = load_lines(path)?;
    let lapsed: Vec<_> = pending(&events)
        .into_iter()
        .filter(|moved| now.0.saturating_sub(moved.at.0) > 600)
        .map(|moved| MoveEvent::Lapsed {
            at: now,
            id: moved.id,
        })
        .collect();
    if !lapsed.is_empty() {
        append_lines(path, &lapsed)?;
        events.extend(lapsed);
    }
    Ok(events)
}

/// Read all move history, recording expired pending moves without pruning it.
pub fn read_moves(dir: &Path, now: Utc) -> io::Result<Vec<MoveEvent>> {
    locked(dir, "moves.jsonl", |path| current(path, now))
}

/// Atomically consume the oldest pending move of this kind, recording its call.
pub fn take(
    dir: &Path,
    kind: &str,
    now: Utc,
    call: Option<&str>,
) -> io::Result<Option<PendingMove>> {
    let until = Instant::now() + BUSY_WAIT;
    take_if(dir, kind, now, call, until, |moved| {
        Ok((moved.cloned(), true))
    })
}

/// Evaluate with the oldest pending move while holding its lock. Consume it
/// only if the action succeeds and accepts it; refusals and errors leave it
/// pending. Admission writes its audit inside the action, before consumption,
/// with [`append_held`]. Where that finds the policy log busy, the moves lock
/// is let go and the action runs again, from the moves as they then stand.
/// Each try judges the moves at the time that has passed since `now`, once
/// it holds the lock, so that one lapsed in any wait is not used. No try
/// starts after `until`, the caller's bound, and none waits for the moves lock
/// past it: a hook that has stopped waiting for its worker must not have a
/// move used for a call it did not answer.
pub(crate) fn take_if<T>(
    dir: &Path,
    kind: &str,
    now: Utc,
    call: Option<&str>,
    until: Instant,
    mut action: impl FnMut(Option<&PendingMove>) -> io::Result<(T, bool)>,
) -> io::Result<T> {
    let start = Instant::now();
    loop {
        match take_once(dir, kind, now, start, until, call, &mut action) {
            Err(error) if Busy::is(&error) && Instant::now() < until => {
                std::thread::sleep(Duration::from_millis(20));
            }
            result => return result,
        }
    }
}

/// One try of [`take_if`], judging the moves at `now` and the time that has
/// passed since `start`, taken once the lock is held, which it waits for no
/// later than `until`.
fn take_once<T>(
    dir: &Path,
    kind: &str,
    now: Utc,
    start: Instant,
    until: Instant,
    call: Option<&str>,
    action: &mut impl FnMut(Option<&PendingMove>) -> io::Result<(T, bool)>,
) -> io::Result<T> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(Busy::error(&dir.join("moves.jsonl.lock")));
    }
    locked_within(dir, "moves.jsonl", left, |path| {
        let now = now.plus(start.elapsed().as_secs());
        let events = current(path, now)?;
        let moved = pending(&events)
            .into_iter()
            .filter(|moved| moved.kind == kind)
            .min_by_key(|moved| (moved.at, moved.id))
            .cloned();
        let (result, accepted) = action(moved.as_ref())?;
        if accepted && let Some(moved) = &moved {
            append_lines(
                path,
                &[MoveEvent::Used {
                    at: now,
                    id: moved.id,
                    call: call.map(str::to_owned),
                }],
            )?;
        }
        Ok(result)
    })
}

/// Append one move under the same persistent lock discipline as readings.
pub fn make(
    dir: &Path,
    kind: &str,
    direction: Move,
    reason: &str,
    provider: &str,
    now: Utc,
) -> io::Result<PendingMove> {
    locked(dir, "moves.jsonl", |path| {
        let events = current(path, now)?;
        let next = events
            .iter()
            .map(MoveEvent::id)
            .max()
            .unwrap_or(0)
            .checked_add(1)
            .ok_or_else(|| io::Error::other("move identities exhausted"))?;
        let moved = PendingMove {
            id: next,
            at: now,
            kind: kind.into(),
            direction,
            reason: reason.into(),
            provider: provider.into(),
        };
        append_lines(
            path,
            &[MoveEvent::Made {
                moved: moved.clone(),
            }],
        )?;
        Ok(moved)
    })
}

/// The mark a bead carries when a move was made on it.
const MARK: &str = "weforge.policy.moved";

fn way(direction: Move) -> &'static str {
    match direction {
        Move::Up => "up",
        Move::Down => "down",
    }
}

/// The moves of the file and of the marked beads of the city's scope and each
/// rig's, one `move:` line for each, a bead's work after its moves, and a last
/// line counting them by kind and direction.
///
/// A move of the file is `used`, `lapsed` or `pending`; one of a bead is
/// listed with the bead's status. A bead's reason and time are those of the
/// comment that made the move, which the hand and the assignment word each in
/// their own way; the bead's own update time stands where no comment names it.
pub fn moves(dir: &Path, city: &Path, env: &Env, now: Utc) -> Result<String, String> {
    let mut out = String::new();
    let mut counts: BTreeMap<(String, &'static str), usize> = BTreeMap::new();

    let events =
        read_moves(dir, now).map_err(|error| format!("cannot read the file of moves: {error}"))?;
    let ended: std::collections::HashMap<u64, &'static str> = events
        .iter()
        .filter_map(|event| match event {
            MoveEvent::Made { .. } => None,
            MoveEvent::Used { id, .. } => Some((*id, "used")),
            MoveEvent::Lapsed { id, .. } => Some((*id, "lapsed")),
        })
        .collect();
    for event in &events {
        if let MoveEvent::Made { moved } = event {
            let state = ended.get(&moved.id).copied().unwrap_or("pending");
            out.push_str(&format!(
                "move: {} {} {} file {state}: {}\n",
                moved.kind,
                way(moved.direction),
                moved.at,
                moved.reason
            ));
            *counts
                .entry((moved.kind.clone(), way(moved.direction)))
                .or_default() += 1;
        }
    }

    for scope in scopes(city, env)? {
        let mut call = vec!["bd"];
        if let Some(rig) = &scope {
            call.extend(["--rig", rig.as_str()]);
        }
        let mut listing = call.clone();
        listing.extend(["list", "--all", "--json", "-n", "0"]);
        let beads = json(city, env, &listing)?;
        for bead in beads.as_array().into_iter().flatten() {
            let (Some(id), Some(mark)) = (
                bead["id"].as_str(),
                bead["metadata"][MARK].as_str().filter(|m| !m.is_empty()),
            ) else {
                continue;
            };
            let mut comments = call.clone();
            comments.extend(["comments", id, "--json"]);
            let comments = json(city, env, &comments)?;
            let status = bead["status"].as_str().unwrap_or("unknown");
            for (kind, direction) in mark.split(',').filter_map(|part| part.split_once(':')) {
                let direction = match direction {
                    "up" => "up",
                    "down" => "down",
                    _ => continue,
                };
                let (at, reason) = comment_of(&comments, kind, direction, bead);
                out.push_str(&format!(
                    "move: {kind} {direction} {at} {id} {status}: {reason}\n"
                ));
                *counts.entry((kind.to_owned(), direction)).or_default() += 1;
            }
            let metadata = &bead["metadata"];
            out.push_str(&format!(
                "ended: {id} {status} merged {} rounds {} parks {}\n",
                key(metadata, "weforge.close.merged_commit").unwrap_or_else(|| "none".into()),
                key(metadata, "gc.build.review_fix_attempts").unwrap_or_else(|| "none".into()),
                key(metadata, "weforge.park.count").unwrap_or_else(|| "0".into()),
            ));
        }
    }

    let total: usize = counts.values().sum();
    if total == 0 {
        out.push_str("moves: 0\n");
    } else {
        let by: Vec<String> = counts
            .iter()
            .map(|((kind, direction), n)| format!("{kind} {direction} {n}"))
            .collect();
        out.push_str(&format!("moves: {total}: {}\n", by.join(", ")));
    }
    Ok(out)
}

/// The city's scope, then each rig's that is not the city's own.
fn scopes(city: &Path, env: &Env) -> Result<Vec<Option<String>>, String> {
    let mut scopes = vec![None];
    let rigs = json(city, env, &["rig", "list", "--json"])?;
    for rig in rigs["rigs"].as_array().into_iter().flatten() {
        if rig["hq"].as_bool() != Some(true)
            && let Some(name) = rig["name"].as_str()
        {
            scopes.push(Some(name.to_owned()));
        }
    }
    Ok(scopes)
}

fn json(city: &Path, env: &Env, args: &[&str]) -> Result<Value, String> {
    let output = program::gc(city, env, args)?;
    if output.status != 0 {
        return Err(format!(
            "gc {} failed: {}",
            args.join(" "),
            output.stderr.trim()
        ));
    }
    serde_json::from_str(&output.stdout)
        .map_err(|error| format!("gc {} did not answer JSON: {error}", args.join(" ")))
}

/// A metadata value as text, whether the store holds it as a string or a number.
fn key(metadata: &Value, name: &str) -> Option<String> {
    match &metadata[name] {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// The time and reason of the comment that made the move: the hand's
/// `Policy move: <kind> one tier <way>: <reason>` or the assignment's
/// `Moved: <kind> <way>: <reason>`. The last such comment wins.
fn comment_of(comments: &Value, kind: &str, direction: &str, bead: &Value) -> (String, String) {
    let hand = format!("Policy move: {kind} one tier {direction}: ");
    let assigned = format!("Moved: {kind} {direction}: ");
    comments
        .as_array()
        .into_iter()
        .flatten()
        .rev()
        .find_map(|comment| {
            let text = comment["text"].as_str()?;
            let reason = text
                .strip_prefix(hand.as_str())
                .or_else(|| text.strip_prefix(assigned.as_str()))?;
            let at = comment["created_at"].as_str()?;
            Some((at.to_owned(), reason.trim().to_owned()))
        })
        .unwrap_or_else(|| {
            (
                bead["updated_at"].as_str().unwrap_or("unknown").to_owned(),
                "none recorded".to_owned(),
            )
        })
}
