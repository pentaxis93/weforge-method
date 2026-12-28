//! The reader of builds that ended. It reads the event log from a cursor of its
//! own, for each `bead.closed` that may end a build, and mails the Mayor once
//! for a merge, a non-merged close, or one failure of a build.

use std::collections::BTreeMap;
use std::ffi::{OsStr, OsString};
use std::ops::ControlFlow;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::sweep::listing;
use super::{MAYOR, Wake, gc_line, load, save, text};
use crate::digest;
use crate::process::{self, Ended};
use crate::workflow::{self, StoreRead, rig_of};

pub(super) const FILE: &str = "wake-closed.json";
/// The condition check's own budget and lock wait: it runs at every tick of the
/// controller's.
pub(super) const CHECK_BUDGET: Duration = Duration::from_secs(25);
pub(super) const CHECK_LOCK_WAIT: Duration = Duration::from_secs(5);
/// One read of the event stream.
const READ_BOUND: Duration = Duration::from_secs(20);
const NO_REASON: &str = "gc gave no reason";
/// A failure beneath a root that is still open.
const OPEN: &str = "open";

#[derive(Default, Deserialize, Serialize)]
struct State {
    /// The last event handled.
    last_seq: Option<u64>,
    /// When it was recorded.
    #[serde(default)]
    last_at: Option<String>,
    /// The failure each build's last mail reported, by the build's root: the
    /// root's `closed_at`, or [`OPEN`].
    #[serde(default)]
    failed: BTreeMap<String, String>,
    /// That mail, sent and nudged, by the same root.
    #[serde(default)]
    mail: BTreeMap<String, String>,
    /// As the watch before this one wrote them, each build's last mail and
    /// those a nudge followed. Read once, at the upgrade.
    #[serde(default, skip_serializing)]
    last_mail: BTreeMap<String, String>,
    #[serde(default, skip_serializing)]
    nudged_mail: BTreeMap<String, String>,
}

impl State {
    /// The state at `path`. A mail the watch before this one sent and never
    /// nudged is forgotten, so that its close, read again, sends under the same
    /// key, finds that mail and nudges.
    fn read(path: &Path) -> State {
        let mut state = load::<State>(path);
        for (root, mail) in std::mem::take(&mut state.last_mail) {
            if state.nudged_mail.get(&root) == Some(&mail) {
                state.mail.insert(root, mail);
            } else {
                state.failed.remove(&root);
            }
        }
        state
    }

    /// Move the cursor to a handled event.
    fn handled(&mut self, seq: u64, event: &Value) {
        self.last_seq = Some(seq);
        if let Some(at) = text(event, "ts") {
            self.last_at = Some(at.to_owned());
        }
    }
}

/// The cursor and the event head, for the doctor's check of a reader that does
/// not move.
pub(super) fn cursor(path: &Path) -> Option<(u64, Option<String>)> {
    let state: State = load(path);
    Some((state.last_seq?, state.last_at))
}

