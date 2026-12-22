//! The queue: the ready pieces of work in order, the state of every open
//! change, and what strands the ones that are stranded.
//!
//! This module reads no file, runs no process, and asks no clock. The card and
//! the sweep gather [`Facts`] for it and print or mail its answer, and neither
//! judges for itself. The two hold different views of the stores: the card
//! lists closed beads and asks nothing, and the sweep lists none, so it is told
//! what to look up and keeps the answers in [`Known`].

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::pipeline::{Scope, Stores, has_label, labels, member, parent, text};
use crate::charge::{Phase, hand_session, is_hand_alias, session_phase};
use crate::clock::Utc;
use crate::wait::{self, Entry, Record, Until};
use crate::workflow::{self, StoreRead};

/// An epic with no phase is asked about again after this many seconds.
const ASK_AGAIN: u64 = 24 * 60 * 60;

/// A bead, an epic, or a build that could not be read, after this many.
const RETRY: u64 = 60 * 60;

/// What the queue is read from.
pub struct Facts<'a> {
    /// Beads not closed, deferred ones among them. Closed ones too where
    /// `closed` says so.
    pub stores: &'a Stores,
    /// Whether the stores list closed beads, so that a missing ID is a bead no
    /// scope holds and not one that may be closed.
    pub closed: bool,
    /// The scopes that could not be read, as `pipeline::read` names them.
    pub unreadable: &'a [String],
    /// `gc session list`'s rows, where they were read.
    pub sessions: Option<&'a [Value]>,
    pub known: &'a Known,
    /// When the sweep first found each piece and finding, by its key.
    pub since: &'a BTreeMap<String, Utc>,
    pub quiet: u64,
    pub now: Utc,
}

/// What lookups have answered, kept by the sweep across runs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Known {
    /// A closed bead that an entry names, and whether it merged.
    pub closed: BTreeMap<String, bool>,
    /// The epics that have had a phase bead.
    pub changes: BTreeSet<String>,
    /// The part's ID of a build's root that the rows do not give; empty where
    /// the lookup found that the root is no build.
    pub builds: BTreeMap<String, String>,
    /// When a question with no lasting answer was last asked, by its key.
    pub asked: BTreeMap<String, Asked>,
}

/// `none`: the store answered that an epic has no phase. `failed`: no answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Asked {
    pub at: String,
    pub answer: NoAnswer,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoAnswer {
    None,
    Failed,
}

/// One thing to look up in the stores.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ask {
    Bead(String),
    Epic(String),
    Build(String),
}

impl Ask {
    /// The question's key in [`Known::asked`].
    pub fn key(&self) -> String {
        match self {
            Ask::Bead(id) => format!("bead:{id}"),
            Ask::Epic(id) => format!("epic:{id}"),
            Ask::Build(id) => format!("build:{id}"),
        }
    }
}

/// One wait of a bead that is not met.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wait {
    /// A blocking edge to a bead that is not closed.
    Edge(String),
    /// An entry of `weforge.wait.for`.
    Entry(String),
    /// A proposal whose merge has not been read.
    Owner,
    /// A due date ahead, or a deferred bead's defer date.
    Date,
    /// An entry that nothing can meet, or a value that cannot be read.
    Broken(String),
    /// An edge or an entry that has not been read.
    Unknown(String),
}

/// An open build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// Its root's ID.
    pub root: String,
    /// The rig it occupies.
    pub rig: String,
    /// The part it works, where that is known.
    pub part: Option<String>,
    /// Whether a blocked step's ancestry ends at it.
    pub parked: bool,
}

/// A loop's phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    Brainstorm,
    Plan,
    Build,
    Deploy,
}

impl Stage {
    const ALL: [(Stage, &'static str, &'static str); 4] = [
        (Stage::Brainstorm, "brainstorm", "Brainstorm: "),
        (Stage::Plan, "plan", "Plan: "),
        (Stage::Build, "build", "Build: "),
        (Stage::Deploy, "deploy", "Deploy: "),
    ];
}

/// A child of a change's epic that stands for one of its phases.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseBead<'a> {
    pub bead: &'a Value,
    /// Its stage, where its one label or its title says one of the loop's.
    pub stage: Option<Stage>,
    /// Whether it has exactly one `phase:` label.
    pub labelled: bool,
}

