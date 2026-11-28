//! city-capacity: pipeline facts from reduced synthetic store listings.

mod support;

use serde_json::{Map, Value, json};
use std::fs;
use support::Harness;
use weforge_method::capacity::pipeline::{
    Pipeline, Reason, Stage, Stores, fix_batches_ready, pipeline, read,
};

#[test]
fn the_first_phase_bead_not_closed_is_the_stage() {
    let cases = [
        (1, "open", Stage::Briefed, None, (1, 0)),
        (1, "in_progress", Stage::Brainstorm, None, (0, 0)),
        (2, "open", Stage::Queued, Some("waits for its plan"), (0, 1)),
        (2, "in_progress", Stage::Plan, None, (0, 0)),
        (
            3,
            "open",
            Stage::Queued,
            Some("planned, waits to build"),
            (0, 1),
        ),
        (3, "in_progress", Stage::Build, None, (0, 0)),
        (4, "open", Stage::Deploy, Some("waits"), (0, 0)),
        (4, "in_progress", Stage::Deploy, None, (0, 0)),
    ];
    for (first, status, stage, note, queues) in cases {
        let mut city: Vec<Value> =
            serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
        for (index, bead) in city.iter_mut().enumerate().skip(1) {
            bead["status"] = if index < first { "closed" } else { "open" }.into();
            if index == first {
                bead["status"] = status.into();
            }
        }
        // Phase order is semantic, independent of the listing's order.
        city.reverse();
        let result = pipeline(&Stores { city, rigs: vec![] }, &|_| {
            panic!("stage selection needs no build resolution")
        });
        assert_eq!(
            result.lines.len(),
            1,
            "one line for the city-capacity epic, first phase {first}, status {status}"
        );
        let line = &result.lines[0];
        assert_eq!(line.slug, "city-capacity");
        assert_eq!(line.priority, 1);
        assert_eq!(line.stage, stage, "first phase {first}, status {status}");
        assert_eq!(line.note, note, "first phase {first}, status {status}");
        assert_eq!(result.queues, queues);
        assert!(result.unreadable.is_empty());
    }
}

#[test]
fn a_line_with_every_phase_closed_is_no_longer_in_the_pipeline() {
    // Its epic stays open for its follow-up checks, which are the Mayor's;
    // it holds no stage, so neither deploy nor any other stage lists it.
    let mut city: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    for bead in &mut city[1..] {
        bead["status"] = "closed".into();
    }
    let every = facts(&Stores {
        city: city.clone(),
        rigs: vec![],
    });
    assert!(every.lines.is_empty());
    // A change planned with no deploy phase, its build closed.
    let without: Vec<_> = city
        .into_iter()
        .filter(|bead| bead["labels"] != json!(["phase:deploy"]))
        .collect();
    assert_eq!(without.len(), 4);
    let result = facts(&Stores {
        city: without,
        rigs: vec![],
    });
    assert!(result.lines.is_empty());
    assert_eq!(result.queues, (0, 0));
}

fn build() -> Stores {
    let mut city: Vec<Value> =
        serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    for bead in &mut city[1..4] {
        bead["status"] = "closed".into();
    }
    city[3]["status"] = "in_progress".into();
    Stores { city, rigs: vec![] }
}

fn bead(id: &str, kind: &str, status: &str, labels: &[&str], parent: Option<&str>) -> Value {
    let mut value = json!({"id":id,"issue_type":kind,"status":status,"priority":1,
        "created_at":"2026-11-12T00:00:00Z","labels":labels});
    if let Some(parent) = parent {
        value["dependencies"] =
            json!([{"issue_id":id,"depends_on_id":parent,"type":"parent-child"}]);
    }
    value
}

fn facts(stores: &Stores) -> Pipeline {
    pipeline(stores, &|_| Ok(None))
}

#[test]
fn a_waiting_plan_is_in_merge_named_plan() {
    let mut stores = build();
    stores.city[2]["status"] = "in_progress".into();
    stores.city[3]["status"] = "open".into();
    stores.city[2]["metadata"] = json!({
        "weforge.wait.proposal": "plan-proposal",
        "weforge.wait.repository": "/repos/plan",
        "weforge.wait.since": "2026-11-12T10:00:00Z"
    });
    let json = card_json(facts(&stores));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "merge");
    assert_eq!(
        line["wait"],
        json!({
            "what": "plan",
            "since": "2026-11-12T10:00:00Z",
            "declined": false,
            "notes": []
        })
    );
    assert!(line["reason"].is_null());
}

fn card_json(pipeline: Pipeline) -> Value {
    weforge_method::capacity::card::json(&weforge_method::capacity::card::Card {
        at: weforge_method::clock::Utc::parse("2026-11-12T12:00:00Z").unwrap(),
        pipeline,
        burn: vec![],
        routes: vec![],
        kinds: vec![],
        assignments: Default::default(),
        warnings: vec![],
        machine: Default::default(),
    })
}

