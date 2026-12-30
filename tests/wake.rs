//! The sweep and the doctor: what a run finds is told once for as long as it
//! holds, in one letter to each reader, and a letter is sent until it arrives.

#[path = "support/wake.rs"]
mod city;
mod support;

use std::fs;
use std::process::Output;

use city::*;
use serde_json::{Value, json};

/// 2026-11-11T00:00:00Z, the day every run is in.
const MIDNIGHT: u64 = 1_794_355_200;
const RIG: &str = "weforge-method";
/// The arguments of the model list's read, at the tests' address.
const MODEL_LIST: [&str; 14] = [
    "--silent",
    "--show-error",
    "--fail-with-body",
    "--max-time",
    "30",
    "--config",
    "-",
    "-H",
    "anthropic-beta: oauth-2025-04-20",
    "-w",
    "\\n%{http_code}",
    "-H",
    "anthropic-version: 2023-06-01",
    "http://capacity.test/v1/models?limit=100",
];

/// `minute` minutes after midnight.
fn at(minute: u64) -> String {
    format!("2026-11-11T{:02}:{:02}:00Z", minute / 60, minute % 60)
}

/// A letter a run sent, or tried to.
#[derive(Debug)]
struct Letter {
    to: String,
    key: String,
    subject: String,
    body: String,
}

struct Run {
    output: Output,
    letters: Vec<Letter>,
}

impl Run {
    fn stdout(&self) -> String {
        String::from_utf8_lossy(&self.output.stdout).into_owned()
    }

    fn code(&self) -> Option<i32> {
        self.output.status.code()
    }

    /// The one letter, to the Mayor.
    #[track_caller]
    fn letter(&self) -> &Letter {
        assert_eq!(
            self.letters.len(),
            1,
            "{:?}\n{}",
            self.letters,
            self.stdout()
        );
        assert_eq!(self.letters[0].to, "mayor");
        &self.letters[0]
    }

    #[track_caller]
    fn quiet(&self) {
        success(&self.output);
        assert!(self.letters.is_empty(), "{:?}", self.letters);
    }
}

/// A city as one run reads it. Each run answers only the calls its rows call
/// for; the state the program keeps goes on from run to run.
struct City {
    t: WakeTest,
    /// The run's time, in minutes since midnight.
    minute: u64,
    sessions: Vec<Value>,
    /// The city store's beads, and the rig's.
    hq: Vec<Value>,
    beads: Vec<Value>,
    mail: Vec<Value>,
    records: Vec<Value>,
    comments: Vec<(String, Value)>,
    /// What a send and a nudge answer.
    send: Value,
    nudge: Value,
    /// Answers that stand for the run's own, by the call of `gc`'s.
    instead: Vec<(Vec<String>, Value)>,
    env: Vec<(&'static str, String)>,
    /// What the model list answers, where a run reads one.
    listed: Option<Value>,
}

impl City {
    fn new() -> Self {
        Self {
            t: WakeTest::new(),
            minute: 360,
            sessions: vec![],
            hq: vec![],
            beads: vec![],
            mail: vec![],
            records: vec![],
            comments: vec![],
            send: json!({"stdout": json!({"id":"letter"}).to_string()}),
            nudge: json!({}),
            instead: vec![],
            env: vec![],
            listed: None,
        }
    }

    /// A standing session or a pool worker.
    fn session(&mut self, alias: &str, active: u64) {
        self.sessions
            .push(json!({"id":format!("s-{alias}"), "alias":alias,
            "template":alias, "closed":false, "state":"active", "attached":false,
            "last_active":at(active), "created_at":at(60)}));
    }

    /// A hand named `name` on a bead of the rig, charged to work `works`, last
    /// active `idle` minutes before the run.
    fn hand(&mut self, name: &str, works: &str, idle: u64) {
        let alias = format!("{RIG}.{name}");
        self.sessions.push(
            json!({"id":format!("s-{name}"), "alias":alias, "closed":false,
            "state":"active", "last_active":at(self.minute - idle), "created_at":at(60)}),
        );
        self.beads
            .push(json!({"id":format!("wm-{name}"), "status":"in_progress",
            "assignee":alias, "comment_count":1, "updated_at":at(self.minute),
            "metadata":{"weforge.publish.slug":name}}));
        self.comments.push((
            format!("wm-{name}"),
            json!([{"id":"c-1", "author":"mayor", "created_at":at(60),
                "text":format!("Charge for {alias}\nWorks: {works}\nCharge: below\nDo it.")}]),
        ));
    }

    fn row(&mut self, name: &str) -> &mut Value {
        let id = format!("s-{name}");
        self.sessions
            .iter_mut()
            .find(|row| row["id"] == id)
            .unwrap()
    }

