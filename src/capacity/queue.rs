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
    /// The parts with no open task that were found to have closed ones.
    pub tasks: BTreeSet<String>,
    /// The parent of a closed bead that a deploy task's edge names, empty
    /// where it has none.
    pub parents: BTreeMap<String, String>,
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
    /// Whether a part for which no task is listed has closed ones.
    Tasks(String),
}

impl Ask {
    /// The question's key in [`Known::asked`].
    pub fn key(&self) -> String {
        match self {
            Ask::Bead(id) => format!("bead:{id}"),
            Ask::Epic(id) => format!("epic:{id}"),
            Ask::Build(id) => format!("build:{id}"),
            Ask::Tasks(id) => format!("tasks:{id}"),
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
}

impl Stage {
    const ALL: [(Stage, &'static str, &'static str); 3] = [
        (Stage::Brainstorm, "brainstorm", "Brainstorm: "),
        (Stage::Plan, "plan", "Plan: "),
        (Stage::Build, "build", "Build: "),
    ];
}

/// A child of a change's epic that stands for one of its phases.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PhaseBead<'a> {
    pub bead: &'a Value,
    /// Its stage, where its one label or its title says one of the loop's.
    pub stage: Option<Stage>,
    /// Whether it has exactly one `phase:` label.
    pub labeled: bool,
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

/// What one start begins, or one act of the Mayor's finishes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Expedite,
    Plan,
    Build,
    HandPart,
    Phase,
    Settle,
    Deploy,
    Wake,
    Fixes,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::Expedite => "expedite",
            Kind::Plan => "plan",
            Kind::Build => "build",
            Kind::HandPart => "hand-part",
            Kind::Phase => "phase",
            Kind::Settle => "settle",
            Kind::Deploy => "deploy",
            Kind::Wake => "wake",
            Kind::Fixes => "fixes",
        }
    }
}

/// A piece of work that can start.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// Its kind and its bead's ID, or a fix batch's repository. Never printed.
    pub key: String,
    pub kind: Kind,
    /// The beads it is made of: one, or a batch's findings. For the program
    /// alone, never printed.
    pub beads: Vec<String>,
    /// The first bead's title and labels, and the scope of each of `beads`
    /// once, from which the card words the command that finds them.
    pub title: String,
    pub labels: Vec<String>,
    pub scopes: Vec<Option<String>>,
    pub slug: Option<String>,
    /// The part's number in its plan, where it has one.
    pub part: Option<String>,
    /// The rig that holds the bead, `None` for the city's scope.
    pub rig: Option<String>,
    pub repository: Option<String>,
    /// The hand to wake, for `Kind::Wake`.
    pub alias: Option<String>,
    pub priority: u64,
    pub class: u8,
    /// Whether it is a piece of a change in motion.
    pub in_motion: bool,
    pub since: Option<Utc>,
    /// How many changes' epics are blocked by this piece's.
    pub holds: usize,
}

/// Where an open change stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Worked,
    Ready,
    Parked,
    Waits,
    Person,
    Stranded,
}

/// An open change.
#[derive(Debug, Clone, PartialEq)]
pub struct Change {
    /// The epic's ID. Never printed but by `lost`.
    pub epic: String,
    pub slug: Option<String>,
    pub title: String,
    pub priority: u64,
    pub state: State,
    pub parts: Vec<PartOrder>,
}

/// One part not closed, and whether its order is on record.
#[derive(Debug, Clone, PartialEq)]
pub struct PartOrder {
    pub part: Option<String>,
    pub repository: Option<String>,
    pub order: Order,
}

/// `Early`: its plan is not approved yet. `Lone`: it has no order to record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Order {
    Recorded,
    Missing,
    Broken,
    Lone,
    Early,
    Merged,
}

/// What strands a change, or will.
#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub class: Class,
    /// The epic's ID, and the beads it concerns. Never printed but by `lost`.
    pub epic: String,
    pub beads: Vec<String>,
    pub slug: Option<String>,
    /// The epic's title, for the card alone, where the slug cannot be read.
    pub title: String,
    /// Each part it concerns: its number where it has one, and its repository.
    pub parts: Vec<(Option<String>, Option<String>)>,
    pub since: Option<Utc>,
}

impl Finding {
    /// What the sweep keeps the finding's first sighting under. Never printed.
    pub fn key(&self) -> String {
        format!("{}:{}", self.class.name(), self.epic)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    PhaseLabel,
    SlugLabel,
    Order,
    WaitBroken,
    Unreadable,
    NoPart,
    PhasesClosed,
    Deferred,
    Idle,
}

impl Class {
    /// The class's word, as `lost` and the JSON give it.
    pub fn name(self) -> &'static str {
        match self {
            Class::PhaseLabel => "phase-label",
            Class::SlugLabel => "slug-label",
            Class::Order => "order",
            Class::WaitBroken => "wait-broken",
            Class::Unreadable => "unreadable",
            Class::NoPart => "no-part",
            Class::PhasesClosed => "phases-closed",
            Class::Deferred => "deferred",
            Class::Idle => "idle",
        }
    }

    /// What would mend it, naming no store ID.
    pub fn remedy(self) -> &'static str {
        match self {
            Class::PhaseLabel => "add `phase:<name>` to the phase's bead",
            Class::SlugLabel => "leave the epic one plain label, its slug",
            Class::Order => "record it from the plan, `wait --for` or `--for-none`",
            Class::WaitBroken => "name the right bead, or decide what follows",
            Class::Unreadable => "read the scope the card names",
            Class::NoPart => "close the phase on its merges, or make the parts the plan names",
            Class::PhasesClosed => {
                "close the epic on its evidence, or file the follow-up with its date"
            }
            Class::Deferred => "give it a date, or a wait",
            Class::Idle => "start its next piece, or record what it waits for",
        }
    }
}

/// The queue as read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Queue {
    /// The pieces in the queue's order.
    pub pieces: Vec<Piece>,
    pub changes: Vec<Change>,
    pub findings: Vec<Finding>,
    /// The open epics that are outside the loop.
    pub outside: usize,
    /// Accepted findings whose repository cannot be told.
    pub unplaced: usize,
    /// The questions to put now.
    pub asks: Vec<Ask>,
    /// The questions with no answer yet: those to put, and those that failed
    /// and are not due again.
    pub unanswered: usize,
}

