//! What ended, what can start, what waits on nobody and what no list shows.

use std::collections::HashSet;
use std::fs;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::builds::{End, build_of, closed_of};
use super::{MAYOR, Miss, Out, Reads, State, Told, need};
use crate::capacity::pipeline::{change_slug, parent};
use crate::capacity::queue::{Rows, is_part, phase};
use crate::capacity::table::{self, Table};
use crate::city::{Beads, City, text};
use crate::clock::Utc;
use crate::close::text_or_number;
use crate::policy::resolve::{model_at, tier_of};
use crate::workflow::{self, StoreRead, bd, rig_of};

/// Startable work with room for it, and no session started for this long.
const NOTHING_STARTS: u64 = 3 * 60 * 60;
/// An account's reading older than this is no reading of it.
const OLD_READING: i64 = 30 * 60;

/// A close that may end a build, until it is judged.
#[derive(Serialize, Deserialize)]
pub(super) struct Closed {
    bead: Value,
    failed: bool,
}

impl Closed {
    /// The close a `bead.closed` event's payload, or a closed bead, tells of,
    /// where it may end a build.
    pub(super) fn of(payload: &Value) -> Option<Closed> {
        closed_of(payload).map(|(bead, end)| Closed {
            bead: bead.clone(),
            failed: end == End::Failed,
        })
    }

    fn tell(&self, city: &City<'_>, rigs: &Value, out: &mut Out) -> Result<(), String> {
        let end = match self.failed {
            true => End::Failed,
            false => End::Closed,
        };
        let Some((root, merged)) = build_of(city, &self.bead, end, rigs)? else {
            return Ok(());
        };
        let id = text(&root, "id").ok_or("a build's root has no ID")?;
        let rig = rig_of(id, rigs)?.1;
        let slug = workflow::slug(city, &root, rigs)?;
        // One failure is one line, whatever closes beneath the root. A publish
        // helper's pass is a new end after its build's failure.
        let key = match merged {
            true => format!("build:{id}:merged"),
            false
                if !self.failed
                    && !self.bead["metadata"]["weforge.publish.caller_root"].is_null() =>
            {
                format!("build:{id}:published")
            }
            false => format!("build:{id}"),
        };
        let how = match (merged, end) {
            (true, _) => "merged",
            (false, End::Closed) => "closed unmerged",
            (false, End::Failed) => "failed",
        };
        let line = match &slug {
            Some(slug) => format!("{slug}: a build {how} in {rig}."),
            None => format!("A build {how} in {rig}."),
        };
        let found = out.tell(key, MAYOR, line).held().bead(id);
        found.piece = slug;
        Ok(())
    }
}

/// Each build that ended: by the closes the log gave, and after a gap in it by
/// those the stores give.
pub(super) fn ended(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let rigs = need(&reads.rigs)?;
    if let Some(after) = state.gap.clone() {
        for rig in rigs["rigs"].as_array().into_iter().flatten() {
            let name = text(rig, "name").filter(|_| rig["hq"] != true);
            let mut args = bd(name);
            args.extend(["list", "--json", "-n", "0", "--include-ephemeral"]);
            args.extend(["--status", "closed", "--closed-after", &after]);
            let closed = city.list(&args, "closed beads")?;
            state.closed.extend(closed.iter().filter_map(Closed::of));
        }
        state.gap = None;
    }
    let mut fault = None;
    state.closed.retain(|closed| {
        let told = closed.tell(city, rigs, out);
        let unread = told.is_err();
        fault = fault.take().or(told.err());
        unread
    });
    // A build stays told until something follows it.
    let beads = need(&reads.beads)?;
    let rows = Rows::new(beads.rows(), false, reads.now);
    for (key, told) in &state.told {
        if key.starts_with("build:") && !followed(&rows, beads, told) {
            out.keep(key);
        }
    }
    Ok(fault.map_or(Ok(()), Err)?)
}

/// Whether the piece of a build that ended is closed, was taken up or is built
/// again since it was told.
fn followed(rows: &Rows, beads: &Beads, told: &Told) -> bool {
    let open = |id: &str| beads.all.iter().any(|bead| text(bead, "id") == Some(id));
    // While its root is open, the build has not ended.
    if told.ids.first().is_some_and(|root| open(root)) {
        return false;
    }
    let parts: HashSet<&str> = told
        .piece
        .iter()
        .flat_map(|slug| rows.parts(slug))
        .filter_map(|part| text(part, "id"))
        .collect();
    let since = |bead: &Value, key: &str| {
        text(bead, key).is_some_and(|at| Utc::parse(at).is_ok_and(|at| at.0 > told.at))
    };
    let of_part = |id: Option<&str>| id.is_some_and(|id| parts.contains(id));
    parts.is_empty()
        || beads.all.iter().any(|bead| {
            let built = since(bead, "created_at")
                && of_part(text(&bead["metadata"], "weforge.publish.part"));
            let taken = text(bead, "assignee").is_some()
                && since(bead, "started_at")
                && (of_part(text(bead, "id")) || of_part(parent(bead)));
            built || taken
        })
}

