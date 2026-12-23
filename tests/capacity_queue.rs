//! The queue's rules over the rows of a made-up city: what can start, in which
//! order, and what every other feature waits for. No store is read.

use serde_json::{Value, json};
use weforge_method::capacity::card::queue_text;
use weforge_method::capacity::pipeline::Stores;
use weforge_method::capacity::queue::Rows;
use weforge_method::clock::Utc;

const NOW: &str = "2026-12-22T12:00:00Z";
const LATER: &str = "2026-12-23T12:00:00Z";
const FOR: &str = "weforge.wait.for";
const MERGED: &str = "weforge.close.merged_commit";

/// An open task at P2 with `labels` and what `more` says over it. An ID opens
/// with its scope: `c-` the city's, `a-` the rig alpha's.
fn bead(id: &str, labels: &[&str], more: Value) -> Value {
    let mut bead = json!({"id": id, "title": id, "status": "open", "priority": 2,
        "issue_type": "task", "labels": labels, "created_at": NOW});
    let more = more.as_object().unwrap().clone();
    bead.as_object_mut().unwrap().extend(more);
    bead
}

/// A feature in build: its epic `c-<slug>` and the epic's three phases.
fn feature(slug: &str, more: Value) -> Vec<Value> {
    let id = format!("c-{slug}");
    let mut epic = bead(&id, &[slug], more);
    epic["issue_type"] = "epic".into();
    let phase = |name: &str, status: &str| {
        let label = format!("phase:{name}");
        let more = json!({"parent": id, "status": status});
        bead(&format!("{id}.{name}"), &[slug, &label], more)
    };
    vec![
        epic,
        phase("brainstorm", "closed"),
        phase("plan", "closed"),
        phase("build", "in_progress"),
    ]
}

/// A part of `slug` in alpha.
fn part(id: &str, slug: &str, more: Value) -> Value {
    let mut part = bead(id, &[slug, "member:alpha"], more);
    part["issue_type"] = "epic".into();
    part
}

fn waits(on: &str) -> Value {
    json!({"metadata": {FOR: on}})
}

fn blocked_by(on: &str) -> Value {
    json!({"dependencies": [{"type": "blocks", "depends_on_id": on}]})
}

fn stores(beads: &[Value]) -> Stores {
    let of = |scope: &str| {
        let ours = |bead: &&Value| bead["id"].as_str().unwrap().starts_with(scope);
        beads.iter().filter(ours).cloned().collect()
    };
    Stores {
        city: of("c-"),
        rigs: vec![("alpha".into(), of("a-"))],
    }
}

/// The pieces' beads, and each idle feature with its waits and its parts of no
/// recorded order. `closed` says whether closed beads were listed.
fn read(beads: &[Value], closed: bool) -> (Vec<String>, Vec<String>) {
    let stores = stores(beads);
    let rows = Rows::new(stores.rows(), closed, Utc::parse(NOW).unwrap());
    let queue = rows.queue();
    let idle = queue.idle.iter().map(|idle| {
        let waits: Vec<&str> = idle.waits.iter().map(String::as_str).collect();
        format!(
            "{} {} {}",
            idle.feature,
            waits.join("+"),
            idle.unordered.join("+")
        )
    });
    (
        queue.pieces.iter().map(|piece| piece.bead.into()).collect(),
        idle.collect(),
    )
}

/// `read` of the one feature `f` with `beads` beside it.
fn of_f(beads: &[Value]) -> (Vec<String>, Vec<String>) {
    read(&[feature("f", json!({})), beads.to_vec()].concat(), true)
}

fn starts(ids: &[&str]) -> (Vec<String>, Vec<String>) {
    (ids.iter().map(|id| id.to_string()).collect(), vec![])
}

fn idle(line: &str) -> (Vec<String>, Vec<String>) {
    (vec![], vec![line.into()])
}

#[test]
fn an_entry_is_met_by_a_close_and_one_for_a_merge_by_the_merge_too() {
    let merged = json!({"metadata": {MERGED: "0123abc"}});
    let closed = json!({"status": "closed"});
    for (on, until, met) in [
        (json!({}), "merged", false),
        (merged.clone(), "merged", true),
        (merged, "closed", false),
        (closed.clone(), "merged", true),
        (closed, "closed", true),
    ] {
        let told = of_f(&[
            part("a-1", "f", waits(&format!("c-x:{until}"))),
            bead("c-x", &[], on.clone()),
        ]);
        let expected = if met {
            starts(&["a-1"])
        } else {
            idle("f c-x ")
        };
        assert_eq!(told, expected, "{on} {until}");
    }
}

#[test]
fn a_bead_no_scope_lists_is_closed_only_where_closed_beads_are_left_out() {
    let beads = [
        feature("f", json!({})),
        vec![part("a-1", "f", waits("c-gone:closed"))],
    ]
    .concat();
    assert_eq!(read(&beads, false), starts(&["a-1"]));
    assert_eq!(read(&beads, true), idle("f c-gone "));
}