/// What a suspended hand's bead says it waits for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Named {
    /// It names no wait.
    No,
    /// A named wait is not met, or not read.
    Unmet,
    /// Every named wait is met.
    Met,
}

/// How many findings one fix batch takes.
const BATCH: usize = 5;

/// What the title of a fix batch's bead opens with.
const FIX_BATCH: &str = "Fix batch: ";

/// What is known of a part's tasks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tasks {
    None,
    Open,
    AllClosed,
    Unknown,
}

/// One change as the rules see it.
struct View<'a> {
    epic: &'a Value,
    id: &'a str,
    slug: Option<&'a str>,
    priority: u64,
    beads: Beads<'a>,
}

impl<'a> View<'a> {
    /// The first phase bead of `stage` that is not closed.
    fn open_phase(&self, stage: Stage) -> Option<PhaseBead<'a>> {
        self.beads
            .phases
            .iter()
            .find(|phase| phase.stage == Some(stage) && phase.bead["status"] != "closed")
            .copied()
    }

    /// Its plan is not approved yet.
    fn early(&self) -> bool {
        self.open_phase(Stage::Brainstorm).is_some() || self.open_phase(Stage::Plan).is_some()
    }

    /// Every phase bead that is not closed has its one label.
    fn labeled(&self) -> bool {
        self.beads
            .phases
            .iter()
            .all(|phase| phase.labeled || phase.bead["status"] == "closed")
    }

    fn in_motion(&self) -> bool {
        self.open_phase(Stage::Build)
            .is_some_and(|phase| phase.bead["status"] == "in_progress")
            || (!self.early() && self.open_phase(Stage::Build).is_none())
    }

    /// The change's own beads: its epic, its phases, and the rest.
    fn own(&self) -> HashSet<&'a str> {
        self.beads
            .phases
            .iter()
            .map(|phase| phase.bead)
            .chain(self.beads.all.iter().copied())
            .chain([self.epic])
            .filter_map(|bead| text(bead, "id"))
            .collect()
    }

    fn lone(&self, part: &Part) -> bool {
        number(part.bead).is_none() && self.beads.parts.len() == 1
    }
}

/// What the builds occupy.
#[derive(Default)]
struct Builds {
    all: Vec<Build>,
    /// The rigs with a build open.
    busy: HashSet<String>,
    /// The parts a build is known to work.
    parts: HashSet<String>,
    /// The rigs with a build whose part is not known.
    unplaced: HashSet<String>,
}

impl Builds {
    fn of(all: Vec<Build>) -> Builds {
        let mut builds = Builds::default();
        for build in &all {
            builds.busy.insert(build.rig.clone());
            match &build.part {
                Some(part) => builds.parts.insert(part.clone()),
                None => builds.unplaced.insert(build.rig.clone()),
            };
        }
        builds.all = all;
        builds
    }
}