fn card_line(card: &Value) -> (&str, &Value) {
    card["pipeline"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|stage| {
            stage["lines"]
                .as_array()
                .unwrap()
                .iter()
                .find(|line| line["slug"] == "city-capacity")
                .map(|line| (stage["stage"].as_str().unwrap(), line))
        })
        .expect("the change remains visible on the card")
}

fn waiting_part(tasks: &[&str]) -> Stores {
    let mut stores = build();
    rig_part(&mut stores, "waiting-part", "open", tasks);
    stores.rigs[0].1[0]["metadata"] = json!({
        "weforge.wait.proposal": "part-proposal",
        "weforge.wait.repository": "/repos/actual-path",
        "weforge.wait.since": "2026-11-12T10:00:00Z"
    });
    stores
}

#[test]
fn a_waiting_part_is_in_merge_named_by_its_repository() {
    let stores = waiting_part(&["closed"]);
    let json = card_json(facts(&stores));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "merge");
    assert_eq!(
        line["wait"],
        json!({
            "what":"part workshop", "since":"2026-11-12T10:00:00Z",
            "declined":false, "notes":[]
        })
    );
}

#[test]
fn a_declined_line_with_a_round_s_task_open_is_in_merge() {
    let mut stores = waiting_part(&["open"]);
    stores.rigs[0].1[0]["metadata"]["weforge.wait.declined"] = "2026-11-12T11:00:00Z".into();
    let json = card_json(facts(&stores));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "merge");
    assert_eq!(line["wait"]["what"], "part workshop");
    assert_eq!(line["wait"]["declined"], true);
    assert_eq!(line["wait"]["notes"], json!([]));
    assert!(line["reason"].is_null());
}

#[test]
fn a_line_building_one_part_while_another_waits_is_in_build_with_the_note() {
    let mut stores = waiting_part(&["closed"]);
    rig_part(&mut stores, "building-part", "open", &["in_progress"]);
    stores.rigs[0].1.push(running_build());
    let json = card_json(pipeline(&stores, &|_| Ok(Some("city-capacity".into()))));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "build");
    assert_eq!(line["wait"]["what"], "part workshop");
    assert_eq!(line["wait"]["notes"], json!(["part-waits"]));
    assert_eq!(json["running"]["builds"], 1);
}

#[test]
fn a_merged_line_with_its_round_open_is_in_build_with_the_unsettled_note() {
    for status in ["open", "in_progress", "blocked", "closed"] {
        let mut stores = waiting_part(&[status]);
        stores.rigs[0].1[0]["metadata"]["weforge.wait.merged"] = "a".repeat(40).into();
        let json = card_json(facts(&stores));
        let (stage, line) = card_line(&json);
        assert_eq!(
            stage,
            if status == "closed" { "merge" } else { "build" },
            "{status}"
        );
        assert_eq!(line["wait"]["what"], "part workshop");
        assert_eq!(line["wait"]["notes"], json!(["merged-unsettled"]));
    }
}

#[test]
fn a_waiting_line_is_not_parked_idle_or_running() {
    for status in ["open", "in_progress", "blocked"] {
        let mut stores = waiting_part(&["closed"]);
        stores.city[0]["metadata"] = json!({"weforge.capacity.hold":"owner's decision"});
        stores.rigs[0].1[0]["status"] = status.into();
        stores.rigs[0].1[0]["assignee"] = "weforge-method.waiting-hand".into();
        let json = card_json(facts(&stores));
        let (stage, line) = card_line(&json);
        assert_eq!(stage, "merge", "{status}");
        assert_eq!(line["wait"]["what"], "part workshop");
        assert_eq!(line["wait"]["notes"], json!([]));
        assert!(line["reason"].is_null(), "{status}");
        assert_eq!(
            json["running"],
            json!({"builds":0,"rigs":[],"hands":0,"brainstorms":0})
        );
    }
}

#[test]
fn the_record_s_cases_each_give_their_note() {
    for (case, code) in [
        ("unreadable", "unwatchable"),
        ("cannot-merge", "unwatchable"),
        ("owner-unnamed", "word-unread"),
        ("owner-is-factory", "word-unread"),
        ("merged", "merged"),
    ] {
        let mut stores = waiting_part(&["closed"]);
        stores.rigs[0].1[0]["metadata"]["weforge.wait.reported"] =
            format!("{case}@2026-11-12T11:00:00Z").into();
        let json = card_json(facts(&stores));
        let (stage, line) = card_line(&json);
        assert_eq!(stage, "merge");
        assert_eq!(line["wait"]["what"], "part workshop");
        assert_eq!(line["wait"]["notes"], json!([code]), "{case}");
    }
    let mut stores = waiting_part(&["closed"]);
    stores.rigs[0].1[0]["metadata"]["weforge.wait.unanswered"] = "forge-refused: refused".into();
    stores.rigs[0].1[0]["metadata"]["weforge.wait.reported"] =
        "unreadable@2026-11-12T11:00:00Z cannot-merge@2026-11-12T11:00:00Z owner-unnamed@2026-11-12T11:00:00Z owner-is-factory@2026-11-12T11:00:00Z".into();
    let json = card_json(facts(&stores));
    assert_eq!(
        card_line(&json).1["wait"]["notes"],
        json!(["unwatchable", "word-unread", "unanswered"])
    );
}