#[test]
fn a_piece_waits_for_an_edge_a_date_an_answer_and_a_status() {
    let own = |more: Value| of_f(&[part("a-1", "f", more), bead("a-9", &[], json!({}))]);
    for (more, on) in [
        (blocked_by("a-9"), "a-9"),
        (json!({"due_at": LATER, "metadata": {FOR: "none"}}), LATER),
        (
            json!({"defer_until": LATER, "status": "deferred", "metadata": {FOR: "none"}}),
            "2026-12-23T12:00:00Z+deferred",
        ),
        (
            json!({"status": "blocked", "metadata": {FOR: "none"}}),
            "blocked",
        ),
        (
            json!({"metadata": {FOR: "none", "weforge.wait.proposal": "p"}}),
            "an answer",
        ),
        (waits("a-9"), "an order that cannot be read"),
    ] {
        assert_eq!(own(more.clone()), idle(&format!("f {on} ")), "{more}");
    }
    let past = json!({"due_at": "2026-12-21T12:00:00Z", "metadata": {FOR: "none"}});
    assert_eq!(own(past), starts(&["a-1"]));
}

#[test]
fn a_part_waits_where_each_of_its_open_tasks_does() {
    let task = |id: &str, mut more: Value| {
        more["parent"] = "a-1".into();
        bead(id, &[], more)
    };
    let other = bead("a-9", &[], json!({}));
    let waiting = task("a-1.1", blocked_by("a-9"));
    let ordered = part("a-1", "f", waits("none"));
    assert_eq!(
        of_f(&[ordered.clone(), waiting.clone(), other.clone()]),
        idle("f a-9 ")
    );
    let free = task("a-1.2", json!({}));
    assert_eq!(of_f(&[ordered, waiting, other, free]), starts(&["a-1"]));
}

#[test]
fn what_somebody_holds_is_offered_to_no_one_and_its_feature_is_not_idle() {
    let held = json!({"parent": "a-1", "assignee": "alpha/hand"});
    let ordered = part("a-1", "f", waits("none"));
    let task = bead("a-1.1", &[], json!({"parent": "a-1"}));
    let build = [
        bead(
            "a-b",
            &[],
            json!({"metadata": {"gc.kind": "workflow", "gc.input_convoy_id": "a-c"}}),
        ),
        bead(
            "a-c",
            &[],
            json!({"dependencies": [{"type": "tracks", "depends_on_id": "a-1.1"}]}),
        ),
    ];
    assert_eq!(
        of_f(&[ordered.clone(), bead("a-1.1", &[], held)]),
        starts(&[])
    );
    let building = [vec![ordered.clone(), task.clone()], build.to_vec()].concat();
    assert_eq!(of_f(&building), starts(&[]));
    // The convoy and its tasks close before the build's review and publish.
    let mut late = building.clone();
    late[1]["status"] = "closed".into();
    late[3]["status"] = "closed".into();
    assert_eq!(of_f(&late), starts(&[]));
    // Without the closed beads, no part of that rig is offered.
    let mut listed = [feature("f", json!({})), late].concat();
    listed.retain(|bead| bead["status"] != "closed");
    assert_eq!(read(&listed, false), starts(&[]));
    // The publish helper names the part, and a merged one is not built again.
    let publish = json!({"metadata": {"gc.kind": "workflow", "weforge.publish.part": "a-1"}});
    assert_eq!(
        of_f(&[ordered.clone(), bead("a-p", &[], publish)]),
        starts(&[])
    );
    let merged = json!({"metadata": {FOR: "none", MERGED: "abc"}});
    assert_eq!(of_f(&[part("a-1", "f", merged)]), starts(&[]));
    // A hand on the phase itself makes its parts.
    let mut on_phase = feature("f", json!({}));
    on_phase[3]["assignee"] = "alpha/hand".into();
    on_phase.extend([ordered, task]);
    assert_eq!(read(&on_phase, true), starts(&[]));
}

#[test]
fn a_part_with_no_order_on_record_is_said_and_not_offered() {
    let mut beads = vec![part("a-1", "f", json!({})), part("a-2", "f", waits("none"))];
    assert_eq!(of_f(&beads), (vec!["a-2".into()], vec!["f  a-1".into()]));
    // `derive` writes the key after the edge.
    let mut cut = part("a-1", "f", blocked_by("a-9"));
    cut["metadata"]["weforge.plan.part"] = "1".into();
    assert_eq!(
        of_f(&[cut, bead("a-9", &[], json!({"status": "closed"}))]),
        idle("f  a-1")
    );
    // An edge is an order on a part made by hand, and a task needs none.
    beads[0] = part("a-1", "f", blocked_by("a-9"));
    beads.push(bead("a-9", &[], json!({"status": "closed"})));
    beads.push(bead("c-f.9", &["f"], json!({"parent": "c-f"})));
    assert_eq!(of_f(&beads), starts(&["a-1", "a-2", "c-f.9"]));
}