    /// A process of the host's table, as the sweep reads it.
    fn process(&self, pid: u32, parent: u32, group: u32, session: &str) {
        let dir = self.t.h.root.path().join(format!("proc/{pid}"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("stat"),
            format!("{pid} (a ) name) S {parent} {group} 1 0"),
        )
        .unwrap();
        fs::write(
            dir.join("environ"),
            format!("HOME=/h\0GC_SESSION_ID={session}\0"),
        )
        .unwrap();
    }

    fn answer_instead(&mut self, args: &[&str], answer: Value) {
        let args = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.instead.push((args, answer));
    }

    fn answers(&mut self) {
        self.t.answers.clear();
        if let Some(list) = &self.listed {
            let call = json!(["curl", MODEL_LIST]).to_string();
            let answer = json!([{"stdout": format!("{list}\n200")}]);
            self.t.answers.insert(call, answer);
        }
        let unix = MIDNIGHT + self.minute * 60;
        let t = &mut self.t;
        rigs(t);
        answer_json(
            t,
            &["session", "list", "--json"],
            json!({"sessions":self.sessions}),
        );
        for (rig, rows) in [(None, &self.hq), (Some(RIG), &self.beads)] {
            let mut args = vec!["bd"];
            args.extend(rig.iter().flat_map(|rig| ["--rig", rig]));
            args.extend(["list", "--json", "-n", "0", "--include-ephemeral"]);
            args.extend(["--exclude-type", "session,message", "--status"]);
            args.push("open,in_progress,blocked,deferred");
            answer_json(t, &args, json!(rows));
        }
        let list = ["bd", "list", "--json", "-n", "0"];
        let mail = [&list[..], &["--type", "message", "--status", "open"]].concat();
        answer_json(t, &mail, json!(self.mail));
        let records = [
            &list[..],
            &[
                "--include-ephemeral",
                "--type",
                "session",
                "--status",
                "open",
            ],
        ]
        .concat();
        answer_json(t, &records, json!(self.records));
        let episodes = [
            &list[..],
            &["--type", "startup-health-episode", "--status", "open"],
        ]
        .concat();
        answer_json(t, &episodes, json!([]));
        for (id, comments) in &self.comments {
            let mut args = vec!["bd"];
            if !id.starts_with("wf-") {
                args.extend(["--rig", RIG]);
            }
            args.extend(["comments", id, "--json"]);
            answer_json(t, &args, comments.clone());
        }
        for (by, to) in [
            ("sweep", "mayor"),
            ("sweep", "liaison"),
            ("doctor", "mayor"),
        ] {
            let key = format!("weforge.wake.letter.{by}.{to}.{unix}");
            let send = [
                "mail",
                "send",
                to,
                "--from",
                "controller",
                "--dedup",
                &key,
                "-s",
                "*",
                "-m",
                "*",
                "--json",
            ];
            t.answer(&send, self.send.clone());
            for _ in 0..3 {
                t.answer(
                    &["session", "nudge", to, "You have mail from controller"],
                    self.nudge.clone(),
                );
            }
        }
        for (args, answer) in &self.instead {
            let mut full = vec!["--city", t.city.to_str().unwrap()];
            full.extend(args.iter().map(String::as_str));
            t.answers
                .insert(json!(["gc", full]).to_string(), json!([answer]));
        }
    }

    fn run_order(&mut self, order: &str) -> Run {
        let before = self.t.calls().len();
        let mut command = self.t.command();
        command
            .arg(order)
            .env("WEFORGE_NOW", at(self.minute))
            .env("WEFORGE_WAKE_PROC", self.t.h.root.path().join("proc"));
        for (name, value) in &self.env {
            command.env(name, value);
        }
        let output = command.output().unwrap();
        let letters = self.t.calls()[before..]
            .iter()
            .filter(|call| call.starts_with(&["mail".into(), "send".into()]))
            .map(|call| {
                let after = |flag: &str| {
                    let flag = call.iter().position(|arg| arg == flag).unwrap();
                    call[flag + 1].clone()
                };
                Letter {
                    to: call[2].clone(),
                    key: after("--dedup"),
                    subject: after("-s"),
                    body: after("-m"),
                }
            })
            .collect();
        Run { output, letters }
    }

    fn run(&mut self) -> Run {
        self.answers();
        self.run_order("sweep")
    }

    /// The next run, five minutes on.
    fn again(&mut self) -> Run {
        self.minute += 5;
        self.run()
    }

    fn state(&self) -> Value {
        serde_json::from_slice(&fs::read(self.t.state.join("wake-sweep.json")).unwrap()).unwrap()
    }
}

/// A dated check of the rig's, due at `due`.
fn dated(id: &str, due: &str) -> Value {
    json!({"id":id, "status":"open", "due_at":due, "updated_at":at(300), "labels":["a-word"],
        "title":"look at the meter"})
}

// Told once, in one letter.

#[test]
fn one_letter_carries_all_that_is_new_and_nothing_is_told_twice() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.beads.push(dated("wm-check", &at(300)));
    let run = city.run();
    success(&run.output);
    let letter = run.letter();
    assert_eq!(letter.subject, "wake: 2 things need you");
    assert_eq!(
        letter.body,
        format!(
            "alpha: hand {RIG}.alpha is quiet.\n\
             wake: a dated check in {RIG} came due at {}: look at the meter.\n\n\
             Run gc --city {city} session peek <alias>.\n\
             Read gc --city {city} bd --rig {RIG} list --overdue.",
            at(300),
            city = city.t.city.display(),
        )
    );
    city.again().quiet();
    // The hand works and falls quiet again: that is told anew, and alone.
    city.row("alpha")["last_active"] = json!(at(city.minute + 5));
    city.again().quiet();
    city.minute += 30;
    let run = city.again();
    assert_eq!(run.letter().subject, "alpha: a hand is quiet");
}

#[test]
fn a_dozen_quiet_hands_make_one_letter_and_leave_every_case_watched() {
    let mut city = City::new();
    for hand in 0..12 {
        city.hand(&format!("h{hand}"), "alone", 30);
    }
    city.beads.push(dated("wm-check", &at(300)));
    let run = city.run();
    success(&run.output);
    let letter = run.letter();
    assert_eq!(letter.subject, "wake: 13 things need you");
    for hand in 0..12 {
        assert!(
            letter
                .body
                .contains(&format!("hand {RIG}.h{hand} is quiet."))
        );
    }
    assert!(letter.body.contains("a dated check"), "{}", letter.body);
    assert!(!run.stdout().contains("skipped:"), "{}", run.stdout());
    assert_eq!(city.state()["last_complete"], at(360));
}

#[test]
fn what_still_stands_is_named_again_in_one_letter_every_six_hours() {
    let mut city = City::new();
    city.beads = vec![dated("wm-first", &at(300)), dated("wm-ends", &at(301))];
    city.run().letter();
    // What is new later has its own letter, and repeats with the rest.
    city.minute += 60;
    city.beads.push(dated("wm-second", &at(400)));
    let run = city.run();
    assert!(
        !run.letter().body.contains(&at(300)),
        "{}",
        run.letter().body
    );
    city.beads.remove(1);
    city.minute = 715;
    city.run().quiet();
    let run = city.again();
    let letter = run.letter();
    assert_eq!(letter.subject, "wake: 2 things need you");
    assert!(letter.body.contains(&at(300)), "{}", letter.body);
    assert!(letter.body.contains(&at(400)), "{}", letter.body);
    assert!(!letter.body.contains(&at(301)), "{}", letter.body);
    city.again().quiet();
}

#[test]
fn a_hand_that_waits_on_its_owner_is_told_of_only_when_it_has_no_session() {
    let mut city = City::new();
    city.hand("alpha", "with a person", 30);
    city.beads[0]["status"] = json!("blocked");
    city.beads[0]["metadata"]["weforge.wait.on"] = json!("owner");
    city.run().quiet();
    city.sessions.clear();
    let run = city.again();
    assert_eq!(
        run.letter().subject,
        format!("wake: hand {RIG}.alpha waits on its owner with no session")
    );
}

/// The city's feature `ship-it`, with one part in the rig that waits for the
/// city's bead `wf-on`, open where `open`.
fn a_part_that_waits(city: &mut City, open: bool) {
    city.hq = vec![
        json!({"id":"wf-epic", "status":"open", "issue_type":"epic", "priority":2,
            "title":"a private title", "labels":["ship-it"]}),
        json!({"id":"wf-epic.3", "status":"open", "issue_type":"task", "priority":2,
            "title":"a private title", "labels":["phase:build"], "parent":"wf-epic"}),
    ];
    if open {
        city.hq
            .push(json!({"id":"wf-on", "status":"open", "issue_type":"task",
            "updated_at":at(city.minute)}));
    }
    city.beads = vec![json!({"id":"wm-part", "status":"open", "issue_type":"epic",
        "priority":2, "title":"a private title", "labels":["ship-it", "member:weforge-method"],
        "updated_at":at(city.minute), "metadata":{"weforge.wait.for":"wf-on:closed"}})];
    // A second part of the same feature, which frees with the first.
    let mut other = city.beads[0].clone();
    other["id"] = json!("wm-other");
    city.beads.push(other);
}

#[test]
fn work_whose_last_wait_is_met_is_told_once_and_again_after_it_waited_again() {
    let mut city = City::new();
    a_part_that_waits(&mut city, true);
    city.run().quiet();
    a_part_that_waits(&mut city, false);
    let run = city.again();
    let letter = run.letter();
    assert_eq!(letter.subject, "wake: work can start");
    let line = format!("The last wait of ship-it in {RIG} is met, and nobody has it.");
    assert!(letter.body.starts_with(&line), "{}", letter.body);
    // Two parts that read the same are said once.
    assert_eq!(letter.body.matches(&line).count(), 1, "{}", letter.body);
    for private in ["wf-", "wm-", "private title"] {
        assert!(!letter.body.contains(private), "{}", letter.body);
    }
    city.again().quiet();
    a_part_that_waits(&mut city, true);
    city.again().quiet();
    a_part_that_waits(&mut city, false);
    assert_eq!(city.again().letter().subject, "wake: work can start");
}

#[test]
fn waits_that_name_nothing_are_told_as_one_count_every_six_hours() {
    let mut city = City::new();
    let old = "2026-11-10T05:00:00Z";
    city.hq = vec![
        json!({"id":"wf-iced", "status":"deferred", "issue_type":"task",
        "title":"a private title", "updated_at":old, "due_at":"2027-01-01T00:00:00Z"}),
    ];
    city.beads = vec![
        json!({"id":"wm-bare", "status":"blocked", "issue_type":"task", "updated_at":old}),
        json!({"id":"wm-unheld", "status":"in_progress", "issue_type":"task", "updated_at":old}),
        json!({"id":"wm-named", "status":"blocked", "issue_type":"task", "updated_at":old,
            "due_at":"2026-11-12T00:00:00Z"}),
    ];
    let run = city.run();
    let letter = run.letter();
    assert_eq!(letter.subject, "wake: work waits on nothing");
    assert!(
        letter.body.contains(": 3, in the city, weforge-method,"),
        "{}",
        letter.body
    );
    for private in ["wf-", "wm-", "private title"] {
        assert!(!letter.body.contains(private), "{}", letter.body);
    }
    city.minute += 355;
    city.run().quiet();
    assert_eq!(city.again().letter().subject, "wake: work waits on nothing");
}

#[test]
fn a_letter_that_failed_to_send_is_sent_again_under_its_key() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.send = json!({"code":1, "stderr":"gc mail send: the store is away\n"});
    let run = city.run();
    assert_eq!(run.code(), Some(1));
    let key = run.letter().key.clone();
    // Nothing is new at the next run: the letter still goes, under its key.
    city.send = json!({"stdout": json!({"id":"letter"}).to_string()});
    city.answer_instead(
        &[
            "mail",
            "send",
            "mayor",
            "--from",
            "controller",
            "--dedup",
            &key,
            "-s",
            "*",
            "-m",
            "*",
            "--json",
        ],
        city.send.clone(),
    );
    let run = city.again();
    success(&run.output);
    assert_eq!(run.letter().key, key);
    assert_eq!(city.t.nudges().len(), 1);
    city.instead.clear();
    city.again().quiet();
}

