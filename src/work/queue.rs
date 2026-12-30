//! The queue: the pieces of work that can start, in order, and what every other
//! open feature that nobody works on waits for.
//!
//! A piece is a feature's open brainstorm or plan, or, once both are closed,
//! each bead at the top of the feature that is not closed: a part, or a task
//! filed straight under its epic. It can start when nobody holds it or
//! anything beneath it and nothing it waits for is left. The card reads the
//! queue from every bead, and the sweep, which tells the Mayor when a piece's
//! last wait is met, from those that are not closed.

use std::collections::{BTreeSet, HashMap, HashSet};

use serde::Serialize;
use serde_json::Value;

use super::pipeline::{change_slug, edges, has_label, labels, member, parent, text};
use crate::clock::Utc;
use crate::wait;

/// A piece of work that can start.
#[derive(Serialize)]
pub struct Piece<'a> {
    /// The feature's slug, where it has one.
    pub feature: Option<&'a str>,
    /// The rig whose scope holds the bead; the city's where there is none.
    pub rig: Option<&'a str>,
    pub bead: &'a str,
    pub title: &'a str,
    pub priority: u64,
    /// Whether it, or its feature, names another bead that it waited for.
    #[serde(skip)]
    pub waited: bool,
}

/// An open feature that nobody works on and that has no piece to start, or one
/// with a part whose order nobody recorded.
#[derive(Serialize)]
pub struct Idle<'a> {
    /// The feature's slug, or its epic's title where it has none.
    pub feature: &'a str,
    /// What it waits for: beads, dates, and words for the rest.
    pub waits: BTreeSet<String>,
    /// Its parts with no order on record.
    pub unordered: Vec<&'a str>,
}

#[derive(Serialize)]
pub struct Queue<'a> {
    #[serde(rename = "ready")]
    pub pieces: Vec<Piece<'a>>,
    pub idle: Vec<Idle<'a>>,
}

/// The beads of every scope, by ID and by parent.
pub struct Rows<'a> {
    now: Utc,
    /// Whether closed beads are among them, so that one not there is not read
    /// and not closed.
    closed: bool,
    beads: HashMap<&'a str, (&'a Value, Option<&'a str>)>,
    children: HashMap<&'a str, Vec<&'a Value>>,
    /// The tasks and the parts an open build works on, which may have closed.
    building: HashSet<&'a str>,
    /// The rigs with an open build whose convoy is not among the beads: it
    /// closes with its last task, before the build's review and its publish.
    unplaced: HashSet<Option<&'a str>>,
}

impl<'a> Rows<'a> {
    /// The rows of `beads` with no closed one among them.
    pub(crate) fn open(
        beads: impl Iterator<Item = (Option<&'a str>, &'a Value)>,
        now: Utc,
    ) -> Self {
        Rows::new(beads, false, now)
    }

    /// `beads` are each bead with its rig's name, none for the city's.
    pub fn new(
        beads: impl Iterator<Item = (Option<&'a str>, &'a Value)>,
        closed: bool,
        now: Utc,
    ) -> Self {
        let mut rows = Rows {
            now,
            closed,
            beads: HashMap::new(),
            children: HashMap::new(),
            building: HashSet::new(),
            unplaced: HashSet::new(),
        };
        for (rig, bead) in beads {
            if let Some(id) = text(bead, "id") {
                rows.beads.insert(id, (bead, rig));
            }
            if let Some(parent) = parent(bead) {
                rows.children.entry(parent).or_default().push(bead);
            }
        }
        for (root, rig) in rows.beads.values() {
            let metadata = &root["metadata"];
            if root["status"] == "closed" || metadata["gc.kind"] != "workflow" {
                continue;
            }
            rows.building.extend(text(metadata, "weforge.publish.part"));
            let convoy = text(metadata, "gc.input_convoy_id");
            match convoy.map(|convoy| rows.beads.get(convoy)) {
                Some(Some((convoy, _))) => rows.building.extend(edges(convoy, "tracks")),
                Some(None) => _ = rows.unplaced.insert(*rig),
                None => (),
            }
        }
        rows
    }

    fn met(&self, on: &str, merged: bool) -> bool {
        match self.beads.get(on) {
            Some((on, _)) => {
                on["status"] == "closed"
                    || merged && text(&on["metadata"], wait::MERGED_COMMIT).is_some()
            }
            None => !self.closed,
        }
    }

    /// The beads of `weforge.wait.for` on `bead` that are still to come.
    pub fn awaited(&self, bead: &Value) -> Result<Vec<String>, String> {
        let entries = wait::waits_for(bead)?.unwrap_or_default().into_iter();
        Ok(entries
            .filter(|entry| !self.met(&entry.bead, entry.merged))
            .map(|entry| entry.bead)
            .collect())
    }