/// A blocked step of a build.
pub(crate) struct Park<'a> {
    pub(crate) id: &'a str,
    /// How many times it has parked.
    pub(crate) count: String,
    workflow: &'a str,
}

impl<'a> Park<'a> {
    /// `bead`'s park; none where it is no step of a workflow.
    pub(crate) fn of(bead: &'a Value) -> Result<Option<Park<'a>>, String> {
        let metadata = &bead["metadata"];
        let Some(workflow) = text(metadata, "gc.root_bead_id") else {
            return Ok(None);
        };
        Ok(Some(Park {
            id: text(bead, "id").ok_or("blocked step has no ID")?,
            count: text_or_number(&metadata["weforge.park.count"]).unwrap_or_else(|| "0".into()),
            workflow,
        }))
    }

    /// The change of the park, where no open mail of `open`, the Mayor's mail
    /// keys, says it from the step's own lane.
    pub(crate) fn unmailed(
        &self,
        store: &impl StoreRead,
        bead: &Value,
        rigs: &Value,
        open: &HashSet<&str>,
    ) -> Result<Option<Option<String>>, String> {
        let Park { id, count, .. } = self;
        let root = workflow::build_root(store, bead, rigs)?;
        let root_id = text(&root, "id").ok_or("blocked step's build has no ID")?;
        let workflow = match self.workflow == root_id {
            true => root.clone(),
            false => store.show(self.workflow, rigs)?,
        };
        let resumed = text(&workflow["metadata"], "weforge.publish.resumed_at").unwrap_or("none");
        // The publish lane's own mail of the park is open: marking it read
        // adds a label without closing it.
        let lanes = [
            format!("weforge.parked:{id}:{count}"),
            format!("weforge.publish.parked:{}:{resumed}", self.workflow),
            format!("weforge.build.drain_failed:{root_id}"),
        ];
        if lanes.iter().any(|lane| open.contains(lane.as_str())) {
            return Ok(None);
        }
        Ok(Some(workflow::slug(store, &root, rigs)?))
    }
}

/// Each blocked step that no open mail of its own lane tells of.
pub(super) fn blocked(
    city: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let (rigs, beads, mail) = (need(&reads.rigs)?, need(&reads.beads)?, need(&reads.mail)?);
    let open: HashSet<&str> = mail
        .iter()
        .filter(|mail| text(mail, "assignee") == Some(MAYOR))
        .filter_map(|mail| text(&mail["metadata"], "mail.dedup_key"))
        .collect();
    for bead in beads.all.iter().filter(|bead| bead["status"] == "blocked") {
        let Some(park) = Park::of(bead)? else {
            continue;
        };
        let key = format!("blocked:{}:{}", park.id, park.count);
        if state.told.contains_key(&key) {
            out.keep(&key);
            continue;
        }
        let Some(slug) = park.unmailed(city, bead, rigs, &open)? else {
            continue;
        };
        let rig = rig_of(park.id, rigs)?.1;
        let slug = slug.map(|slug| format!("{slug}: ")).unwrap_or_default();
        let line = format!("{slug}a step is blocked in {rig}.");
        out.tell(key, MAYOR, line).bead(park.id);
    }
    Ok(())
}

/// The rig of a row, as a line names it.
pub(super) fn place(rig: Option<&str>) -> &str {
    rig.unwrap_or("the city")
}

/// Work that two runs in a row find startable with nobody on it.
pub(super) fn startable(
    _: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let rows = Rows::new(need(&reads.beads)?.rows(), false, reads.now);
    for piece in rows.queue().pieces {
        let key = format!("start:{}", piece.bead);
        if out.again(&key) || state.told.contains_key(&key) {
            let feature = piece.feature.unwrap_or("Work of no one feature");
            let rig = place(piece.rig);
            let line = format!("{feature}: work can start in {rig}, and nobody has it.");
            out.tell(key, MAYOR, line).bead(piece.bead);
        }
    }
    // One whose place cannot be told for now stays as it was.
    for key in state.told.keys() {
        if key
            .strip_prefix("start:")
            .is_some_and(|id| rows.unplaced(id))
        {
            out.keep(key);
        }
    }
    Ok(())
}

/// A hand or a pool worker that starts ends the spell in which nothing did.
pub(super) fn woke(state: &mut State, alias: &str) {
    if !crate::standing::NAMES.contains(&alias) && !alias.ends_with("control-dispatcher") {
        state.since.remove("idle:");
        state.told.remove("idle:");
    }
}

/// Startable work with room for it for three hours, and no session started:
/// told once, until one starts.
pub(super) fn nothing_starts(
    city: &City<'_>,
    reads: &Reads,
    _: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let beads = need(&reads.beads)?;
    out.keep("idle:");
    let rows = Rows::new(beads.rows(), false, reads.now);
    let pieces = rows.queue().pieces;
    if pieces.is_empty() {
        return Ok(());
    }
    let room = room(city, reads.now)?;
    let table = table::load(city.city)?;
    let mut any = false;
    for piece in pieces {
        let bead = beads
            .all
            .iter()
            .find(|bead| text(bead, "id") == Some(piece.bead));
        let kind = match bead.and_then(phase) {
            Some(0) => "design",
            Some(1) => "plan",
            _ => "implement",
        };
        let may = may_run(&table, kind)?;
        any |= room
            .iter()
            .any(|(account, room)| *room > 0 && may.contains(&account.as_str()));
    }
    if any && reads.now.0.saturating_sub(out.since("idle:")) >= NOTHING_STARTS {
        let line = "Work could start for 3 hours, with room for it, and no session has started.";
        out.tell("idle:".into(), MAYOR, line.into()).held();
    }
    Ok(())
}

/// The accounts that may do work of `kind`: the one the city ties it to, or
/// each with a model at its tier.
fn may_run<'a>(table: &'a Table, kind: &str) -> Result<Vec<&'a str>, String> {
    let (tier, ..) = tier_of(table, kind)?;
    Ok(
        match table
            .kinds
            .get(kind)
            .and_then(|kind| kind.provider.as_deref())
        {
            Some(tie) => vec![tie],
            None => table
                .providers
                .keys()
                .map(String::as_str)
                .filter(|provider| model_at(table, tier, provider).is_some())
                .collect(),
        },
    )
}