/// A topmost bead of a change that is built or worked as one, not closed.
#[derive(Debug, Clone, PartialEq)]
pub struct Part<'a> {
    pub bead: &'a Value,
    /// Every bead beneath it, closed ones where they are listed.
    pub tasks: Vec<&'a Value>,
}

/// The beads of one change, by kind.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Beads<'a> {
    pub phases: Vec<PhaseBead<'a>>,
    /// The parts that are not closed.
    pub parts: Vec<Part<'a>>,
    /// The deploy tasks that are not closed, in a part or not.
    pub deploys: Vec<&'a Value>,
    /// The other beads that are not closed and lie in no part.
    pub loose: Vec<&'a Value>,
    /// Every bead of the change but its phases, closed ones among them.
    pub all: Vec<&'a Value>,
}

/// The facts indexed by scope and by ID.
pub struct Rows<'a> {
    facts: &'a Facts<'a>,
    scopes: Vec<Scope<'a>>,
    by_id: HashMap<&'a str, (usize, &'a Value)>,
}

impl<'a> Rows<'a> {
    pub fn new(facts: &'a Facts<'a>) -> Rows<'a> {
        let scopes: Vec<_> = std::iter::once(Scope::new("the city", &facts.stores.city, true))
            .chain(
                facts
                    .stores
                    .rigs
                    .iter()
                    .map(|(name, rows)| Scope::new(name, rows, false)),
            )
            .collect();
        let by_id = scopes
            .iter()
            .enumerate()
            .flat_map(|(at, scope)| scope.rows.iter().map(move |bead| (at, bead)))
            .filter_map(|(at, bead)| Some((text(bead, "id")?, (at, bead))))
            .collect();
        Rows {
            facts,
            scopes,
            by_id,
        }
    }

    pub fn bead(&self, id: &str) -> Option<&'a Value> {
        self.by_id.get(id).map(|(_, bead)| *bead)
    }

    /// The rig that holds the bead `id`, `None` for the city's scope.
    pub fn rig(&self, id: &str) -> Option<&'a str> {
        let (at, _) = self.by_id.get(id)?;
        (!self.scopes[*at].city).then_some(self.scopes[*at].name)
    }

    /// Every bead beneath `bead` in its own scope.
    fn beneath(&self, bead: &Value) -> Vec<&'a Value> {
        let Some(at) = text(bead, "id").and_then(|id| Some(self.by_id.get(id)?.0)) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let mut seen = HashSet::new();
        let mut next: Vec<&Value> = self.scopes[at].children(bead).to_vec();
        next.reverse();
        while let Some(child) = next.pop() {
            if seen.insert(text(child, "id")) {
                next.extend(self.scopes[at].children(child).iter().rev().copied());
                if let Some(id) = text(child, "id")
                    && let Some((_, row)) = self.by_id.get(id)
                {
                    found.push(*row);
                }
            }
        }
        found
    }

    /// The beads of the change whose epic is `epic`, whose slug is `slug`: the
    /// epic's descendants, and in each rig the beads with the slug and theirs.
    /// A finding of the fix lane is no bead of a change.
    pub fn beads_of(&self, epic: &Value, slug: Option<&str>) -> Beads<'a> {
        let mut beads = Beads::default();
        let children = self.scopes[0].children(epic);
        let mut phase_ids = HashSet::new();
        for child in children {
            if let Some(phase) = phase_of(child) {
                phase_ids.insert(text(child, "id"));
                beads.phases.push(phase);
            }
        }
        let mut found = self.beneath(epic);
        if let Some(slug) = slug {
            for scope in self.scopes.iter().filter(|scope| !scope.city) {
                for bead in scope.rows.iter().filter(|bead| has_label(bead, slug)) {
                    found.push(bead);
                    found.extend(self.beneath(bead));
                }
            }
        }
        let mut seen = HashSet::new();
        beads.all = found
            .into_iter()
            .filter(|bead| {
                let id = text(bead, "id");
                seen.insert(id) && !phase_ids.contains(&id) && !is_finding(bead)
            })
            .collect();

        let ids: HashSet<_> = beads
            .all
            .iter()
            .filter_map(|bead| text(bead, "id"))
            .collect();
        let mut in_parts = HashSet::new();
        for bead in &beads.all {
            let bead = *bead;
            let city = text(bead, "id").is_some_and(|id| self.rig(id).is_none());
            if bead["status"] != "closed"
                && !has_label(bead, "deploy")
                && parent(bead).is_none_or(|parent| !ids.contains(parent))
                && (member(bead) || (city && !self.scopes[0].children(bead).is_empty()))
            {
                let tasks: Vec<_> = self
                    .beneath(bead)
                    .into_iter()
                    .filter(|task| !is_finding(task))
                    .collect();
                in_parts.insert(text(bead, "id"));
                in_parts.extend(tasks.iter().map(|task| text(task, "id")));
                beads.parts.push(Part { bead, tasks });
            }
        }
        for bead in &beads.all {
            if bead["status"] == "closed" {
                continue;
            }
            if has_label(bead, "deploy") {
                beads.deploys.push(bead);
            } else if !in_parts.contains(&text(bead, "id")) {
                beads.loose.push(bead);
            }
        }
        beads
    }

    /// Whether a claim of `bead` is live: a hand's while its session is listed
    /// and not stopped, or while the bead changed less than the quiet limit
    /// ago, so that a hand being started is not read as absent; any other
    /// claim as long as it stands.
    pub fn live(&self, bead: &Value) -> bool {
        if !claimed(bead) {
            return false;
        }
        let Some(alias) = text(bead, "assignee").filter(|alias| is_hand_alias(alias)) else {
            return true;
        };
        let Some(sessions) = self.facts.sessions else {
            return true;
        };
        hand_session(sessions, alias)
            .is_some_and(|session| session_phase(session["state"].as_str()) != Phase::Stopped)
            || at(bead, "updated_at").is_some_and(|changed| {
                (self.facts.now.since(changed).max(0) as u64) < self.facts.quiet
            })
    }

    /// The open builds of the rigs.
    pub fn builds(&self) -> Vec<Build> {
        let mut builds = Vec::new();
        for scope in self.scopes.iter().filter(|scope| !scope.city) {
            // Each build's root, with the publish helper that names it.
            let mut roots: BTreeMap<&str, Option<&Value>> = BTreeMap::new();
            for bead in scope.rows {
                let metadata = &bead["metadata"];
                if bead["status"] == "closed" || metadata["gc.kind"] != "workflow" {
                    continue;
                }
                if let Some(caller) = text(metadata, "weforge.publish.caller_root") {
                    if self.bead(caller).is_none_or(|root| self.derived(root)) {
                        roots.insert(caller, Some(bead));
                    }
                } else if let Some(id) = text(bead, "id")
                    && self.derived(bead)
                {
                    roots.entry(id).or_insert(None);
                }
            }
            let parked: HashSet<String> = scope
                .rows
                .iter()
                .filter(|bead| {
                    bead["status"] == "blocked"
                        && text(&bead["metadata"], "gc.root_bead_id").is_some()
                })
                .filter_map(|step| {
                    let root = workflow::build_root(self, step, &Value::Null).ok()?;
                    text(&root, "id").map(String::from)
                })
                .collect();
            for (root, helper) in roots {
                if self
                    .facts
                    .known
                    .builds
                    .get(root)
                    .is_some_and(String::is_empty)
                {
                    continue;
                }
                builds.push(Build {
                    root: root.to_owned(),
                    rig: scope.name.to_owned(),
                    part: self.part_of_build(root, helper),
                    parked: parked.contains(root),
                });
            }
        }
        builds
    }

    /// Whether a workflow root is a build: its input convoy is one `derive`
    /// makes, or is not listed, as a closed one is not. A drain's unit is a
    /// step of a build and none itself.
    fn derived(&self, root: &Value) -> bool {
        let metadata = &root["metadata"];
        let Some(convoy) = text(metadata, "gc.input_convoy_id") else {
            return false;
        };
        text(metadata, "gc.drain_control_id").is_none()
            && self.bead(convoy).is_none_or(is_derived_convoy)
    }

    fn part_of_build(&self, root: &str, helper: Option<&Value>) -> Option<String> {
        let root_bead = self.bead(root);
        for bead in [root_bead, helper].into_iter().flatten() {
            if let Some(part) = text(&bead["metadata"], "weforge.publish.part") {
                return Some(part.to_owned());
            }
        }
        let tracked = root_bead
            .and_then(|bead| text(&bead["metadata"], "gc.input_convoy_id"))
            .and_then(|convoy| self.bead(convoy))
            .and_then(|convoy| {
                tracks(convoy)
                    .filter_map(|task| self.bead(task))
                    .find_map(parent)
            });
        tracked
            .map(String::from)
            .or_else(|| self.facts.known.builds.get(root).cloned())
    }

    /// The beads that a convoy `derive` makes tracks.
    pub fn derived_tasks(&self) -> HashSet<&'a str> {
        self.scopes
            .iter()
            .flat_map(|scope| scope.rows)
            .filter(|bead| is_derived_convoy(bead))
            .flat_map(tracks)
            .collect()
    }

    /// Every wait of `bead` that is not met. None hides another.
    pub fn waits(&self, bead: &Value) -> Vec<Wait> {
        let mut waits: Vec<Wait> = edges(bead)
            .filter_map(|(on, _)| self.edge(bead, on))
            .collect();
        let record = Record::parse(bead).0;
        if record.proposal.is_some() && record.merged.is_none() {
            waits.push(Wait::Owner);
        }
        match wait::waits_for(bead) {
            Ok(entries) => waits.extend(
                entries
                    .iter()
                    .flatten()
                    .filter_map(|entry| self.entry(entry)),
            ),
            Err(why) => waits.push(Wait::Broken(format!("{}: {why}", wait::FOR))),
        }
        let ahead = |key| at(bead, key).is_some_and(|date| date > self.facts.now);
        if ahead("due_at") || (bead["status"] == "deferred" && ahead("defer_until")) {
            waits.push(Wait::Date);
        }
        waits
    }

    /// A blocking edge of `bead` to `on`, where it is not met. An edge joins
    /// beads of one scope, so where that scope was read, a bead missing from it
    /// is closed.
    fn edge(&self, bead: &Value, on: &str) -> Option<Wait> {
        match self.bead(on) {
            Some(row) => (row["status"] != "closed").then(|| Wait::Edge(on.to_owned())),
            None => {
                let unread = text(bead, "id")
                    .and_then(|id| self.by_id.get(id))
                    .is_some_and(|(at, _)| {
                        let scope = self.scopes[*at].name;
                        self.facts.unreadable.iter().any(|name| name == scope)
                    });
                unread.then(|| Wait::Unknown(on.to_owned()))
            }
        }
    }

    /// An entry of `weforge.wait.for`, where it is not met. A row in the
    /// listing always wins over what is remembered.
    fn entry(&self, entry: &Entry) -> Option<Wait> {
        let on = entry.bead.as_str();
        let merged = entry.until == Until::Merged;
        let closed =
            |was_merged: bool| (merged && !was_merged).then(|| Wait::Broken(on.to_owned()));
        if let Some(row) = self.bead(on) {
            return if row["status"] == "closed" {
                closed(wait::is_merged(row))
            } else {
                (!(merged && wait::is_merged(row))).then(|| Wait::Entry(on.to_owned()))
            };
        }
        if !self.facts.closed {
            return match self.facts.known.closed.get(on) {
                Some(was_merged) => closed(*was_merged),
                None => Some(Wait::Unknown(on.to_owned())),
            };
        }
        // Every bead is listed, unless the scope that may hold this one could
        // not be read.
        let prefix = |id: &str| id.split_once('-').map(|(prefix, _)| prefix.to_owned());
        let of = prefix(on);
        let read = self
            .by_id
            .keys()
            .any(|id| prefix(id).is_some() && prefix(id) == of);
        Some(if read || self.facts.unreadable.is_empty() {
            Wait::Broken(on.to_owned())
        } else {
            Wait::Unknown(on.to_owned())
        })
    }

    /// Open, with no assignee, and with no wait of any kind.
    pub fn free(&self, bead: &Value) -> bool {
        bead["status"] == "open" && text(bead, "assignee").is_none() && self.waits(bead).is_empty()
    }

    /// What must be looked up before the next reading, and is due to be asked.
    /// A reading over the closed beads asks nothing.
    pub fn asks(&self) -> Vec<Ask> {
        if self.facts.closed {
            return Vec::new();
        }
        let known = self.facts.known;
        let mut asks = BTreeSet::new();
        for scope in &self.scopes {
            for bead in scope.rows.iter().filter(|bead| bead["status"] != "closed") {
                for entry in wait::waits_for(bead).ok().flatten().unwrap_or_default() {
                    if self.bead(&entry.bead).is_none() && !known.closed.contains_key(&entry.bead) {
                        asks.insert(Ask::Bead(entry.bead));
                    }
                }
            }
        }
        for epic in self.scopes[0].rows.iter().filter(|bead| open_epic(bead)) {
            if let Some(id) = text(epic, "id")
                && !known.changes.contains(id)
                && !self.scopes[0]
                    .children(epic)
                    .iter()
                    .any(|child| phase_of(child).is_some())
            {
                asks.insert(Ask::Epic(id.to_owned()));
            }
        }
        for build in self.builds() {
            if build.part.is_none() && !known.builds.contains_key(&build.root) {
                asks.insert(Ask::Build(build.root));
            }
        }
        asks.into_iter().filter(|ask| self.due(ask)).collect()
    }

    fn due(&self, ask: &Ask) -> bool {
        let Some(asked) = self.facts.known.asked.get(&ask.key()) else {
            return true;
        };
        let again = match asked.answer {
            NoAnswer::None => ASK_AGAIN,
            NoAnswer::Failed => RETRY,
        };
        Utc::parse(&asked.at).map_or(true, |at| (self.facts.now.since(at).max(0) as u64) >= again)
    }
}