impl Wake<'_> {
    pub(super) fn builds(&self, path: &Path) -> Result<(), String> {
        let mut state = State::read(path);
        let read = self.read_builds(&mut state);
        if state.last_seq.is_some() {
            save(path, &state)?;
        }
        read
    }

    fn read_builds(&self, state: &mut State) -> Result<(), String> {
        let Some(after) = state.last_seq else {
            let seq = self.head()?;
            state.last_seq = Some(seq);
            state.last_at = Some(self.now()?.to_string());
            println!("seeded: bead.closed at {seq}");
            return Ok(());
        };
        let head = self.head()?;
        let read = match head > after {
            true => self.read_after(after, head, |_| false)?,
            false => Read::default(),
        };
        let mut rigs = None;
        let mut incident = false;
        for event in &read.events {
            let seq = event["seq"].as_u64().expect("read events have a seq");
            if let Some((bead, end)) = closed_of(event) {
                let listing = match &rigs {
                    Some(listing) => listing,
                    None => rigs.insert(self.rigs()?),
                };
                incident |= self.ended(bead, seq, end, listing, state)?;
            }
            state.handled(seq, event);
        }
        read.finish(after)?;
        if let Some(through) = state.last_seq.filter(|through| *through < head) {
            println!("behind: read through {through}, the head is {head}");
        }
        if !incident {
            println!("quiet: nothing stopped");
        }
        Ok(())
    }

    /// Whether the order has anything to do, for its condition trigger. The
    /// cursor moves past the events that end no build, so that the run, and the
    /// next check, read only from the first that may. A cursor far behind the
    /// head moves by what each check can read, until it catches up.
    pub(super) fn builds_due(&self, path: &Path) -> Result<bool, String> {
        let mut state = State::read(path);
        let due = self.due(&mut state);
        if state.last_seq.is_some() {
            save(path, &state)?;
        }
        due
    }

    fn due(&self, state: &mut State) -> Result<bool, String> {
        let Some(after) = state.last_seq else {
            // A first run seeds the cursor.
            return Ok(true);
        };
        let head = self.head()?;
        if head <= after {
            // Gas City keeps sequence numbers across its own rotations, so a
            // head below the cursor is a log replaced by hand: go on from its
            // head.
            state.last_seq = Some(head);
            return Ok(false);
        }
        let read = self.read_after(after, head, |event| closed_of(event).is_some())?;
        for event in &read.events {
            let seq = event["seq"].as_u64().expect("read events have a seq");
            if closed_of(event).is_some() {
                return Ok(true);
            }
            state.handled(seq, event);
        }
        read.finish(after)?;
        Ok(false)
    }

    /// The sequence number of the newest event.
    pub(super) fn head(&self) -> Result<u64, String> {
        self.gc(&["events", "--seq"])?
            .trim()
            .parse::<u64>()
            .map_err(|_| "events --seq did not return a sequence number".into())
    }

    /// Read the events after `after`, of every kind, in order, until one reaches
    /// `head`, `stop` takes one, or the read's bound passes.
    ///
    /// gc's `--watch` lists the events after a sequence number from the head
    /// down and prints none until it reaches the number, so a cursor further
    /// behind than one bound can read was never read again. gc's stream replays
    /// from the cursor up, so a read cut short still moves the cursor.
    fn read_after(
        &self,
        after: u64,
        head: u64,
        stop: impl Fn(&Value) -> bool,
    ) -> Result<Read, String> {
        let left = self.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("the wake's time ran out".into());
        }
        let bound = READ_BOUND.min(left);
        let mut args = vec!["--city".into(), self.city.as_os_str().to_owned()];
        let after_text = after.to_string();
        args.extend(
            ["events", "--follow", "--after", after_text.as_str()]
                .iter()
                .map(OsString::from),
        );
        let mut read = Read::default();
        let lines = process::run_lines(
            OsStr::new("gc"),
            &args,
            self.city,
            self.env,
            b"",
            bound,
            |line| {
                if line.trim().is_empty() {
                    return ControlFlow::Continue(());
                }
                let event = serde_json::from_str::<Value>(line)
                    .ok()
                    .filter(|event| event["seq"].as_u64().is_some());
                let Some(event) = event else {
                    read.fault = Some("gc wrote a line that is not an event".into());
                    return ControlFlow::Break(());
                };
                let seq = event["seq"].as_u64().unwrap_or_default();
                if seq <= read.through().unwrap_or(after) {
                    return ControlFlow::Continue(());
                }
                let done = seq >= head || stop(&event);
                read.events.push(event);
                match done {
                    true => ControlFlow::Break(()),
                    false => ControlFlow::Continue(()),
                }
            },
        )
        .map_err(|error| error.to_string())?;
        if read.fault.is_none() {
            let reason = gc_line(&lines.stderr).unwrap_or(NO_REASON);
            read.fault = match lines.ended {
                Ended::Stopped | Ended::Exited(0) => None,
                Ended::TimedOut if !read.events.is_empty() => {
                    // What was read stands; a stream that broke on the way says
                    // why, and the next read goes on.
                    if reason != NO_REASON {
                        println!("cut short: {reason}");
                    }
                    None
                }
                Ended::TimedOut => Some(format!(
                    "no event arrived within {}s: {reason}",
                    bound.as_secs()
                )),
                Ended::Exited(code) => Some(format!("gc exited {code}: {reason}")),
            };
        }
        Ok(read)
    }

    /// Whether a passing close has a recorded merge commit, on the bead itself
    /// or on the publish helper it names.
    fn has_merge_evidence(&self, bead: &Value, rigs: &Value) -> Result<bool, String> {
        if has_merged_commit(bead) {
            return Ok(true);
        }
        if let Some(helper) = text(&bead["metadata"], "weforge.publish.helper_root") {
            return Ok(has_merged_commit(&self.show(helper, rigs)?));
        }
        Ok(false)
    }

    /// Tell the Mayor that a build merged, closed or failed. One non-merge end
    /// of a build is one mail, whatever closes beneath its root: a later close
    /// folds into it where the root's own close is the one told of, or the mail
    /// is unread.
    fn ended(
        &self,
        bead: &Value,
        seq: u64,
        end: End,
        rigs: &Value,
        state: &mut State,
    ) -> Result<bool, String> {
        let from_helper = text(&bead["metadata"], "weforge.publish.caller_root");
        let (root, merged) = match (end, from_helper) {
            (End::Closed, Some(caller)) => {
                // The helper's close is the build's when the build's root has
                // closed failed; while it is open, its own close reports it.
                let build = self.show(caller, rigs)?;
                if build["status"] != "closed" || build["metadata"]["gc.outcome"] != "fail" {
                    return Ok(false);
                }
                let merged = bead["metadata"]["gc.outcome"] == "pass"
                    && (has_merged_commit(bead) || has_merged_commit(&build));
                (build, merged)
            }
            (End::Closed, None) => {
                let merged = bead["metadata"]["gc.outcome"] == "pass"
                    && self.has_merge_evidence(bead, rigs)?;
                (bead.clone(), merged)
            }
            (End::Failed, _) => (workflow::build_root(self, bead, rigs)?, false),
        };
        let id = text(&root, "id").ok_or("build root has no ID")?;
        let (store, rig) = rig_of(id, rigs)?;
        let case = match (end, merged) {
            (_, true) => "merged",
            (End::Closed, false) => "closed",
            (End::Failed, false) => "failed",
        };
        let label = format!("build-{case} {rig}");
        // A resumed publish helper's own pass is a new ending after the build's
        // earlier failed close, so it does not fold into that failure.
        let fold = !merged && !(end == End::Closed && from_helper.is_some());
        let failure = fold.then(|| match root["status"] == "closed" {
            true => text(&root, "closed_at").unwrap_or("closed").to_owned(),
            false => OPEN.to_owned(),
        });
        if let Some(failure) = &failure {
            let reported = failure != OPEN && state.failed.get(id) == Some(failure);
            let unread = match state.mail.get(id) {
                Some(mail) if !reported => self.unread(mail)?,
                _ => false,
            };
            if reported || unread {
                println!("folded: {label}");
                state.failed.insert(id.to_owned(), failure.clone());
                return Ok(true);
            }
        }
        let slug = workflow::slug(self, &root, rigs)?;
        let subject = format!(
            "{}: a build {case} in {rig}",
            slug.as_deref().unwrap_or("wake")
        );
        let said = format!("A build {case} in {rig}.");
        let dedup = format!(
            "weforge.wake.closed.{}",
            digest::short(format!("{id}:{case}:{seq}").as_bytes())
        );
        let mail = self.tell_of_build(&dedup, &subject, &said, store, slug.as_deref(), &label)?;
        if let Some(failure) = failure {
            state.failed.insert(id.to_owned(), failure);
            state.mail.insert(id.to_owned(), mail);
        }
        Ok(true)
    }

    /// Mail the Mayor of a build and nudge, and return the mail's ID. A run that
    /// ends between the two reads the event again, and the mail's key then holds
    /// back a second copy.
    fn tell_of_build(
        &self,
        dedup: &str,
        subject: &str,
        said: &str,
        store: Option<&str>,
        slug: Option<&str>,
        label: &str,
    ) -> Result<String, String> {
        let body = format!("{said}\n{}", listing(self, store, slug));
        let sent = self.send(MAYOR, dedup, subject, &body)?;
        println!("mailed: {label}");
        self.follow(&sent, label)?;
        Ok(text(&sent, "id").unwrap_or_default().to_owned())
    }
}

