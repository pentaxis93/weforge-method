//! The proposals: the watcher keeps their clock while it is live, and tells the
//! Mayor that one was answered or that one passed.

use std::time::Instant;

use super::{LIAISON, MAYOR, Miss, Out, Reads, State, need};
use crate::channel::carrier::{Carrier, Healthchecks};
use crate::channel::clock::{self, CALL_FLOOR, LIAISON_BOUND_SECS, Round, Step, slug_of};
use crate::channel::store::{Bead, Comment, Store};
use crate::channel::{
    CLOSED_BY, DEADLINE, PASSED_MAILED_AT, PING_VARIABLE, PINGED_AT, REPORTED_THROUGH,
};
use crate::city::{Beads, City};
use crate::clock::Utc;
use crate::settings::{self, Span};
use crate::standing;
use crate::work::pipeline::{labels, text};

/// How far before the last reading the closed proposals are asked for, and how
/// far back at most.
const OVERLAP: u64 = 10 * 60;
const REACH: u64 = 7 * 24 * 60 * 60;
/// What opens the key of an answer.
const ANSWERED: &str = "answered:";

/// A proposal that is open, or was closed of late, with what was said on it.
pub(super) struct Proposed {
    bead: Bead,
    comments: Vec<Comment>,
}

fn store(city: &City<'_>) -> Store {
    Store::new(city.city, city.env).within(city.deadline, CALL_FLOOR)
}

/// The open proposals, from the city's beads, and those closed since the last
/// run, each with its comments.
pub(super) fn read(
    city: &City<'_>,
    beads: &Beads,
    state: &State,
    now: Utc,
) -> Result<Vec<Proposed>, String> {
    let store = store(city);
    let mut proposals = Vec::new();
    for row in &beads.stores.city {
        let open = matches!(
            text(row, "status"),
            Some("open" | "in_progress" | "blocked")
        );
        if !open || !labels(row).any(|label| label == "escalation") {
            continue;
        }
        let bead = Bead::from_json(row).map_err(|error| error.to_string())?;
        let comments = match row["comment_count"] == 0 {
            true => Vec::new(),
            false => store
                .comments(&bead.id)
                .map_err(|error| error.to_string())?,
        };
        proposals.push(Proposed { bead, comments });
    }
    let closed = store
        .closed_escalations_since(since(state, now))
        .map_err(|error| error.to_string())?;
    for bead in closed {
        let comments = store
            .comments(&bead.id)
            .map_err(|error| error.to_string())?;
        proposals.push(Proposed { bead, comments });
    }
    Ok(proposals)
}

/// From when the closed proposals are read: a little before the last reading,
/// and as far back as an answer that is still remembered.
fn since(state: &State, now: Utc) -> Utc {
    let reach = now.0.saturating_sub(REACH);
    let last = state
        .proposals_at
        .as_deref()
        .and_then(|at| Utc::parse(at).ok())
        .map_or(reach, |at| at.0.saturating_sub(OVERLAP));
    let waiting = state
        .told
        .iter()
        .filter(|(key, _)| key.starts_with(ANSWERED));
    let oldest = waiting.map(|(_, told)| told.at).min();
    Utc(last.min(oldest.unwrap_or(last)).max(reach))
}