#[test]
fn an_open_brainstorm_or_plan_is_the_piece_until_it_is_closed() {
    for (at, label) in [(1, "brainstorm"), (2, "plan")] {
        let mut beads = feature("f", json!({}));
        beads[at]["status"] = "open".into();
        beads.push(part("a-1", "f", waits("none")));
        assert_eq!(read(&beads, true), starts(&[&format!("c-f.{label}")]));
        // Its title says which phase it is where its label is missing.
        beads[at]["labels"] = json!(["f"]);
        beads[at]["title"] = if at == 1 { "Brainstorm: f" } else { "Plan: f" }.into();
        assert_eq!(read(&beads, true), starts(&[&format!("c-f.{label}")]));
    }
    // A build with no part yet is a piece. A phase that is no longer worked, as an
    // older feature may have, is none.
    assert_eq!(of_f(&[]), starts(&["c-f.build"]));
    let review = bead("c-f.7", &["f", "phase:review"], json!({"parent": "c-f"}));
    assert_eq!(of_f(&[review]), starts(&["c-f.build"]));
}

#[test]
fn an_epic_s_wait_holds_its_pieces_but_not_the_beads_it_waits_for() {
    let mut beads = feature("f", blocked_by("c-g"));
    beads.push(part("a-1", "f", waits("none")));
    beads.extend(feature("g", json!({"assignee": "mayor"})));
    assert_eq!(read(&beads, true), idle("f c-g "));

    // So does its status, whose reason nobody wrote.
    let mut beads = feature("f", json!({"status": "blocked"}));
    beads.push(part("a-1", "f", waits("none")));
    assert_eq!(read(&beads, true), idle("f blocked "));

    let mut beads = feature("f", blocked_by("c-f.9"));
    beads.push(bead("c-f.9", &["f", "deploy"], json!({"parent": "c-f"})));
    assert_eq!(read(&beads, true), starts(&["c-f.9"]));
}

#[test]
fn a_feature_nobody_has_is_told_whatever_it_lacks() {
    let done = json!({"status": "closed"});
    let mut finished = feature("f", json!({}));
    finished[3]["status"] = done["status"].clone();
    assert_eq!(read(&finished, true), idle("f  "));
    // No phase, and no one slug: its title names it. P4 is no plan of anyone's.
    let bare = |priority: u64| {
        let more = json!({"issue_type": "epic", "priority": priority, "title": "Some day"});
        bead("c-1", &[], more)
    };
    assert_eq!(read(&[bare(3)], true), idle("Some day  "));
    assert_eq!(read(&[bare(4)], true), starts(&[]));
}

#[test]
fn pieces_come_by_priority_then_a_feature_in_motion_then_age() {
    let at = |day: u32, mut more: Value| {
        more["created_at"] = format!("2026-12-{day:02}T12:00:00Z").into();
        more
    };
    let mut fresh = feature("fresh", json!({"priority": 1}));
    for (phase, status) in fresh[1..].iter_mut().zip(["open", "open", "open"]) {
        phase["status"] = status.into();
        phase["created_at"] = "2026-11-01T12:00:00Z".into();
    }
    let beads = [
        fresh,
        feature("one", json!({"priority": 1})),
        feature("two", json!({"priority": 2})),
        vec![
            part("a-old", "two", at(1, waits("none"))),
            part("a-new", "one", at(9, waits("none"))),
            part("a-mid", "one", at(5, waits("none"))),
            // A task filed under a feature comes by its own priority.
            bead(
                "c-one.9",
                &["one"],
                json!({"parent": "c-one", "priority": 3}),
            ),
            bead(
                "a-now",
                &[],
                at(20, json!({"metadata": {"weforge.stage": "expedite"}})),
            ),
            bead("c-carry", &["deploy"], json!({"priority": 4})),
            bead("a-loose", &[], json!({"priority": 0})),
        ],
    ]
    .concat();
    assert_eq!(
        read(&beads, true),
        starts(&[
            "a-now",
            "a-mid",
            "a-new",
            "c-fresh.brainstorm",
            "a-old",
            "c-one.9",
            "c-carry"
        ])
    );
}

#[test]
fn the_card_names_each_piece_and_says_why_each_other_feature_stands() {
    let beads = [
        feature("free", json!({"priority": 1})),
        feature("lost", json!({})),
        feature("stuck", json!({})),
        vec![
            part("a-1", "free", waits("none")),
            part("a-2", "lost", json!({})),
            part("a-3", "stuck", waits("a-1:merged")),
        ],
    ]
    .concat();
    let stores = stores(&beads);
    let rows = Rows::new(stores.rows(), true, Utc::parse(NOW).unwrap());
    assert_eq!(
        queue_text(&rows.queue()),
        "Next      free  alpha  a-1  a-1\n\
         Idle      lost  order not recorded: a-2\n          \
         stuck  waits for a-1\n"
    );

    let none = Stores {
        city: vec![],
        rigs: vec![],
    };
    let rows = Rows::new(none.rows(), true, Utc::parse(NOW).unwrap());
    assert_eq!(queue_text(&rows.queue()), "Next      nothing can start\n");
}