#[test]
fn a_letter_whose_nudge_failed_is_nudged_when_sent_again() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.nudge = json!({"code":1, "stderr":"gc session nudge: no pane\n"});
    let run = city.run();
    assert_eq!(run.code(), Some(1));
    let key = run.letter().key.clone();
    assert!(city.t.nudges().is_empty());
    city.nudge = json!({});
    city.answer_instead(
        &[
            "mail",
            "send",
            "mayor",
            "--from",
            "controller",
            "--dedup",
            &key,
            "-s",
            "*",
            "-m",
            "*",
            "--json",
        ],
        json!({"stdout": json!({"id":"letter", "already_done":true}).to_string()}),
    );
    success(&city.again().output);
    assert_eq!(city.t.nudges().len(), 1);
}

// Hands.

#[test]
fn only_a_hand_that_works_alone_and_waits_on_nothing_is_quiet() {
    let mut city = City::new();
    for name in ["alone", "person", "blocked", "waits", "asleep"] {
        let works = if name == "person" {
            "with a person"
        } else {
            "alone"
        };
        city.hand(name, works, 30);
    }
    city.row("asleep")["state"] = json!("asleep");
    let held = |name: &str| format!("wm-{name}");
    for bead in &mut city.beads {
        if bead["id"] == held("blocked") {
            bead["status"] = json!("blocked");
        }
        if bead["id"] == held("waits") {
            bead["dependencies"] = json!([{"type":"blocks", "depends_on_id":"wm-on"}]);
        }
    }
    city.beads
        .push(json!({"id":"wm-on", "status":"open", "updated_at":at(360)}));
    let run = city.run();
    success(&run.output);
    let body = &run.letter().body;
    let quiet: Vec<&str> = ["alone", "person", "blocked", "waits", "asleep"]
        .into_iter()
        .filter(|name| body.contains(&format!("{RIG}.{name} ")))
        .collect();
    assert_eq!(quiet, ["alone", "asleep"], "{body}");
}

#[test]
fn a_hand_is_not_quiet_while_a_command_it_started_runs_until_four_hours() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    // The harness, and a helper of its own in its group: no command.
    city.process(10, 1, 10, "s-alpha");
    city.process(11, 10, 10, "s-alpha");
    // Another session's command is not this hand's.
    city.process(20, 1, 20, "s-other");
    city.process(21, 20, 21, "s-other");
    assert!(city.run().letter().body.contains("is quiet."));

    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.process(10, 1, 10, "s-alpha");
    city.process(12, 10, 12, "s-alpha");
    city.run().quiet();
    city.minute += 210;
    city.run().quiet();
    city.minute += 5;
    let run = city.run();
    let line = format!("hand {RIG}.alpha has waited over 4h on a command it started.");
    assert!(run.letter().body.contains(&line), "{}", run.letter().body);
}

#[test]
fn a_hand_with_no_running_session_is_gone() {
    let mut city = City::new();
    for name in ["stopped", "missing", "starting"] {
        city.hand(name, "alone", 30);
    }
    city.row("stopped")["state"] = json!("drained");
    city.row("starting")["state"] = json!("start-pending");
    city.sessions.retain(|row| row["id"] != "s-missing");
    let run = city.run();
    success(&run.output);
    let body = &run.letter().body;
    assert!(body.contains(&format!("{RIG}.stopped has no running session.")));
    assert!(body.contains(&format!("{RIG}.missing has no running session.")));
    assert!(!body.contains("starting"), "{body}");
}

#[test]
fn a_hand_with_no_session_whose_bead_waits_on_the_store_is_not_gone() {
    let mut city = City::new();
    for name in ["blocked", "dep", "deferred", "gone"] {
        city.hand(name, "alone", 30);
    }
    city.sessions.clear();
    for bead in &mut city.beads {
        match bead["id"].as_str() {
            Some("wm-blocked") => bead["status"] = json!("blocked"),
            Some("wm-dep") => {
                bead["dependencies"] = json!([{"type":"blocks", "depends_on_id":"wm-blocker"}]);
            }
            Some("wm-deferred") => {
                bead["status"] = json!("deferred");
                bead["defer_until"] = json!(at(420));
            }
            _ => {}
        }
    }
    city.beads
        .push(json!({"id":"wm-blocker", "status":"open", "updated_at":at(360)}));
    let run = city.run();
    success(&run.output);
    let body = &run.letter().body;
    assert!(
        body.contains(&format!("{RIG}.gone has no running session.")),
        "{body}"
    );
    for waiting in ["blocked", "dep", "deferred"] {
        assert!(!body.contains(waiting), "{waiting} should wait: {body}");
    }

    // Once the blocker closes, the hand with no session is gone.
    city.beads.pop();
    let run = city.again();
    success(&run.output);
    let body = &run.letter().body;
    assert!(
        body.contains(&format!("{RIG}.dep has no running session.")),
        "{body}"
    );
    for other in ["blocked", "deferred", "gone"] {
        assert!(!body.contains(other), "{other} should not be told: {body}");
    }
}

#[test]
fn a_hand_whose_bead_is_deferred_holds_it() {
    let mut city = City::new();
    for name in ["charged", "unreadable", "bare"] {
        city.hand(name, "alone", 30);
        city.row(name)["template"] = json!("weforge-method/weforge-method.hand");
    }
    for bead in &mut city.beads {
        bead["status"] = json!("deferred");
        bead["defer_until"] = json!(at(420));
    }
    city.comments[1].1 = json!([{"id":"c-1", "created_at":at(60), "text":"Charge for someone"}]);
    city.beads.pop();
    city.comments.pop();
    for name in ["charged", "unreadable", "bare"] {
        let alias = format!("{RIG}.{name}");
        let closed = [
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--status",
            "closed",
            "--assignee",
            &alias,
            "--limit",
            "1",
        ];
        city.answer_instead(&closed, json!({"stdout": "[]"}));
    }
    let run = city.run();
    success(&run.output);
    let body = &run.letter().body;
    assert!(!body.contains("charged"), "{body}");
    for name in ["unreadable", "bare"] {
        let line = format!("{RIG}.{name} has no charge's record the sweep can read.");
        assert!(body.contains(&line), "{body}");
    }
}