/// Keep the clock of each proposal, where the watcher is live: the first
/// result says whether it is, and the second what could not be done. With
/// settings that cannot be read, it stays as it was and rings by the file the
/// last ones named: it delivers, and nothing passes.
pub(super) fn attend(
    city: &City<'_>,
    reads: &mut Reads,
    state: &mut State,
) -> (bool, Result<(), String>) {
    if let Ok(settings) = &reads.settings {
        let from_file = settings.channel.escalation_ping.as_ref();
        state.ping = settings::integration(city.env, PING_VARIABLE, from_file);
    }
    let live = reads
        .settings
        .as_ref()
        .map_or(state.live, |settings| settings.watch.live);
    if !live {
        return (false, Ok(()));
    }
    let ping = state.ping.clone();
    let (check, mut done) = match ping
        .map(|file| clock::check(file, city.env, city.deadline))
        .transpose()
    {
        Ok(check) => (check, Ok(())),
        Err(error) => (None, Err(error)),
    };
    let Ok(proposals) = &mut reads.proposals else {
        return (true, done);
    };
    let settings = reads.settings.as_ref().ok();
    let store = store(city);
    let liaison = reads
        .sessions
        .as_ref()
        .is_ok_and(|rows| standing::running(rows, LIAISON).is_some());
    let clock = Clock {
        city,
        store: &store,
        check: check.as_ref(),
        line: settings.and_then(|settings| settings.autonomy.proposal_deadline.as_ref()),
        now: reads.now,
        liaison,
        broken: settings.is_none(),
    };
    let open = proposals
        .iter()
        .filter(|proposed| proposed.bead.status != "closed")
        .count();
    for proposed in proposals {
        if let Err((step, why)) = clock.keep(proposed, open, state) {
            let slug = slug_of(&proposed.bead);
            done = done.and(Err(format!("{slug}: {step}: {why}")));
        }
    }
    // Between proposals the check stays up and quiet.
    if open == 0
        && let Some(check) = &check
        && let Err(error) = check.clear()
    {
        done = done.and(Err(error.to_string()));
    }
    (true, done)
}

/// What a live watcher keeps each proposal's clock with.
struct Clock<'a> {
    city: &'a City<'a>,
    store: &'a Store,
    /// What delivers and reminds; none where the city names none or its file
    /// cannot be read. A pass needs none.
    check: Option<&'a Healthchecks>,
    line: Option<&'a Span>,
    now: Utc,
    liaison: bool,
    /// The settings cannot be read.
    broken: bool,
}

impl Clock<'_> {
    fn round(&self) -> Option<Round<'_>> {
        self.check.map(|check| Round {
            store: self.store,
            carrier: check,
            line: self.line,
            now: self.now,
            liaison: self.liaison,
        })
    }

    fn keep(
        &self,
        proposed: &mut Proposed,
        open: usize,
        state: &State,
    ) -> Result<(), (&'static str, String)> {
        let Proposed { bead, comments } = proposed;
        // An answer is reported once the letter that tells of it has gone: a
        // silent run's letters reached no one. The next run reads the record,
        // and forgets the answer to a proposal that the Mayor has closed.
        let sent = state.live && !state.pending.contains_key(MAYOR);
        let reported = answers(bead, comments)
            .filter(|answer| sent && state.told.contains_key(&answer.key))
            .map(|answer| answer.at)
            .max();
        if let Some(through) = reported.filter(|at| bead.meta_time(REPORTED_THROUGH) < Some(*at)) {
            self.store
                .set_metadata(&bead.id, &[(REPORTED_THROUGH, &through.to_string())])
                .map_err(|error| ("recording the report", error.to_string()))?;
        }
        if bead.status == "closed" {
            return Ok(());
        }
        if !bead.metadata.contains_key(PINGED_AT)
            && let Some(round) = self.round()
            && clock::due(
                bead,
                comments,
                round.liaison.then_some(LIAISON_BOUND_SECS),
                round.now,
            )
        {
            let left = self.city.deadline.saturating_duration_since(Instant::now());
            // It takes the senders' lock and reads the proposal again under it.
            // Under settings that cannot be read no deadline is known, so the
            // text says that the proposal waits for a word.
            let waits = self.broken;
            round.deliver(
                self.city.city,
                &bead.id,
                LIAISON_BOUND_SECS,
                "watcher",
                waits,
                left,
            )?;
        }
        // Nor is anyone reminded: with no deadline, every proposal would be
        // reminded of as one that waits.
        if self.broken {
            return Ok(());
        }
        match clock::step(bead, comments, self.line, self.now)? {
            Step::Rest => Ok(()),
            Step::Remind { left } => self
                .round()
                .map_or(Ok(()), |round| round.remind(bead, open, left)),
            Step::Pass { .. } => self.pass(proposed),
        }
    }

    /// Record that silence passed the proposal, if it still holds on the bead
    /// and comments as they stand now. The case tells of the record, so a run
    /// that stops before its notice is saved tells of it at the next.
    fn pass(&self, proposed: &mut Proposed) -> Result<(), (&'static str, String)> {
        let failed =
            |step| move |error: crate::channel::store::StoreError| (step, error.to_string());
        let id = proposed.bead.id.clone();
        let open = self
            .store
            .open_escalations()
            .map_err(failed("reading the bead again"))?;
        let Some(bead) = open.into_iter().find(|bead| bead.id == id) else {
            return Ok(());
        };
        proposed.comments = self
            .store
            .comments(&id)
            .map_err(failed("reading the comments"))?;
        proposed.bead = bead;
        let step = clock::step(&proposed.bead, &proposed.comments, self.line, self.now)?;
        if !matches!(step, Step::Pass { .. }) {
            return Ok(());
        }
        let now = self.now.to_string();
        self.store
            .set_metadata(&id, &[(PASSED_MAILED_AT, &now)])
            .map_err(failed("recording the pass"))?;
        proposed
            .bead
            .metadata
            .insert(PASSED_MAILED_AT.into(), now.into());
        Ok(())
    }
}