#[test]
fn an_open_round_without_a_running_build_keeps_the_line_in_build() {
    let stores = waiting_part(&["open"]);
    let json = card_json(facts(&stores));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "build");
    assert_eq!(line["wait"]["notes"], json!(["part-waits"]));
}

#[test]
fn an_old_phase_s_record_does_not_wait_for_a_later_phase() {
    let mut stores = build();
    stores.city[2]["metadata"] = json!({"weforge.wait.proposal":"old-plan"});
    let json = card_json(facts(&stores));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "build");
    assert!(line["wait"].is_null());
}

#[test]
fn several_waiting_parts_keep_their_names_time_and_notes() {
    let mut stores = waiting_part(&["closed"]);
    rig_part(&mut stores, "second-part", "open", &["closed"]);
    stores.rigs[0].1[2]["labels"] = json!(["city-capacity", "member:second-repository"]);
    stores.rigs[0].1[2]["metadata"] = json!({
        "weforge.wait.proposal":"second-proposal",
        "weforge.wait.since":"2026-11-12T09:00:00Z",
        "weforge.wait.reported":"cannot-merge@2026-11-12T11:00:00Z"
    });
    let json = card_json(facts(&stores));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "merge");
    assert_eq!(
        line["wait"]["what"],
        "part second-repository, part workshop"
    );
    assert_eq!(line["wait"]["since"], "2026-11-12T09:00:00Z");
    assert_eq!(line["wait"]["notes"], json!(["unwatchable"]));
    stores.rigs[0].1.reverse();
    assert_eq!(
        card_line(&card_json(facts(&stores))).1["wait"],
        line["wait"]
    );
}

#[test]
fn a_declined_wait_s_charged_round_is_not_counted_as_running() {
    let mut stores = waiting_part(&["in_progress"]);
    stores.rigs[0].1[0]["metadata"]["weforge.wait.declined"] = "2026-11-12T11:00:00Z".into();
    stores.rigs[0].1[1]["assignee"] = "weforge-method.round-hand".into();
    // Another change's hand still counts, including when it shares the rig.
    let mut other = bead("other-hand", "task", "in_progress", &["other-change"], None);
    other["assignee"] = "weforge-method.other-hand".into();
    stores.rigs[0].1.push(other);
    let json = card_json(facts(&stores));
    assert_eq!(card_line(&json).0, "merge");
    assert_eq!(json["running"]["hands"], 1);
}

#[test]
fn a_city_merge_line_s_charged_round_is_not_counted_as_running() {
    let mut stores = build();
    let mut part = bead(
        "cpart",
        "task",
        "open",
        &["member:city"],
        Some("city-change"),
    );
    part["metadata"] = json!({
        "weforge.wait.proposal":"p",
        "weforge.wait.since":"2026-11-12T10:00:00Z",
        "weforge.wait.declined":"2026-11-12T11:00:00Z"
    });
    let mut task = bead("cpart.1", "task", "in_progress", &[], Some("cpart"));
    task["assignee"] = "weforge-method.round-hand".into();
    stores.city.extend([part, task]);
    let json = card_json(facts(&stores));
    let (stage, line) = card_line(&json);
    assert_eq!(stage, "merge");
    assert_eq!(line["wait"]["what"], "part city");
    assert_eq!(line["wait"]["declined"], true);
    assert_eq!(json["running"]["hands"], 0);

    // Bead ids are local to a store: the same id in another scope still counts.
    let mut other = bead("cpart.1", "task", "in_progress", &[], None);
    other["assignee"] = "weforge-method.other-hand".into();
    stores.rigs.push(("workshop".into(), vec![other]));
    let json = card_json(facts(&stores));
    assert_eq!(json["running"]["hands"], 1);
}

fn rig_part(stores: &mut Stores, id: &str, status: &str, tasks: &[&str]) {
    if stores.rigs.is_empty() {
        stores.rigs.push(("workshop".into(), vec![]));
    }
    let rows = &mut stores.rigs[0].1;
    rows.push(bead(
        id,
        "epic",
        status,
        &["city-capacity", "member:workshop"],
        None,
    ));
    for (i, status) in tasks.iter().enumerate() {
        rows.push(bead(
            &format!("{id}.{}", i + 1),
            "task",
            status,
            &["city-capacity"],
            Some(id),
        ));
    }
}

#[test]
fn an_epic_without_phase_beads_is_no_line() {
    let mut stores = build();
    stores.city.truncate(1);
    assert!(facts(&stores).lines.is_empty());
}

#[test]
fn a_deferred_or_p4_epic_is_no_line() {
    for status in ["deferred", "closed", "tombstone"] {
        let mut stores = build();
        stores.city[0]["status"] = status.into();
        assert!(facts(&stores).lines.is_empty(), "{status}");
    }
    let mut stores = build();
    stores.city[0]["priority"] = 4.into();
    assert!(facts(&stores).lines.is_empty());
}

