//! The queue's rules, as tables: the rows of a made-up city, and what is read
//! from them. No store is read and no program runs.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use weforge_method::capacity::pipeline::Stores;
use weforge_method::capacity::queue::{
    Ask, Asked, Build, Class, Facts, Known, Named, NoAnswer, Order, Piece, Queue, Rows, Stage,
    State, Wait, read,
};
use weforge_method::clock::Utc;
use weforge_method::wait::is_merged;

const NOW: &str = "2026-12-22T12:00:00Z";
/// When a row was made or last changed, where the case does not say.
const OLD: &str = "2026-12-01T12:00:00Z";
const QUIET: u64 = 1800;

fn utc(time: &str) -> Utc {
    Utc::parse(time).unwrap()
}

/// A listed bead: an open task at P2.
#[derive(Clone)]
struct Bead(Value);

fn bead(id: &str) -> Bead {
    Bead(json!({
        "id": id,
        "title": id,
        "status": "open",
        "priority": 2,
        "issue_type": "task",
        "labels": [],
        "metadata": {},
        "dependencies": [],
        "created_at": OLD,
        "updated_at": OLD,
    }))
}

impl Bead {
    fn set(mut self, key: &str, value: impl Into<Value>) -> Bead {
        self.0[key] = value.into();
        self
    }

    fn status(self, status: &str) -> Bead {
        self.set("status", status)
    }

    fn kind(self, kind: &str) -> Bead {
        self.set("issue_type", kind)
    }

    fn title(self, title: &str) -> Bead {
        self.set("title", title)
    }

    fn parent(self, parent: &str) -> Bead {
        self.set("parent", parent)
    }

    fn assignee(self, assignee: &str) -> Bead {
        self.set("assignee", assignee)
    }

    fn label(mut self, label: &str) -> Bead {
        self.0["labels"].as_array_mut().unwrap().push(label.into());
        self
    }

    fn meta(mut self, key: &str, value: &str) -> Bead {
        self.0["metadata"][key] = value.into();
        self
    }

    fn edge(mut self, on: &str, kind: &str, made: &str) -> Bead {
        let edge = json!({"issue_id": self.0["id"], "depends_on_id": on, "type": kind, "created_at": made});
        self.0["dependencies"].as_array_mut().unwrap().push(edge);
        self
    }

    fn blocks(self, on: &str) -> Bead {
        self.edge(on, "blocks", OLD)
    }
}

fn session(alias: &str, state: &str) -> Value {
    json!({"alias": alias, "state": state, "closed": false})
}

/// The made-up city: a city's scope whose IDs open with `c-`, and the rigs
/// `alpha` (`a-`) and `beta` (`b-`).
#[derive(Clone)]
struct World {
    stores: [Vec<Value>; 3],
    sessions: Option<Vec<Value>>,
    unreadable: Vec<String>,
    known: Known,
    since: BTreeMap<String, Utc>,
    closed: bool,
}

impl World {
    fn new(beads: impl IntoIterator<Item = Bead>) -> World {
        let mut world = World {
            stores: Default::default(),
            sessions: Some(Vec::new()),
            unreadable: Vec::new(),
            known: Known::default(),
            since: BTreeMap::new(),
            closed: true,
        };
        world.add(beads);
        world
    }

    fn add(&mut self, beads: impl IntoIterator<Item = Bead>) {
        for bead in beads {
            let id = bead.0["id"].as_str().unwrap();
            let scope = match &id[..2] {
                "c-" => 0,
                "a-" => 1,
                "b-" => 2,
                _ => panic!("no scope for {id}"),
            };
            match self.stores[scope].iter_mut().find(|row| row["id"] == id) {
                Some(row) => *row = bead.0,
                None => self.stores[scope].push(bead.0),
            }
        }
    }

    fn with(mut self, beads: impl IntoIterator<Item = Bead>) -> World {
        self.add(beads);
        self
    }

    fn sessions(mut self, sessions: impl IntoIterator<Item = Value>) -> World {
        self.sessions = Some(sessions.into_iter().collect());
        self
    }

    fn stores(&self) -> Stores {
        let [city, alpha, beta] = self.stores.clone();
        Stores {
            city,
            rigs: vec![("alpha".into(), alpha), ("beta".into(), beta)],
        }
    }

    /// Run `read` over the rows.
    fn read<T>(&self, read: impl FnOnce(&Rows) -> T) -> T {
        let stores = self.stores();
        let facts = Facts {
            stores: &stores,
            closed: self.closed,
            unreadable: &self.unreadable,
            sessions: self.sessions.as_deref(),
            known: &self.known,
            since: &self.since,
            quiet: QUIET,
            now: utc(NOW),
        };
        read(&Rows::new(&facts))
    }
}

/// The epic `c-<slug>` of a change and its phases: brainstorm and plan closed,
/// build open.
fn change(slug: &str) -> Vec<Bead> {
    let epic = format!("c-{slug}");
    let phase = |name: &str, status: &str| {
        bead(&format!("{epic}-{name}"))
            .label(&format!("phase:{name}"))
            .parent(&epic)
            .status(status)
    };
    vec![
        bead(&epic).kind("epic").label(slug),
        phase("brainstorm", "closed"),
        phase("plan", "closed"),
        phase("build", "open"),
    ]
}

/// A part of the change `slug` in `rig`'s scope, `a` or `b`, with its order
/// recorded as none, and the two tasks `derive` makes, tracked by its convoy.
fn derived_part(slug: &str, rig: &str, number: &str) -> Vec<Bead> {
    let repository = if rig == "a" { "alpha" } else { "beta" };
    let part = format!("{rig}-{slug}{number}");
    let first = format!("{part}-t1");
    let second = format!("{part}-t2");
    vec![
        bead(&part)
            .kind("epic")
            .label(slug)
            .label(&format!("member:{repository}"))
            .meta("weforge.plan.part", number)
            .meta("weforge.wait.for", "none"),
        bead(&first).label(slug).parent(&part),
        bead(&second).label(slug).parent(&part).blocks(&first),
        bead(&format!("{part}-convoy"))
            .kind("convoy")
            .meta("gc.plan.kind", "convoy")
            .edge(&first, "tracks", OLD)
            .edge(&second, "tracks", OLD),
    ]
}

/// A build's root over the convoy of the part `part`.
fn root(id: &str, part: &str) -> Bead {
    bead(id)
        .status("in_progress")
        .meta("gc.kind", "workflow")
        .meta("gc.input_convoy_id", &format!("{part}-convoy"))
}

/// The publish helper a build calls.
fn helper(id: &str, caller: &str, part: Option<&str>) -> Bead {
    let helper = bead(id)
        .meta("gc.kind", "workflow")
        .meta("weforge.publish.caller_root", caller);
    match part {
        Some(part) => helper.meta("weforge.publish.part", part),
        None => helper,
    }
}

