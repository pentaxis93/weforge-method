//! The proposals' clock: whose comment answers a proposal, what holds one, when
//! it goes to the operator, is brought to mind and passes, and the lock that
//! lets one sender deliver at a time. The watcher and the watchdog keep it, and
//! `escalate` and the liaison's button deliver under the same lock.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::carrier::{self, Carrier, Healthchecks, read_ping_file};
use super::store::{Bead, Comment, Store};
use super::{
    ACKNOWLEDGED_AT, DEADLINE, PASSED_MAILED_AT, PINGED_AT, REMIND_AT, REMINDED_AT,
    REPORTED_THROUGH, SENT_AT, WAITS, handover, record_delivery, recorded, reminder_to_send,
    text_to_send,
};
use crate::clock::Utc;
use crate::settings::Span;
use crate::state;

/// The least a store or carrier call is started with: one that would be killed
/// a moment after it started is not run.
pub(crate) const CALL_FLOOR: Duration = Duration::from_secs(5);

/// How long a proposal may be, with a liaison running, before the clock
/// delivers it itself: the liaison has that long to take it.
pub(crate) const LIAISON_BOUND_SECS: i64 = 15 * 60;

/// A proposal that waits is reminded of this often.
const WAITING_REMINDER_SECS: i64 = 72 * 60 * 60;

/// How long `escalate` and the button wait for another sender's turn: a send is
/// two pings of at most 45 seconds, and the store's reads and writes around it.
pub(crate) const TURN_WAIT: Duration = Duration::from_secs(120);

/// The turn to deliver a proposal, held until it is dropped; none when another
/// sender still holds it after `wait`.
pub(crate) fn turn(city: &Path, wait: Duration) -> Result<Option<File>, String> {
    let dir = state::city_dir(city);
    fs::create_dir_all(&dir).map_err(|error| format!("{}: {error}", dir.display()))?;
    state::lock(&dir.join("proposals.lock"), wait)
}

/// The check the proposals ring through, from the file that holds its URL; an
/// error that names no URL when that file cannot be read. Its pings keep to
/// `deadline`.
pub(crate) fn check(
    ping_file: PathBuf,
    env: &HashMap<OsString, OsString>,
    deadline: Instant,
) -> Result<Healthchecks, String> {
    read_ping_file(&ping_file).map_err(|error| error.to_string())?;
    Ok(Healthchecks {
        ping_file,
        env: env.clone(),
        pause: carrier::PAUSE,
        deadline: Some((deadline, CALL_FLOOR)),
    })
}

/// The change the bead is about: the label that is not `escalation`.
pub(crate) fn slug_of(bead: &Bead) -> String {
    bead.labels
        .iter()
        .find(|label| label.as_str() != "escalation")
        .cloned()
        .unwrap_or_else(|| "an escalation".into())
}

/// A comment answers a proposal when its author is neither the Mayor nor an
/// order. The author is the operator or the liaison.
pub(crate) fn answers(comment: &Comment) -> bool {
    comment.author != "mayor" && !comment.author.starts_with("order:")
}

/// Whether the proposal was answered since it was sent, the second of the send
/// included, by another than `but`.
pub(crate) fn answered(bead: &Bead, comments: &[Comment], but: Option<&str>) -> bool {
    let sent = bead.meta_time(SENT_AT).unwrap_or(Utc(0));
    comments
        .iter()
        .filter(|comment| answers(comment) && but != Some(&comment.author))
        .any(|comment| comment.created_at >= sent)
}

/// Whether the Mayor has not yet looked at an answer written `at`: it is newer
/// than `acknowledged_at`, or no older than `sent_at` when nothing was
/// acknowledged.
///
/// Times are whole seconds, so an answer in the second of the acknowledgement
/// may have come before it or after. It stands until the run that reports it
/// has ended (`bead` is as that run found it), and no longer: held for as long
/// as the two are equal, an acknowledgement written in the reply's own second
/// would never let the proposal go on.
pub(crate) fn unacknowledged(bead: &Bead, at: Utc) -> bool {
    let Some(seen) = bead.meta_time(ACKNOWLEDGED_AT) else {
        return at >= bead.meta_time(SENT_AT).unwrap_or(Utc(0));
    };
    at > seen || (at == seen && bead.meta_time(REPORTED_THROUGH) < Some(at))
}

/// Whether an answer the Mayor has not looked at stands: while one does, the
/// operator is neither reminded nor passed over.
fn held(bead: &Bead, comments: &[Comment]) -> bool {
    comments
        .iter()
        .any(|comment| answers(comment) && unacknowledged(bead, comment.created_at))
}

/// Whether the clock delivers an open proposal that no one has delivered: not
/// once it is answered; else at once when no liaison runs (`bound` none), and
/// when one runs once the proposal is as old as `bound`. A proposal of no
/// readable `sent_at` has no age, so a running liaison keeps it.
pub(crate) fn due(bead: &Bead, comments: &[Comment], bound: Option<i64>, now: Utc) -> bool {
    !answered(bead, comments, None)
        && bound.is_none_or(|bound| {
            bead.meta_time(SENT_AT)
                .is_some_and(|sent| now.since(sent) >= bound)
        })
}

/// What the clock of an open proposal asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Step {
    Rest,
    /// The operator is reminded, with `left` seconds until silence passes it,
    /// none for one that waits.
    Remind {
        left: u64,
    },
    /// Silence has made it consent at `deadline`, which is not yet recorded.
    Pass {
        deadline: Utc,
    },
}