#[test]
fn a_suspended_hand_is_woken_once_all_it_waits_for_is_met() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.row("alpha")["state"] = json!("suspended");
    city.beads[0]["metadata"]["weforge.wait.for"] = json!("wm-on:closed");
    city.beads[0]["due_at"] = json!(at(365));
    city.beads
        .push(json!({"id":"wm-on", "status":"open", "updated_at":at(360)}));
    city.run().quiet();
    city.beads.pop();
    city.beads[0]["due_at"] = json!(at(365));
    city.minute += 5;
    let run = city.run();
    let body = &run.letter().body;
    assert!(body.contains("can be woken: its wait is over."), "{body}");
    assert!(body.contains("session wake <alias>."), "{body}");
    city.again().quiet();
}

#[test]
fn a_hand_started_without_a_readable_charge_is_told_as_a_fault_of_the_charging() {
    let mut city = City::new();
    city.hand("alpha", "alone", 0);
    city.comments[0].1 = json!([{"id":"c-1", "created_at":at(60), "text":"Charge for someone"}]);
    city.hand("bare", "alone", 0);
    city.beads.pop();
    city.comments.pop();
    city.row("bare")["template"] = json!("weforge-method/weforge-method.hand");
    let closed = [
        "bd",
        "list",
        "--json",
        "-n",
        "0",
        "--status",
        "closed",
        "--assignee",
        "weforge-method.bare",
        "--limit",
        "1",
    ];
    // The bead it closed before this session began charged no such session.
    city.answer_instead(
        &closed,
        json!({"stdout": json!([{"closed_at":at(30)}]).to_string()}),
    );
    let run = city.run();
    success(&run.output);
    let body = &run.letter().body;
    for name in ["alpha", "bare"] {
        let line = format!("{RIG}.{name} has no charge's record the sweep can read.");
        assert!(body.contains(&line), "{body}");
    }
}

#[test]
fn a_session_that_does_not_come_back_is_told_once_and_by_no_later_case() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.records = vec![
        json!({"id":"s-alpha", "metadata":{"alias":format!("{RIG}.alpha"),
        "sleep_reason":"quarantine", "quarantined_until":at(500)}}),
    ];
    let run = city.run();
    success(&run.output);
    assert_eq!(
        run.letter().subject,
        format!("wake: session {RIG}.alpha is in quarantine after repeated deaths")
    );
    city.again().quiet();
}

/// A start-failure record gives a session's name alone, and Gas City names a pool
/// session with no alias after its template and a bead.
#[test]
fn a_failing_start_is_told_by_the_alias_of_its_record_and_never_by_its_name() {
    let name = "superpowers__implementer-wf-wisp-abc";
    for (alias, who) in [
        (
            None,
            "a session of superpowers.implementer with no alias on record",
        ),
        (Some("rig/hand.alpha"), "session rig/hand.alpha"),
    ] {
        let mut city = City::new();
        city.records = vec![json!({"id":"wf-wisp-abc", "metadata":{"session_name":name,
            "alias":alias, "template":"superpowers.implementer"}})];
        let episodes = json!([{"metadata":{"startup_health_session_name":name,
            "startup_health_consecutive":"3"}}]);
        city.answer_instead(
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--type",
                "startup-health-episode",
                "--status",
                "open",
            ],
            json!({"stdout":episodes.to_string()}),
        );
        let run = city.run();
        success(&run.output);
        let letter = run.letter();
        assert_eq!(
            letter.subject,
            format!("wake: {who} keeps failing to start")
        );
        assert!(!letter.body.contains("wisp"), "{}", letter.body);
    }
}

/// Gives `city` the one session record `record` and a start-failure count of
/// three for the session `name`.
fn failing_to_start(city: &mut City, name: &str, record: Value) {
    city.records = vec![record];
    let episodes = json!([{"metadata":{"startup_health_session_name":name,
        "startup_health_consecutive":"3"}}]);
    city.answer_instead(
        &[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "startup-health-episode",
            "--status",
            "open",
        ],
        json!({"stdout":episodes.to_string()}),
    );
}

#[test]
fn a_hand_told_of_as_failing_to_start_is_told_of_by_no_later_case() {
    let (alias, name) = (format!("{RIG}.alpha"), "s-wf-wisp-abc");
    // With no session and a charge it reads, with none, waiting on its owner,
    // and listed under a rig while its bead was assigned before the prefix.
    for (bead, listed) in [
        ("charged", alias.clone()),
        ("uncharged", alias.clone()),
        ("owner", alias.clone()),
        ("charged", format!("rig/{alias}")),
    ] {
        let mut city = City::new();
        city.hand("alpha", "alone", 30);
        city.sessions.clear();
        match bead {
            "uncharged" => city.comments[0].1 = json!([]),
            "owner" => city.beads[0]["metadata"]["weforge.wait.on"] = json!("owner"),
            _ => {}
        }
        failing_to_start(
            &mut city,
            name,
            json!({"id":"wf-wisp-abc", "metadata":{"session_name":name,
                "alias":listed, "template":"weforge-method/weforge-method.hand"}}),
        );
        let run = city.run();
        success(&run.output);
        assert_eq!(
            run.letter().subject,
            format!("wake: session {listed} keeps failing to start"),
            "{bead}: {}",
            run.letter().body
        );
    }
}

#[test]
fn a_pool_worker_told_of_as_failing_to_start_is_told_of_by_no_later_case() {
    // It holds work it does not run, its lease run out, and has left its mail,
    // which names it by its ID where the listing gives no other name.
    let name = "s-wf-wisp-abc";
    let mut city = City::new();
    city.sessions.push(
        json!({"id":"wf-wisp-abc", "template":"weforge-method/claude",
            "closed":false, "state":"failed-create", "created_at":at(60)}),
    );
    city.beads.push(
        json!({"id":"wm-work", "status":"in_progress", "assignee":"wf-wisp-abc",
            "updated_at":at(60), "lease_expires_at":at(30), "metadata":{}}),
    );
    city.mail.push(
        json!({"id":"m-1", "assignee":"wf-wisp-abc", "created_at":at(60),
            "status":"open", "metadata":{}}),
    );
    failing_to_start(
        &mut city,
        name,
        json!({"id":"wf-wisp-abc", "metadata":{"session_name":name,
            "template":"weforge-method/claude"}}),
    );
    let run = city.run();
    success(&run.output);
    assert_eq!(
        run.letter().subject,
        "wake: a session of weforge-method/claude with no alias on record keeps failing to start",
        "{}",
        run.letter().body
    );
    // The stranded case waits for a second run.
    city.minute += 5;
    let run = city.run();
    success(&run.output);
    run.quiet();
}

/// Gas City names a session with no alias after a bead, and mail is public.
#[test]
fn a_session_with_no_alias_is_told_without_the_name_gas_city_made_for_it() {
    let mut city = City::new();
    city.records = vec![
        json!({"id":"wf-wisp-abc", "metadata":{"session_name":"s-wf-wisp-abc",
        "template":"weforge-method/claude", "sleep_reason":"rate_limit"}}),
    ];
    let run = city.run();
    success(&run.output);
    let letter = run.letter();
    assert_eq!(
        letter.subject,
        "wake: a session of weforge-method/claude with no alias on record is held for a rate limit"
    );
    assert!(letter.body.starts_with("A session of"), "{}", letter.body);
    assert!(!letter.body.contains("wisp"), "{}", letter.body);
}

// Prompts.

#[test]
fn a_prompt_goes_to_whoever_answers_it_without_its_words() {
    let mut city = City::new();
    city.hand("alone", "alone", 30);
    city.hand("person", "with a person", 30);
    city.session("liaison", 359);
    city.t.supervisor.pending(
        "city",
        &[("s-alone", "req-1"), ("s-person", "req-2")],
        PROMPT_MARKER,
    );
    let run = city.run();
    success(&run.output);
    let mut told: Vec<(&str, &str)> = run
        .letters
        .iter()
        .map(|letter| (letter.to.as_str(), letter.subject.as_str()))
        .collect();
    told.sort_unstable();
    // The hand that waits on a prompt is not quiet as well.
    let subject = |name: &str| format!("wake: a prompt waits in {RIG}.{name}");
    assert_eq!(
        told,
        [
            ("liaison", &*subject("person")),
            ("mayor", &*subject("alone"))
        ]
    );
    let sent = city.t.calls().concat().join(" ");
    assert!(!sent.contains(PROMPT_MARKER), "{sent}");
    city.again().quiet();
}