/// The rows as the store that `workflow::build_root` follows. A bead that is
/// not listed ends the chain it is on.
impl StoreRead for Rows<'_> {
    fn json(&self, _: &[&str]) -> Result<Value, String> {
        Err("the queue reads no store".into())
    }

    fn show(&self, id: &str, _: &Value) -> Result<Value, String> {
        Ok(self
            .bead(id)
            .cloned()
            .unwrap_or_else(|| json!({"id": id, "metadata": {}})))
    }
}

/// A bead is claimed when it is in progress with an assignee, or is assigned to
/// a hand's alias.
pub fn claimed(bead: &Value) -> bool {
    bead["status"] != "closed"
        && text(bead, "assignee")
            .is_some_and(|alias| bead["status"] == "in_progress" || is_hand_alias(alias))
}

/// The phase a child of a change's epic stands for: by its `phase:` label, or,
/// for a task with no `member:` or `deploy` label, by how its title opens.
fn phase_of(bead: &Value) -> Option<PhaseBead<'_>> {
    let named: Vec<_> = labels(bead)
        .filter_map(|label| label.strip_prefix("phase:"))
        .collect();
    let (stage, labelled) = match named[..] {
        [] => {
            if bead["issue_type"] != "task" || member(bead) || has_label(bead, "deploy") {
                return None;
            }
            let title = text(bead, "title")?;
            let (stage, ..) = Stage::ALL
                .into_iter()
                .find(|(_, _, opening)| title.starts_with(opening))?;
            (Some(stage), false)
        }
        [name] => (
            Stage::ALL
                .into_iter()
                .find(|(_, label, _)| *label == name)
                .map(|(stage, ..)| stage),
            true,
        ),
        _ => (None, false),
    };
    Some(PhaseBead {
        bead,
        stage,
        labelled,
    })
}