    /// What `bead` waits for and has not got: beads, dates, and its owner.
    pub fn waits(&self, bead: &Value) -> BTreeSet<String> {
        let mut waits: BTreeSet<String> = edges(bead, "blocks")
            .filter(|on| !self.met(on, false))
            .map(String::from)
            .collect();
        let awaited = self.awaited(bead);
        waits.extend(awaited.unwrap_or_else(|_| vec![UNREADABLE.into()]));
        for key in ["due_at", "defer_until"] {
            if let Some(Ok(at)) = text(bead, key).map(Utc::parse)
                && at > self.now
            {
                waits.insert(at.to_string());
            }
        }
        if wait::waits_on(bead).is_some() {
            waits.insert("an answer".into());
        }
        waits
    }

    /// The rigs' parts of the feature `slug`.
    pub(crate) fn parts(&self, slug: &str) -> impl Iterator<Item = &'a Value> {
        let beads = self.beads.values();
        beads.filter_map(move |(bead, rig)| (rig.is_some() && is_part(bead, slug)).then_some(*bead))
    }

    /// Whether somebody holds `bead` or a bead beneath it.
    fn held(&self, bead: &Value) -> bool {
        bead["status"] != "closed" && text(bead, "assignee").is_some()
            || text(bead, "id").is_some_and(|id| self.building.contains(id))
            || self.children(bead).any(|child| self.held(child))
    }

    /// Whether a build in the rig of the bead `id` works on a part not known.
    pub fn unplaced(&self, id: &str) -> bool {
        let bead = self.beads.get(id);
        bead.is_some_and(|(_, rig)| self.unplaced.contains(rig))
    }

    fn children(&self, bead: &Value) -> impl Iterator<Item = &'a Value> {
        let children = text(bead, "id").and_then(|id| self.children.get(id));
        children.into_iter().flatten().copied()
    }

    /// What `bead` waits for, and its status where that is one that stops it.
    fn halts(&self, bead: &Value) -> BTreeSet<String> {
        let mut halts = self.waits(bead);
        let status = text(bead, "status");
        halts.extend(
            status
                .filter(|on| ["blocked", "deferred"].contains(on))
                .map(String::from),
        );
        halts
    }

    /// What keeps `bead` from starting: that, and the same of its open children
    /// where each of them waits.
    fn stops(&self, bead: &Value) -> BTreeSet<String> {
        let mut stops = self.halts(bead);
        let open = self
            .children(bead)
            .filter(|child| child["status"] != "closed")
            .map(|child| self.stops(child));
        let beneath: Vec<_> = open.collect();
        if beneath.iter().all(|stops| !stops.is_empty()) {
            stops.extend(beneath.into_iter().flatten());
        }
        stops
    }

    pub fn queue(&self) -> Queue<'a> {
        let mut pieces = Vec::new();
        let mut idle = Vec::new();
        for (epic, rig) in self.beads.values().copied() {
            let priority = epic["priority"].as_u64().unwrap_or(4);
            if parent(epic).is_some() || epic["status"] == "closed" {
                continue;
            }
            if epic["issue_type"] != "epic" {
                // Filed on its own: an urgent finding, or a delivery that
                // carries the work of several features.
                let expedite = epic["metadata"]["weforge.stage"] == "expedite";
                if (expedite || rig.is_none() && has_label(epic, "deploy"))
                    && !self.held(epic)
                    && self.stops(epic).is_empty()
                {
                    let priority = if expedite { 0 } else { priority };
                    pieces.push((!expedite, self.piece(epic, change_slug(epic), priority)));
                }
                continue;
            }
            if rig.is_some() || priority > 3 {
                continue;
            }
            let (phases, mut tops): (Vec<_>, Vec<_>) = self
                .children(epic)
                .partition(|child| phase(child).is_some());
            let feature = change_slug(epic);
            tops.extend(feature.into_iter().flat_map(|slug| self.parts(slug)));
            // An older feature may still have a phase that is no longer worked.
            tops.retain(|top| {
                top["status"] != "closed" && !labels(top).any(|label| label.starts_with("phase:"))
            });
            let step = (0..PHASES.len()).find_map(|at| {
                let mut open = phases.iter().filter(|bead| bead["status"] != "closed");
                open.find(|bead| phase(bead) == Some(at)).copied()
            });
            let building = step.is_none_or(|step| phase(step) == Some(PHASES.len() - 1));
            let own: HashSet<&str> = std::iter::once(epic)
                .chain(tops.iter().copied())
                .chain(phases.iter().copied())
                .flat_map(|bead| self.children(bead).chain([bead]))
                .filter_map(|bead| text(bead, "id"))
                .collect();
            // An epic or a build's phase may wait for its own beads to close,
            // which holds none of them. A closed one may not have been listed.
            let beneath = format!("{}.", text(epic, "id").unwrap_or_default());
            let other = |on: &String| !own.contains(on.as_str()) && !on.starts_with(&beneath);
            let whole = || [Some(epic), step].into_iter().flatten();
            let above: BTreeSet<String> = whole()
                .flat_map(|bead| self.halts(bead))
                .filter(other)
                .collect();
            let waited = whole().flat_map(named).any(|on| other(&on));
            if !building || tops.is_empty() {
                tops = step.into_iter().collect();
            }
            let started = phases.iter().any(|bead| bead["status"] != "open");
            let mut worked =
                text(epic, "assignee").is_some() || step.is_some_and(|step| self.held(step));
            if worked {
                continue;
            }
            let mut left = Idle {
                feature: feature.or(text(epic, "title")).unwrap_or_default(),
                waits: above.clone(),
                unordered: Vec::new(),
            };
            for top in tops {
                let part = member(top) && phase(top).is_none();
                // A merged part is to be settled, not built.
                if self.held(top)
                    || part && text(top, "id").is_some_and(|id| self.unplaced(id))
                    || text(&top["metadata"], wait::MERGED_COMMIT).is_some()
                {
                    worked = true;
                    continue;
                }
                let mut stops = self.stops(top);
                stops.extend(above.iter().cloned());
                if !stops.is_empty() {
                    left.waits.append(&mut stops);
                } else if part && !ordered(top) {
                    left.unordered.extend(text(top, "id"));
                } else {
                    worked = true;
                    let own = top["priority"].as_u64().unwrap_or(4);
                    let of_feature = part || phase(top).is_some();
                    let priority = if of_feature {
                        priority
                    } else {
                        own.max(priority)
                    };
                    let mut piece = self.piece(top, feature, priority);
                    piece.waited |= waited;
                    pieces.push((!started, piece));
                }
            }
            left.unordered.sort_unstable();
            if !worked || !left.unordered.is_empty() {
                idle.push((priority, left));
            }
        }
        pieces.sort_by_cached_key(|(quiet, piece)| {
            let made = text(self.beads[piece.bead].0, "created_at");
            (piece.priority, *quiet, made, piece.bead)
        });
        idle.sort_by_key(|(priority, idle)| (*priority, idle.feature));
        Queue {
            pieces: pieces.into_iter().map(|(_, piece)| piece).collect(),
            idle: idle.into_iter().map(|(_, idle)| idle).collect(),
        }
    }

    fn piece(&self, bead: &'a Value, feature: Option<&'a str>, priority: u64) -> Piece<'a> {
        let id = text(bead, "id").unwrap_or_default();
        Piece {
            feature,
            rig: self.beads.get(id).and_then(|(_, rig)| *rig),
            bead: id,
            title: text(bead, "title").unwrap_or_default(),
            priority,
            waited: !named(bead).is_empty(),
        }
    }
}