#[test]
fn rig_parts_are_found_by_slug_and_member() {
    let mut stores = build();
    rig_part(&mut stores, "part-one", "closed", &["closed"]);
    rig_part(&mut stores, "part-two", "open", &["open"]);
    stores.rigs[0].1.extend([
        bead(
            "other",
            "epic",
            "open",
            &["another-change", "member:workshop"],
            None,
        ),
        bead("no-member", "epic", "open", &["city-capacity"], None),
        bead(
            "no-epic",
            "task",
            "open",
            &["city-capacity", "member:workshop"],
            None,
        ),
    ]);
    assert_eq!(facts(&stores).lines[0].parts, (1, 2));
}

#[test]
fn rig_parts_with_extra_labels_count_progress_and_charged_hands() {
    let mut stores = build();
    rig_part(&mut stores, "part", "open", &["closed", "in_progress"]);
    stores.rigs[0].1[0]["labels"] = json!(["city-capacity", "member:workshop", "deploy"]);
    stores.rigs[0].1[0]["assignee"] = "weforge-method.part-hand".into();
    stores.rigs[0].1[2]["assignee"] = "weforge-method.task-hand".into();
    let result = facts(&stores);
    assert_eq!(result.lines[0].parts, (0, 1));
    assert_eq!(result.lines[0].tasks, Some((1, 2)));
    assert_eq!(result.running.hands, 2);
}

#[test]
fn city_parts_are_children_with_tasks_or_a_member_label() {
    let mut stores = build();
    stores.city.extend([
        bead("local", "task", "open", &[], Some("city-change")),
        bead("local.1", "task", "open", &[], Some("local")),
        bead(
            "member",
            "task",
            "closed",
            &["member:city"],
            Some("city-change"),
        ),
        bead("outside", "epic", "open", &["member:city"], None),
    ]);
    assert_eq!(facts(&stores).lines[0].parts, (1, 2));
}

#[test]
fn findings_beneath_the_epic_are_no_part() {
    let mut stores = build();
    rig_part(&mut stores, "part-one", "open", &["open"]);
    stores.city.push(bead(
        "finding",
        "bug",
        "open",
        &["city-capacity"],
        Some("city-change"),
    ));
    assert_eq!(facts(&stores).lines[0].parts, (0, 1));
}

#[test]
fn the_bar_counts_parts_and_then_the_started_parts_tasks() {
    let mut stores = build();
    rig_part(&mut stores, "finished", "closed", &["closed", "closed"]);
    rig_part(
        &mut stores,
        "started",
        "open",
        &["closed", "in_progress", "open"],
    );
    rig_part(&mut stores, "waiting", "open", &["open", "open"]);
    let result = facts(&stores);
    let line = &result.lines[0];
    assert_eq!(line.parts, (1, 3));
    assert_eq!(line.tasks, Some((1, 3)));
}

#[test]
fn one_part_counts_its_tasks() {
    let mut stores = build();
    rig_part(&mut stores, "only", "open", &["closed", "open", "open"]);
    let result = facts(&stores);
    let line = &result.lines[0];
    assert_eq!(line.parts, (0, 1));
    assert_eq!(line.tasks, Some((1, 3)));
}

#[test]
fn eleven_parts_scale_to_ten_cells() {
    let mut stores = build();
    for i in 0..11 {
        rig_part(
            &mut stores,
            &format!("part-{i}"),
            if i < 8 { "closed" } else { "open" },
            &[],
        );
    }
    // Preserve raw counts: the card scales eight of eleven to seven filled cells.
    assert_eq!(facts(&stores).lines[0].parts, (8, 11));
}

#[test]
fn deploy_counts_the_tasks_labelled_deploy() {
    let mut stores = build();
    stores.city[3]["status"] = "closed".into();
    stores.city[4]["status"] = "in_progress".into();
    stores.city.push(bead(
        "deploy-city",
        "task",
        "closed",
        &["city-capacity", "deploy"],
        None,
    ));
    stores.rigs.push((
        "workshop".into(),
        vec![
            bead(
                "deploy-rig",
                "task",
                "open",
                &["city-capacity", "deploy"],
                None,
            ),
            bead(
                "wrong-change",
                "task",
                "closed",
                &["another-change", "deploy"],
                None,
            ),
            bead("ordinary", "task", "open", &["city-capacity"], None),
        ],
    ));
    assert_eq!(facts(&stores).lines[0].deploy, Some((1, 2)));
}

#[test]
fn a_blocked_step_parks_its_change() {
    let mut stores = build();
    stores.city[0]["metadata"] = json!({"weforge.capacity.hold":"its live day"});
    let mut step = bead("step", "task", "blocked", &[], None);
    step["metadata"] = json!({"gc.root_bead_id":"build"});
    stores.rigs.push(("workshop".into(), vec![step]));
    let result = pipeline(&stores, &|_| Ok(Some("city-capacity".into())));
    assert_eq!(result.lines[0].reason, Some(Reason::Parked));
}

#[test]
fn a_labelled_blocked_task_parks_without_resolution() {
    let mut stores = build();
    stores
        .city
        .push(bead("blocked", "task", "blocked", &["city-capacity"], None));
    assert_eq!(facts(&stores).lines[0].reason, Some(Reason::Parked));
}

