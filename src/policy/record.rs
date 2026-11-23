//! Policy events and the Mayor's durable, single-agent moves.

use std::collections::HashSet;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::capacity::readings::{
    RETENTION_SECONDS, append_lines, load_lines, locked, replace_lines, utc,
};
use crate::clock::Utc;

use super::resolve::Move;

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
pub fn append(dir: &Path, events: &[Value], now: Utc) -> io::Result<()> {
    if events.iter().any(|event| {
        event_time(event).is_none() || event.get("door").and_then(Value::as_str).is_none()
    }) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "policy records need at and door",
        ));
    }
    locked(dir, "policy.jsonl", |path| {
        append_lines(path, events)?;
        let cutoff = Utc(now.0.saturating_sub(RETENTION_SECONDS));
        let kept: Vec<Value> = load_lines(path)?
            .into_iter()
            .filter(|event| event_time(event).is_some_and(|at| at >= cutoff))
            .collect();
        replace_lines(path, &kept)
    })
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
    take_if(dir, kind, now, call, |moved| Ok((moved.cloned(), true)))
}

/// Evaluate with the oldest pending move while holding its lock. Consume it
/// only if the action succeeds and accepts it; refusals and errors leave it
/// pending. Admission writes its audit inside the action, before consumption.
pub(crate) fn take_if<T>(
    dir: &Path,
    kind: &str,
    now: Utc,
    call: Option<&str>,
    action: impl FnOnce(Option<&PendingMove>) -> io::Result<(T, bool)>,
) -> io::Result<T> {
    locked(dir, "moves.jsonl", |path| {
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