fn ids(beads: &[&Value]) -> Vec<String> {
    let mut ids: Vec<String> = beads
        .iter()
        .map(|bead| bead["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

#[test]
fn each_bead_of_a_change_is_of_one_kind() {
    let world = World::new(change("s")).with([
        // A city part: it has children. A city task with a member label is one
        // too, and a deploy task in no part is none.
        bead("c-part").parent("c-s"),
        bead("c-part-t").parent("c-part"),
        bead("c-part-d").parent("c-part").label("deploy"),
        bead("c-task-part").parent("c-s").label("member:x"),
        bead("c-check").parent("c-s"),
        bead("c-deploy").parent("c-s").label("deploy"),
        bead("c-done")
            .parent("c-s")
            .label("member:x")
            .status("closed"),
        bead("c-fix")
            .parent("c-s")
            .meta("weforge.stage", "accepted"),
        bead("c-fix2").parent("c-s").label("finding"),
        // A rig's bead with the slug, and another with it beneath.
        bead("a-part").kind("epic").label("s").label("member:alpha"),
        bead("a-inner")
            .label("s")
            .label("member:alpha")
            .parent("a-part"),
        bead("a-other").label("t").label("member:alpha"),
        bead("a-bare").label("s"),
    ]);

    world.read(|rows| {
        let beads = rows.beads_of(rows.bead("c-s").unwrap(), Some("s"));
        let mut parts: Vec<_> = beads.parts.iter().map(|part| part.bead).collect();
        parts.sort_by_key(|part| part["id"].as_str().unwrap().to_string());
        assert_eq!(ids(&parts), ["a-part", "c-part", "c-task-part"]);
        let alpha = beads
            .parts
            .iter()
            .find(|p| p.bead["id"] == "a-part")
            .unwrap();
        assert_eq!(ids(&alpha.tasks), ["a-inner"]);
        assert_eq!(ids(&beads.deploys), ["c-deploy", "c-part-d"]);
        assert_eq!(ids(&beads.loose), ["a-bare", "c-check"]);
        let stages: Vec<_> = beads.phases.iter().map(|phase| phase.stage).collect();
        assert_eq!(
            stages,
            [
                Some(Stage::Brainstorm),
                Some(Stage::Plan),
                Some(Stage::Build)
            ]
        );
        assert!(
            beads
                .all
                .iter()
                .all(|bead| !bead["id"].as_str().unwrap().starts_with("c-fix"))
        );
    });
}

#[test]
fn a_phase_is_read_by_its_label_or_its_title() {
    let epic = bead("c-s").kind("epic").label("s");
    let child = |id: &str| bead(id).parent("c-s");
    let world = World::new([
        epic,
        child("c-titled").title("Plan: s"),
        child("c-unused").label("phase:review"),
        child("c-two").label("phase:plan").label("phase:build"),
        child("c-deploy-task").title("Deploy: s").label("deploy"),
        child("c-member").title("Build: s").label("member:x"),
    ]);

    world.read(|rows| {
        let beads = rows.beads_of(rows.bead("c-s").unwrap(), Some("s"));
        let phases: Vec<_> = beads
            .phases
            .iter()
            .map(|p| (p.bead["id"].as_str().unwrap(), p.stage, p.labeled))
            .collect();
        assert_eq!(
            phases,
            [
                ("c-titled", Some(Stage::Plan), false),
                ("c-unused", None, true),
                ("c-two", None, false),
            ]
        );
    });
}

#[test]
fn a_hand_s_claim_is_live_while_its_session_is_or_the_bead_has_just_changed() {
    let hand = "weforge-method.s";
    let claim = || bead("c-t").status("in_progress").assignee(hand);
    let live = |world: World| world.read(|rows| rows.live(rows.bead("c-t").unwrap()));

    for (state, expected) in [
        ("active", true),
        ("asleep", true),
        ("creating", true),
        ("suspended", false),
        ("drained", false),
    ] {
        let world = World::new([claim()]).sessions([session(hand, state)]);
        assert_eq!(live(world), expected, "{state}");
    }
    assert!(!live(World::new([claim()])), "no session");
    assert!(
        live(World::new([
            claim().set("updated_at", "2026-12-22T11:45:00Z")
        ])),
        "changed within the quiet limit"
    );
    assert!(
        live(World::new([claim()]).sessions([session("alpha/weforge-method.s", "active")])),
        "a charge without its rig's prefix"
    );
    let mut unlisted = World::new([claim()]);
    unlisted.sessions = None;
    assert!(live(unlisted), "no session list");
    // A hand's alias claims a bead that is not yet in progress, and a pool
    // worker's claim stands with no session of a hand's.
    let open = World::new([bead("c-t").assignee(hand)]).sessions([session(hand, "active")]);
    assert!(live(open));
    assert!(live(World::new([bead("c-t")
        .status("in_progress")
        .assignee("worker-1")])));
    assert!(!live(World::new([bead("c-t").assignee("worker-1")])));
    assert!(!live(World::new([claim().status("closed")])));
}

/// The waits of `c-t`, with the rows of `world` beside it.
fn waits(world: World) -> Vec<Wait> {
    world.read(|rows| rows.waits(rows.bead("c-t").unwrap()))
}

fn entry(bead_: &str) -> Bead {
    bead("c-t").meta("weforge.wait.for", bead_)
}

fn id(id: &str) -> String {
    id.to_string()
}

#[test]
fn each_wait_is_read_and_none_hides_another() {
    let merged = |id: &str| bead(id).meta("weforge.close.merged_commit", "0123abc");
    let cases: Vec<(&str, World, Vec<Wait>)> = vec![
        (
            "an edge to an open bead",
            World::new([bead("c-t").blocks("c-on"), bead("c-on")]),
            vec![Wait::Edge(id("c-on"))],
        ),
        (
            "an edge to a closed bead",
            World::new([bead("c-t").blocks("c-on"), bead("c-on").status("closed")]),
            vec![],
        ),
        (
            "an edge to a bead missing from a scope that was read",
            World::new([bead("c-t").blocks("c-on")]),
            vec![],
        ),
        (
            "a proposal with no merge read",
            World::new([bead("c-t").meta("weforge.wait.proposal", "p")]),
            vec![Wait::Owner],
        ),
        (
            "a proposal whose merge was read",
            World::new([bead("c-t")
                .meta("weforge.wait.proposal", "p")
                .meta("weforge.wait.merged", &"a".repeat(40))]),
            vec![],
        ),
        (
            "a due date ahead",
            World::new([bead("c-t").set("due_at", "2026-12-23T00:00:00Z")]),
            vec![Wait::Date],
        ),
        (
            "a due date passed",
            World::new([bead("c-t").set("due_at", "2026-12-21T00:00:00Z")]),
            vec![],
        ),
        (
            "a deferred bead's defer date ahead",
            World::new([bead("c-t")
                .status("deferred")
                .set("defer_until", "2026-12-23T00:00:00Z")]),
            vec![Wait::Date],
        ),
        (
            "a merge met by the key on an open bead",
            World::new([entry("a-on:merged"), merged("a-on")]),
            vec![],
        ),
        (
            "a merge not met",
            World::new([entry("a-on:merged"), bead("a-on")]),
            vec![Wait::Entry(id("a-on"))],
        ),
        (
            "a merge met by a close's reason",
            World::new([
                entry("a-on:merged"),
                bead("a-on")
                    .status("closed")
                    .set("close_reason", "Merged as 0123abc"),
            ]),
            vec![],
        ),
        (
            "a merge that a close does not show",
            World::new([entry("a-on:merged"), bead("a-on").status("closed")]),
            vec![Wait::Broken(id("a-on"))],
        ),
        (
            "a close met",
            World::new([entry("a-on:closed"), bead("a-on").status("closed")]),
            vec![],
        ),
        (
            "a close not met by a merge",
            World::new([entry("a-on:closed"), merged("a-on")]),
            vec![Wait::Entry(id("a-on"))],
        ),
        (
            "two at once",
            World::new([
                entry("a-on:closed")
                    .blocks("c-on")
                    .meta("weforge.wait.proposal", "p"),
                bead("a-on"),
                bead("c-on"),
            ]),
            vec![Wait::Edge(id("c-on")), Wait::Owner, Wait::Entry(id("a-on"))],
        ),
        (
            "a bead no scope holds",
            World::new([entry("a-gone:merged"), bead("a-other")]),
            vec![Wait::Broken(id("a-gone"))],
        ),
    ];
    for (name, world, expected) in cases {
        assert_eq!(waits(world), expected, "{name}");
    }
    let malformed = waits(World::new([entry("a-on")]));
    assert!(matches!(malformed[..], [Wait::Broken(_)]), "{malformed:?}");
}

#[test]
fn what_was_not_read_is_unknown_and_never_met() {
    // An edge to a missing bead in a scope that was not read.
    let mut world = World::new([bead("c-t").blocks("c-on")]);
    world.unreadable = vec!["the city".into()];
    assert_eq!(waits(world), [Wait::Unknown(id("c-on"))]);

    // A missing entry: unknown where the scope that may hold it was not read.
    let mut world = World::new([entry("a-on:merged")]);
    world.unreadable = vec!["alpha".into()];
    assert_eq!(waits(world), [Wait::Unknown(id("a-on"))]);

    // A sweep's listing holds no closed bead: unknown until it is told.
    let mut world = World::new([entry("a-on:merged")]);
    world.closed = false;
    assert_eq!(waits(world.clone()), [Wait::Unknown(id("a-on"))]);
    world.known.closed.insert(id("a-on"), true);
    assert_eq!(waits(world.clone()), []);
    world.known.closed.insert(id("a-on"), false);
    assert_eq!(waits(world.clone()), [Wait::Broken(id("a-on"))]);

    // A bead opened again after it was known as closed is read as open.
    world.known.closed.insert(id("a-on"), true);
    world.add([bead("a-on")]);
    assert_eq!(waits(world), [Wait::Entry(id("a-on"))]);
}

#[test]
fn free_is_open_with_no_assignee_and_no_wait() {
    let free = |bead: Bead| World::new([bead]).read(|rows| rows.free(rows.bead("c-t").unwrap()));

    assert!(free(bead("c-t")));
    assert!(!free(bead("c-t").status("blocked")));
    assert!(!free(bead("c-t").status("deferred")));
    assert!(!free(bead("c-t").status("in_progress")));
    assert!(!free(bead("c-t").assignee("x")));
    assert!(!free(bead("c-t").meta("weforge.wait.for", "")));
}

fn builds(world: &World) -> Vec<Build> {
    world.read(|rows| rows.builds())
}

fn build(root: &str, rig: &str, part: Option<&str>, parked: bool) -> Build {
    Build {
        root: root.into(),
        rig: rig.into(),
        part: part.map(String::from),
        parked,
    }
}

#[test]
fn a_build_s_part_is_found_by_the_publish_the_convoy_or_a_lookup() {
    let parts = || {
        World::new(change("s"))
            .with(derived_part("s", "a", "1"))
            .with(derived_part("s", "a", "2"))
    };
    // By a task its convoy tracks, and only the part it builds.
    let world = parts().with([root("a-root", "a-s2")]);
    assert_eq!(
        builds(&world),
        [build("a-root", "alpha", Some("a-s2"), false)]
    );
    // By `weforge.publish.part`, on the helper.
    let world = parts().with([
        root("a-root", "a-s2"),
        helper("a-publish", "a-root", Some("a-s1")),
    ]);
    assert_eq!(
        builds(&world),
        [build("a-root", "alpha", Some("a-s1"), false)]
    );
    // A sweep lists no closed convoy and no closed task: the lookup's answer,
    // or none, and the rig is occupied either way.
    let mut world = World::new([root("a-root", "a-s1")]);
    world.closed = false;
    assert_eq!(builds(&world), [build("a-root", "alpha", None, false)]);
    world.known.builds.insert(id("a-root"), id("a-s1"));
    assert_eq!(
        builds(&world),
        [build("a-root", "alpha", Some("a-s1"), false)]
    );
    // The lookup found that it is no build.
    world.known.builds.insert(id("a-root"), String::new());
    assert_eq!(builds(&world), []);
}

#[test]
fn what_is_and_is_not_a_build() {
    let part = || World::new(derived_part("s", "a", "1"));
    // An open convoy whose tracked tasks are all closed is still built.
    let world = part().with([
        bead("a-s1-t1").status("closed").parent("a-s1"),
        bead("a-s1-t2").status("closed").parent("a-s1"),
        root("a-root", "a-s1"),
    ]);
    assert_eq!(builds(&world).len(), 1);
    // A root still open after its convoy closed, and one that has closed.
    let world = part().with([
        bead("a-s1-convoy")
            .kind("convoy")
            .status("closed")
            .meta("gc.plan.kind", "convoy")
            .edge("a-s1-t1", "tracks", OLD),
        root("a-root", "a-s1"),
    ]);
    assert_eq!(builds(&world).len(), 1);
    let world = part().with([root("a-root", "a-s1").status("closed")]);
    assert_eq!(builds(&world), []);
    // A publish helper open after its caller closed is still the build.
    let world = part().with([
        root("a-root", "a-s1").status("closed"),
        helper("a-publish", "a-root", None),
    ]);
    assert_eq!(
        builds(&world),
        [build("a-root", "alpha", Some("a-s1"), false)]
    );
    // A drain unit's root, and a workflow over a convoy derive did not make.
    let world = part().with([
        root("a-unit", "a-s1").meta("gc.drain_control_id", "a-drain"),
        bead("a-plain").kind("convoy"),
        bead("a-other")
            .meta("gc.kind", "workflow")
            .meta("gc.input_convoy_id", "a-plain"),
    ]);
    assert_eq!(builds(&world), []);
}

#[test]
fn a_build_is_parked_where_a_blocked_step_s_ancestry_ends_at_it() {
    let parts = || World::new(derived_part("s", "a", "1")).with([root("a-root", "a-s1")]);
    // Beneath a drain unit: the step, its unit's root, the drain, the build.
    let world = parts().with([
        bead("a-step")
            .status("blocked")
            .meta("gc.root_bead_id", "a-unit"),
        root("a-unit", "a-s1").meta("gc.drain_control_id", "a-drain"),
        bead("a-drain").meta("gc.root_bead_id", "a-root"),
    ]);
    assert!(builds(&world)[0].parked);
    // In a publish helper.
    let world = parts().with([
        helper("a-publish", "a-root", None),
        bead("a-step")
            .status("blocked")
            .meta("gc.root_bead_id", "a-publish"),
    ]);
    assert!(builds(&world)[0].parked);
    let world = parts().with([bead("a-step").meta("gc.root_bead_id", "a-root")]);
    assert!(!builds(&world)[0].parked);
}

#[test]
fn a_sweep_asks_what_its_rows_cannot_tell_when_it_is_due() {
    let mut world = World::new([
        bead("c-s").kind("epic").label("s"),
        bead("c-bare").kind("epic").label("bare"),
        bead("c-low").kind("epic").set("priority", 4),
        bead("c-t")
            .parent("c-s")
            .meta("weforge.wait.for", "a-on:merged c-s:closed"),
        root("b-root", "b-part"),
    ]);
    assert_eq!(world.read(|rows| rows.asks()), [], "a card asks nothing");

    world.closed = false;
    let all = [
        Ask::Bead(id("a-on")),
        Ask::Epic(id("c-bare")),
        Ask::Epic(id("c-s")),
        Ask::Build(id("b-root")),
    ];
    assert_eq!(world.read(|rows| rows.asks()), all);

    // What is known is not asked; an epic with no phase is asked again after a
    // day, and a question that failed after an hour.
    let asked = |at: &str, answer| Asked {
        at: at.into(),
        answer,
    };
    world.known.closed.insert(id("a-on"), true);
    world.known.changes = BTreeSet::from([id("c-s")]);
    for (ask, at, answer, due) in [
        (
            Ask::Epic(id("c-bare")),
            "2026-12-21T13:00:00Z",
            NoAnswer::None,
            false,
        ),
        (
            Ask::Epic(id("c-bare")),
            "2026-12-21T12:00:00Z",
            NoAnswer::None,
            true,
        ),
        (
            Ask::Build(id("b-root")),
            "2026-12-22T11:30:00Z",
            NoAnswer::Failed,
            false,
        ),
        (
            Ask::Build(id("b-root")),
            "2026-12-22T11:00:00Z",
            NoAnswer::Failed,
            true,
        ),
    ] {
        let mut world = world.clone();
        world.known.asked.insert(ask.key(), asked(at, answer));
        assert_eq!(
            world.read(|rows| rows.asks()).contains(&ask),
            due,
            "{ask:?} {at}"
        );
    }
}

// The pieces of work, in the queue's order.

impl World {
    /// The queue read from the rows. Every table holds the queue to its two
    /// promises: each open epic is accounted for once, and the reader that
    /// lists no closed bead comes to the same answer as the one that lists all.
    fn queue(&self) -> Queue {
        let queue = self.queue_once();
        self.accounts_for_every_epic(&queue);
        if self.closed && self.unreadable.is_empty() && !self.names_an_absent_bead() {
            let (sweep, swept) = self.swept();
            sweep.accounts_for_every_epic(&swept);
            assert_eq!(swept.pieces, queue.pieces, "the two readers' pieces");
            assert_eq!(swept.changes, queue.changes, "the two readers' changes");
            assert_eq!(swept.findings, queue.findings, "the two readers' findings");
            assert_eq!(swept.outside, queue.outside, "the two readers' outside");
        }
        queue
    }

    /// Whether a wait names a bead no scope holds, which the card calls broken
    /// and the sweep cannot, since the store answers alike for such a bead and
    /// for a read that failed.
    fn names_an_absent_bead(&self) -> bool {
        let rows: Vec<&Value> = self.stores.iter().flatten().collect();
        rows.iter()
            .filter_map(|row| row["metadata"]["weforge.wait.for"].as_str())
            .flat_map(|value| value.split([',', ' ', '\n']))
            .filter_map(|entry| entry.split_once(':'))
            .any(|(id, _)| !rows.iter().any(|row| row["id"] == id))
    }

    /// Each open epic at P0 to P3 with no parent is one change, or counted
    /// outside the loop, or asked about.
    fn accounts_for_every_epic(&self, queue: &Queue) {
        let epics: BTreeSet<&str> = self.stores[0]
            .iter()
            .filter(|row| {
                row["issue_type"] == "epic"
                    && row["status"] != "closed"
                    && row["priority"].as_u64() <= Some(3)
                    && !row["dependencies"].as_array().is_some_and(|edges| {
                        edges.iter().any(|edge| edge["type"] == "parent-child")
                    })
                    && row.get("parent").is_none()
            })
            .filter_map(|row| row["id"].as_str())
            .collect();
        let changes: BTreeSet<&str> = queue
            .changes
            .iter()
            .map(|change| change.epic.as_str())
            .collect();
        let asked: BTreeSet<&str> = queue
            .asks
            .iter()
            .filter_map(|ask| match ask {
                Ask::Epic(id) => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(changes.len(), queue.changes.len(), "a change listed twice");
        assert!(changes.is_subset(&epics) && asked.is_subset(&epics));
        assert!(changes.is_disjoint(&asked));
        assert_eq!(
            changes.len() + asked.len() + queue.outside,
            epics.len(),
            "an epic passed over: {:?}",
            self.stores[0]
        );
    }

    /// What the sweep holds once its lookups are answered from these rows.
    fn swept(&self) -> (World, Queue) {
        let mut sweep = self.clone();
        sweep.closed = false;
        for store in &mut sweep.stores {
            store.retain(|row| row["status"] != "closed");
        }
        let full = self.queue_once();
        let builds = self.read(|rows| rows.builds());
        for _ in 0..4 {
            let queue = sweep.queue_once();
            if queue.asks.is_empty() {
                return (sweep, queue);
            }
            for ask in &queue.asks {
                let row = |id: &str| self.stores.iter().flatten().find(|row| row["id"] == id);
                let answered = match ask {
                    Ask::Bead(id) => row(id)
                        .map(|row| {
                            sweep.known.closed.insert(id.clone(), is_merged(row));
                            let parent = row["parent"].as_str().unwrap_or_default();
                            sweep.known.parents.insert(id.clone(), parent.to_owned());
                        })
                        .is_some(),
                    Ask::Epic(id) => {
                        let change = full.changes.iter().any(|change| &change.epic == id);
                        if change {
                            sweep.known.changes.insert(id.clone());
                        }
                        change
                    }
                    Ask::Build(id) => {
                        let part = builds
                            .iter()
                            .find(|build| &build.root == id)
                            .and_then(|build| build.part.clone());
                        sweep
                            .known
                            .builds
                            .insert(id.clone(), part.unwrap_or_default());
                        true
                    }
                    Ask::Tasks(id) => {
                        let tasks = self.stores.iter().flatten().any(|row| {
                            row["parent"] == **id && row["metadata"].get("weforge.stage").is_none()
                        });
                        if tasks {
                            sweep.known.tasks.insert(id.clone());
                        }
                        tasks
                    }
                };
                if !answered {
                    sweep.known.asked.insert(
                        ask.key(),
                        Asked {
                            at: NOW.into(),
                            answer: NoAnswer::None,
                        },
                    );
                }
            }
        }
        panic!("the sweep goes on asking: {:?}", sweep.queue_once().asks);
    }

    fn queue_once(&self) -> Queue {
        let stores = self.stores();
        read(&Facts {
            stores: &stores,
            closed: self.closed,
            unreadable: &self.unreadable,
            sessions: self.sessions.as_deref(),
            known: &self.known,
            since: &self.since,
            quiet: QUIET,
            now: utc(NOW),
        })
    }
}

/// A piece as `<kind> <slug or -> <part, or the repository, or ->`.
fn line(piece: &Piece) -> String {
    format!(
        "{} {} {}",
        piece.kind.name(),
        piece.slug.as_deref().unwrap_or("-"),
        piece
            .part
            .as_deref()
            .or(piece.repository.as_deref())
            .unwrap_or("-"),
    )
}

fn pieces(world: &World) -> Vec<String> {
    world.queue().pieces.iter().map(line).collect()
}

/// A row of `world` changed by `change`.
fn alter(world: &World, id: &str, change: impl FnOnce(Bead) -> Bead) -> World {
    let mut world = world.clone();
    let row = world
        .stores
        .iter()
        .flatten()
        .find(|row| row["id"] == id)
        .unwrap_or_else(|| panic!("no row {id}"))
        .clone();
    world.add([change(Bead(row))]);
    world
}

fn close(world: &World, id: &str) -> World {
    alter(world, id, |bead| bead.status("closed"))
}

/// A change `s` whose build is open over one derived part of `alpha`.
fn building() -> World {
    World::new(change("s")).with(derived_part("s", "a", "1"))
}

#[test]
fn a_derived_part_is_built_until_one_condition_fails() {
    assert_eq!(pieces(&building()), ["build s 1"]);

    let base = building();
    let off: Vec<(&str, World)> = vec![
        ("no derived convoy and no free task", {
            let w = close(&base, "a-s1-convoy");
            let w = alter(&w, "a-s1-convoy", |b| b.meta("gc.plan.kind", "other"));
            alter(&w, "a-s1-t1", |b| b.status("blocked"))
        }),
        (
            "the part is assigned",
            alter(&base, "a-s1", |b| b.assignee("x")),
        ),
        (
            "the part waits",
            alter(&base, "a-s1", |b| b.set("due_at", "2026-12-30T00:00:00Z")),
        ),
        ("no order is recorded", {
            let mut w = base.clone().with(derived_part("s", "a", "2"));
            w = alter(&w, "a-s2", |b| b.status("blocked"));
            alter(&w, "a-s1", |b| {
                let mut b = b;
                b.0["metadata"]
                    .as_object_mut()
                    .unwrap()
                    .remove("weforge.wait.for");
                b
            })
        }),
        (
            "the change is early",
            alter(&base, "c-s-plan", |b| b.status("in_progress")),
        ),
        (
            "the build's phase is blocked",
            alter(&base, "c-s-build", |b| b.status("blocked")),
        ),
        (
            "the build's phase waits outside",
            alter(&base, "c-s-build", |b| {
                b.set("due_at", "2026-12-30T00:00:00Z")
            }),
        ),
        (
            "no task is free",
            alter(&base, "a-s1-t1", |b| b.status("blocked")),
        ),
        (
            "a claim beneath it is live",
            alter(&base, "a-s1-t1", |b| {
                b.status("in_progress").assignee("worker")
            }),
        ),
        (
            "a build of it is open",
            base.clone().with([root("a-root", "a-s1")]),
        ),
        ("its rig is busy", {
            let w = base.clone().with(derived_part("t", "a", "9"));
            w.with([root("a-root", "a-t9")])
        }),
        (
            "the epic is deferred",
            alter(&base, "c-s", |b| b.status("deferred")),
        ),
        (
            "the epic waits",
            alter(&base, "c-s", |b| b.meta("weforge.wait.proposal", "p")),
        ),
        (
            "a phase bead has no label",
            base.clone()
                .with([bead("c-s-d").title("Build: s").parent("c-s")]),
        ),
        (
            "a phase bead has two",
            base.clone().with([bead("c-s-d")
                .label("phase:deploy")
                .label("phase:plan")
                .parent("c-s")
                .status("blocked")]),
        ),
        ("two plain labels", alter(&base, "c-s", |b| b.label("t"))),
    ];
    for (name, world) in off {
        let found: Vec<_> = pieces(&world)
            .into_iter()
            .filter(|piece| piece.starts_with("build s") || piece.starts_with("hand-part s"))
            .collect();
        assert_eq!(found, Vec::<String>::new(), "{name}");
    }
}

#[test]
fn a_part_no_convoy_tracks_is_a_hand_s_and_one_with_no_task_is_ready() {
    let part = bead("c-part")
        .parent("c-s")
        .label("member:x")
        .meta("weforge.wait.for", "none");
    let world = World::new(change("s")).with([part.clone()]);
    assert_eq!(pieces(&world), ["hand-part s x"]);

    let tasked = world.clone().with([bead("c-t").parent("c-part")]);
    assert_eq!(pieces(&tasked), ["hand-part s x"]);
    let waiting = alter(&tasked, "c-t", |b| b.status("blocked"));
    assert_eq!(pieces(&waiting), Vec::<String>::new());
    // A lone part with no number has no order to record.
    let lone = World::new(change("s")).with([bead("c-part").parent("c-s").label("member:x")]);
    assert_eq!(pieces(&lone), ["hand-part s x"]);
    // A hand's part is offered while its rig builds another.
    let world = building()
        .with([bead("a-hand")
            .kind("epic")
            .label("s")
            .label("member:alpha")
            .meta("weforge.wait.for", "none")])
        .with([root("a-root", "a-s1")]);
    assert_eq!(pieces(&world), ["hand-part s alpha"]);
}

#[test]
fn a_build_whose_part_is_not_known_holds_the_rig_s_derived_parts() {
    let mut world = building().with([
        bead("a-hand")
            .kind("epic")
            .label("s")
            .label("member:alpha")
            .meta("weforge.wait.for", "none"),
        bead("a-root")
            .status("in_progress")
            .meta("gc.kind", "workflow")
            .meta("gc.input_convoy_id", "a-closed-convoy"),
    ]);
    world.closed = false;
    world.known.changes.insert("c-s".into());
    world.known.tasks.insert("a-hand".into());

    let queue = world.queue();

    assert!(
        queue.asks.contains(&Ask::Build("a-root".into())),
        "{:?}",
        queue.asks
    );
    assert!(
        queue
            .pieces
            .iter()
            .all(|piece| piece.kind.name() != "build"),
        "{:?}",
        queue.pieces
    );
}

#[test]
fn the_plan_and_the_phase() {
    let planning =
        World::new(change("s")).with([bead("c-s-plan").label("phase:plan").parent("c-s")]);
    assert_eq!(pieces(&planning), ["plan s -"]);
    let briefed = alter(&planning, "c-s-brainstorm", |b| b.status("open"));
    assert_eq!(pieces(&briefed), Vec::<String>::new());
    let held = alter(&planning, "c-s-plan", |b| b.assignee("weforge-method.s"));
    assert_eq!(pieces(&held), Vec::<String>::new());
    let waiting = alter(&planning, "c-s", |b| {
        b.set("due_at", "2026-12-30T00:00:00Z")
    });
    assert_eq!(pieces(&waiting), Vec::<String>::new());

    // A build's phase that never started, with no part.
    let unbuilt = World::new(change("s"));
    assert_eq!(pieces(&unbuilt), ["phase s -"]);
    let begun = alter(&unbuilt, "c-s-build", |b| b.status("in_progress"));
    assert_eq!(pieces(&begun), Vec::<String>::new());
    let mut unread = unbuilt.clone();
    unread.unreadable = vec!["beta".into()];
    assert_eq!(pieces(&unread), Vec::<String>::new());
    assert_eq!(pieces(&building()), ["build s 1"], "a part is left");
}

#[test]
fn a_part_is_settled_when_merged_or_its_tasks_are_done() {
    let merged = |world: &World| {
        alter(world, "a-s1", |b| {
            b.meta("weforge.close.merged_commit", "0123abc")
        })
    };
    let done = close(&close(&building(), "a-s1-t1"), "a-s1-t2");
    assert_eq!(pieces(&done), ["settle s 1"]);
    let open_merged = merged(&done);
    assert_eq!(pieces(&open_merged), ["settle s 1"]);
    // A merged part with a free task that is no deploy task, and one with only
    // a deploy task.
    assert_eq!(pieces(&merged(&building())), ["settle s 1"]);
    let deploying = merged(&alter(&close(&building(), "a-s1-t1"), "a-s1-t2", |b| {
        b.label("deploy")
    }));
    assert_eq!(pieces(&deploying), ["deploy s 1"]);
    let claimed = alter(&done, "a-s1", |b| {
        b.status("in_progress").assignee("worker")
    });
    assert_eq!(pieces(&claimed), Vec::<String>::new());
    let publishing = done.clone().with([root("a-root", "a-s1")]);
    assert_eq!(pieces(&publishing), Vec::<String>::new());

    // A plan's merge that was read.
    let plan = World::new(change("s")).with([bead("c-s-plan")
        .label("phase:plan")
        .parent("c-s")
        .status("in_progress")
        .meta("weforge.wait.proposal", "p")
        .meta("weforge.wait.merged", &"a".repeat(40))]);
    assert_eq!(pieces(&plan), ["settle s -"]);
}

#[test]
fn a_close_that_shows_a_merge_frees_what_waits_for_it() {
    let world = building()
        .with(derived_part("s", "a", "2"))
        .with([bead("a-s1-d")
            .label("s")
            .label("deploy")
            .parent("a-s1")
            .blocks("a-s1-t2")]);
    let world = close(&close(&world, "a-s1-t1"), "a-s1-t2");
    let world = alter(&world, "a-s2", |b| {
        b.meta("weforge.wait.for", "a-s1:merged")
    });
    for merged in [
        alter(&world, "a-s1", |b| {
            b.meta("weforge.close.merged_commit", "0123abc")
        }),
        alter(&world, "a-s1", |b| {
            b.status("closed").set("close_reason", "Merged as 0123abc")
        }),
    ] {
        assert!(
            pieces(&merged).contains(&"build s 2".to_string()),
            "{:?}",
            pieces(&merged)
        );
    }
    assert!(!pieces(&world).contains(&"build s 2".to_string()));
}

#[test]
fn a_deploy_task_waits_for_what_it_delivers() {
    let part = |number: &str, order: &str| {
        bead(&format!("c-p{number}"))
            .parent("c-s")
            .label("member:x")
            .meta("weforge.plan.part", number)
            .meta("weforge.wait.for", order)
    };
    let deploys = |world: &World| -> Vec<String> {
        pieces(world)
            .into_iter()
            .filter(|piece| piece.starts_with("deploy"))
            .collect()
    };

    // After a part's own work: not before the merge, sibling closed or not.
    let after = building().with([bead("a-s1-d")
        .label("s")
        .label("deploy")
        .parent("a-s1")
        .blocks("a-s1-t2")]);
    let after = close(&close(&after, "a-s1-t1"), "a-s1-t2");
    assert_eq!(deploys(&after), Vec::<String>::new());
    let mut sweep = after.clone();
    sweep.closed = false;
    sweep.stores[1].retain(|row| row["status"] != "closed");
    sweep.known.changes.insert("c-s".into());
    assert_eq!(deploys(&sweep), Vec::<String>::new());
    let merged = alter(&after, "a-s1", |b| {
        b.meta("weforge.close.merged_commit", "0123abc")
    });
    assert_eq!(deploys(&merged), ["deploy s 1"]);
    // Held while its build is at its last step, the merge recorded or not.
    assert_eq!(
        deploys(&merged.clone().with([root("a-root", "a-s1")])),
        Vec::<String>::new()
    );
    assert_eq!(
        deploys(&after.clone().with([root("a-root", "a-s1")])),
        Vec::<String>::new()
    );

    // The first task of a delivery's part: offered only when its order, which
    // names something, is met.
    let delivery = |order: Option<&str>| {
        let mut bead_ = bead("c-p2")
            .parent("c-s")
            .label("member:city")
            .meta("weforge.plan.part", "2");
        if let Some(order) = order {
            bead_ = bead_.meta("weforge.wait.for", order);
        }
        World::new(change("s")).with([
            part("1", "none"),
            bead_,
            bead("c-d").parent("c-p2").label("deploy"),
        ])
    };
    assert_eq!(deploys(&delivery(None)), Vec::<String>::new());
    assert_eq!(deploys(&delivery(Some("none"))), Vec::<String>::new());
    assert_eq!(
        deploys(&delivery(Some("c-p1:merged"))),
        Vec::<String>::new()
    );
    let met = alter(&delivery(Some("c-p1:merged")), "c-p1", |b| {
        b.meta("weforge.close.merged_commit", "0123abc")
    });
    assert_eq!(deploys(&met), ["deploy s 2"]);
    // The epic may wait for the deploy to close; that holds no deploy.
    let gated = alter(&met, "c-s", |b| b.blocks("c-d"));
    assert_eq!(deploys(&gated), ["deploy s 2"]);

    // In no part: every part, after the build's phase.
    let loose = World::new(change("s"))
        .with([part("1", "none"), bead("c-d").parent("c-s").label("deploy")]);
    assert_eq!(
        deploys(&loose),
        Vec::<String>::new(),
        "the build's phase is open"
    );
    let built = close(&loose, "c-s-build");
    assert_eq!(
        deploys(&built),
        Vec::<String>::new(),
        "a part is not merged"
    );
    let merged = alter(&built, "c-p1", |b| {
        b.meta("weforge.close.merged_commit", "0123abc")
    });
    assert_eq!(deploys(&merged), ["deploy s -"]);
    let closed = close(&built, "c-p1");
    assert_eq!(
        deploys(&closed),
        ["deploy s -"],
        "a part closed without a merge holds nothing"
    );
}

#[test]
fn a_part_whose_tasks_are_done_is_asked_about_where_closed_beads_are_not_listed() {
    let done = close(&close(&building(), "a-s1-t1"), "a-s1-t2");
    let done = close(&done, "a-s1-convoy");
    let mut sweep = done.clone();
    sweep.closed = false;
    for store in &mut sweep.stores {
        store.retain(|row| row["status"] != "closed");
    }
    sweep.known.changes.insert("c-s".into());

    let queue = sweep.queue();
    assert_eq!(queue.asks, [Ask::Tasks("a-s1".into())]);
    assert_eq!(queue.pieces, [], "unknown is never met");

    let mut answered = sweep.clone();
    answered.known.tasks.insert("a-s1".into());
    assert_eq!(pieces(&answered), pieces(&done));
    assert_eq!(answered.queue().asks, []);

    // A part with no task at all is ready once the store says so, and is asked
    // about again after a day.
    let mut none = sweep.clone();
    let ask = Ask::Tasks("a-s1".into());
    for (at, asks) in [("2026-12-22T11:00:00Z", 0), ("2026-12-21T11:00:00Z", 1)] {
        none.known.asked.insert(
            ask.key(),
            Asked {
                at: at.into(),
                answer: NoAnswer::None,
            },
        );
        assert_eq!(pieces(&none), ["hand-part s 1"], "{at}");
        assert_eq!(none.queue().asks.len(), asks, "{at}");
    }
}

#[test]
fn a_suspended_hand_is_woken_when_every_wait_it_names_is_met() {
    let hand = "weforge-method.s";
    let claim = bead("c-t")
        .status("in_progress")
        .assignee(hand)
        .set("started_at", "2026-12-20T00:00:00Z");
    let later = "2026-12-21T00:00:00Z";
    let world = |claim: Bead| {
        World::new(change("s"))
            .with([
                claim.parent("c-s"),
                bead("c-on"),
                bead("c-off").status("closed"),
            ])
            .sessions([session(hand, "suspended")])
    };
    let named = |world: &World| world.read(|rows| rows.named(rows.bead("c-t").unwrap()));
    let woken = |world: &World| pieces(world).iter().any(|piece| piece.starts_with("wake"));

    let met = world(claim.clone().edge("c-off", "blocks", later));
    assert_eq!(named(&met), Named::Met);
    assert!(woken(&met));
    assert_eq!(met.queue().pieces[0].alias.as_deref(), Some(hand));

    for (name, claim, expected) in [
        (
            "an unmet edge",
            claim.clone().edge("c-on", "blocks", later),
            Named::Unmet,
        ),
        (
            "one of two met",
            claim
                .clone()
                .edge("c-off", "blocks", later)
                .meta("weforge.wait.for", "c-on:closed"),
            Named::Unmet,
        ),
        (
            "an entry nothing meets",
            claim.clone().meta("weforge.wait.for", "c-off:merged"),
            Named::Unmet,
        ),
        (
            "a date ahead",
            claim.clone().set("due_at", "2026-12-30T00:00:00Z"),
            Named::Unmet,
        ),
        (
            "a date passed",
            claim.clone().set("due_at", "2026-12-21T00:00:00Z"),
            Named::Met,
        ),
        (
            "an edge older than the claim",
            claim.clone().blocks("c-off"),
            Named::No,
        ),
        ("no wait", claim.clone(), Named::No),
        (
            "an order of none",
            claim.clone().meta("weforge.wait.for", "none"),
            Named::No,
        ),
    ] {
        let world = world(claim);
        assert_eq!(named(&world), expected, "{name}");
        assert_eq!(woken(&world), expected == Named::Met, "{name}");
    }

    let mut unknown = world(claim.meta("weforge.wait.for", "c-gone:closed"));
    unknown.closed = false;
    assert_eq!(named(&unknown), Named::Unmet);
    let drained = met.clone().sessions([session(hand, "drained")]);
    assert!(!woken(&drained));
    let proposed = alter(&met, "c-t", |b| b.meta("weforge.wait.proposal", "p"));
    assert!(!woken(&proposed));
}

/// A change `slug` at `priority` with its plan ready, and in motion or not.
fn planning(slug: &str, priority: u64) -> Vec<Bead> {
    let mut beads = change(slug);
    beads[0] = beads[0].clone().set("priority", priority);
    beads[2] = beads[2].clone().status("open");
    beads
}

#[test]
fn the_queue_is_ordered_by_class_motion_priority_and_age() {
    // In motion: its build's phase is in progress.
    let moving = |slug: &str, priority: u64| {
        let mut beads = change(slug);
        beads[0] = beads[0].clone().set("priority", priority);
        beads[3] = beads[3].clone().status("in_progress");
        let mut part = derived_part(slug, "a", "1");
        if slug == "m2" {
            part = derived_part(slug, "b", "1");
        }
        beads.extend(part);
        beads
    };
    let at = |bead: Bead, made: &str| bead.set("created_at", made);
    let mut world = World::new(planning("p0", 0))
        .with(planning("q1", 1))
        .with(planning("q3", 3))
        .with(planning("old", 2))
        .with(planning("new", 2))
        .with(moving("m2", 2))
        .with([
            at(
                bead("c-fix")
                    .meta("weforge.stage", "accepted")
                    .label("fixes:x"),
                OLD,
            ),
            bead("c-hot")
                .meta("weforge.stage", "expedite")
                .set("priority", 3),
        ]);
    world = alter(&world, "c-new-plan", |b| at(b, "2026-12-09T00:00:00Z"));
    let order = |world: &World| pieces(world);

    assert_eq!(
        order(&world),
        [
            "plan p0 -",
            "expedite - -",
            "plan q1 -",
            "build m2 1",
            "fixes - x",
            "plan old -",
            "plan new -",
            "plan q3 -",
        ]
    );

    // The time the sweep first found a piece stands before its creation.
    let mut found = world.clone();
    found
        .since
        .insert("plan:c-new-plan".into(), utc("2026-11-01T00:00:00Z"));
    let lines = order(&found);
    let place = |line: &str| lines.iter().position(|l| l == line).unwrap();
    assert!(place("plan new -") < place("plan old -"), "{lines:?}");

    // A wake goes to the head of its change's class.
    let hand = "weforge-method.q";
    let woken = world
        .with([bead("c-q3-t")
            .parent("c-q1")
            .status("in_progress")
            .assignee(hand)
            .set("started_at", OLD)
            .set("due_at", "2026-12-21T00:00:00Z")])
        .sessions([session(hand, "suspended")]);
    let lines = order(&woken);
    let place = |line: &str| lines.iter().position(|l| l.starts_with(line)).unwrap();
    assert!(place("wake q1") < place("plan q1"), "{lines:?}");
    assert!(place("expedite") < place("wake q1"), "{lines:?}");
}

#[test]
fn the_fix_batch_takes_five_of_one_repository() {
    let finding = |id: &str, made: &str| {
        bead(id)
            .meta("weforge.stage", "accepted")
            .set("created_at", made)
    };
    let batch = |world: &World| -> Option<(String, Vec<String>)> {
        world
            .queue()
            .pieces
            .into_iter()
            .find(|piece| piece.kind.name() == "fixes")
            .map(|piece| (piece.repository.unwrap(), piece.beads))
    };
    let mut world =
        World::new((1..=6).map(|n| finding(&format!("a-{n}"), &format!("2026-12-0{n}T00:00:00Z"))))
            .with([
                finding("b-1", "2026-12-02T00:00:00Z"),
                finding("a-0", "2026-11-01T00:00:00Z").assignee("x"),
                finding("a-7", "2026-11-02T00:00:00Z").set("due_at", "2026-12-30T00:00:00Z"),
                finding("a-8", "2026-11-03T00:00:00Z").blocks("a-1"),
            ]);
    let (repository, beads) = batch(&world).unwrap();
    assert_eq!(repository, "alpha");
    assert_eq!(beads, ["a-1", "a-2", "a-3", "a-4", "a-5"]);

    // The city's findings are placed by their one label.
    world.add([
        finding("c-m", "2026-10-01T00:00:00Z").label("member:m"),
        finding("c-both", "2026-10-02T00:00:00Z")
            .label("member:m")
            .label("fixes:m"),
        finding("c-neither", "2026-09-01T00:00:00Z"),
        finding("c-two", "2026-09-02T00:00:00Z")
            .label("member:m")
            .label("fixes:n"),
    ]);
    let (repository, beads) = batch(&world).unwrap();
    assert_eq!((repository.as_str(), beads.len()), ("m", 2));
    assert_eq!(world.queue().unplaced, 2);

    let running = world.clone().with([bead("c-batch").title("Fix batch: m")]);
    assert_eq!(batch(&running), None);
    assert!(batch(&close(&running, "c-batch")).is_some());
    let mut unread = world.clone();
    unread.unreadable = vec!["beta".into()];
    assert_eq!(batch(&unread), None);
}

#[test]
fn a_piece_names_how_many_changes_wait_on_its_epic() {
    let mut world = World::new(planning("s", 2));
    for slug in ["x", "y", "z"] {
        let mut beads = change(slug);
        beads[0] = beads[0].clone().blocks("c-s");
        world.add(beads);
    }

    let queue = world.queue();

    assert_eq!(
        queue.pieces.iter().map(line).collect::<Vec<_>>(),
        ["plan s -"]
    );
    assert_eq!(queue.pieces[0].holds, 3);
    assert_eq!(queue.pieces[0].key, "plan:c-s-plan");
}

#[test]
fn two_pieces_of_one_change_are_both_given() {
    let world = building().with([bead("a-hand")
        .kind("epic")
        .label("s")
        .label("member:alpha")
        .meta("weforge.plan.part", "2")
        .meta("weforge.wait.for", "none")]);

    assert_eq!(pieces(&world), ["build s 1", "hand-part s 2"]);
}

#[test]
fn the_other_kinds_stop_where_one_condition_fails() {
    let urgent = World::new([bead("c-x").meta("weforge.stage", "expedite")]);
    assert_eq!(pieces(&urgent), ["expedite - -"]);
    for (name, world) in [
        ("held", alter(&urgent, "c-x", |b| b.assignee("x"))),
        (
            "waiting",
            alter(&urgent, "c-x", |b| b.set("due_at", "2026-12-30T00:00:00Z")),
        ),
        (
            "accepted",
            alter(&urgent, "c-x", |b| b.meta("weforge.stage", "accepted")),
        ),
        ("closed", close(&urgent, "c-x")),
    ] {
        assert!(
            !pieces(&world).contains(&"expedite - -".to_string()),
            "{name}"
        );
    }

    let unbuilt = World::new(change("s"));
    let early = alter(&unbuilt, "c-s-plan", |b| b.status("open"));
    assert!(!pieces(&early).contains(&"phase s -".to_string()));

    let done = close(&close(&building(), "a-s1-t1"), "a-s1-t2");
    let blocked = alter(&done, "a-s1-t2", |b| b.status("blocked"));
    assert_eq!(
        pieces(&blocked),
        Vec::<String>::new(),
        "a task is open and not free"
    );
    let claimed = alter(&done, "a-s1-t2", |b| {
        b.status("in_progress").assignee("worker")
    });
    assert_eq!(
        pieces(&claimed),
        Vec::<String>::new(),
        "a claim beneath is live"
    );

    let deploying = close(&World::new(change("s")), "c-s-build")
        .with([bead("c-d").parent("c-s").label("deploy")]);
    assert_eq!(pieces(&deploying), ["deploy s -"]);
    assert_eq!(deploying.queue().pieces[0].beads, ["c-d"]);
    let held = alter(&deploying, "c-d", |b| b.assignee("x"));
    assert_eq!(pieces(&held), Vec::<String>::new());
    let with_part = deploying.with([bead("c-part")
        .parent("c-s")
        .label("member:x")
        .status("blocked")]);
    assert_eq!(pieces(&with_part), Vec::<String>::new());
}

/// A change has three phases. A `phase:deploy` bead is left from the fourth,
/// and only the deploy tasks a city files are work.
#[test]
fn a_phase_deploy_bead_is_read_by_nothing() {
    let without = phases("closed", "closed", "closed");
    for retired in [
        phase("deploy"),
        phase("deploy").status("in_progress"),
        bead("c-s-deploy").title("Deploy: s").parent("c-s"),
    ] {
        let with = without.clone().with([retired]);
        assert_eq!(stand(&with), (State::Stranded, vec!["phases-closed"]));
        assert_eq!(with.queue().pieces, []);
        assert_eq!(
            with.queue().findings[0].beads,
            without.queue().findings[0].beads
        );
    }
    // A deploy task beneath one is the change's own, as any other is.
    let tasked = without.with([
        phase("deploy"),
        bead("c-d").parent("c-s-deploy").label("deploy"),
    ]);
    assert_eq!(pieces(&tasked), ["deploy s -"]);
    assert_eq!(tasked.queue().pieces[0].beads, ["c-d"]);
}

/// A deploy task of the city's scope may carry several changes and outlive
/// each, so one with no parent is a piece of its own.
#[test]
fn a_deploy_task_filed_on_its_own_is_offered() {
    let own = bead("c-deploy").label("deploy").label("s").label("t");
    let world = phases("closed", "closed", "closed").with([own]);
    assert_eq!(pieces(&world), ["deploy - -"]);
    assert_eq!(world.queue().pieces[0].beads, ["c-deploy"]);
    // Its one label is no change's slug.
    let lone = phases("closed", "closed", "closed").with([bead("c-deploy").label("deploy")]);
    assert_eq!(pieces(&lone), ["deploy - -"]);
    // Nor when it wakes the hand that had taken it up.
    let mut woken = alter(&lone, "c-deploy", |b| {
        b.status("in_progress")
            .assignee("weforge-method.h")
            .set("started_at", OLD)
            .set("due_at", OLD)
    });
    woken.sessions = Some(vec![session("weforge-method.h", "suspended")]);
    assert_eq!(pieces(&woken), ["wake - -"]);
    for held in [
        alter(&world, "c-deploy", |b| b.set("due_at", AHEAD)),
        alter(&world, "c-deploy", |b| b.assignee("x")),
        alter(&world, "c-deploy", |b| b.status("closed")),
    ] {
        assert_eq!(pieces(&held), Vec::<String>::new());
    }
}

#[test]
fn a_loose_deploy_waits_with_its_change_and_a_stuck_one_is_not_told_to_close() {
    let world =
        phases("closed", "closed", "closed").with([bead("c-d").parent("c-s").label("deploy")]);
    assert_eq!(pieces(&world), ["deploy s -"]);
    let deferred = alter(&world, "c-s", |b| b.status("deferred"));
    assert_eq!(pieces(&deferred), Vec::<String>::new());
    // An epic that waits for its own deploys to close holds none of them.
    let gated = alter(&world, "c-s", |b| b.blocks("c-d"));
    assert_eq!(pieces(&gated), ["deploy s -"]);
    let two = gated.with([bead("c-d2").parent("c-s").label("deploy")]);
    let both = alter(&two, "c-s", |b| b.blocks("c-d2"));
    assert_eq!(both.queue().pieces.len(), 2);
    // Nor does it hold a start, on whose merge such a deploy waits.
    let unplanned =
        phases("closed", "open", "open").with([bead("c-d").parent("c-s").label("deploy")]);
    assert_eq!(
        pieces(&alter(&unplanned, "c-s", |b| b.blocks("c-d"))),
        ["plan s -"]
    );
    let unbuilt =
        phases("closed", "closed", "open").with([bead("c-d").parent("c-s").label("deploy")]);
    assert_eq!(
        pieces(&alter(&unbuilt, "c-s", |b| b.blocks("c-d"))),
        ["phase s -"]
    );
    let parted = building().with([bead("c-d").parent("c-s").label("deploy")]);
    let offered = pieces(&parted);
    assert!(!offered.is_empty());
    assert_eq!(pieces(&alter(&parted, "c-s", |b| b.blocks("c-d"))), offered);
    // A wait on anything else still does.
    let other = both.with([bead("c-other")]);
    let held = alter(&other, "c-s", |b| b.blocks("c-other"));
    assert_eq!(pieces(&held), Vec::<String>::new());

    let stuck = alter(&world, "c-d", |b| b.status("blocked"));
    assert_eq!(stand(&stuck), (State::Stranded, vec!["idle"]));
    assert!(stuck.queue().findings[0].beads.iter().any(|id| id == "c-d"));
}

// The state of every open change, and what strands it.

/// The one change's state and its findings' words.
fn stand(world: &World) -> (State, Vec<&'static str>) {
    let queue = world.queue();
    let change = queue
        .changes
        .iter()
        .find(|change| change.epic == "c-s")
        .unwrap_or_else(|| panic!("no change: {queue:?}"));
    let classes = queue
        .findings
        .iter()
        .filter(|finding| finding.epic == "c-s")
        .map(|finding| finding.class.name())
        .collect();
    (change.state, classes)
}

/// The change `s` with its brainstorm, plan, and build phases at `statuses`.
fn phases(brainstorm: &str, plan: &str, build: &str) -> World {
    let mut beads = change("s");
    for (at, status) in [(1, brainstorm), (2, plan), (3, build)] {
        beads[at] = beads[at].clone().status(status);
    }
    World::new(beads)
}

/// A phase bead of `s`.
fn phase(name: &str) -> Bead {
    bead(&format!("c-s-{name}"))
        .label(&format!("phase:{name}"))
        .parent("c-s")
}

const AHEAD: &str = "2026-12-30T00:00:00Z";

#[test]
fn every_shape_of_open_epic_has_a_state() {
    use State::*;
    let unbuilt = || World::new(change("s"));
    let shapes: Vec<(&str, World, State, &[&str])> = vec![
        (
            "brainstorm open",
            phases("open", "open", "open"),
            Person,
            &[],
        ),
        (
            "brainstorm in progress",
            phases("in_progress", "open", "open"),
            Person,
            &[],
        ),
        (
            "brainstorm claimed",
            alter(&phases("open", "open", "open"), "c-s-brainstorm", |b| {
                b.status("in_progress").assignee("worker")
            }),
            Worked,
            &[],
        ),
        (
            "brainstorm alone",
            World::new([change("s").remove(0), phase("brainstorm")]),
            Person,
            &[],
        ),
        ("plan open", phases("closed", "open", "open"), Ready, &[]),
        (
            "plan in progress",
            phases("closed", "in_progress", "open"),
            Stranded,
            &["idle"],
        ),
        (
            "plan alone",
            World::new([change("s").remove(0), phase("plan")]),
            Ready,
            &[],
        ),
        (
            "two plans",
            phases("closed", "open", "open")
                .with([bead("c-s-plan2").label("phase:plan").parent("c-s")]),
            Ready,
            &[],
        ),
        ("build open", unbuilt(), Ready, &[]),
        (
            "build in progress",
            phases("closed", "closed", "in_progress"),
            Stranded,
            &["no-part"],
        ),
        (
            "build alone",
            World::new([change("s").remove(0), phase("build")]),
            Ready,
            &[],
        ),
        (
            "a phase the loop does not use",
            phases("closed", "closed", "closed").with([phase("review")]),
            Stranded,
            &["idle"],
        ),
        (
            "all closed",
            phases("closed", "closed", "closed"),
            Stranded,
            &["phases-closed"],
        ),
        (
            "all closed, a dated check",
            phases("closed", "closed", "closed")
                .with([bead("c-check").parent("c-s").set("due_at", AHEAD)]),
            Waits,
            &[],
        ),
        (
            "all closed, the date passed",
            phases("closed", "closed", "closed")
                .with([bead("c-check").parent("c-s").set("due_at", OLD)]),
            Stranded,
            &["phases-closed"],
        ),
        (
            "all closed, a task with no date",
            phases("closed", "closed", "closed").with([bead("c-check").parent("c-s")]),
            Stranded,
            &["phases-closed"],
        ),
        (
            "a title in place of a label",
            World::new([
                change("s").remove(0),
                bead("c-s-build").title("Build: s").parent("c-s"),
            ]),
            Stranded,
            &["phase-label"],
        ),
        (
            "the epic in progress",
            alter(&unbuilt(), "c-s", |b| b.status("in_progress")),
            Ready,
            &[],
        ),
        (
            "the epic blocked",
            alter(&unbuilt(), "c-s", |b| b.status("blocked")),
            Stranded,
            &["idle"],
        ),
        (
            "the epic deferred with no date",
            alter(&unbuilt(), "c-s", |b| b.status("deferred")),
            Stranded,
            &["deferred"],
        ),
        (
            "the epic deferred to a date",
            alter(&unbuilt(), "c-s", |b| {
                b.status("deferred").set("defer_until", AHEAD)
            }),
            Waits,
            &[],
        ),
    ];
    for (name, world, state, classes) in shapes {
        assert_eq!(stand(&world), (state, classes.to_vec()), "{name}");
    }

    let none = World::new([bead("c-s").kind("epic").label("s")]);
    let queue = none.queue();
    assert_eq!(
        (queue.changes.len(), queue.outside),
        (0, 1),
        "no phase at all"
    );
    let left_out = World::new([
        bead("c-s").kind("epic").set("priority", 4),
        bead("c-p4").parent("c-s").label("phase:plan"),
        bead("c-t").kind("epic").parent("c-s"),
    ]);
    let queue = left_out.queue();
    assert_eq!(
        (queue.changes.len(), queue.outside),
        (0, 0),
        "P4 and a child epic"
    );
}

#[test]
fn an_epic_not_yet_looked_up_is_counted_nowhere() {
    let mut sweep = World::new([bead("c-s").kind("epic").label("s")]);
    sweep.closed = false;

    let queue = sweep.queue();
    assert_eq!(queue.asks, [Ask::Epic("c-s".into())]);
    assert_eq!((queue.changes.len(), queue.outside), (0, 0));

    sweep.known.changes.insert("c-s".into());
    assert_eq!(stand(&sweep), (State::Stranded, vec!["phases-closed"]));
}

#[test]
fn an_early_change_is_judged_by_its_plan_s_phase() {
    let world = phases("closed", "open", "open").with(derived_part("s", "a", "1"));
    let world = alter(&world, "a-s1", |mut b| {
        b.0["metadata"]
            .as_object_mut()
            .unwrap()
            .remove("weforge.wait.for");
        b
    });

    assert_eq!(pieces(&world), ["plan s -"]);
    assert_eq!(stand(&world), (State::Ready, vec![]));
    assert_eq!(world.queue().changes[0].parts[0].order, Order::Early);
    let waiting = alter(&world, "c-s-plan", |b| b.set("due_at", AHEAD));
    assert_eq!(stand(&waiting), (State::Waits, vec![]));
}

#[test]
fn the_first_state_that_holds_is_the_change_s() {
    let two = building().with(derived_part("s", "b", "2"));
    let claim = |world: &World| {
        alter(world, "a-s1-t1", |b| {
            b.status("in_progress").assignee("worker")
        })
    };
    // One piece worked and another ready.
    assert_eq!(stand(&claim(&two)), (State::Worked, vec![]));
    assert!(pieces(&claim(&two)).contains(&"build s 2".to_string()));

    let parked = |world: &World| {
        world.clone().with([
            root("a-root", "a-s1"),
            bead("a-step")
                .status("blocked")
                .meta("gc.root_bead_id", "a-root"),
        ])
    };
    let running = two.clone().with([root("a-root", "a-s1")]);
    assert_eq!(stand(&running), (State::Worked, vec![]));
    // A parked build, and another part ready.
    assert_eq!(stand(&parked(&two)), (State::Ready, vec![]));
    // A parked build, and the rest waiting.
    let waiting = alter(&parked(&two), "b-s2", |b| b.set("due_at", AHEAD));
    assert_eq!(stand(&waiting), (State::Parked, vec![]));
    // A brainstorm with a date waits; without one it is a person's.
    let brainstorm = phases("open", "open", "open");
    let dated = alter(&brainstorm, "c-s-brainstorm", |b| b.set("due_at", AHEAD));
    assert_eq!(stand(&dated), (State::Waits, vec![]));
    assert_eq!(stand(&brainstorm), (State::Person, vec![]));
}

#[test]
fn a_wait_hides_only_what_it_holds() {
    let other = bead("c-other").kind("task");
    // Later phases wait on the change's own earlier one, and nothing moves.
    let chained = alter(&phases("closed", "in_progress", "open"), "c-s-build", |b| {
        b.blocks("c-s-plan")
    });
    assert_eq!(stand(&chained), (State::Stranded, vec!["idle"]));
    // The first step waits on another change's bead.
    let outside = alter(&chained.with([other]), "c-s-plan", |b| b.blocks("c-other"));
    assert_eq!(stand(&outside), (State::Waits, vec![]));
    // The last step has a date and the first waits for nothing.
    let late = alter(&phases("closed", "in_progress", "open"), "c-s-build", |b| {
        b.set("due_at", AHEAD)
    });
    assert_eq!(stand(&late), (State::Stranded, vec!["idle"]));
    // Of two deploys, one has a date and the other waits for nothing.
    let late = phases("closed", "closed", "closed").with([
        bead("c-d1").parent("c-s").label("deploy").status("blocked"),
        bead("c-d2")
            .parent("c-s")
            .label("deploy")
            .set("due_at", AHEAD),
    ]);
    assert_eq!(stand(&late), (State::Stranded, vec!["idle"]));
    // One part waits outside and another has no order.
    let mixed = building().with(derived_part("s", "a", "2"));
    let mixed = alter(&mixed, "a-s1", |b| b.set("due_at", AHEAD));
    let mixed = alter(&mixed, "a-s2", |mut b| {
        b.0["metadata"]
            .as_object_mut()
            .unwrap()
            .remove("weforge.wait.for");
        b
    });
    assert_eq!(stand(&mixed), (State::Stranded, vec!["order"]));
    // Every part waits outside: by date, by its tasks, or for its rig.
    let dated = alter(&building(), "a-s1", |b| b.set("due_at", AHEAD));
    assert_eq!(stand(&dated), (State::Waits, vec![]));
    let tasked = alter(&building(), "a-s1-t1", |b| b.set("due_at", AHEAD));
    assert_eq!(stand(&tasked), (State::Waits, vec![]));
    let busy = building()
        .with(derived_part("t", "a", "9"))
        .with([root("a-root", "a-t9")]);
    assert_eq!(stand(&busy), (State::Waits, vec![]));
}

#[test]
fn each_finding_is_made_by_one_row_and_mended_by_it() {
    let unrecord = |world: &World, id: &str| {
        alter(world, id, |mut b| {
            b.0["metadata"]
                .as_object_mut()
                .unwrap()
                .remove("weforge.wait.for");
            b
        })
    };
    let classes = |world: &World| stand(world).1;
    let sound = building().with(derived_part("s", "a", "2"));
    assert_eq!(classes(&sound), Vec::<&str>::new());

    let broken: Vec<(&str, World)> = vec![
        (
            "phase-label",
            alter(&sound, "c-s-build", |mut b| {
                b.0["labels"] = json!([]);
                b.title("Build: s")
            }),
        ),
        ("slug-label", alter(&sound, "c-s", |b| b.label("t"))),
        ("order", unrecord(&sound, "a-s2")),
        (
            "wait-broken",
            alter(&sound, "a-s2", |b| {
                b.meta("weforge.wait.for", "a-gone:merged")
            }),
        ),
        (
            "wait-broken",
            alter(
                &sound.clone().with([bead("a-x").status("closed")]),
                "a-s2-t2",
                |b| b.meta("weforge.wait.for", "a-x:merged"),
            ),
        ),
    ];
    for (class, world) in &broken {
        // Shown while the change is offered or worked.
        assert!(
            classes(world).contains(class),
            "{class}: {:?}",
            stand(world)
        );
        let worked = alter(world, "a-s1-t1", |b| b.status("in_progress").assignee("w"));
        assert!(classes(&worked).contains(class), "{class} while worked");
    }
    // A change with no plain label loses its parts, so it is told of that too.
    let unnamed = alter(&sound, "c-s", |mut b| {
        b.0["labels"] = json!([]);
        b
    });
    assert!(classes(&unnamed).contains(&"slug-label"));

    let mut unread = sound.clone();
    unread.unreadable = vec!["beta".into()];
    assert_eq!(
        classes(&unread),
        Vec::<&str>::new(),
        "it holds nothing of this change"
    );
    unread.stores[0]
        .iter_mut()
        .filter(|row| row["id"] == "c-s")
        .for_each(|row| row["labels"] = json!(["s", "member:beta"]));
    assert_eq!(classes(&unread), ["unreadable"]);
    let mut unbuilt = World::new(change("s"));
    unbuilt.unreadable = vec!["beta".into()];
    assert_eq!(classes(&unbuilt), ["unreadable"], "its parts may be there");

    // The last four only where stranded with none of the first five.
    let idle = alter(&sound, "c-s-build", |b| b.status("blocked"));
    assert_eq!(classes(&idle), ["idle"]);
    assert_eq!(classes(&unrecord(&idle, "a-s2")), ["order"]);

    // A lone part with no number has no order to record.
    let lone = World::new(change("s")).with([bead("c-part").parent("c-s").label("member:x")]);
    assert_eq!(classes(&lone), Vec::<&str>::new());
    assert_eq!(lone.queue().changes[0].parts[0].order, Order::Lone);
}

#[test]
fn the_parts_of_one_class_share_a_finding_and_findings_have_an_order() {
    let mut world = building().with(derived_part("s", "b", "2"));
    for id in ["a-s1", "b-s2"] {
        world = alter(&world, id, |mut b| {
            b.0["metadata"]
                .as_object_mut()
                .unwrap()
                .remove("weforge.wait.for");
            b
        });
    }
    let mut urgent = change("a");
    urgent[0] = urgent[0].clone().set("priority", 1).label("z");
    let mut world = world.with(urgent);
    world
        .since
        .insert("order:c-s".into(), utc("2026-12-20T00:00:00Z"));

    let queue = world.queue();

    let found: Vec<_> = queue
        .findings
        .iter()
        .map(|finding| (finding.epic.as_str(), finding.class))
        .collect();
    assert_eq!(found, [("c-a", Class::SlugLabel), ("c-s", Class::Order)]);
    let order = &queue.findings[1];
    assert_eq!(order.beads, ["a-s1", "b-s2"]);
    assert_eq!(
        order.parts,
        [
            (Some("1".into()), Some("alpha".into())),
            (Some("2".into()), Some("beta".into()))
        ]
    );
    assert_eq!(order.key(), "order:c-s");
    assert_eq!(order.since, Some(utc("2026-12-20T00:00:00Z")));
}

#[test]
fn a_ready_change_hidden_by_a_missing_label_is_found() {
    let mut world = building().with([]);
    for slug in ["x", "y", "z"] {
        let mut beads = change(slug);
        beads[0] = beads[0].clone().blocks("c-s");
        world.add(beads);
    }
    let hidden = alter(&world, "c-s-build", |mut b| {
        b.0["labels"] = json!([]);
        b.title("Build: s")
    });

    assert!(!pieces(&hidden).contains(&"build s 1".to_string()));
    assert_eq!(stand(&hidden), (State::Stranded, vec!["phase-label"]));

    let queue = world.queue();
    let piece = queue
        .pieces
        .iter()
        .find(|piece| line(piece) == "build s 1")
        .unwrap();
    assert_eq!(piece.holds, 3);
}

#[test]
fn a_change_whose_every_phase_is_closed_is_not_outside() {
    let world = phases("closed", "closed", "closed");

    assert_eq!(world.queue().outside, 0);
    assert_eq!(stand(&world), (State::Stranded, vec!["phases-closed"]));
}

#[test]
fn a_remedy_is_given_for_every_class() {
    for class in [
        Class::PhaseLabel,
        Class::SlugLabel,
        Class::Order,
        Class::WaitBroken,
        Class::Unreadable,
        Class::NoPart,
        Class::PhasesClosed,
        Class::Deferred,
        Class::Idle,
    ] {
        assert!(!class.name().is_empty() && !class.remedy().is_empty());
    }
}

#[test]
fn a_build_whose_part_is_not_known_holds_what_that_rig_could_settle_or_deploy() {
    // The build's convoy is closed, so nothing says which part it works.
    let held = |world: World| {
        let mut world = world.with([bead("a-root")
            .status("in_progress")
            .meta("gc.kind", "workflow")
            .meta("gc.input_convoy_id", "a-gone")]);
        world.closed = false;
        world.known.changes.insert("c-s".into());
        world.known.tasks.insert("a-s1".into());
        (pieces(&world), stand(&world))
    };
    let done = close(&close(&building(), "a-s1-t1"), "a-s1-t2");
    let mut done = close(&done, "a-s1-convoy");
    done.stores[1].retain(|row| row["status"] != "closed");
    // What is held back for it waits, and strands nothing.
    let waits = (Vec::<String>::new(), (State::Waits, vec![]));
    assert_eq!(held(done), waits);
    let merged = alter(&building(), "a-s1", |b| {
        b.meta("weforge.close.merged_commit", "0123abc")
    });
    let merged = merged.with([bead("a-s1-d").label("s").label("deploy").parent("a-s1")]);
    assert_eq!(held(merged), waits);
}

#[test]
fn a_change_with_a_mislabeled_phase_offers_no_piece_of_any_kind() {
    // With two labels the program cannot tell which phase is open.
    let twice = |world: &World| {
        world.clone().with([bead("c-s-bad")
            .parent("c-s")
            .label("phase:plan")
            .label("phase:build")])
    };
    let settled = close(&close(&building(), "a-s1-t1"), "a-s1-t2");
    let delivered =
        phases("closed", "closed", "closed").with([bead("c-d").parent("c-s").label("deploy")]);
    for world in [settled, delivered] {
        assert_eq!(pieces(&world).len(), 1);
        assert_eq!(pieces(&twice(&world)), Vec::<String>::new());
    }
}

#[test]
fn a_wake_rests_on_a_bead_the_hand_has_taken_up() {
    let hand = "weforge-method.s";
    let woken = |claim: Bead| {
        let world = World::new([
            claim
                .assignee(hand)
                .meta("weforge.wait.for", "c-off:closed"),
            bead("c-off").status("closed"),
        ])
        .sessions([session(hand, "suspended")]);
        pieces(&world).iter().any(|piece| piece.starts_with("wake"))
    };
    let started = |claim: Bead| claim.set("started_at", OLD);
    assert!(woken(started(bead("c-t"))), "started, then open again");
    assert!(woken(bead("c-t").status("blocked")));
    // The sweep's case of the hands mails none of these, so no card offers one.
    assert!(!woken(bead("c-t")), "never started");
    assert!(!woken(started(bead("c-t").status("deferred"))));
}

#[test]
fn a_delivery_s_part_that_names_nothing_to_deliver_is_not_started() {
    let part = |order: Option<&str>| {
        let part = bead("c-p").parent("c-s").label("member:x");
        let part = match order {
            Some(order) => part.meta("weforge.wait.for", order),
            None => part,
        };
        World::new(change("s")).with([
            part,
            bead("c-d").parent("c-p").label("deploy"),
            bead("c-t").parent("c-p"),
        ])
    };
    for order in [Some("none"), None] {
        assert_eq!(pieces(&part(order)), Vec::<String>::new(), "{order:?}");
        assert_eq!(stand(&part(order)).1, ["order"], "{order:?}");
    }
}

#[test]
fn nothing_of_an_early_change_s_parts_is_offered_or_judged() {
    let world = phases("closed", "open", "open").with(derived_part("s", "a", "1"));
    let done = close(&close(&world, "a-s1-t1"), "a-s1-t2");
    let merged = alter(&world, "a-s1", |b| {
        b.meta("weforge.close.merged_commit", "0123abc")
    })
    .with([bead("a-s1-d").label("s").label("deploy").parent("a-s1")]);
    for world in [done, merged] {
        assert_eq!(pieces(&world), ["plan s -"]);
    }
    let waiting = alter(&world, "c-s-plan", |b| b.set("due_at", AHEAD));
    let broken = alter(&waiting, "a-s1", |b| {
        b.meta("weforge.wait.for", "a-gone:merged")
    });
    assert_eq!(stand(&broken), (State::Waits, vec![]));
}

#[test]
fn a_delivery_waits_for_no_bead_outside_its_part() {
    // Its deploy task also holds an edge to the delivery it rides, now closed.
    let world = delivery();
    assert_eq!(pieces(&world), ["deploy s 2"]);
    // The sweep asks whose child the closed bead was before it offers it.
    let mut sweep = world.clone();
    sweep.closed = false;
    sweep.stores[0].retain(|row| row["status"] != "closed");
    sweep.known.changes.insert("c-s".into());
    sweep.known.closed.insert("c-p1".into(), true);
    assert_eq!(pieces(&sweep), Vec::<String>::new());
    assert!(sweep.queue().asks.contains(&Ask::Bead("c-ride".into())));
    sweep.known.parents.insert("c-ride".into(), String::new());
    assert_eq!(pieces(&sweep), ["deploy s 2"]);
}

/// A delivery's part whose deploy task rides a closed delivery elsewhere.
fn delivery() -> World {
    World::new(change("s")).with([
        bead("c-p1")
            .parent("c-s")
            .label("member:x")
            .status("closed")
            .meta("weforge.plan.part", "1")
            .meta("weforge.close.merged_commit", "0123abc"),
        bead("c-p2")
            .parent("c-s")
            .label("member:city")
            .meta("weforge.plan.part", "2")
            .meta("weforge.wait.for", "c-p1:merged"),
        bead("c-d").parent("c-p2").label("deploy").blocks("c-ride"),
        bead("c-ride").status("closed"),
    ])
}

#[test]
fn a_part_not_merged_with_only_its_later_deploy_left_is_not_hidden_by_another() {
    let world = building()
        .with(derived_part("s", "a", "2"))
        .with([bead("a-s1-d")
            .label("s")
            .label("deploy")
            .parent("a-s1")
            .blocks("a-s1-t2")]);
    let world = close(&close(&world, "a-s1-t1"), "a-s1-t2");
    let world = alter(&world, "a-s2", |b| b.set("due_at", AHEAD));
    assert_eq!(stand(&world), (State::Stranded, vec!["idle"]));
}

#[test]
fn a_stranded_change_s_finding_holds_the_beads_it_stands_on() {
    let world = alter(&building(), "c-s", |b| b.status("deferred"));
    let world = alter(&world, "a-s1", |b| b.status("blocked"));
    let findings = world.queue().findings;
    assert_eq!(findings.len(), 1, "{findings:?}");
    for id in ["c-s", "c-s-build", "a-s1"] {
        assert!(findings[0].beads.iter().any(|held| held == id), "{id}");
    }
}

#[test]
fn a_dated_loose_delivery_waits() {
    let world = phases("closed", "closed", "closed").with([bead("c-d")
        .parent("c-s")
        .label("deploy")
        .set("due_at", AHEAD)]);
    assert_eq!(stand(&world), (State::Waits, vec![]));
}

#[test]
fn a_phase_not_open_or_not_labeled_starts_nothing() {
    let deferred = alter(&building(), "c-s-build", |b| b.status("deferred"));
    assert_eq!(pieces(&deferred), Vec::<String>::new());
    let mislabeled = phases("closed", "closed", "closed").with([
        bead("c-d").parent("c-s").label("deploy"),
        bead("c-s-bad")
            .parent("c-s")
            .label("phase:plan")
            .label("phase:build"),
    ]);
    assert_eq!(pieces(&mislabeled), Vec::<String>::new());
}

#[test]
fn an_expedite_finding_takes_no_change_s_motion_and_its_wake_keeps_its_place() {
    let mut moving = change("m");
    moving[3] = moving[3].clone().status("in_progress");
    let world = World::new(planning("p", 0))
        .with(moving)
        .with([bead("c-hot")
            .meta("weforge.stage", "expedite")
            .set("priority", 3)
            .label("m")]);
    assert_eq!(pieces(&world), ["plan p -", "expedite m -"]);

    let hand = "weforge-method.x";
    let woken = World::new(planning("q", 1))
        .with([bead("c-hot")
            .meta("weforge.stage", "expedite")
            .status("in_progress")
            .assignee(hand)
            .set("started_at", OLD)
            .set("due_at", "2026-12-21T00:00:00Z")])
        .sessions([session(hand, "suspended")]);
    assert!(
        pieces(&woken)[0].starts_with("wake"),
        "{:?}",
        pieces(&woken)
    );
}

#[test]
fn a_findings_class_label_names_no_change() {
    let expedite = |id: &str| bead(id).meta("weforge.stage", "expedite");
    let world = World::new([
        expedite("c-one").label("finding"),
        expedite("c-two").label("findings").label("gazette"),
    ]);
    let mut slugs: Vec<_> = world
        .queue()
        .pieces
        .into_iter()
        .map(|piece| piece.slug)
        .collect();
    slugs.sort();
    assert_eq!(slugs, [None, Some("gazette".to_owned())]);
}

#[test]
fn a_hand_waits_while_any_bead_of_its_names_a_wait_that_is_not_met() {
    let hand = "weforge-method.s";
    let claim = |id: &str, on: &str| {
        bead(id)
            .status("in_progress")
            .assignee(hand)
            .meta("weforge.wait.for", on)
    };
    let world = World::new([
        claim("c-one", "c-off:closed"),
        claim("c-two", "c-on:closed"),
        bead("c-on"),
        bead("c-off").status("closed"),
    ])
    .sessions([session(hand, "suspended")]);
    let woken = |world: &World| {
        pieces(world)
            .iter()
            .filter(|piece| piece.starts_with("wake"))
            .count()
    };
    assert_eq!(woken(&world), 0);
    assert_eq!(woken(&world.with([bead("c-on").status("closed")])), 2);
}