/// Each account's room, from the newest line of the model programs' readings,
/// for those read in the last half hour.
fn room(city: &City<'_>, now: Utc) -> Result<Vec<(String, u64)>, String> {
    let path = city.city.join(".gc/weforge-models/readings.jsonl");
    let text_of = fs::read_to_string(&path)
        .map_err(|error| format!("the accounts' readings cannot be read: {error}"))?;
    let newest = text_of.lines().next_back().unwrap_or_default();
    let line: Value = serde_json::from_str(newest)
        .map_err(|_| "the newest line of the accounts' readings is not JSON")?;
    let room: Vec<(String, u64)> = line["accounts"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|account| {
            text(account, "read_at")
                .and_then(|at| Utc::parse(at).ok())
                .is_some_and(|at| now.since(at) <= OLD_READING)
        })
        .filter_map(|account| {
            Some((
                text(account, "account")?.to_owned(),
                account["room"].as_u64()?,
            ))
        })
        .collect();
    match room.is_empty() {
        true => Err("no account's room was read in the last 30 minutes".into()),
        false => Ok(room),
    }
}

/// Parts the queue ties to no open feature, features and parts set aside with
/// no wait that can end, and parts with no recorded order. The findings and
/// tasks that lie free are only counted, for the standing list.
pub(super) fn unlisted(
    _: &City<'_>,
    reads: &Reads,
    state: &mut State,
    out: &mut Out,
) -> Result<(), Miss> {
    let beads = need(&reads.beads)?;
    let rows = Rows::new(beads.rows(), false, reads.now);
    let top = |bead: &Value| bead["issue_type"] == "epic" && parent(bead).is_none();
    let features: Vec<&str> = beads
        .rows()
        .filter(|(rig, bead)| rig.is_none() && top(bead))
        .filter_map(|(_, bead)| change_slug(bead))
        .collect();
    let mut free = 0;
    for (rig, bead) in beads.rows() {
        let Some(id) = text(bead, "id") else {
            continue;
        };
        let waits = rows.waits(bead);
        if !top(bead) {
            free += usize::from(
                parent(bead).is_none()
                    && bead["status"] == "open"
                    && bead["issue_type"] != "epic"
                    && text(bead, "assignee").is_none()
                    && waits.is_empty(),
            );
            continue;
        }
        let named = change_slug(bead)
            .map(|slug| format!("{slug}: "))
            .unwrap_or_default();
        if rig.is_some() && !features.iter().any(|slug| is_part(bead, slug)) {
            let rig = place(rig);
            let line =
                format!("{named}a part in {rig} is tied to no open feature, so no list has it.");
            out.tell(format!("unlisted:part:{id}"), MAYOR, line)
                .bead(id);
        }
        if matches!(text(bead, "status"), Some("blocked" | "deferred")) && waits.is_empty() {
            let what = if rig.is_some() { "part" } else { "feature" };
            let line = format!("{named}a {what} is set aside, and names no wait that can end.");
            out.tell(format!("unlisted:aside:{id}"), MAYOR, line)
                .bead(id);
        }
    }
    for idle in rows.queue().idle {
        for part in idle.unordered {
            let line = format!(
                "{}: a part has no recorded order, so the queue holds it back.",
                idle.feature
            );
            out.tell(format!("unlisted:order:{part}"), MAYOR, line)
                .bead(part);
        }
    }
    state.free = free;
    Ok(())
}