/// A comment that answers a proposal, or a close that another than the Mayor
/// made of it.
struct Answer<'a> {
    key: String,
    at: Utc,
    /// Who commented; none for the close.
    by: Option<&'a str>,
}

fn answers<'a>(bead: &'a Bead, comments: &'a [Comment]) -> impl Iterator<Item = Answer<'a>> {
    let id = &bead.id;
    let said = comments
        .iter()
        .filter(|comment| clock::answers(comment))
        .map(move |comment| Answer {
            key: format!("{ANSWERED}{id}:{}", comment.id),
            at: comment.created_at,
            by: Some(&comment.author),
        });
    let closed = bead
        .closed_at
        .filter(|_| bead.status == "closed" && !closed_by_mayor(bead))
        .map(|at| Answer {
            key: format!("{ANSWERED}{id}:closed:{at}"),
            at,
            by: None,
        });
    said.chain(closed)
}

fn closed_by_mayor(bead: &Bead) -> bool {
    bead.meta_text(CLOSED_BY).as_deref() == Some("mayor")
}

/// Each answer the Mayor has not acknowledged. One on a proposal the Mayor has
/// closed stays only until it is recorded as reported.
pub(super) fn the_operator_answered(
    _: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    for Proposed { bead, comments } in need(&reads.proposals)? {
        let slug = slug_of(bead);
        let over = bead.status == "closed" && closed_by_mayor(bead);
        for answer in answers(bead, comments) {
            let done = over && bead.meta_time(REPORTED_THROUGH) >= Some(answer.at);
            if done || !clock::unacknowledged(bead, answer.at) {
                continue;
            }
            let line = match answer.by {
                Some(author) => format!("{slug}: {author} commented on the proposal."),
                None => format!("{slug}: the proposal was closed, and not by you."),
            };
            out.tell(answer.key, MAYOR, line).held().bead(&bead.id).at = answer.at.0;
        }
    }
    Ok(())
}

/// Each open proposal whose pass is recorded.
pub(super) fn a_proposal_passed(
    _: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    for Proposed { bead, .. } in need(&reads.proposals)? {
        if bead.status == "closed" || !bead.metadata.contains_key(PASSED_MAILED_AT) {
            continue;
        }
        let slug = slug_of(bead);
        let deadline = bead.meta_text(DEADLINE).unwrap_or_default();
        let line = format!("{slug}: the proposal passed by lazy consensus at {deadline}.");
        out.tell(format!("passed:{}", bead.id), MAYOR, line)
            .held()
            .bead(&bead.id);
    }
    Ok(())
}