// Pool work, parks, dated checks, items and checks.

#[test]
fn pool_work_nobody_attends_is_told_at_the_second_run_that_finds_it() {
    let mut city = City::new();
    city.sessions = vec![
        json!({"id":"wm-sess", "alias":"pool-worker", "closed":false,
        "state":"drained"}),
    ];
    let held = |id: &str, on: &str, lease: u64| {
        json!({"id":id, "status":"in_progress", "assignee":on, "lease_expires_at":at(lease),
            "updated_at":at(360), "metadata":{"gc.root_bead_id":"wm-root"}})
    };
    city.beads = vec![
        held("wm-held", "wm-sess", 300),
        held("wm-orphan", "wm-gone", 300),
        held("wm-leased", "wm-gone", 500),
    ];
    city.run().quiet();
    let run = city.again();
    success(&run.output);
    let body = &run.letter().body;
    assert!(
        body.contains("Pool worker pool-worker holds work, does not run"),
        "{body}"
    );
    assert_eq!(body.matches("a step is stalled").count(), 1, "{body}");
    city.again().quiet();
}

#[test]
fn a_blocked_step_is_told_unless_its_lane_s_mail_is_open() {
    for lane in [
        None,
        Some("weforge.parked:wm-step:1"),
        Some("weforge.publish.parked:wm-root:none"),
        Some("weforge.build.drain_failed:wm-root"),
    ] {
        let mut city = City::new();
        city.beads = vec![
            json!({"id":"wm-step", "status":"blocked", "updated_at":at(360),
            "metadata":{"gc.root_bead_id":"wm-root", "weforge.park.count":1}}),
        ];
        city.answer_instead(
            &["bd", "--rig", RIG, "show", "wm-root", "--json"],
            json!({"stdout": json!([{"id":"wm-root", "metadata":{
                "gc.kind":"workflow", "weforge.publish.slug":"loop-in-city"}}])
            .to_string()}),
        );
        city.mail = lane
            .map(|key| {
                json!({"id":"m-1", "assignee":"mayor", "labels":["read"],
                    "created_at":at(360), "metadata":{"mail.dedup_key":key}})
            })
            .into_iter()
            .collect();
        let run = city.run();
        success(&run.output);
        match lane {
            Some(_) => run.quiet(),
            None => assert_eq!(
                run.letter().subject,
                format!("loop-in-city: a step is blocked in {RIG}")
            ),
        }
    }
}

#[test]
fn a_dated_check_comes_due_at_its_date_and_again_at_a_new_one() {
    let mut city = City::new();
    city.beads = vec![dated("wm-check", &at(362))];
    city.run().quiet();
    assert!(
        city.again()
            .letter()
            .subject
            .ends_with("a dated check came due")
    );
    city.again().quiet();
    city.beads[0]["due_at"] = json!(at(372));
    city.again().letter();
    // A date the sweep cannot read is a skip, once the others are told.
    city.beads.push(dated("wm-bad", "tomorrow"));
    city.beads.push(dated("wm-late", &at(300)));
    let run = city.again();
    success(&run.output);
    run.letter();
    assert!(
        run.stdout().contains("skipped: dated: 1 dated bead(s)"),
        "{}",
        run.stdout()
    );
}

#[test]
fn a_proposal_in_progress_that_came_due_is_told_by_its_slug_and_a_check_is_not() {
    let mut city = City::new();
    let mut proposal = dated("wf-proposal", &at(300));
    proposal["status"] = json!("in_progress");
    proposal["labels"] = json!(["escalation", "a-slug"]);
    let mut check = dated("wf-check", &at(300));
    check["status"] = json!("in_progress");
    check["title"] = json!("read the other meter");
    // Both are held, as a bead in progress is.
    for bead in [&mut proposal, &mut check] {
        bead["assignee"] = json!("mayor");
    }
    city.hq = vec![proposal, check];
    let run = city.run();
    success(&run.output);
    let letter = run.letter();
    assert_eq!(letter.subject, "a-slug: a proposal came due");
    assert!(
        !letter.body.contains("read the other meter"),
        "{}",
        letter.body
    );
    city.again().quiet();
}

#[test]
fn a_proposal_comes_due_at_its_date_once_whatever_its_status_and_again_at_a_new_one() {
    let mut city = City::new();
    let mut proposal = dated("wf-proposal", &at(365));
    proposal["labels"] = json!(["escalation", "a-slug"]);
    city.hq = vec![proposal];
    city.run().quiet();
    let run = city.again();
    let letter = run.letter();
    assert_eq!(letter.subject, "a-slug: a proposal came due");
    assert!(
        letter.body.contains("Close it as lapsed"),
        "{}",
        letter.body
    );
    city.hq[0]["status"] = json!("in_progress");
    city.hq[0]["assignee"] = json!("mayor");
    city.again().quiet();
    city.hq[0]["due_at"] = json!(at(375));
    assert_eq!(city.again().letter().subject, "a-slug: a proposal came due");
}

/// The liaison's store holds one item that came due at `due`.
fn an_item(city: &mut City, due: &str) {
    fs::create_dir_all(city.t.city.join(".gc/weforge-liaison/.beads")).unwrap();
    city.t.h.link("bd");
    let item = json!({"id":"lia-observe", "title":"read the instrument", "status":"open",
        "due_at":due, "labels":["to:liaison"], "priority":2, "created_at":at(60)});
    city.answers();
    let args = [
        "list",
        "--json",
        "-n",
        "0",
        "--status",
        "open,in_progress,blocked",
    ];
    city.t.answers.insert(
        json!(["bd", args]).to_string(),
        json!([{"stdout": json!([item]).to_string()}]),
    );
}

#[test]
fn a_due_item_is_told_to_the_liaison_or_to_the_mayor_where_none_runs() {
    for runs in [true, false] {
        let mut city = City::new();
        if runs {
            city.session("liaison", 359);
        }
        an_item(&mut city, &at(300));
        let run = city.run_order("sweep");
        success(&run.output);
        assert_eq!(run.letters.len(), 1, "{}", run.stdout());
        assert_eq!(run.letters[0].to, if runs { "liaison" } else { "mayor" });
        assert!(
            !run.letters[0].body.contains("private"),
            "{:?}",
            run.letters
        );
    }
}

const KEY: &str = "synthetic-checks-key-7d1a";

/// Healthchecks answers that `machine` is `status`, or `answer` in its place.
fn checks(city: &mut City, answer: Value) {
    if city.env.is_empty() {
        city.t.h.link("curl");
        let key = city.t.h.root.path().join("checks-key");
        fs::write(&key, format!("{KEY}\n")).unwrap();
        city.env
            .push(("WEFORGE_WAKE_CHECKS_KEY", key.display().to_string()));
    }
    city.answers();
    let args = [
        "--silent",
        "--show-error",
        "--fail",
        "--max-time",
        "30",
        "--config",
        "-",
        "https://healthchecks.io/api/v3/checks/",
    ];
    city.t
        .answers
        .insert(json!(["curl", args]).to_string(), json!([answer]));
}

fn machine(status: &str) -> Value {
    json!({"stdout": json!({"checks":[
        {"name":"machine", "status":status},
        {"name":"city-healthy", "status":"down"},
        {"name":"mayor-escalation", "status":"down"}]})
    .to_string()})
}