/// A finding of the fix lane, which is no bead of a change.
fn is_finding(bead: &Value) -> bool {
    bead["metadata"].get("weforge.stage").is_some() || has_label(bead, "finding")
}

/// An epic of the city's scope with no parent, not closed, at P0 to P3.
fn open_epic(bead: &Value) -> bool {
    bead["issue_type"] == "epic"
        && parent(bead).is_none()
        && bead["status"] != "closed"
        && bead["priority"]
            .as_u64()
            .is_some_and(|priority| priority <= 3)
}

fn is_derived_convoy(bead: &Value) -> bool {
    bead["metadata"]["gc.plan.kind"] == "convoy"
}

/// The dependencies of a listed bead of the kind `kind`: the other end, and
/// when the edge was made.
fn dependencies<'a>(
    bead: &'a Value,
    kind: &'static str,
) -> impl Iterator<Item = (&'a str, Option<Utc>)> {
    bead["dependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(move |edge| {
            edge["type"] == kind
                && (edge.get("issue_id").is_none() || edge["issue_id"] == bead["id"])
        })
        .filter_map(|edge| Some((text(edge, "depends_on_id")?, at(edge, "created_at"))))
}

fn edges(bead: &Value) -> impl Iterator<Item = (&str, Option<Utc>)> {
    dependencies(bead, "blocks")
}

fn tracks(convoy: &Value) -> impl Iterator<Item = &str> {
    dependencies(convoy, "tracks").map(|(task, _)| task)
}

fn at(value: &Value, key: &str) -> Option<Utc> {
    Utc::parse(text(value, key)?).ok()
}
