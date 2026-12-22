//! The queue's rules, as tables: the rows of a made-up city, and what is read
//! from them. No store is read and no program runs.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{Value, json};
use weforge_method::capacity::pipeline::Stores;
use weforge_method::capacity::queue::{
    Ask, Asked, Build, Facts, Known, NoAnswer, Rows, Stage, Wait,
};
use weforge_method::clock::Utc;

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
            .map(|p| (p.bead["id"].as_str().unwrap(), p.stage, p.labelled))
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