#[test]
fn a_check_down_is_told_once_until_it_is_read_up() {
    let mut city = City::new();
    let mut read = |answer: Value| {
        checks(&mut city, answer);
        let run = city.run_order("sweep");
        city.minute += 5;
        assert!(!city.t.calls().concat().join(" ").contains(KEY));
        run
    };
    assert_eq!(
        read(machine("down")).letter().subject,
        "wake: a check is down: machine"
    );
    read(machine("down")).quiet();
    // A read that fails says nothing of the check, up or down.
    let failed = read(json!({"code":22, "stderr":KEY}));
    failed.quiet();
    assert!(
        failed.stdout().contains("skipped: check: "),
        "{}",
        failed.stdout()
    );
    assert!(!failed.stdout().contains(KEY), "{}", failed.stdout());
    read(machine("down")).quiet();
    read(machine("up")).quiet();
    read(machine("down")).letter();
}

/// A credit pool whose newest reading, at `read_at`, says `basis`, beside the
/// table that names it.
fn credit(city: &City, basis: &str, read_at: u64) {
    let table = r#"dir = "capacity"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[policy]
speed = "standard"
second = "none"

[providers.claude]
reader = "claude-oauth-usage"

[providers.gemini-api]
reader = "credit-ledger"
socket = "/nonexistent/gate.sock"
label = "Gemini API"

[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
"#;
    fs::write(city.t.city.join("capacity.toml"), table).unwrap();
    fs::create_dir_all(city.t.city.join("capacity")).unwrap();
    let reading = json!({"at":at(read_at), "provider":"gemini-api", "meter":"gemini-api",
        "remaining_micros":0u64, "burn_24h_micros":1_200_000u64,
        "basis":basis, "gauge_at":at(read_at)});
    fs::write(
        city.t.city.join("capacity/readings.jsonl"),
        format!("{reading}\n"),
    )
    .unwrap();
}

#[test]
fn a_latched_credit_pool_is_told_once_for_each_turning_on() {
    let latched = "wake: Gemini API is exhausted (http 402)";
    let mut city = City::new();
    credit(&city, "exhausted-402", 360);
    assert_eq!(city.run().letter().subject, latched);
    city.again().quiet();
    // An old reading neither shows the latch nor lifts it.
    city.minute = 700;
    city.run().quiet();
    credit(&city, "exhausted-402", 700);
    city.again().quiet();
    credit(&city, "anchored", 710);
    city.again().quiet();
    credit(&city, "exhausted-402", 715);
    assert_eq!(city.again().letter().subject, latched);
}

// The run's own health.

#[test]
fn a_case_skipped_three_runs_in_a_row_is_told_and_a_core_one_leaves_no_complete_run() {
    let mut city = City::new();
    city.answer_instead(
        &[
            "bd",
            "list",
            "--json",
            "-n",
            "0",
            "--type",
            "startup-health-episode",
            "--status",
            "open",
        ],
        json!({"code":1, "stderr":"a warning\ngc bd: the store is away\n"}),
    );
    let run = city.run();
    success(&run.output);
    assert!(
        run.stdout()
            .contains("skipped: session: gc exited 1: gc bd: the store is away"),
        "{}",
        run.stdout()
    );
    assert_eq!(city.state()["last_complete"], Value::Null);
    city.again().quiet();
    let run = city.again();
    assert_eq!(
        run.letter().subject,
        "wake: the session case is not being watched"
    );
    city.again().quiet();
    city.instead.clear();
    city.again().quiet();
    assert_eq!(city.state()["last_complete"], at(city.minute));
}

#[test]
fn a_shared_read_that_fails_skips_the_cases_that_need_it_and_no_other() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.beads.push(dated("wm-check", &at(300)));
    city.answer_instead(
        &["session", "list", "--json"],
        json!({"code":1, "stderr":"gc session: no\n"}),
    );
    let outcome = city.t.h.root.path().join("outcome.json");
    city.env
        .push(("GC_ORDER_OUTCOME_FILE", outcome.display().to_string()));
    let run = city.run();
    success(&run.output);
    assert!(run.letter().subject.ends_with("a dated check came due"));
    let declared: Value = serde_json::from_slice(&fs::read(outcome).unwrap()).unwrap();
    assert_eq!(declared["outcome"], "partial", "{declared}");
    let skipped = declared["scopes"].to_string();
    for case in ["hand", "turn", "lost"] {
        assert!(skipped.contains(case), "{skipped}");
    }
}

#[test]
fn the_quiet_limit_is_the_order_s_or_the_city_s_setting() {
    let mut city = City::new();
    city.hand("alpha", "alone", 10);
    city.run().quiet();
    fs::write(city.t.city.join("weforge.toml"), "[wake]\nquiet = \"8m\"\n").unwrap();
    city.run().letter();
    city.env.push(("WEFORGE_WAKE_QUIET", "20m".into()));
    city.run().quiet();
    city.env = vec![("WEFORGE_WAKE_QUIET", "soon".into())];
    let run = city.run();
    assert_eq!(run.code(), Some(1));
    let said = String::from_utf8_lossy(&run.output.stderr).into_owned();
    assert!(said.contains("must be <n>m or <n>s"), "{said}");
}

// What is lost.

/// Unread mail to `to`, made at `minute`.
fn mail(id: &str, to: &str, minute: u64) -> Value {
    json!({"id":id, "assignee":to, "status":"open", "issue_type":"message", "labels":[],
        "created_at":at(minute), "metadata":{"from":"mayor"}})
}

#[test]
fn a_hand_that_leaves_its_mail_is_told_and_a_person_s_keeps_it() {
    let mut city = City::new();
    city.hand("alpha", "alone", 3);
    city.hand("person", "with a person", 3);
    city.mail = vec![
        mail("wf-mail-1", &format!("{RIG}.alpha"), 330),
        mail("wf-mail-2", &format!("{RIG}.person"), 330),
    ];
    city.records = city
        .sessions
        .iter()
        .map(|row| json!({"id":row["id"], "metadata":{"alias":row["alias"]}}))
        .collect();
    let run = city.run();
    success(&run.output);
    let letter = run.letter();
    assert_eq!(
        letter.subject,
        "alpha: a session in the city has left its mail"
    );
    assert!(
        letter.body.contains(&format!("{RIG}.alpha holds work")),
        "{}",
        letter.body
    );
    assert!(!letter.body.contains("wf-mail"), "{}", letter.body);
    city.again().quiet();
}

#[test]
fn a_hand_told_of_as_quiet_is_not_told_again_for_its_mail() {
    let mut city = City::new();
    city.hand("alpha", "alone", 30);
    city.mail = vec![mail("wf-mail-1", &format!("{RIG}.alpha"), 300)];
    city.records = vec![json!({"id":"s-alpha", "metadata":{"alias":format!("{RIG}.alpha")}})];
    let run = city.run();
    success(&run.output);
    assert_eq!(run.letter().subject, "alpha: a hand is quiet");
}

// The turn a standing session is owed.

/// The Mayor, idle, with a mail from another that it has not read.
fn owed(city: &mut City, name: &str) {
    city.session(name, 340);
    city.mail = vec![mail("wf-mail-1", name, 355)];
    city.mail[0]["metadata"]["from"] = json!("human");
    city.records = vec![json!({"id":format!("s-{name}"), "metadata":{"alias":name}})];
}

fn restarts(city: &City) -> usize {
    city.t
        .calls()
        .iter()
        .filter(|call| call[..2] == ["session", "reset"])
        .count()
}

/// A run in which the Mayor's nudge and reset are answered.
fn owed_run(city: &mut City) -> Run {
    city.answers();
    for _ in 0..3 {
        city.t.answer(
            &[
                "session",
                "nudge",
                "mayor",
                "You have 1 unread mail. Read it with gc mail inbox.",
            ],
            json!({}),
        );
    }
    city.t.answer(&["session", "reset", "mayor"], json!({}));
    city.run_order("sweep")
}