fn running_build() -> Value {
    let mut root = bead("build", "task", "open", &[], None);
    root["metadata"] = json!({"gc.kind":"workflow","gc.input_convoy_id":"convoy"});
    root
}

#[test]
fn a_running_build_with_no_task_in_progress_is_not_idle() {
    let mut stores = build();
    stores.rigs.push(("workshop".into(), vec![running_build()]));
    let result = pipeline(&stores, &|_| Ok(Some("city-capacity".into())));
    assert_eq!(result.lines[0].reason, None);
    assert_eq!(result.running.builds, 1);
    assert_eq!(result.running.rigs, ["workshop"]);
}

#[test]
fn a_line_with_nothing_running_is_idle() {
    assert_eq!(facts(&build()).lines[0].reason, Some(Reason::Idle));
}

#[test]
fn a_hold_shows_its_reason() {
    let mut stores = build();
    stores.city[0]["metadata"] = json!({"weforge.capacity.hold":"its live day"});
    assert_eq!(
        facts(&stores).lines[0].reason,
        Some(Reason::Held("its live day".into()))
    );
}

#[test]
fn queues_count_briefed_and_queued() {
    let mut stores = build();
    stores.city[1]["status"] = "open".into();
    let mut second = build().city;
    second[0]["id"] = "second".into();
    second[0]["labels"] = json!(["another-change"]);
    second[3]["status"] = "open".into();
    for (i, row) in second.iter_mut().enumerate().skip(1) {
        row["id"] = format!("second.{i}").into();
        row["dependencies"] = json!([{"issue_id":format!("second.{i}"),"depends_on_id":"second","type":"parent-child"}]);
    }
    stores.city.extend(second);
    assert_eq!(facts(&stores).queues, (1, 1));
}

#[test]
fn running_counts_rigs_building_hands_and_brainstorms() {
    let mut stores = build();
    stores.city[1]["status"] = "in_progress".into();
    stores.city[2]["assignee"] = "weforge-method.plan-hand".into();
    stores.city[2]["status"] = "open".into();
    rig_part(&mut stores, "part", "open", &["in_progress", "closed"]);
    stores.rigs[0].1[0]["assignee"] = "weforge-method.part-hand".into();
    stores.rigs[0].1[1]["assignee"] = "weforge-method.task-hand".into();
    stores.rigs[0].1[2]["assignee"] = "weforge-method.closed-hand".into();
    stores.rigs[0].1.extend([running_build(), running_build()]);
    stores
        .rigs
        .push(("second-shop".into(), vec![running_build()]));
    // A brainstorm's hand is counted under brainstorms, not again as a hand.
    stores.city[1]["assignee"] = "weforge-method.brainstorm-hand".into();
    let result = pipeline(&stores, &|_| Ok(Some("city-capacity".into())));
    assert_eq!(result.running.builds, 2);
    assert_eq!(result.running.rigs, ["second-shop", "workshop"]);
    assert_eq!(result.running.hands, 3);
    assert_eq!(result.running.brainstorms, 1);
}

#[test]
fn the_standing_bead_is_no_line_and_the_liaison_no_hand() {
    // The bead of the operator's standing decisions is a record, and the liaison's
    // session holds no charge: the card reads the city as without them.
    let mut stores = build();
    stores.city[1]["status"] = "in_progress".into();
    stores.city[2]["assignee"] = "weforge-method.plan-hand".into();
    stores.city[2]["status"] = "open".into();
    rig_part(&mut stores, "part", "open", &["in_progress", "closed"]);
    stores.rigs[0].1[0]["assignee"] = "weforge-method.part-hand".into();
    let resolve = |_: &Value| Ok(Some("city-capacity".to_owned()));
    let without = pipeline(&stores, &resolve);

    let mut standing = bead("standing", "task", "open", &["standing-decision"], None);
    standing["priority"] = 2.into();
    standing["title"] = "weforge: the operator's standing decisions".into();
    standing["comments"] = json!([{"author":"liaison","text":"kind: routine policy \u{b7} given 2026-11-15\nA decision, with its reason."}]);
    let mut session = bead("liaison", "task", "in_progress", &[], None);
    session["assignee"] = "liaison".into();
    session["metadata"] = json!({"gc.session_name":"liaison"});
    stores.city.extend([standing, session]);
    let with = pipeline(&stores, &resolve);

    assert_eq!(with.lines.len(), without.lines.len());
    for (a, b) in with.lines.iter().zip(&without.lines) {
        assert_eq!(
            (&a.slug, a.priority, a.stage),
            (&b.slug, b.priority, b.stage)
        );
        assert_eq!((a.parts, a.tasks, a.deploy), (b.parts, b.tasks, b.deploy));
    }
    assert_eq!(with.queues, without.queues);
    assert_eq!(with.running.builds, without.running.builds);
    assert_eq!(with.running.rigs, without.running.rigs);
    assert_eq!(with.running.hands, without.running.hands);
    assert_eq!(with.running.brainstorms, without.running.brainstorms);
    assert_eq!(with.running.hands, 2);
}