/// The clock of an open proposal: nothing before it reached the operator
/// (`pinged_at`), once it has lapsed, or while it is held; for one that waits,
/// as every one does where the city sets no `proposal_deadline` (`line` none),
/// a reminder every 72 hours from its delivery or its last reminder; for the
/// rest, one reminder from `remind_at` and, when the deadline has passed, the
/// pass. The error is the step that failed and why.
pub(crate) fn step(
    bead: &Bead,
    comments: &[Comment],
    line: Option<&Span>,
    now: Utc,
) -> Result<Step, (&'static str, String)> {
    let proposal =
        recorded(bead).ok_or(("reading the proposal", "it has no readable proposal".into()))?;
    // A due date that is not a time authorizes neither a reminder nor a pass.
    let lapse = bead.lapse(proposal.lapses_at).map_err(|written| {
        (
            "reading the due date",
            format!("it is not a time: {written:?}"),
        )
    })?;
    if !bead.metadata.contains_key(PINGED_AT) || lapse.is_some_and(|at| at <= now) {
        return Ok(Step::Rest);
    }
    let delivered = bead.meta_time(PINGED_AT).ok_or((
        "reading the time it was delivered",
        "it is not a time".into(),
    ))?;
    if held(bead, comments) {
        return Ok(Step::Rest);
    }
    // Silence passes a proposal only by the city's line, whatever an earlier
    // send recorded on the bead.
    let waits = line.is_none() || bead.meta_bool(WAITS).unwrap_or(proposal.waits);
    if waits {
        let since = bead
            .meta_time(REMINDED_AT)
            .map_or(delivered, |reminded| reminded.max(delivered));
        return Ok(match now.since(since) >= WAITING_REMINDER_SECS {
            true => Step::Remind { left: 0 },
            false => Step::Rest,
        });
    }
    let deadline = bead
        .meta_time(DEADLINE)
        .ok_or(("reading the deadline", "it has none".into()))?;
    if deadline <= now {
        return Ok(match bead.metadata.contains_key(PASSED_MAILED_AT) {
            true => Step::Rest,
            false => Step::Pass { deadline },
        });
    }
    let asked = bead.meta_time(REMIND_AT).is_some_and(|at| at <= now)
        && !bead.metadata.contains_key(REMINDED_AT);
    Ok(match asked {
        true => Step::Remind {
            left: u64::try_from(deadline.since(now)).unwrap_or(0),
        },
        false => Step::Rest,
    })
}

/// What one run of a clock delivers and reminds with.
pub(crate) struct Round<'a> {
    pub(crate) store: &'a Store,
    pub(crate) carrier: &'a dyn Carrier,
    /// The city's `proposal_deadline`, none where it sets none or its settings
    /// cannot be read.
    pub(crate) line: Option<&'a Span>,
    pub(crate) now: Utc,
    /// A liaison runs.
    pub(crate) liaison: bool,
}

impl Round<'_> {
    /// Deliver the proposal `id` as `by`: under the sender's turn, read the
    /// bead and its comments again, hold every gate against them, send and
    /// mark. `waits` delivers it as one that waits for a word, whatever its
    /// clock was.
    pub(crate) fn deliver(
        &self,
        city: &Path,
        id: &str,
        bound: i64,
        by: &str,
        waits: bool,
        wait: Duration,
    ) -> Result<(), (&'static str, String)> {
        let failed = |step| move |error: String| (step, error);
        let _turn = turn(city, wait)
            .map_err(failed("delivering the proposal"))?
            .ok_or((
                "delivering the proposal",
                "another sender still holds the turn".to_owned(),
            ))?;
        let open = self
            .store
            .open_escalations()
            .map_err(|error| ("reading the bead again", error.to_string()))?;
        let Some(bead) = open
            .iter()
            .find(|bead| bead.id == id && !bead.metadata.contains_key(PINGED_AT))
        else {
            return Ok(());
        };
        let comments = self
            .store
            .comments(id)
            .map_err(|error| ("reading the comments", error.to_string()))?;
        let bound = self.liaison.then_some(bound);
        if !due(bead, &comments, bound, self.now) {
            return Ok(());
        }
        let handover = match handover(bead, self.line, self.now, false) {
            super::Handover::Lapsed => return Ok(()),
            _ if waits => super::Handover::Waits,
            handover => handover,
        };
        let text = handover
            .applied(bead)
            .and_then(|bead| text_to_send(&bead, self.line, open.len(), self.liaison));
        let Some(text) = text else {
            return Ok(());
        };
        self.carrier
            .send(&text)
            .map_err(|error| ("delivering the proposal", error.to_string()))?;
        record_delivery(self.store, id, self.now, by, &handover)
            .map_err(|error| ("recording the delivery", error.to_string()))
    }

    /// Remind the operator of `bead`, one of `open`, with `left` seconds of its
    /// time, and mark it.
    pub(crate) fn remind(
        &self,
        bead: &Bead,
        open: usize,
        left: u64,
    ) -> Result<(), (&'static str, String)> {
        let text = reminder_to_send(bead, self.line, open, self.liaison, left)
            .ok_or(("sending the reminder", "it cannot be rendered".into()))?;
        self.carrier
            .send(&text)
            .map_err(|error| ("sending the reminder", error.to_string()))?;
        self.store
            .set_metadata(&bead.id, &[(REMINDED_AT, &self.now.to_string())])
            .map_err(|error| ("recording the reminder", error.to_string()))
    }
}