#[test]
fn an_owed_turn_is_nudged_once_and_the_mayor_reset_once_at_fifteen_minutes() {
    let mut city = City::new();
    owed(&mut city, "mayor");
    success(&owed_run(&mut city).output);
    assert_eq!(city.t.nudges().len(), 1);
    assert_eq!(restarts(&city), 0);
    city.minute = 370;
    success(&owed_run(&mut city).output);
    assert_eq!(restarts(&city), 1);
    city.minute = 375;
    success(&owed_run(&mut city).output);
    assert_eq!(restarts(&city), 1);
    assert_eq!(city.t.nudges().len(), 1);
}

#[test]
fn the_mayor_is_not_reset_while_attached_or_at_a_prompt_or_the_prompts_unread() {
    for held in ["attached", "prompt", "unread", "partial"] {
        let mut city = City::new();
        owed(&mut city, "mayor");
        owed_run(&mut city);
        match held {
            "attached" => city.sessions[0]["attached"] = json!(true),
            "prompt" => city
                .t
                .supervisor
                .pending("city", &[("s-mayor", "req-1")], PROMPT_MARKER),
            "partial" => city
                .t
                .supervisor
                .pending_body("city", r#"{"items":[],"partial":true}"#),
            _ => city
                .t
                .supervisor
                .endpoint
                .serve_body("/v0/city/city/pending", "not the list"),
        }
        city.session("liaison", 359);
        city.minute = 370;
        owed_run(&mut city);
        assert_eq!(restarts(&city), 0, "{held}");
    }
}

/// `name` owed a turn in a session with a terminal attached, on a `tmux` that
/// logs each call and then runs `script`, a shell `case` over the subcommand.
fn attached(city: &mut City, name: &str, script: &str) {
    owed(city, name);
    city.sessions[0]["attached"] = json!(true);
    city.sessions[0]["session_name"] = json!("pane");
    let log = city.t.h.root.path().join("tmux.log");
    support::stand_in(
        &city.t.h.bin.join("tmux"),
        &format!(
            "echo \"$*\" >> '{}'\ncase \"$3\" in\n{script}\nesac\n",
            log.display()
        ),
    );
}

/// The calls the city's `tmux` had.
fn tmux_calls(city: &City) -> String {
    fs::read_to_string(city.t.h.root.path().join("tmux.log")).unwrap_or_default()
}

/// A `tmux` that lists a client for each input, so many seconds before the run
/// in which fifteen minutes are owed.
fn inputs(ago: &[i64]) -> String {
    let now = i64::try_from(MIDNIGHT + 370 * 60).unwrap();
    let times: Vec<String> = ago.iter().map(|ago| (now - ago).to_string()).collect();
    format!(
        "has-session) ;;\nlist-clients) printf '%s\\n' {} ;;",
        times.join(" ")
    )
}

/// The run that nudges, and the run fifteen minutes into the owed turn.
fn owed_fifteen_minutes(city: &mut City) -> Run {
    success(&owed_run(city).output);
    assert_eq!(tmux_calls(city), "");
    city.minute = 370;
    let run = owed_run(city);
    success(&run.output);
    assert!(!run.stdout().contains("skipped"), "{}", run.stdout());
    run
}

#[test]
fn an_attached_mayor_left_alone_for_over_fifteen_minutes_is_reset_once() {
    for ago in [&[901][..], &[5000, 4000]] {
        let mut city = City::new();
        attached(&mut city, "mayor", &inputs(ago));
        owed_fifteen_minutes(&mut city);
        assert_eq!(restarts(&city), 1, "{ago:?}");
        assert_eq!(
            tmux_calls(&city),
            "-L city has-session -t =pane\n\
             -L city list-clients -t =pane -F #{client_activity}\n"
        );
        city.minute = 375;
        success(&owed_run(&mut city).output);
        assert_eq!(restarts(&city), 1, "{ago:?}");
    }
}

#[test]
fn an_attached_mayor_is_not_reset_without_proof_that_it_was_left_alone() {
    let held = [
        ("recent input", inputs(&[60])),
        ("input exactly fifteen minutes ago", inputs(&[900])),
        ("one client of two in use", inputs(&[5000, 10])),
        ("a time to come", inputs(&[-60])),
        ("no client", "has-session) ;;\nlist-clients) ;;".into()),
        (
            "an empty time",
            "has-session) ;;\nlist-clients) echo ;;".into(),
        ),
        (
            "a time that is none",
            "has-session) ;;\nlist-clients) printf '1\\nsoon\\n' ;;".into(),
        ),
        (
            "no session on the server",
            "has-session) exit 1 ;;\nlist-clients) echo 1 ;;".into(),
        ),
        (
            "clients unread",
            "has-session) ;;\nlist-clients) echo 1; exit 1 ;;".into(),
        ),
    ];
    for (case, script) in held {
        let mut city = City::new();
        attached(&mut city, "mayor", &script);
        owed_fifteen_minutes(&mut city);
        assert!(!tmux_calls(&city).is_empty(), "{case}");
        assert_eq!(restarts(&city), 0, "{case}");
    }
}

#[test]
fn tmux_is_not_asked_of_a_mayor_at_a_prompt_nor_of_a_liaison() {
    let mut city = City::new();
    attached(&mut city, "mayor", &inputs(&[5000]));
    city.t
        .supervisor
        .pending("city", &[("s-mayor", "req-1")], PROMPT_MARKER);
    owed_fifteen_minutes(&mut city);
    assert_eq!(tmux_calls(&city), "");
    assert_eq!(restarts(&city), 0);

    let mut city = City::new();
    attached(&mut city, "liaison", &inputs(&[5000]));
    for _ in 0..2 {
        city.answers();
        city.t.answer(
            &[
                "session",
                "nudge",
                "liaison",
                "You have 1 unread mail. Read it with gc mail inbox.",
            ],
            json!({}),
        );
        success(&city.run_order("sweep").output);
        city.minute = 370;
    }
    assert_eq!(tmux_calls(&city), "");
    assert_eq!(restarts(&city), 0);
}

#[test]
fn a_liaison_that_owes_a_turn_is_told_to_the_mayor_and_never_reset() {
    let mut city = City::new();
    owed(&mut city, "liaison");
    let words = "You have 1 unread mail. Read it with gc mail inbox.";
    let nudge = ["session", "nudge", "liaison", words];
    city.answer_instead(&nudge, json!({}));
    city.run().quiet();
    city.minute = 370;
    let run = city.run();
    success(&run.output);
    assert_eq!(
        run.letter().subject,
        "wake: the liaison has not taken its turn"
    );
    assert_eq!(restarts(&city), 0);
}

// The doctor.

const DOCTOR: &str = "controller,supervisor-http-api,agent-sessions,zombie-sessions,\
    orphan-sessions,startup-health-episodes,order-firing-current,beads-store,events-log-size,\
    route-recovery-quarantine,nudge-unconfirmed";

/// A run of the doctor order in which `failing` fail and `missing` are left out.
fn doctor(city: &mut City, failing: &[&str], missing: &[&str]) -> Run {
    let results: Vec<Value> = DOCTOR
        .split(',')
        .filter(|name| !missing.contains(name))
        .map(|name| {
            let status = if failing.contains(&name) {
                "error"
            } else {
                "ok"
            };
            json!({"name":name, "status":status})
        })
        .collect();
    city.answers();
    let code = i32::from(!failing.is_empty());
    city.t.answer(
        &["doctor", "--check", DOCTOR, "--json"],
        json!({"code":code, "stdout": json!({"results":results}).to_string()}),
    );
    let run = city.run_order("doctor");
    city.minute += 30;
    run
}

#[test]
fn a_failing_check_of_the_doctor_is_told_once_until_it_passes() {
    let mut city = City::new();
    doctor(&mut city, &[], &[]).quiet();
    let run = doctor(&mut city, &["beads-store", "zombie-sessions"], &[]);
    success(&run.output);
    let body = &run.letter().body;
    for name in ["beads-store", "zombie-sessions"] {
        assert!(
            body.contains(&format!("Read gc doctor --check {name}.")),
            "{body}"
        );
    }
    doctor(&mut city, &["beads-store"], &[]).quiet();
    // A check the doctor leaves out stays as it was, and the run fails once the
    // others are told.
    let run = doctor(&mut city, &["controller"], &["beads-store"]);
    assert_eq!(run.code(), Some(1));
    assert_eq!(
        run.letter().subject,
        "wake: the doctor's check controller fails"
    );
    doctor(&mut city, &["controller", "beads-store"], &[]).quiet();
    doctor(&mut city, &[], &[]).quiet();
    doctor(&mut city, &["beads-store"], &[]).letter();
}

#[test]
fn a_reader_of_builds_that_stands_is_told_by_the_doctor() {
    let mut city = City::new();
    let cursor = json!({"last_seq":10, "last_at":at(340)});
    fs::write(city.t.state.join("wake-closed.json"), cursor.to_string()).unwrap();
    city.minute = 350;
    doctor(&mut city, &[], &[]).quiet();
    city.answers();
    city.minute = 360;
    city.answer_instead(&["events", "--seq"], json!({"stdout":"12\n"}));
    let run = doctor(&mut city, &[], &[]);
    success(&run.output);
    assert_eq!(
        run.letter().subject,
        "wake: the doctor's check wake-closed-cursor fails"
    );
    assert!(
        run.letter().body.contains("holds 2 events"),
        "{}",
        run.letter().body
    );
}

/// A table one release behind its model list: `claude-sonnet-5-5`, while the
/// list also holds a later `claude-sonnet-5-6`. The other list is level.
fn a_release_behind(city: &mut City) {
    let root = city.t.h.root.path().to_owned();
    let (home, codex) = (root.join("home"), root.join("codex"));
    fs::create_dir_all(home.join(".claude")).unwrap();
    fs::create_dir(&codex).unwrap();
    fs::write(
        home.join(".claude/.credentials.json"),
        json!({"claudeAiOauth": {"accessToken": "made-up-for-tests"}}).to_string(),
    )
    .unwrap();
    fs::write(
        codex.join("models_cache.json"),
        json!({"fetched_at": at(0), "models": [{"slug": "gpt-6.1-sol", "visibility": "list"}]})
            .to_string(),
    )
    .unwrap();
    fs::write(
        city.t.city.join("capacity.toml"),
        r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2
[policy]
speed = "standard"
second = "none"
[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
[classes.heavyweight]
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "high" }
"#,
    )
    .unwrap();
    city.t.h.link("curl");
    city.env = vec![
        ("HOME", home.display().to_string()),
        ("CODEX_HOME", codex.display().to_string()),
        ("WEFORGE_CAPACITY_CLAUDE_URL", "http://capacity.test".into()),
    ];
    city.listed = Some(json!({"data": [
        {"id": "claude-sonnet-5-5", "created_at": "2026-10-01T00:00:00Z"},
        {"id": "claude-sonnet-5-6", "created_at": "2026-11-10T00:00:00Z"}
    ]}));
}

#[test]
fn a_newer_release_of_a_line_is_told_by_the_doctor_once() {
    let mut city = City::new();
    a_release_behind(&mut city);
    let apply = format!(
        "gc --city {} weforge-method policy apply",
        city.t.city.display()
    );
    let run = doctor(&mut city, &[], &[]);
    success(&run.output);
    let body = &run.letter().body;
    for words in [
        "claude-sonnet-5-6",
        "claude-sonnet-5-5",
        "capacity.toml",
        &apply,
    ] {
        assert!(body.contains(words), "{words}: {body}");
    }
    let state = fs::read(city.t.state.join("wake-doctor.json")).unwrap();
    let state: Value = serde_json::from_slice(&state).unwrap();
    assert!(
        state["told"].get("doctor:model:claude:sonnet").is_some(),
        "{state}"
    );
    doctor(&mut city, &[], &[]).quiet();
}

/// The keys the doctor's state holds as told.
fn told(city: &City) -> Vec<String> {
    let state = fs::read(city.t.state.join("wake-doctor.json")).unwrap();
    let state: Value = serde_json::from_slice(&state).unwrap();
    state["told"].as_object().unwrap().keys().cloned().collect()
}

#[test]
fn an_uncertain_model_writer_holds_notices_and_an_active_writer_owns_them() {
    let mut city = City::new();
    a_release_behind(&mut city);
    doctor(&mut city, &[], &[]).letter();
    let fragment = city.t.city.join(".gc/weforge-models/in-force.toml");
    fs::create_dir_all(fragment.parent().unwrap()).unwrap();
    fs::write(
        &fragment,
        "# weforge-models refresh writes this file; city.toml includes it.\n",
    )
    .unwrap();
    let config = city.t.city.join("city.toml");
    fs::write(
        &config,
        r#"include = [".gc/weforge-capacity/routes.toml", ".gc/weforge-models/in-force.toml"]"#,
    )
    .unwrap();
    let run = doctor(&mut city, &[], &[]);
    assert_eq!(run.code(), Some(1));
    assert!(run.letters.is_empty(), "{:?}", run.letters);
    assert_eq!(told(&city), ["doctor:model:claude:sonnet"]);

    fs::write(config, r#"include = [".gc/weforge-models/in-force.toml"]"#).unwrap();
    doctor(&mut city, &[], &[]).quiet();
    assert!(told(&city).is_empty());
}

#[test]
fn a_newer_release_is_named_again_after_six_hours_until_the_table_names_it() {
    let mut city = City::new();
    a_release_behind(&mut city);
    doctor(&mut city, &[], &[]).letter();
    city.minute += 6 * 60;
    let run = doctor(&mut city, &[], &[]);
    assert!(run.letter().body.contains("claude-sonnet-5-6"));
    let path = city.t.city.join("capacity.toml");
    let table = fs::read_to_string(&path).unwrap();
    fs::write(
        &path,
        table.replace("claude-sonnet-5-5", "claude-sonnet-5-6"),
    )
    .unwrap();
    city.minute += 6 * 60;
    doctor(&mut city, &[], &[]).quiet();
    assert_eq!(told(&city), [""; 0]);
}

#[test]
fn a_list_or_table_that_cannot_be_read_keeps_what_was_told_and_stops_no_check() {
    let mut city = City::new();
    a_release_behind(&mut city);
    doctor(&mut city, &[], &[]).letter();
    let root = city.t.h.root.path().to_owned();
    // One list cannot be read, while the other now holds a newer release.
    fs::remove_file(root.join("home/.claude/.credentials.json")).unwrap();
    fs::write(
        root.join("codex/models_cache.json"),
        json!({"fetched_at": at(0), "models": [{"slug": "gpt-6.2-sol", "visibility": "list"}]})
            .to_string(),
    )
    .unwrap();
    let run = doctor(&mut city, &["beads-store"], &[]);
    assert_eq!(run.code(), Some(1));
    let body = &run.letter().body;
    assert!(body.contains("gpt-6.2-sol"), "{body}");
    assert!(body.contains("gc doctor --check beads-store"), "{body}");
    let held = [
        "doctor:beads-store",
        "doctor:model:claude:sonnet",
        "doctor:model:codex:sol",
    ];
    assert_eq!(told(&city), held);
    fs::write(city.t.city.join("capacity.toml"), "no table").unwrap();
    let run = doctor(&mut city, &["beads-store", "controller"], &[]);
    assert_eq!(run.code(), Some(1));
    assert!(run.letter().body.contains("gc doctor --check controller"));
    assert_eq!(
        told(&city),
        [&["doctor:beads-store", "doctor:controller"], &held[1..]].concat()
    );
}