#[test]
fn resolution_errors_are_sanitized_and_contribute_to_no_line() {
    let mut stores = build();
    let mut step = bead("step", "task", "blocked", &[], None);
    step["metadata"] = json!({"gc.root_bead_id":"build"});
    stores
        .rigs
        .push(("workshop".into(), vec![running_build(), step]));
    let result = pipeline(&stores, &|_| {
        Err("private store identifier and error body".into())
    });
    assert_eq!(
        result.unreadable,
        ["workshop: a build's change could not be read"]
    );
    assert_eq!(result.lines[0].reason, Some(Reason::Idle));
}

#[test]
fn a_labelled_blocked_step_with_failed_resolution_parks_no_line() {
    for city_scope in [true, false] {
        let mut stores = build();
        let mut step = bead("step", "task", "blocked", &["city-capacity"], None);
        step["metadata"] = json!({"gc.root_bead_id":"build"});
        let scope = if city_scope {
            stores.city.push(step);
            "the city"
        } else {
            stores.rigs.push(("workshop".into(), vec![step]));
            "workshop"
        };
        let result = pipeline(&stores, &|_| Err("private store error".into()));
        assert_eq!(result.lines[0].reason, Some(Reason::Idle));
        assert_eq!(
            result.unreadable,
            [format!("{scope}: a build's change could not be read")]
        );
        assert_eq!(result.running.builds, 0);
    }
}

#[test]
fn a_labelled_running_root_with_failed_resolution_only_occupies_its_rig() {
    for status in ["in_progress", "blocked", "open"] {
        let mut stores = build();
        let mut root = running_build();
        root["status"] = status.into();
        root["labels"] = json!(["city-capacity"]);
        stores.rigs.push(("workshop".into(), vec![root]));
        let result = pipeline(&stores, &|_| Err("private store error".into()));
        assert_eq!(result.lines[0].reason, Some(Reason::Idle), "{status}");
        assert_eq!(
            result.unreadable,
            ["workshop: a build's change could not be read"]
        );
        assert_eq!(result.running.builds, 1);
        assert_eq!(result.running.rigs, ["workshop"]);
    }
}

#[test]
fn completed_builds_do_not_run_or_require_resolution() {
    let mut stores = build();
    let mut root = running_build();
    root["status"] = "closed".into();
    stores.rigs.push(("workshop".into(), vec![root]));
    let result = pipeline(&stores, &|_| panic!("closed build must not resolve"));
    assert_eq!(result.lines[0].reason, Some(Reason::Idle));
    assert_eq!(result.running.builds, 0);
}

#[test]
fn in_progress_labelled_work_prevents_idle() {
    let mut stores = build();
    stores.city.push(bead(
        "work",
        "task",
        "in_progress",
        &["city-capacity"],
        None,
    ));
    assert_eq!(facts(&stores).lines[0].reason, None);
}

#[test]
fn missing_phases_are_skipped() {
    let mut stores = build();
    stores.city.drain(1..3);
    assert_eq!(facts(&stores).lines[0].stage, Stage::Build);
}

#[test]
fn part_tasks_never_cross_scope_boundaries() {
    let mut stores = build();
    rig_part(&mut stores, "same", "open", &["closed"]);
    stores.rigs.push((
        "other".into(),
        vec![bead(
            "stray",
            "task",
            "open",
            &["city-capacity"],
            Some("same"),
        )],
    ));
    assert_eq!(facts(&stores).lines[0].tasks, Some((1, 1)));
}

#[test]
fn lines_sort_by_stage_then_priority_then_creation() {
    let mut stores = build();
    for (i, priority, at) in [
        (1, 2, "2026-11-11T00:00:00Z"),
        (2, 1, "2026-11-11T00:00:00Z"),
    ] {
        let root = format!("line-{i}");
        let mut epic = bead(&root, "epic", "open", &[&format!("change-{i}")], None);
        epic["priority"] = priority.into();
        epic["created_at"] = at.into();
        stores.city.push(epic);
        stores.city.push(bead(
            &format!("{root}.1"),
            "task",
            "in_progress",
            &["phase:build"],
            Some(&root),
        ));
    }
    let slugs: Vec<_> = facts(&stores).lines.into_iter().map(|l| l.slug).collect();
    assert_eq!(slugs, ["change-2", "city-capacity", "change-1"]);
}

fn store_read(answers: &[(&[&str], Value)]) -> (Stores, Vec<String>, Vec<Value>) {
    let h = Harness::new();
    h.link("gc");
    let city = h.root.path().join("city");
    fs::create_dir(&city).unwrap();
    let mut fixture = Map::new();
    for (args, answer) in answers {
        let mut full = vec!["--city".to_owned(), city.display().to_string()];
        full.extend(args.iter().map(|s| s.to_string()));
        fixture.insert(json!(["gc", full]).to_string(), json!([answer]));
    }
    let path = h.root.path().join("answers.json");
    fs::write(&path, Value::Object(fixture).to_string()).unwrap();
    let mut env: weforge_method::capacity::Env = h
        .env()
        .into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect();
    env.insert("STUB_FIXTURE".into(), path.into_os_string());
    env.insert("STUB_LOG".into(), h.log.clone().into_os_string());
    let (stores, unreadable) = read(&city, &env);
    (stores, unreadable, h.calls())
}