/// Read the queue.
pub fn read(facts: &Facts) -> Queue {
    let rows = Rows::new(facts);
    let builds = Builds::of(rows.builds());
    let derived = rows.derived_tasks();
    let mut queue = Queue::default();
    let mut asks = rows.needed();

    let views = rows.views();
    for view in &views {
        rows.pieces(view, &builds, &derived, &mut queue.pieces, &mut asks);
    }
    rows.expedites(&mut queue.pieces);
    rows.deploys(&mut queue.pieces);
    rows.wakes(&views, &mut queue.pieces);
    rows.fixes(&mut queue);
    rows.order(&mut queue.pieces);
    rows.stand(&views, &builds, &derived, &mut queue);
    queue.unanswered = asks
        .iter()
        .filter(|ask| {
            !facts
                .known
                .asked
                .get(&ask.key())
                .is_some_and(|asked| asked.answer == NoAnswer::None)
        })
        .count();
    queue.asks = asks.into_iter().filter(|ask| rows.due(ask)).collect();
    queue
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

    /// The open epics of the city that have, or have had, a phase bead.
    fn views(&self) -> Vec<View<'a>> {
        self.scopes[0]
            .rows
            .iter()
            .filter(|epic| open_epic(epic))
            .filter_map(|epic| {
                let id = text(epic, "id")?;
                let phased = self.scopes[0]
                    .children(epic)
                    .iter()
                    .any(|child| phase_of(child).is_some());
                if !phased && !self.facts.known.changes.contains(id) {
                    return None;
                }
                let slug = slug_of(epic);
                Some(View {
                    epic,
                    id,
                    slug,
                    priority: epic["priority"].as_u64()?,
                    beads: self.beads_of(epic, slug),
                })
            })
            .collect()
    }

    /// Whether a part has tasks, and whether any is open. A sweep lists no
    /// closed task, so it must be told of a part for which it lists none.
    fn tasks(&self, part: &Part) -> Tasks {
        if part.tasks.iter().any(|task| task["status"] != "closed") {
            return Tasks::Open;
        }
        if self.facts.closed {
            return if part.tasks.is_empty() {
                Tasks::None
            } else {
                Tasks::AllClosed
            };
        }
        let id = text(part.bead, "id").unwrap_or_default();
        if self.facts.known.tasks.contains(id) {
            return Tasks::AllClosed;
        }
        match self.facts.known.asked.get(&Ask::Tasks(id.into()).key()) {
            Some(asked) if asked.answer == NoAnswer::None => Tasks::None,
            _ => Tasks::Unknown,
        }
    }

    /// The pieces of one change.
    fn pieces(
        &self,
        view: &View<'a>,
        builds: &Builds,
        derived: &HashSet<&str>,
        pieces: &mut Vec<Piece>,
        asks: &mut BTreeSet<Ask>,
    ) {
        let early = view.early();
        for part in &view.beads.parts {
            if !early
                && !self.facts.closed
                && !wait::is_merged(part.bead)
                && matches!(self.tasks(part), Tasks::None | Tasks::Unknown)
                && let Some(id) = text(part.bead, "id")
                && !self.facts.known.tasks.contains(id)
            {
                asks.insert(Ask::Tasks(id.to_owned()));
            }
        }
        if !early {
            asks.extend(self.unread_siblings(view));
        }
        // Without its slug a change's beads are not all known, and without its
        // phases' labels it is not known which phase is open.
        if view.slug.is_none() || !view.labeled() {
            return;
        }
        let mut offer = |kind: Kind, bead: &Value, rig: Option<&str>, part: Option<&Value>| {
            pieces.push(self.piece(view, kind, bead, rig, part));
        };
        let own = view.own();
        let epic_open = matches!(view.epic["status"].as_str(), Some("open" | "in_progress"));
        let epic_waits = self.waits(view.epic);
        let epic_waits_for_nothing = epic_open && epic_waits.is_empty();
        // An epic may wait for its deploys to close, which holds none of them.
        let epic_allows_deploys = epic_open
            && epic_waits.iter().all(|wait| {
                matches!(wait, Wait::Edge(on) | Wait::Entry(on)
                    if view.beads.deploys.iter().any(|d| text(d, "id") == Some(on.as_str())))
            });
        let build = view.open_phase(Stage::Build);
        let build_allows = build.is_none_or(|phase| {
            matches!(phase.bead["status"].as_str(), Some("open" | "in_progress"))
                && !self
                    .waits(phase.bead)
                    .iter()
                    .any(|wait| outside(wait, &own))
        });
        let all_read = self.facts.unreadable.is_empty();

        if let Some(plan) = view.open_phase(Stage::Plan) {
            if Record::parse(plan.bead).0.merged.is_some() {
                if !self.live(plan.bead) {
                    offer(Kind::Settle, plan.bead, None, None);
                }
            } else if epic_waits_for_nothing
                && view.open_phase(Stage::Brainstorm).is_none()
                && self.free(plan.bead)
            {
                offer(Kind::Plan, plan.bead, None, None);
            }
        }
        if let Some(phase) = build
            && epic_waits_for_nothing
            && !early
            && all_read
            && view.beads.parts.is_empty()
            && self.free(phase.bead)
        {
            offer(Kind::Phase, phase.bead, None, None);
        }

        // An early change's parts are not offered.
        let parts = if early { &[][..] } else { &view.beads.parts };
        for part in parts {
            let Some(id) = text(part.bead, "id") else {
                continue;
            };
            let rig = self.rig(id);
            let convoyed = std::iter::once(part.bead)
                .chain(part.tasks.iter().copied())
                .any(|bead| text(bead, "id").is_some_and(|id| derived.contains(id)));
            let building = builds.parts.contains(id)
                || (convoyed && rig.is_some_and(|rig| builds.unplaced.contains(rig)));
            let claimed = std::iter::once(part.bead)
                .chain(part.tasks.iter().copied())
                .any(|bead| self.live(bead));
            let open: Vec<&Value> = part
                .tasks
                .iter()
                .copied()
                .filter(|task| task["status"] != "closed")
                .collect();
            let a_free_task = open
                .iter()
                .any(|task| !has_label(task, "deploy") && self.free(task));
            let merged = wait::is_merged(part.bead);
            let tasks = self.tasks(part);
            // A build whose part is not known may be any part's of its rig.
            let held = rig.is_some_and(|rig| builds.unplaced.contains(rig));
            if merged || tasks == Tasks::AllClosed {
                if !building && !held && !claimed && (open.is_empty() || a_free_task) {
                    offer(Kind::Settle, part.bead, rig, Some(part.bead));
                }
                continue;
            }
            let recorded = matches!(self.order_of(view, part), Order::Recorded | Order::Lone);
            if !(epic_waits_for_nothing && build_allows && recorded && !building && !claimed)
                || !self.free(part.bead)
                || tasks == Tasks::Unknown
                || (tasks == Tasks::Open && !a_free_task)
            {
                continue;
            }
            if !convoyed {
                offer(Kind::HandPart, part.bead, rig, Some(part.bead));
            } else if a_free_task && rig.is_none_or(|rig| !builds.busy.contains(rig)) {
                offer(Kind::Build, part.bead, rig, Some(part.bead));
            }
        }

        let deploys = if early { &[][..] } else { &view.beads.deploys };
        for deploy in deploys {
            if !self.free(deploy) {
                continue;
            }
            let Some(id) = text(deploy, "id") else {
                continue;
            };
            let holds = |part: &&Part| part.tasks.iter().any(|task| text(task, "id") == Some(id));
            let part = view.beads.parts.iter().find(holds);
            let ready = match part {
                Some(part) => {
                    let part_id = text(part.bead, "id").unwrap_or_default();
                    let building = builds.parts.contains(part_id)
                        || self
                            .rig(part_id)
                            .is_some_and(|rig| builds.unplaced.contains(rig));
                    if building {
                        false
                    } else if wait::is_merged(part.bead) {
                        true
                    } else {
                        // A delivery's part begins with its deploy task, and
                        // delivers what its order names.
                        self.follows_a_sibling(deploy) == Some(false)
                            && epic_allows_deploys
                            && !early
                            && matches!(wait::waits_for(part.bead), Ok(Some(order)) if !order.is_empty())
                            && self.free(part.bead)
                    }
                }
                None => {
                    !early
                        && build.is_none()
                        && epic_allows_deploys
                        && all_read
                        && view
                            .beads
                            .parts
                            .iter()
                            .all(|part| wait::is_merged(part.bead))
                }
            };
            if ready {
                offer(
                    Kind::Deploy,
                    deploy,
                    self.rig(id),
                    part.map(|part| part.bead),
                );
            }
        }
    }

    /// Whether a task has, or had, a blocking edge to a sibling, and so comes
    /// after its part's own work; `None` while an edge's other end has not
    /// been read.
    fn follows_a_sibling(&self, task: &Value) -> Option<bool> {
        let mut unread = false;
        for (on, _) in edges(task) {
            let other = match self.bead(on) {
                Some(row) => Some(parent(row).unwrap_or_default()),
                // Every bead is listed, so this one is in no scope.
                None if self.facts.closed && self.facts.unreadable.is_empty() => Some(""),
                None => self.facts.known.parents.get(on).map(String::as_str),
            };
            match other {
                Some(other) if parent(task) == Some(other) => return Some(true),
                Some(_) => {}
                None => unread = true,
            }
        }
        (!unread).then_some(false)
    }

    /// The questions about the beads that the edges of an unmerged part's
    /// deploy tasks name and whose parent has not been read.
    fn unread_siblings(&self, view: &View<'a>) -> Vec<Ask> {
        if self.facts.closed {
            return Vec::new();
        }
        view.beads
            .parts
            .iter()
            .filter(|part| !wait::is_merged(part.bead))
            .flat_map(|part| part.tasks.iter().copied())
            .filter(|task| task["status"] != "closed" && has_label(task, "deploy"))
            .flat_map(edges)
            .filter(|(on, _)| {
                self.bead(on).is_none() && !self.facts.known.parents.contains_key(*on)
            })
            .map(|(on, _)| Ask::Bead(on.to_owned()))
            .collect()
    }

    fn piece(
        &self,
        view: &View,
        kind: Kind,
        bead: &Value,
        rig: Option<&str>,
        part: Option<&Value>,
    ) -> Piece {
        let id = text(bead, "id").unwrap_or_default();
        let repository = part
            .and_then(repository_of)
            .or_else(|| repository_of(bead))
            .or(rig);
        Piece {
            key: format!("{}:{id}", kind.name()),
            kind,
            beads: vec![id.to_owned()],
            title: text(bead, "title").unwrap_or_default().to_owned(),
            labels: labels(bead).map(String::from).collect(),
            scopes: vec![rig.map(String::from)],
            slug: view.slug.map(String::from),
            part: part.and_then(number),
            rig: rig.map(String::from),
            repository: repository.map(String::from),
            alias: None,
            priority: view.priority,
            class: class(view.priority, view.in_motion()),
            in_motion: view.in_motion(),
            since: None,
            holds: self.held_by(view.id),
        }
    }

    /// How many open epics of the city have a blocking edge on `epic`.
    fn held_by(&self, epic: &str) -> usize {
        self.scopes[0]
            .rows
            .iter()
            .filter(|other| open_epic(other) && edges(other).any(|(on, _)| on == epic))
            .count()
    }

    /// A piece that belongs to no change by the loop's reading.
    fn loose_piece(&self, kind: Kind, bead: &Value) -> Piece {
        let id = text(bead, "id").unwrap_or_default();
        let priority = bead["priority"].as_u64().unwrap_or(4);
        Piece {
            key: format!("{}:{id}", kind.name()),
            kind,
            beads: vec![id.to_owned()],
            title: text(bead, "title").unwrap_or_default().to_owned(),
            labels: labels(bead).map(String::from).collect(),
            scopes: vec![self.rig(id).map(String::from)],
            slug: loose_slug(bead).map(String::from),
            part: None,
            rig: self.rig(id).map(String::from),
            repository: self
                .rig(id)
                .or_else(|| repository_of(bead))
                .map(String::from),
            alias: None,
            priority,
            class: class(priority, true),
            in_motion: false,
            since: None,
            holds: 0,
        }
    }

    fn all(&self) -> impl Iterator<Item = &'a Value> {
        self.scopes.iter().flat_map(|scope| scope.rows)
    }

    fn expedites(&self, pieces: &mut Vec<Piece>) {
        for bead in self.all() {
            if bead["metadata"]["weforge.stage"] == "expedite" && self.free(bead) {
                let mut piece = self.loose_piece(Kind::Expedite, bead);
                piece.class = 1;
                pieces.push(piece);
            }
        }
    }

    /// The deploy tasks a city files on their own. One may carry the work of
    /// several changes, and may outlive each, so it is a piece of no change.
    fn deploys(&self, pieces: &mut Vec<Piece>) {
        for bead in self.scopes[0].rows {
            if has_label(bead, "deploy")
                && parent(bead).is_none()
                && bead["issue_type"] != "epic"
                && self.free(bead)
            {
                let mut piece = self.loose_piece(Kind::Deploy, bead);
                // None of its labels names its one change.
                piece.slug = None;
                pieces.push(piece);
            }
        }
    }

    /// What a bead's hand says it waits for: a blocking edge made after the
    /// claim, an entry of `weforge.wait.for`, or a due date.
    pub fn named(&self, bead: &Value) -> Named {
        let started = at(bead, "started_at");
        let edges: Vec<&str> = edges(bead)
            .filter(|(_, made)| {
                started.is_some_and(|started| made.is_some_and(|made| made > started))
            })
            .map(|(on, _)| on)
            .collect();
        let order = wait::waits_for(bead);
        let entries = !matches!(&order, Ok(None)) && !matches!(&order, Ok(Some(o)) if o.is_empty());
        let due = at(bead, "due_at");
        if edges.is_empty() && !entries && due.is_none() {
            return Named::No;
        }
        let unmet = edges.iter().any(|on| self.edge(bead, on).is_some())
            || self.awaits(bead)
            || due.is_some_and(|due| due > self.facts.now);
        if unmet { Named::Unmet } else { Named::Met }
    }

    /// Whether an entry of `weforge.wait.for` on `bead` is not met, or not
    /// read.
    pub fn awaits(&self, bead: &Value) -> bool {
        match wait::waits_for(bead) {
            Ok(entries) => entries
                .iter()
                .flatten()
                .any(|entry| self.entry(entry).is_some()),
            Err(_) => true,
        }
    }

    /// Whether an entry of `weforge.wait.for` on `bead` can still be met: it
    /// waits on a bead not closed, or on one not read. A broken one cannot be,
    /// and a record that cannot be read names none.
    pub fn pending(&self, bead: &Value) -> bool {
        wait::waits_for(bead)
            .ok()
            .flatten()
            .unwrap_or_default()
            .iter()
            .any(|entry| matches!(self.entry(entry), Some(Wait::Entry(_) | Wait::Unknown(_))))
    }

    /// The IDs of the city's epics at P0 to P3 with no parent, not closed:
    /// each is a change or outside the loop.
    pub fn open_epics(&self) -> impl Iterator<Item = &'a str> {
        self.scopes[0]
            .rows
            .iter()
            .filter(|epic| open_epic(epic))
            .filter_map(|epic| text(epic, "id"))
    }

    /// A suspended hand whose named wait is met. A bead whose proposal waits
    /// for its owner is passed over, as the sweep passes over it.
    fn wakes(&self, views: &[View<'a>], pieces: &mut Vec<Piece>) {
        let Some(sessions) = self.facts.sessions else {
            return;
        };
        let held: Vec<(&str, &Value, Named)> = self
            .all()
            .filter_map(|bead| {
                let alias = text(bead, "assignee").filter(|alias| is_hand_alias(alias))?;
                let suspended = taken_up(bead)
                    && !Record::parse(bead).0.waits()
                    && hand_session(sessions, alias)
                        .is_some_and(|session| session["state"] == "suspended");
                suspended.then(|| (alias, bead, self.named(bead)))
            })
            .collect();
        // A hand waits while any wait that one of its beads names is not met.
        let waiting: HashSet<&str> = held
            .iter()
            .filter(|(.., named)| *named == Named::Unmet)
            .map(|(alias, ..)| *alias)
            .collect();
        for (alias, bead, named) in held {
            if named != Named::Met || waiting.contains(alias) {
                continue;
            }
            let id = text(bead, "id").unwrap_or_default();
            let view = views.iter().find(|view| view.own().contains(id));
            let mut piece = match view {
                Some(view) => self.piece(view, Kind::Wake, bead, self.rig(id), None),
                None => self.loose_piece(Kind::Wake, bead),
            };
            // A finding's wake keeps the finding's place.
            if bead["metadata"]["weforge.stage"] == "expedite" {
                piece.class = 1;
            } else if text(bead, "title").is_some_and(|title| title.starts_with(FIX_BATCH)) {
                piece.class = 4;
            }
            piece.alias = Some(alias.to_owned());
            pieces.push(piece);
        }
    }

    /// One batch of the fix lane's accepted findings, where none is running.
    fn fixes(&self, queue: &mut Queue) {
        let mut placed: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
        for bead in self.all() {
            if bead["metadata"]["weforge.stage"] != "accepted" || !self.free(bead) {
                continue;
            }
            let rig = text(bead, "id").and_then(|id| self.rig(id));
            let repository = rig.or_else(|| {
                let mut named = labels(bead).filter_map(|label| {
                    label
                        .strip_prefix("member:")
                        .or_else(|| label.strip_prefix("fixes:"))
                        .filter(|repository| !repository.is_empty())
                });
                let first = named.next()?;
                named.all(|other| other == first).then_some(first)
            });
            match repository {
                Some(repository) => placed.entry(repository).or_default().push(bead),
                None => queue.unplaced += 1,
            }
        }
        let running = self.all().any(|bead| {
            bead["status"] != "closed"
                && text(bead, "title").is_some_and(|title| title.starts_with(FIX_BATCH))
        });
        // A batch that cannot be seen may be running.
        if running || !self.facts.unreadable.is_empty() {
            return;
        }
        for findings in placed.values_mut() {
            findings.sort_by_key(|bead| (at(bead, "created_at"), text(bead, "id")));
        }
        let Some((repository, findings)) = placed
            .into_iter()
            .min_by_key(|(_, findings)| findings.first().and_then(|bead| at(bead, "created_at")))
        else {
            return;
        };
        let oldest = findings[0];
        let mut piece = self.loose_piece(Kind::Fixes, oldest);
        piece.key = format!("{}:{repository}", Kind::Fixes.name());
        piece.beads = findings
            .iter()
            .take(BATCH)
            .filter_map(|bead| text(bead, "id").map(String::from))
            .collect();
        piece.slug = None;
        let scopes: BTreeSet<Option<String>> = piece
            .beads
            .iter()
            .map(|id| self.rig(id).map(String::from))
            .collect();
        piece.scopes = scopes.into_iter().collect();
        piece.repository = Some(repository.to_owned());
        piece.class = 4;
        queue.pieces.push(piece);
    }

    /// By class, then a wake, then a change in motion, then priority, then the
    /// time ready, then the slug and the part's number.
    fn order(&self, pieces: &mut [Piece]) {
        for piece in pieces.iter_mut() {
            piece.since = self.facts.since.get(&piece.key).copied();
        }
        pieces.sort_by_cached_key(|piece| {
            let ready = piece.since.or_else(|| {
                piece
                    .beads
                    .first()
                    .and_then(|id| self.bead(id))
                    .and_then(|bead| at(bead, "created_at"))
            });
            (
                piece.class,
                piece.kind != Kind::Wake,
                // A piece of no change is in no motion, so priority decides
                // between it and a queued one.
                !piece.in_motion,
                piece.priority,
                ready,
                piece.slug.clone(),
                piece
                    .part
                    .as_deref()
                    .and_then(|part| part.parse::<u64>().ok()),
                piece.key.clone(),
            )
        });
    }

    /// Where each open change stands, what strands it, and how many open epics
    /// are no change.
    fn stand(
        &self,
        views: &[View<'a>],
        builds: &Builds,
        derived: &HashSet<&str>,
        queue: &mut Queue,
    ) {
        let offered: HashSet<&str> = queue
            .pieces
            .iter()
            .flat_map(|piece| piece.beads.iter().map(String::as_str))
            .collect();
        for view in views {
            let own = view.own();
            let claimed = view
                .beads
                .phases
                .iter()
                .map(|phase| phase.bead)
                .chain(view.beads.all.iter().copied())
                .chain([view.epic])
                .any(|bead| self.live(bead));
            let building: Vec<&Build> = builds
                .all
                .iter()
                .filter(|build| build.part.as_deref().is_some_and(|part| own.contains(part)))
                .collect();
            let mut findings = self.faults(view);
            let unrecorded = findings
                .iter()
                .any(|finding| matches!(finding.class, Class::Order | Class::WaitBroken));
            let state = if claimed || building.iter().any(|build| !build.parked) {
                State::Worked
            } else if own.iter().any(|id| offered.contains(id)) {
                State::Ready
            } else if !building.is_empty() {
                State::Parked
            } else {
                let steps = self.next_steps(view, builds, derived, &offered);
                if !unrecorded && !steps.is_empty() && steps.iter().all(|outside| *outside) {
                    State::Waits
                } else if view.open_phase(Stage::Brainstorm).is_some() {
                    State::Person
                } else {
                    State::Stranded
                }
            };
            if state == State::Stranded && findings.is_empty() {
                // The beads the change stands on, so that a mail which counts
                // one of them as waiting counts this no second time.
                let stands_on = std::iter::once(view.epic)
                    .chain(
                        view.beads
                            .phases
                            .iter()
                            .map(|phase| phase.bead)
                            .chain(view.beads.parts.iter().map(|part| part.bead))
                            .chain(view.beads.deploys.iter().copied())
                            .filter(|bead| bead["status"] != "closed"),
                    )
                    .filter_map(|bead| text(bead, "id").map(str::to_owned))
                    .collect();
                findings.push(self.finding(view, self.stall(view), stands_on, &[]));
            }
            queue.findings.append(&mut findings);
            queue.changes.push(Change {
                epic: view.id.to_owned(),
                slug: view.slug.map(String::from),
                title: text(view.epic, "title").unwrap_or_default().to_owned(),
                priority: view.priority,
                state,
                parts: self.part_orders(view),
            });
        }
        queue
            .changes
            .sort_by(|a, b| (a.priority, &a.slug, &a.epic).cmp(&(b.priority, &b.slug, &b.epic)));
        let priorities: HashMap<&str, u64> =
            views.iter().map(|view| (view.id, view.priority)).collect();
        queue.findings.sort_by(|a, b| {
            let of = |finding: &Finding| priorities.get(finding.epic.as_str()).copied();
            (of(a), &a.slug, a.class, &a.epic).cmp(&(of(b), &b.slug, b.class, &b.epic))
        });

        // An epic is outside the loop once it is known to have no phase.
        queue.outside = self.scopes[0]
            .rows
            .iter()
            .filter(|epic| open_epic(epic))
            .filter_map(|epic| text(epic, "id"))
            .filter(|id| !views.iter().any(|view| view.id == *id))
            .filter(|id| {
                self.facts.closed
                    || self
                        .facts
                        .known
                        .asked
                        .get(&Ask::Epic((*id).to_owned()).key())
                        .is_some_and(|asked| asked.answer == NoAnswer::None)
                        && !self.due(&Ask::Epic((*id).to_owned()))
            })
            .count();
    }

    fn finding(
        &self,
        view: &View<'a>,
        class: Class,
        beads: Vec<String>,
        parts: &[&Value],
    ) -> Finding {
        let mut finding = Finding {
            class,
            epic: view.id.to_owned(),
            beads,
            slug: view.slug.map(String::from),
            title: text(view.epic, "title").unwrap_or_default().to_owned(),
            parts: parts
                .iter()
                .map(|part| (number(part), self.repository(part)))
                .collect(),
            since: None,
        };
        finding.since = self.facts.since.get(&finding.key()).copied();
        finding
    }

    /// A part's repository: what its `member:` label names, or its rig.
    fn repository(&self, part: &Value) -> Option<String> {
        repository_of(part)
            .or_else(|| text(part, "id").and_then(|id| self.rig(id)))
            .map(String::from)
    }

    /// The findings that are shown whatever the change's state.
    fn faults(&self, view: &View<'a>) -> Vec<Finding> {
        let ids = |beads: &[&Value]| -> Vec<String> {
            beads
                .iter()
                .filter_map(|bead| text(bead, "id").map(String::from))
                .collect()
        };
        let open: Vec<&Value> = view
            .beads
            .phases
            .iter()
            .map(|phase| phase.bead)
            .chain(view.beads.all.iter().copied())
            .chain([view.epic])
            .filter(|bead| bead["status"] != "closed")
            .collect();
        let mut findings = Vec::new();

        let unlabeled: Vec<&Value> = view
            .beads
            .phases
            .iter()
            .filter(|phase| !phase.labeled && phase.bead["status"] != "closed")
            .map(|phase| phase.bead)
            .collect();
        if !unlabeled.is_empty() {
            findings.push(self.finding(view, Class::PhaseLabel, ids(&unlabeled), &[]));
        }
        if view.slug.is_none() {
            findings.push(self.finding(view, Class::SlugLabel, ids(&[view.epic]), &[]));
        }
        let unordered: Vec<&Value> = view
            .beads
            .parts
            .iter()
            .filter(|part| self.order_of(view, part) == Order::Missing)
            .map(|part| part.bead)
            .collect();
        if !unordered.is_empty() {
            findings.push(self.finding(view, Class::Order, ids(&unordered), &unordered));
        }
        // An early change's parts have no finding.
        let unjudged: HashSet<Option<&str>> = view
            .beads
            .parts
            .iter()
            .filter(|_| view.early())
            .flat_map(|part| std::iter::once(part.bead).chain(part.tasks.iter().copied()))
            .map(|bead| text(bead, "id"))
            .collect();
        let broken: Vec<&Value> = open
            .iter()
            .copied()
            .filter(|bead| !unjudged.contains(&text(bead, "id")))
            .filter(|bead| {
                self.waits(bead)
                    .iter()
                    .any(|wait| matches!(wait, Wait::Broken(_)))
            })
            .collect();
        if !broken.is_empty() {
            let parts: Vec<&Value> = view
                .beads
                .parts
                .iter()
                .filter(|part| {
                    std::iter::once(part.bead)
                        .chain(part.tasks.iter().copied())
                        .any(|bead| broken.iter().any(|other| other["id"] == bead["id"]))
                })
                .map(|part| part.bead)
                .collect();
            findings.push(self.finding(view, Class::WaitBroken, ids(&broken), &parts));
        }
        if self.hidden(view, &open) {
            findings.push(self.finding(view, Class::Unreadable, Vec::new(), &[]));
        }
        findings
    }

    /// Whether a scope that could not be read may hold beads of the change.
    fn hidden(&self, view: &View<'a>, open: &[&Value]) -> bool {
        let unread = self.facts.unreadable;
        if unread.is_empty() {
            return false;
        }
        let named = |bead: &Value| {
            labels(bead)
                .filter_map(|label| label.strip_prefix("member:"))
                .any(|member| unread.iter().any(|name| name == member))
        };
        unread.iter().any(|name| name == "rigs" || name == "the city")
            || open.iter().any(|bead| {
                named(bead)
                    || self.waits(bead).iter().any(|wait| {
                        matches!(wait, Wait::Unknown(on) if !self.scope_read(on))
                    })
            })
            // A change past its plan with no part in sight may have them
            // there, and a delivery in no part is held until every part is.
            || (!view.early()
                && (view.beads.parts.is_empty()
                    || (view.open_phase(Stage::Build).is_none()
                        && !view.beads.deploys.is_empty())))
    }

    /// Why a change with none of the other findings is stranded.
    fn stall(&self, view: &View<'a>) -> Class {
        let no_phase = view
            .beads
            .phases
            .iter()
            .all(|phase| phase.bead["status"] == "closed");
        let no_part = !view.early()
            && view.beads.parts.is_empty()
            && view
                .open_phase(Stage::Build)
                .is_some_and(|phase| phase.bead["status"] == "in_progress");
        if no_part {
            Class::NoPart
        } else if no_phase && view.beads.deploys.is_empty() {
            Class::PhasesClosed
        } else if view.epic["status"] == "deferred" && at(view.epic, "defer_until").is_none() {
            Class::Deferred
        } else {
            Class::Idle
        }
    }

    fn order_of(&self, view: &View<'a>, part: &Part<'a>) -> Order {
        if wait::is_merged(part.bead) {
            return Order::Merged;
        }
        if view.early() {
            return Order::Early;
        }
        let broken = self
            .waits(part.bead)
            .iter()
            .any(|wait| matches!(wait, Wait::Broken(_)));
        match wait::waits_for(part.bead) {
            Err(_) => Order::Broken,
            Ok(_) if broken => Order::Broken,
            // A delivery's part delivers what its order names, so one that
            // names nothing has not recorded it.
            Ok(Some(order)) if order.is_empty() && self.delivers(part) => Order::Missing,
            Ok(Some(_)) => Order::Recorded,
            Ok(None) if view.lone(part) && !self.delivers(part) => Order::Lone,
            Ok(None) => Order::Missing,
        }
    }

    /// Whether a part begins with a deploy task, and so delivers what its
    /// order names.
    fn delivers(&self, part: &Part<'a>) -> bool {
        part.tasks.iter().any(|task| {
            task["status"] != "closed"
                && has_label(task, "deploy")
                && self.follows_a_sibling(task) == Some(false)
        })
    }

    fn part_orders(&self, view: &View<'a>) -> Vec<PartOrder> {
        let mut orders: Vec<PartOrder> = view
            .beads
            .parts
            .iter()
            .map(|part| PartOrder {
                part: number(part.bead),
                repository: self.repository(part.bead),
                order: self.order_of(view, part),
            })
            .collect();
        orders.sort_by_cached_key(|order| {
            (
                order
                    .part
                    .as_deref()
                    .and_then(|part| part.parse::<u64>().ok()),
                order.repository.clone(),
            )
        });
        orders
    }

    /// The change's next steps that are not pieces, and for each whether it
    /// waits on something outside the change. A step that waits on another open
    /// bead of its own change is a later one and is left out.
    fn next_steps(
        &self,
        view: &View<'a>,
        builds: &Builds,
        derived: &HashSet<&str>,
        offered: &HashSet<&str>,
    ) -> Vec<bool> {
        let own = view.own();
        let early = view.early();
        let build = view.open_phase(Stage::Build);
        // Until the plan is approved the build is a later step, so what it
        // waits for is not the change's wait.
        let built = build.filter(|_| !early).map(|phase| phase.bead);
        let shared: Vec<Wait> = [Some(view.epic), built]
            .into_iter()
            .flatten()
            .flat_map(|bead| self.waits(bead))
            .collect();
        let shared = shared.iter().any(|wait| outside(wait, &own));
        let later = |bead: &Value| {
            self.waits(bead).iter().any(|wait| match wait {
                Wait::Edge(on) | Wait::Entry(on) => own.contains(on.as_str()),
                _ => false,
            })
        };

        // Each step's bead, and the part it lies in.
        let mut steps: Vec<(&Value, Option<&Part>)> = Vec::new();
        if !early {
            for part in &view.beads.parts {
                let mut open = part.tasks.iter().filter(|task| task["status"] != "closed");
                // A merged part, or a delivery's, with only deploys left
                // waits on them. Any other is judged by itself.
                let deploying = open.clone().next().is_some()
                    && open.clone().all(|task| has_label(task, "deploy"))
                    && (wait::is_merged(part.bead)
                        || open.any(|task| self.follows_a_sibling(task) == Some(false)));
                if !deploying {
                    steps.push((part.bead, Some(part)));
                }
            }
            for deploy in &view.beads.deploys {
                let part = view
                    .beads
                    .parts
                    .iter()
                    .find(|part| part.tasks.iter().any(|task| task["id"] == deploy["id"]));
                let next = match part {
                    // After the part's own work.
                    Some(part) => {
                        wait::is_merged(part.bead) || self.follows_a_sibling(deploy) != Some(true)
                    }
                    // After every part and the build's phase.
                    None => {
                        build.is_none()
                            && view
                                .beads
                                .parts
                                .iter()
                                .all(|part| wait::is_merged(part.bead))
                    }
                };
                if next {
                    steps.push((deploy, part));
                }
            }
        }
        let phase = view
            .beads
            .phases
            .iter()
            .filter(|phase| phase.bead["status"] != "closed")
            .min_by_key(|phase| (phase.stage.is_none(), phase.stage));
        match phase {
            Some(phase) if early || view.beads.parts.is_empty() => {
                steps.push((phase.bead, None));
            }
            Some(_) => {}
            None => steps.extend(
                view.beads
                    .loose
                    .iter()
                    .filter(|bead| at(bead, "due_at").is_some())
                    .map(|bead| (*bead, None)),
            ),
        }

        steps
            .into_iter()
            .filter(|(bead, part)| {
                !text(bead, "id").is_some_and(|id| offered.contains(id))
                    && !later(bead)
                    && !part.is_some_and(|part| later(part.bead))
            })
            .map(|(bead, part)| {
                let of_part = part.filter(|part| part.bead["id"] == bead["id"]);
                let waits_outside =
                    |bead: &Value| self.waits(bead).iter().any(|wait| outside(wait, &own));
                let tasks = match of_part {
                    Some(part) => part.tasks.clone(),
                    None => self.beneath(bead),
                };
                let free_standing: Vec<&Value> = tasks
                    .into_iter()
                    .filter(|task| {
                        task["status"] != "closed" && !has_label(task, "deploy") && !later(task)
                    })
                    .collect();
                let busy = of_part.is_some_and(|part| {
                    let id = text(part.bead, "id").unwrap_or_default();
                    std::iter::once(part.bead)
                        .chain(part.tasks.iter().copied())
                        .any(|bead| text(bead, "id").is_some_and(|id| derived.contains(id)))
                        && self.rig(id).is_some_and(|rig| builds.busy.contains(rig))
                }) || part.is_some_and(|part| {
                    // A build whose part is not known may be this one's.
                    text(part.bead, "id")
                        .and_then(|id| self.rig(id))
                        .is_some_and(|rig| builds.unplaced.contains(rig))
                });
                // What has not been looked up is never met.
                let unread = of_part.is_some_and(|part| {
                    !wait::is_merged(part.bead) && self.tasks(part) == Tasks::Unknown
                }) || part.is_some_and(|part| {
                    !wait::is_merged(part.bead)
                        && part.tasks.iter().any(|task| {
                            has_label(task, "deploy") && self.follows_a_sibling(task).is_none()
                        })
                });
                shared
                    || waits_outside(bead)
                    || part.is_some_and(|part| waits_outside(part.bead))
                    || (!free_standing.is_empty()
                        && free_standing.iter().all(|task| waits_outside(task)))
                    || busy
                    || unread
            })
            .collect()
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
            } else if retired_phase(child) {
                // It is no bead of the change, though what lies beneath is.
                phase_ids.insert(text(child, "id"));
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

        // A part is a topmost bead that is not closed.
        let ids: HashSet<_> = beads
            .all
            .iter()
            .filter(|bead| bead["status"] != "closed")
            .filter_map(|bead| text(bead, "id"))
            .collect();
        let mut in_parts = HashSet::new();
        for bead in &beads.all {
            let bead = *bead;
            let city = text(bead, "id").is_some_and(|id| self.rig(id).is_none());
            if bead["status"] != "closed"
                && !has_label(bead, "deploy")
                && parent(bead).is_none_or(|parent| !ids.contains(parent))
                && (member(bead)
                    || (city
                        && self.scopes[0]
                            .children(bead)
                            .iter()
                            .any(|child| !is_finding(child))))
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
            if let Some(was_merged) = self.facts.known.closed.get(on) {
                return closed(*was_merged);
            }
            return Some(Wait::Unknown(on.to_owned()));
        }
        // Every bead is listed, unless the scope that may hold this one could
        // not be read.
        Some(if self.scope_read(on) || self.facts.unreadable.is_empty() {
            Wait::Broken(on.to_owned())
        } else {
            Wait::Unknown(on.to_owned())
        })
    }

    /// Whether a listed bead shares `id`'s prefix, so that its scope was read.
    fn scope_read(&self, id: &str) -> bool {
        let prefix = |id: &str| id.split_once('-').map(|(prefix, _)| prefix.to_owned());
        let of = prefix(id);
        of.is_some() && self.by_id.keys().any(|held| prefix(held) == of)
    }

    /// Open, with no assignee, and with no wait of any kind.
    pub fn free(&self, bead: &Value) -> bool {
        bead["status"] == "open" && text(bead, "assignee").is_none() && self.waits(bead).is_empty()
    }

    /// What must be looked up before the next reading, and is due to be asked.
    /// A reading over the closed beads asks nothing.
    pub fn asks(&self) -> Vec<Ask> {
        self.needed()
            .into_iter()
            .filter(|ask| self.due(ask))
            .collect()
    }

    /// What the rows alone do not tell, whether or not it is due.
    fn needed(&self) -> BTreeSet<Ask> {
        if self.facts.closed {
            return BTreeSet::new();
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
        asks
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

/// Which class of the queue a change's piece is in.
fn class(priority: u64, in_motion: bool) -> u8 {
    match priority {
        0 => 1,
        1 => 2,
        _ if in_motion => 3,
        _ => 5,
    }
}

/// Whether a wait is on something outside the change whose beads are `own`.
fn outside(wait: &Wait, own: &HashSet<&str>) -> bool {
    match wait {
        Wait::Edge(on) | Wait::Entry(on) => !own.contains(on.as_str()),
        Wait::Owner | Wait::Date | Wait::Broken(_) | Wait::Unknown(_) => true,
    }
}

/// The one label without a colon.
fn slug_of(bead: &Value) -> Option<&str> {
    let mut plain = labels(bead).filter(|label| !label.contains(':'));
    let slug = plain.next()?;
    plain.next().is_none().then_some(slug)
}

/// The slug of a bead of no change, as `slug_of` reads it, apart from the
/// labels that say a bead is a finding and name no change.
fn loose_slug(bead: &Value) -> Option<&str> {
    let mut plain = labels(bead)
        .filter(|label| !label.contains(':') && !matches!(*label, "finding" | "findings"));
    let slug = plain.next()?;
    plain.next().is_none().then_some(slug)
}

fn repository_of(bead: &Value) -> Option<&str> {
    labels(bead).find_map(|label| label.strip_prefix("member:"))
}

/// A part's number in its plan, which bd may hold as a number.
fn number(part: &Value) -> Option<String> {
    match &part["metadata"]["weforge.plan.part"] {
        Value::String(number) => Some(number.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// A bead is claimed when it is in progress with an assignee, or is assigned to
/// a hand's alias.
pub fn claimed(bead: &Value) -> bool {
    bead["status"] != "closed"
        && text(bead, "assignee")
            .is_some_and(|alias| bead["status"] == "in_progress" || is_hand_alias(alias))
}

/// Whether a hand has taken up a bead assigned to it: it is in progress or
/// blocked, or was started and is neither deferred nor closed.
pub fn taken_up(bead: &Value) -> bool {
    match text(bead, "status") {
        Some("in_progress" | "blocked") => true,
        Some("closed" | "deferred") => false,
        _ => text(bead, "started_at").is_some(),
    }
}

/// The names a bead's `phase:` labels give.
fn phase_labels(bead: &Value) -> Vec<&str> {
    labels(bead)
        .filter_map(|label| label.strip_prefix("phase:"))
        .collect()
}

/// Whether a bead with no `phase:` label can stand for a phase by its title.
fn titled(bead: &Value) -> bool {
    bead["issue_type"] == "task" && !member(bead) && !has_label(bead, "deploy")
}

/// Whether a child of a change's epic is left from the fourth phase, deploy,
/// which a change no longer has. Nothing reads it, as the pipeline reads none;
/// one labeled `deploy` is a deploy task and is read as that.
fn retired_phase(bead: &Value) -> bool {
    !has_label(bead, "deploy")
        && match phase_labels(bead)[..] {
            ["deploy"] => true,
            [] => titled(bead) && text(bead, "title").is_some_and(|it| it.starts_with("Deploy: ")),
            _ => false,
        }
}

/// The phase a child of a change's epic stands for: by its `phase:` label, or,
/// for a task with no `member:` or `deploy` label, by how its title opens.
fn phase_of(bead: &Value) -> Option<PhaseBead<'_>> {
    let (stage, labeled) = match phase_labels(bead)[..] {
        ["deploy"] => return None,
        [] => {
            if !titled(bead) {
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
        labeled,
    })
}

/// Whether an epic's `children` hold a phase bead, so that it is a change.
pub fn has_phase<'a>(children: impl IntoIterator<Item = &'a Value>) -> bool {
    children.into_iter().any(|child| phase_of(child).is_some())
}

/// A finding of the fix lane, which is no bead of a change.
pub fn is_finding(bead: &Value) -> bool {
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