/// Whether `bead` is a part of the feature `slug`, where a rig holds it.
pub(crate) fn is_part(bead: &Value, slug: &str) -> bool {
    bead["issue_type"] == "epic" && member(bead) && has_label(bead, slug)
}

/// Whether the order of `part` is on record. `derive` writes the key last, so
/// that an edge alone is an order only on a part made by hand.
fn ordered(part: &Value) -> bool {
    let metadata = &part["metadata"];
    metadata.get(wait::FOR).is_some()
        || metadata.get("weforge.plan.part").is_none() && edges(part, "blocks").next().is_some()
}

/// The beads that `bead` waits for or waited for.
pub fn named(bead: &Value) -> Vec<String> {
    let entries = match wait::waits_for(bead) {
        Ok(entries) => entries.unwrap_or_default(),
        Err(_) => return vec![UNREADABLE.into()],
    };
    let entries = entries.into_iter().map(|entry| entry.bead);
    edges(bead, "blocks")
        .map(String::from)
        .chain(entries)
        .collect()
}

/// What stands for a recorded order that cannot be read.
const UNREADABLE: &str = "an order that cannot be read";

/// A feature's phases in order, as a label names them and as a title opens.
const PHASES: [(&str, &str); 3] = [
    ("phase:brainstorm", "Brainstorm: "),
    ("phase:plan", "Plan: "),
    ("phase:build", "Build: "),
];

/// Which phase a child of a feature's epic is, by its label, or by its title
/// where it has no label that names a phase or a part.
fn phase(bead: &Value) -> Option<usize> {
    PHASES.iter().position(|(label, opening)| {
        has_label(bead, label)
            || text(bead, "title").is_some_and(|title| title.starts_with(opening))
                && !labels(bead).any(|label| label.contains(':'))
    })
}