#[test]
fn stores_are_read_once_per_scope_with_an_explicit_city() {
    let city: Value = serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    let (stores, unreadable, calls) = store_read(&[
        (
            &["bd", "list", "--all", "--json", "-n", "0"],
            json!({"stdout":city.to_string()}),
        ),
        (
            &["rig", "list", "--json"],
            json!({"stdout":json!({"rigs":[{"name":"hq","hq":true},{"name":"workshop"}]}).to_string()}),
        ),
        (
            &[
                "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
            ],
            json!({"stdout":"[]"}),
        ),
    ]);
    assert!(unreadable.is_empty());
    assert_eq!(stores.city.len(), 5);
    assert_eq!(stores.rigs.len(), 1);
    assert_eq!(calls.len(), 3);
    assert!(calls.iter().all(|c| c["argv"][0] == "--city"));
}

/// A city whose files name its rig, and `bd` answering each scope in turn.
fn direct_read(
    answers: &[Value],
) -> (
    Stores,
    Vec<String>,
    Vec<Value>,
    std::path::PathBuf,
    std::path::PathBuf,
) {
    let h = Harness::new();
    h.link("bd");
    let city = h.root.path().join("city");
    let rig = h.root.path().join("workshop");
    fs::create_dir_all(city.join(".gc")).unwrap();
    fs::create_dir_all(rig.join(".beads")).unwrap();
    fs::write(
        rig.join(".beads/metadata.json"),
        r#"{"dolt_database": "ws"}"#,
    )
    .unwrap();
    fs::write(city.join("city.toml"), "[[rigs]]\nname = \"workshop\"\n").unwrap();
    fs::write(
        city.join(".gc/site.toml"),
        format!(
            "workspace_name = \"town\"\nworkspace_prefix = \"tn\"\n\
             [[rig]]\nname = \"workshop\"\npath = \"{}\"\n",
            rig.display()
        ),
    )
    .unwrap();
    let key = json!(["bd", ["list", "--all", "--brief", "--json", "-n", "0"]]).to_string();
    let mut fixture = Map::new();
    fixture.insert(key, Value::Array(answers.to_vec()));
    let path = h.root.path().join("answers.json");
    fs::write(&path, Value::Object(fixture).to_string()).unwrap();
    let mut env: weforge_method::capacity::Env = h
        .env()
        .into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect();
    env.insert("STUB_FIXTURE".into(), path.into_os_string());
    env.insert("STUB_LOG".into(), h.log.clone().into_os_string());
    let (stores, unreadable) = read(&city, &env);
    // The directories are gone with the harness; the calls name their real paths.
    (
        stores,
        unreadable,
        h.calls(),
        city.canonicalize().unwrap(),
        rig.canonicalize().unwrap(),
    )
}

#[test]
fn a_city_whose_files_name_its_rigs_is_read_by_bd_in_each_scope_without_gc() {
    let city: Value = serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    let (stores, unreadable, calls, city_path, rig_path) =
        direct_read(&[json!({"stdout": city.to_string()}), json!({"stdout": "[]"})]);
    assert!(unreadable.is_empty(), "{unreadable:?}");
    assert_eq!(stores.city.len(), 5);
    assert_eq!(stores.rigs.len(), 1);
    assert_eq!(stores.rigs[0].0, "workshop");
    assert_eq!(calls.len(), 2, "one read per scope and no gc");
    assert!(calls.iter().all(|call| call["tool"] == "bd"));
    // Each in its own directory, naming its own store.
    for (call, root) in calls.iter().zip([&city_path, &rig_path]) {
        assert_eq!(call["cwd"].as_str().unwrap(), root.to_str().unwrap());
        let beads = std::path::Path::new(call["gc_env"]["BEADS_DIR"].as_str().unwrap());
        assert!(beads.ends_with(".beads"), "{beads:?}");
        assert_eq!(beads.parent().unwrap().file_name(), root.file_name());
    }
}

#[test]
fn a_scope_bd_cannot_read_is_named_and_the_others_are_kept() {
    let (stores, unreadable, _, _, _) = direct_read(&[
        json!({"stdout": "private error body", "code": 1}),
        json!({"stdout": "[]"}),
    ]);
    assert_eq!(unreadable, ["the city"]);
    assert!(stores.city.is_empty());
    assert_eq!(stores.rigs.len(), 1);
}

#[test]
fn an_unreadable_scope_does_not_hide_readable_scopes() {
    let (stores, unreadable, _) = store_read(&[
        (
            &["bd", "list", "--all", "--json", "-n", "0"],
            json!({"stdout":"private error body","code":1}),
        ),
        (
            &["rig", "list", "--json"],
            json!({"stdout":json!({"rigs":[{"name":"broken"},{"name":"workshop"}]}).to_string()}),
        ),
        (
            &[
                "bd", "--rig", "broken", "list", "--all", "--json", "-n", "0",
            ],
            json!({"stdout":"{}"}),
        ),
        (
            &[
                "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
            ],
            json!({"stdout":"[]"}),
        ),
    ]);
    assert_eq!(unreadable, ["the city", "broken"]);
    assert!(stores.city.is_empty());
    assert_eq!(stores.rigs.len(), 1);
    assert_eq!(stores.rigs[0].0, "workshop");
}