/// What a read of the events after a cursor gave: the events, in order, and why
/// it could not read on, where it could not.
#[derive(Default)]
struct Read {
    events: Vec<Value>,
    fault: Option<String>,
}

impl Read {
    /// The last event read.
    fn through(&self) -> Option<u64> {
        self.events.last().and_then(|event| event["seq"].as_u64())
    }

    /// The read's failure, once the events it did read are handled.
    fn finish(&self, after: u64) -> Result<(), String> {
        match &self.fault {
            None => Ok(()),
            Some(fault) => Err(format!(
                "cannot read the events after {}: {fault}",
                self.through().unwrap_or(after)
            )),
        }
    }
}

/// Whether `bead`'s metadata records a merged commit.
fn has_merged_commit(bead: &Value) -> bool {
    let metadata = &bead["metadata"];
    [
        "weforge.forge.merge.merged_commit",
        crate::wait::MERGED_COMMIT,
    ]
    .iter()
    .any(|key| text(metadata, key).is_some_and(crate::wait::is_commit))
}

/// How a closed bead may end a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum End {
    Closed,
    Failed,
}

/// A `bead.closed` event's bead, and how it may end a build: none for any other
/// event, and for a bead that ends none.
///
/// A build ends when its root closes, whatever outcome it closed with: merged
/// only where it passed with a recorded merge commit, failed on `fail`, and
/// closed otherwise. A publish helper's root is a build end too, when it closes
/// passing after its build's root closed failed on a park: that build's root
/// never closes again, so the helper's close is the only word of it.
fn closed_of(event: &Value) -> Option<(&Value, End)> {
    if event["type"] != "bead.closed" {
        return None;
    }
    let payload = event.get("payload")?;
    let bead = payload.get("bead").unwrap_or(payload);
    let metadata = &bead["metadata"];
    if metadata.get("gc.attempt").is_some() {
        return None;
    }
    let workflow = metadata["gc.kind"] == "workflow";
    if metadata["gc.outcome"] == "fail" && (workflow || metadata.get("gc.root_bead_id").is_some()) {
        return Some((bead, End::Failed));
    }
    let top_root = workflow
        && metadata.get("gc.root_bead_id").is_none()
        && metadata.get("gc.drain_control_id").is_none();
    if !top_root {
        return None;
    }
    // A publish helper's own close matters only on pass (after a failed build
    // root) or on fail (caught above); a skipped or canceled helper is left to
    // its build root.
    if metadata.get("weforge.publish.caller_root").is_some() && metadata["gc.outcome"] != "pass" {
        return None;
    }
    Some((bead, End::Closed))
}