#[test]
fn a_phase_label_never_makes_a_city_child_a_part() {
    let mut stores = build();
    stores.city.extend([
        bead(
            "phase-other",
            "task",
            "open",
            &["phase:other", "member:city"],
            Some("city-change"),
        ),
        bead("phase-other.1", "task", "open", &[], Some("phase-other")),
    ]);
    assert_eq!(facts(&stores).lines[0].parts, (0, 0));
}

#[test]
fn a_bead_assigned_to_no_hand_is_no_running_hand() {
    // A worker's session, the Mayor and the liaison hold beads too; only a
    // hand's alias counts, and one alias counts once.
    let mut stores = build();
    let mut beads = Vec::new();
    for (id, assignee) in [
        ("worker", "weforge-method/superpowers.implementer-1"),
        ("mayor", "mayor"),
        ("liaison", "weforge-method.liaison"),
        ("hand", "weforge-method.real-hand"),
        ("again", "weforge-method.real-hand"),
    ] {
        let mut bead = bead(id, "task", "in_progress", &["route-audit"], None);
        bead["assignee"] = assignee.into();
        beads.push(bead);
    }
    stores.city.extend(beads);
    assert_eq!(facts(&stores).running.hands, 1);
}

#[test]
fn a_hand_charged_with_a_task_of_no_part_is_counted_once() {
    // A hand charged with an audit or a fix is at work as a part's hand is.
    let mut stores = build();
    let mut audit = bead("audit", "task", "in_progress", &["route-audit"], None);
    audit["assignee"] = "weforge-method.audit-hand".into();
    let mut again = bead("again", "task", "open", &["route-audit"], None);
    again["assignee"] = "weforge-method.audit-hand".into();
    let mut deferred = bead("later", "task", "deferred", &[], None);
    deferred["assignee"] = "weforge-method.deferred-hand".into();
    let mut member = bead("member", "epic", "open", &["member:workshop"], None);
    member["assignee"] = "weforge-method.fix-hand".into();
    stores.city.extend([audit, again, deferred]);
    stores.rigs.push(("workshop".into(), vec![member]));
    assert_eq!(facts(&stores).running.hands, 2);
}

/// A finding of a `fixes:<repo>` batch, in the stage the Mayor set on it.
fn finding(id: &str, repo: &str, stage: &str, status: &str) -> Value {
    let mut finding = bead(id, "task", status, &[&format!("fixes:{repo}")], None);
    finding["metadata"] = json!({"weforge.stage":stage});
    finding
}

#[test]
fn an_accepted_fix_batch_is_ready_work() {
    // The batch is the findings of one `fixes:<repo>` label that the Mayor has
    // accepted; it is named by its repository, in either kind of scope.
    let mut stores = Stores {
        city: vec![finding("wf-1", "weforge-method", "accepted", "open")],
        rigs: vec![(
            "workshop".into(),
            vec![finding("wm-1", "workshop", "accepted", "open")],
        )],
    };
    assert_eq!(fix_batches_ready(&stores), ["weforge-method", "workshop"]);
    // One accepted finding of a batch whose others wait is the batch ready.
    stores
        .city
        .push(finding("wf-2", "weforge-method", "waiting", "open"));
    assert_eq!(fix_batches_ready(&stores), ["weforge-method", "workshop"]);
}

#[test]
fn a_batch_with_an_assigned_bead_is_not() {
    // A bead taken by a hand, or in progress with none named, is the batch
    // started: the room has been used.
    let mut taken = finding("wf-1", "weforge-method", "accepted", "open");
    taken["assignee"] = "weforge-method.fix-hand".into();
    let stores = Stores {
        city: vec![taken, finding("wf-2", "weforge-method", "accepted", "open")],
        rigs: vec![],
    };
    assert!(fix_batches_ready(&stores).is_empty());
    let stores = Stores {
        city: vec![
            finding("wf-1", "weforge-method", "accepted", "in_progress"),
            finding("wf-2", "weforge-method", "accepted", "open"),
        ],
        rigs: vec![],
    };
    assert!(fix_batches_ready(&stores).is_empty());
}

#[test]
fn a_batch_not_accepted_is_not() {
    // A `fixes:` label alone names a backlog. Only the Mayor's stage
    // `accepted` makes work ready, and a closed finding is no work.
    let stores = Stores {
        city: vec![
            finding("wf-1", "weforge-method", "parked", "open"),
            finding("wf-2", "weforge-method", "waiting", "open"),
            finding("wf-3", "weforge-method", "expedite", "open"),
            finding("wf-4", "weforge-method", "accepted", "closed"),
            bead("wf-5", "task", "open", &["fixes:weforge-method"], None),
        ],
        rigs: vec![],
    };
    assert!(fix_batches_ready(&stores).is_empty());
}
