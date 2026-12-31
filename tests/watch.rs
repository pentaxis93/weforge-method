//! The watcher: each thing it tells of is a small city in files, with the
//! letter it must give and one it must not; what it told stays told, and what
//! it could not judge is neither told nor forgotten.

// Shared with the other watchers' tests, which use more of it.
#[allow(dead_code)]
#[path = "support/wake.rs"]
mod city;
mod support;

use std::fs;
use std::io::Write;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::thread;
use std::time::Duration;

use city::*;
use serde_json::{Value, json};
use support::{RealCity, StubEndpoint, stand_in};
use weforge_method::channel::carrier::Healthchecks;
use weforge_method::channel::message::Proposal;
use weforge_method::channel::store::{Bead, Store};
use weforge_method::channel::{
    ACKNOWLEDGED_AT, Context, DELIVERED_BY, PASSED_MAILED_AT, PINGED_AT, REMINDED_AT,
    REPORTED_THROUGH, WAITS, send_with,
};
use weforge_method::clock::Utc;

/// 2026-11-11T00:00:00Z, the day every run starts in.
const MIDNIGHT: u64 = 1_794_355_200;
const RIG: &str = "weforge-method";

fn at(minute: u64) -> String {
    let (day, minute) = (11 + minute / (24 * 60), minute % (24 * 60));
    format!("2026-11-{day}T{:02}:{:02}:00Z", minute / 60, minute % 60)
}

/// What one run gave: the letters it wrote, each with its reader and lines.
struct Run {
    output: Output,
    letters: Vec<(String, Vec<String>)>,
}

impl Run {
    fn stdout(&self) -> String {
        String::from_utf8_lossy(&self.output.stdout).into_owned()
    }

    /// The lines of the letter to `reader`.
    fn to(&self, reader: &str) -> Vec<&str> {
        let letters = self.letters.iter().filter(|(to, _)| to == reader);
        letters
            .flat_map(|(_, lines)| lines.iter().map(String::as_str))
            .collect()
    }

    #[track_caller]
    fn quiet(&self) {
        assert!(self.letters.is_empty(), "{:?}", self.letters);
    }

    /// The Mayor is told one thing, which says each of `words`.
    #[track_caller]
    fn tells(&self, words: &[&str]) {
        let lines = self.to("mayor");
        assert_eq!(lines.len(), 1, "{:?}\n{}", self.letters, self.stdout());
        for word in words {
            assert!(lines[0].contains(word), "{:?} lacks {word:?}", lines[0]);
        }
    }
}

/// A city as one run reads it.
struct City {
    t: WakeTest,
    minute: u64,
    sessions: Vec<Value>,
    records: Vec<Value>,
    hq: Vec<Value>,
    beads: Vec<Value>,
    mail: Vec<Value>,
    episodes: Vec<Value>,
    comments: Vec<(String, Value)>,
    /// Answers that stand for the run's own, by the call of `gc`'s.
    instead: Vec<(Vec<String>, Value)>,
    env: Vec<(&'static str, String)>,
    seq: u64,
    pid: u32,
    /// The case whose failure a test expects a run to print.
    blind: Option<&'static str>,
    /// The city's own store and the check its proposals ring, where a test
    /// keeps proposals.
    proposals: Option<(RealCity, StubEndpoint)>,
}

impl City {
    fn new() -> Self {
        let t = WakeTest::new();
        let gc = t.city.join(".gc");
        fs::create_dir_all(gc.join("runtime/session-reconciler-trace/segments")).unwrap();
        fs::write(gc.join("events.jsonl"), "").unwrap();
        fs::create_dir_all(t.h.root.path().join("claude/sessions")).unwrap();
        // The city's store holds no proposal, open or closed, unless a test
        // gives it one of its own.
        stand_in(&t.h.bin.join("bd"), "echo '[]'\n");
        Self {
            t,
            minute: 360,
            sessions: vec![],
            records: vec![],
            hq: vec![],
            beads: vec![],
            mail: vec![],
            episodes: vec![],
            comments: vec![],
            instead: vec![],
            env: vec![],
            seq: 0,
            pid: 100,
            blind: None,
            proposals: None,
        }
    }

    fn settings(&self, text: &str) {
        fs::write(self.t.city.join("weforge.toml"), text).unwrap();
    }

    /// An event of the city's log, at the time of the next run.
    fn event(&mut self, kind: &str, subject: &str, payload: Value) {
        self.seq += 1;
        let event = json!({"seq":self.seq, "type":kind, "ts":at(self.minute),
            "actor":"gc", "subject":subject, "payload":payload});
        let log = self.t.city.join(".gc/events.jsonl");
        let mut file = fs::OpenOptions::new().append(true).open(log).unwrap();
        writeln!(file, "{event}").unwrap();
    }

    /// The log is replaced by one that starts past what was read, with no
    /// archive of what came between.
    fn lose_events(&mut self) {
        let log = self.t.city.join(".gc/events.jsonl");
        let kept = fs::read(&log).unwrap();
        fs::write(&log, "").unwrap();
        self.seq += 40;
        self.event("bead.updated", "wf-x", json!({}));
        let new = fs::read(&log).unwrap();
        fs::write(&log, kept).unwrap();
        fs::write(log.with_extension("new"), new).unwrap();
        fs::rename(log.with_extension("new"), &log).unwrap();
    }

    fn session(&mut self, alias: &str, state: &str) {
        let template = match alias.contains("weforge-method.") {
            true => format!("{RIG}/weforge-method.hand"),
            false => alias.trim_end_matches("-1").to_owned(),
        };
        // A pool worker has no alias, and its place in the pool for a title.
        let pool = alias.contains('/') && !alias.contains("weforge-method.");
        let named = (!pool).then_some(alias);
        self.sessions.push(
            json!({"id":format!("s-{alias}"), "alias":named, "title":alias,
            "session_name":name(alias), "template":template, "closed":false,
            "state":state, "created_at":at(60), "last_active":at(self.minute)}),
        );
    }

    /// A hand on a bead of the rig, charged to work `works`, with a live
    /// session in `state`.
    fn hand(&mut self, slug: &str, works: &str, state: &str) -> String {
        let alias = format!("{RIG}/weforge-method.{slug}");
        self.session(&alias, state);
        self.beads
            .push(json!({"id":format!("wm-{slug}"), "status":"in_progress",
            "issue_type":"task", "assignee":alias, "comment_count":1, "labels":[slug],
            "updated_at":at(self.minute), "metadata":{}}));
        self.comments.push((
            format!("wm-{slug}"),
            json!([{"id":"c-1", "author":"mayor", "created_at":at(60),
                "text":format!("Charge for {alias}\nWorks: {works}\nCharge: below\nDo it.")}]),
        ));
        alias
    }

    fn bead(&mut self, id: &str) -> &mut Value {
        let beads = self.beads.iter_mut().chain(&mut self.hq);
        beads.into_iter().find(|bead| bead["id"] == id).unwrap()
    }

    /// The state file of `alias`'s process, `status` since `since`; a process
    /// that has ended where `alive` is not.
    fn harness(&mut self, alias: &str, status: &str, since: u64, alive: bool) {
        self.pid += 1;
        let root = self.t.h.root.path();
        let file = json!({"pid":self.pid, "procStart":"7", "status":status,
            "statusUpdatedAt":(MIDNIGHT + since * 60) * 1000, "startedAt":self.pid,
            "tmux":format!("{}:@1.%1", name(alias))});
        fs::write(
            root.join(format!("claude/sessions/{}.json", self.pid)),
            file.to_string(),
        )
        .unwrap();
        if alive {
            let dir = root.join(format!("proc/{}", self.pid));
            fs::create_dir_all(&dir).unwrap();
            let stat = format!("{} (claude) S{} 7 0", self.pid, " 0".repeat(18));
            fs::write(dir.join("stat"), stat).unwrap();
        }
    }

    /// A Codex process of `alias`, with the record it holds open: `source` says
    /// how it was started, or nothing, and each of `turns` is an event and its minute.
    fn codex(&mut self, alias: &str, source: &str, turns: &[(&str, u64)]) {
        self.pid += 1;
        let root = self.t.h.root.path();
        let record = root.join(format!("codex/rollout-{}.jsonl", self.pid));
        fs::create_dir_all(record.parent().unwrap()).unwrap();
        let source = Some(source).filter(|source| !source.is_empty());
        let mut lines = vec![json!({"type":"session_meta", "payload":{"source":source}})];
        lines.extend(turns.iter().map(|(turn, minute)| {
            json!({"timestamp":at(*minute).replace('Z', ".147Z"), "type":"event_msg",
                "payload":{"type":turn}})
        }));
        // What the session read may name a turn's event, and is none.
        lines.push(json!({"type":"response_item", "payload":{"text":"task_started"}}));
        let lines: String = lines.iter().map(|line| format!("{line}\n")).collect();
        fs::write(&record, lines).unwrap();
        let dir = root.join(format!("proc/{}", self.pid));
        fs::create_dir_all(dir.join("fd")).unwrap();
        fs::write(dir.join("comm"), "codex\n").unwrap();
        let env = format!("HOME=/h\0GC_SESSION_NAME={}\0", name(alias));
        fs::write(dir.join("environ"), env).unwrap();
        symlink(record, dir.join("fd/29")).unwrap();
    }

    fn answer_instead(&mut self, args: &[&str], answer: Value) {
        let args = args.iter().map(|arg| (*arg).to_owned()).collect();
        self.instead.push((args, answer));
    }

    fn answers(&mut self) {
        self.t.answers.retain(|key, _| !key.starts_with("[\"gc\""));
        let t = &mut self.t;
        rigs(t);
        // The beads of the city are the store's own, where there is one.
        let hq = match &self.proposals {
            Some((real, _)) => real.bd_as("channel-test", &HELD),
            None => json!(self.hq),
        };
        answer_json(
            t,
            &["session", "list", "--json"],
            json!({"sessions":self.sessions}),
        );
        for (rig, rows) in [(None, hq), (Some(RIG), json!(self.beads))] {
            let mut args = vec!["bd"];
            args.extend(rig.iter().flat_map(|rig| ["--rig", rig]));
            args.extend(["list", "--json", "-n", "0", "--include-ephemeral"]);
            args.extend(["--exclude-type", "session,message", "--status"]);
            args.push("open,in_progress,blocked,deferred");
            answer_json(t, &args, rows);
        }
        let list = ["bd", "list", "--json", "-n", "0"];
        let mail = [&list[..], &["--type", "message", "--status", "open"]].concat();
        answer_json(t, &mail, json!(self.mail));
        let records = [
            "--include-ephemeral",
            "--type",
            "session",
            "--status",
            "open",
        ];
        answer_json(t, &[&list[..], &records].concat(), json!(self.records));
        let episodes = ["--type", "startup-health-episode", "--status", "open"];
        answer_json(t, &[&list[..], &episodes].concat(), json!(self.episodes));
        for (id, comments) in &self.comments {
            let mut args = vec!["bd"];
            if !id.starts_with("wf-") {
                args.extend(["--rig", RIG]);
            }
            args.extend(["comments", id, "--json"]);
            answer_json(t, &args, comments.clone());
        }
        for (args, answer) in &self.instead {
            let mut full = vec!["--city", t.city.to_str().unwrap()];
            full.extend(args.iter().map(String::as_str));
            t.answers
                .insert(json!(["gc", full]).to_string(), json!([answer]));
        }
    }

    fn written(&self) -> String {
        fs::read_to_string(self.t.state.join("watch-letters.txt")).unwrap_or_default()
    }

    fn program(&mut self, args: &[&str], vars: &[(&str, &str)]) -> Output {
        self.command(args, vars).output().unwrap()
    }

    fn command(&mut self, args: &[&str], vars: &[(&str, &str)]) -> Command {
        self.answers();
        let root = self.t.h.root.path();
        let mut command = self.t.program("weforge-watch");
        command
            .args(args)
            .env("WEFORGE_NOW", at(self.minute))
            .env("CLAUDE_CONFIG_DIR", root.join("claude"))
            .env("WEFORGE_WATCH_PROC", root.join("proc"));
        for (name, value) in &self.env {
            command.env(name, value);
        }
        for (name, value) in vars {
            command.env(name, value);
        }
        command
    }

    #[track_caller]
    fn run(&mut self) -> Run {
        let before = self.written().len();
        let output = self.program(&[], &[]);
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{stdout}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        for line in stdout.lines().filter(|line| line.starts_with("unjudged:")) {
            let expected = self.blind.is_some_and(|case| line.contains(case));
            assert!(expected, "{line}");
        }
        let letters = self.written()[before..]
            .split("\n\n")
            .filter(|block| block.contains("  to "))
            .map(|block| {
                let mut lines = block.lines();
                let head = lines.next().unwrap();
                let to = head.split("  ").nth(1).unwrap()[3..].to_owned();
                (to, lines.map(str::to_owned).collect())
            })
            .collect();
        Run { output, letters }
    }

    /// The next run, `minutes` on.
    #[track_caller]
    fn after(&mut self, minutes: u64) -> Run {
        self.minute += minutes;
        self.run()
    }

    #[track_caller]
    fn again(&mut self) -> Run {
        self.after(5)
    }

    fn record(&self) -> Value {
        serde_json::from_slice(&fs::read(self.t.state.join("watch-record.json")).unwrap()).unwrap()
    }

    fn state(&self) -> PathBuf {
        self.t.state.join("watch.json")
    }
}

/// The session name Gas City gives the session of `alias`.
fn name(alias: &str) -> String {
    format!("s-{}", alias.replace(['/', '.'], "-"))
}

/// An open part of the rig for the feature `slug`, and the feature's epic.
fn feature(city: &mut City, slug: &str) {
    city.hq.push(
        json!({"id":format!("wf-{slug}"), "issue_type":"epic", "status":"open",
        "priority":2, "labels":[slug], "title":slug, "created_at":at(10)}),
    );
    city.beads.push(
        json!({"id":format!("wm-{slug}.p"), "issue_type":"epic", "status":"open",
        "priority":2, "labels":[slug, format!("member:{RIG}")], "title":slug,
        "created_at":at(20), "updated_at":at(20), "metadata":{"weforge.wait.for":"none"}}),
    );
}

/// A build's root, closed with `outcome`.
fn root(id: &str, outcome: &str, more: Value) -> Value {
    let mut metadata = json!({"gc.kind":"workflow", "gc.outcome":outcome,
        "weforge.publish.slug":"demo"});
    for (key, value) in more.as_object().into_iter().flatten() {
        metadata[key] = value.clone();
    }
    json!({"id":id, "status":"closed", "closed_at":at(355), "issue_type":"task",
        "metadata":metadata})
}

const COMMIT: &str = "0123456789012345678901234567890123456789";

// The record, and what is told once.

#[test]
fn a_run_records_that_it_was_useful_and_what_it_read_last() {
    let mut city = City::new();
    city.event("bead.updated", "wf-x", json!({}));
    city.run().quiet();
    assert_eq!(
        city.record(),
        json!({"useful_at":at(360), "event_at":at(360), "unjudged":[]})
    );
    // The sessions are asked of the city's own store, whose answer is whole.
    let calls = city.t.h.calls();
    let listed = calls
        .iter()
        .find(|call| call["argv"][2] == "session")
        .unwrap();
    assert_eq!(listed["gc_env"]["GC_NO_API"], "1");
}

#[test]
fn a_scope_that_fails_is_not_a_useful_run_and_is_told_after_fifteen_minutes() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.run();
    city.again()
        .tells(&["demo: work can start in weforge-method"]);
    let args = [
        "bd",
        "--rig",
        RIG,
        "list",
        "--json",
        "-n",
        "0",
        "--include-ephemeral",
        "--exclude-type",
        "session,message",
        "--status",
        "open,in_progress,blocked,deferred",
    ];
    city.answer_instead(
        &args,
        json!({"code":1, "stderr":"gc bd: the store is shut\n"}),
    );
    city.blind = Some("open beads");
    city.again().quiet();
    let record = city.record();
    assert_eq!(record["useful_at"], at(365));
    assert_eq!(record["unjudged"][0]["case"], "open beads");
    assert_eq!(record["unjudged"][0]["since"], at(370));
    city.again().quiet();
    city.again().quiet();
    city.after(5)
        .tells(&["cannot judge its case \"open beads\""]);
    assert!(!city.written().contains("the store is shut"));
    let list = city.program(&["list"], &[]);
    assert!(String::from_utf8_lossy(&list.stdout).contains("the store is shut"));
    // What could not be judged was not forgotten, so it is not told again.
    city.instead.clear();
    city.blind = None;
    city.again().quiet();
    city.again().quiet();
}

#[test]
fn a_list_that_is_empty_once_is_taken_as_unread() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.run();
    city.again();
    let beads = std::mem::take(&mut city.beads);
    city.blind = Some("open beads");
    city.again().quiet();
    // The record leaves the host, so it names the case and the list says why.
    assert_eq!(
        city.record()["unjudged"][0]["why"],
        "the case \"open beads\" cannot be judged"
    );
    let list = city.program(&["list"], &[]);
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    assert!(
        list.contains("the beads of weforge-method came back empty"),
        "{list}"
    );
    // Empty twice, it is believed.
    city.blind = None;
    city.again().quiet();
    assert_eq!(city.record()["useful_at"], at(375));
    city.beads = beads;
}

#[test]
fn a_city_that_is_not_ready_leaves_the_record() {
    let mut city = City::new();
    city.run();
    let record = city.record();
    city.t.supervisor.starting();
    let out = city.program(&[], &[]);
    assert!(String::from_utf8_lossy(&out.stdout).contains("not yet ready"));
    assert_eq!(city.record(), record);
}

#[test]
fn a_lost_state_tells_what_stands_once_more_in_one_letter() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.beads
        .push(json!({"id":"wm-due", "status":"open", "due_at":at(100), "title":"look"}));
    city.run();
    assert_eq!(city.again().to("mayor").len(), 1);
    fs::remove_file(city.state()).unwrap();
    city.again();
    let run = city.again();
    assert_eq!(run.letters.len(), 1);
    assert!(run.to("mayor")[0].contains("work can start"));
    // One that cannot be read is not lost.
    fs::remove_file(city.state()).unwrap();
    fs::create_dir(city.state()).unwrap();
    for args in [&[][..], &["list"]] {
        assert_eq!(city.program(args, &[]).status.code(), Some(1));
    }
}

#[test]
fn a_live_watcher_sends_one_letter_and_keeps_it_until_it_has_gone() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.run();
    city.again();
    // Going live, the first letter holds all that stands.
    city.settings("[watch]\nlive = true\n");
    city.minute += 5;
    let out = city.program(&[], &[]);
    assert!(String::from_utf8_lossy(&out.stderr).contains("cannot send the letter to mayor"));
    let sends = |city: &City| {
        let calls = city.t.calls().into_iter();
        calls.filter(|call| call[0] == "mail").collect::<Vec<_>>()
    };
    let sent = sends(&city).pop().expect("a send");
    let path = city.t.city.to_str().unwrap();
    let body = sent.last().unwrap();
    assert!(!body.contains(path), "{body}");
    // No letter can say that none goes out: the record does.
    let blind = &city.record()["unjudged"][0];
    assert_eq!(blind["case"], "letters");
    assert_eq!(blind["why"], "the watcher's letters cannot be sent");
    // With one more line it is another letter, under a key of its own: Gas City
    // takes no second letter under the key of one it may have taken.
    let key = |sent: &[String]| {
        let at = sent.iter().position(|arg| arg == "--dedup").unwrap();
        sent[at + 1].clone()
    };
    let first = sent;
    feature(&mut city, "other");
    for _ in 0..2 {
        city.minute += 5;
        city.program(&[], &[]);
    }
    let sent = sends(&city).pop().unwrap();
    assert!(sent.last().unwrap().lines().count() > first.last().unwrap().lines().count());
    assert_ne!(key(&sent), key(&first));
    // It goes at the next run, once, under the key of the last try.
    let tried = sends(&city);
    city.answer_instead(
        &sent.iter().map(String::as_str).collect::<Vec<_>>(),
        json!({"stdout":""}),
    );
    city.again();
    city.again();
    assert_eq!(sends(&city), [&tried[..], &[sent]].concat());
    assert_eq!(city.record()["unjudged"], json!([]));
    city.settings("[watch");
    city.minute += 5;
    city.program(&[], &[]);
    city.minute += 15;
    city.program(&[], &[]);
    assert_eq!(sends(&city).len(), tried.len() + 2, "it went silent");
    // The start hook prints what is remembered, a day later too.
    city.minute += 24 * 60;
    let hook = city.program(&["session"], &[("GC_ALIAS", "mayor")]);
    let hook = String::from_utf8_lossy(&hook.stdout).into_owned();
    assert!(
        hook.contains("demo: work can start in weforge-method"),
        "{hook}"
    );
    let other = city.program(&["session"], &[("GC_ALIAS", "demo")]);
    assert!(other.stdout.is_empty());
}

#[test]
fn a_silent_watcher_s_start_hook_says_nothing() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.run();
    city.again();
    let hook = city.program(&["session"], &[("GC_ALIAS", "mayor")]);
    assert!(hook.stdout.is_empty());
    let list = city.program(&["list"], &[]);
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    assert!(
        list.contains(
            "to mayor:\n  demo: work can start in weforge-method, and nobody has it.  [wm-demo.p]"
        ),
        "{list}"
    );
    let listed = city.program(&["list", "--json"], &[]);
    let listed: Value = serde_json::from_slice(&listed.stdout).unwrap();
    assert_eq!(listed["told"][0]["ids"], json!(["wm-demo.p"]));
    assert_eq!(listed["letters"], json!([]));
}

// A build ended.

#[test]
fn a_build_that_ended_is_one_line_and_stands_until_something_follows_it() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.beads[0]["assignee"] = json!("human");
    city.run().quiet();
    // A retry's attempt ends no build.
    city.event(
        "bead.closed",
        "wm-try",
        json!({"bead":
        {"id":"wm-try", "metadata":{"gc.attempt":"1", "gc.outcome":"fail"}}}),
    );
    city.again().quiet();
    city.answer_instead(
        &["bd", "--rig", RIG, "show", "wm-b", "--json"],
        json!({"stdout":json!([root("wm-b", "fail", json!({}))]).to_string()}),
    );
    city.event(
        "bead.closed",
        "wm-b",
        json!({"bead":root("wm-b", "fail", json!({}))}),
    );
    city.again()
        .tells(&["demo: a build failed in weforge-method."]);
    // Whatever closes beneath the root is the same end.
    city.event(
        "bead.closed",
        "wm-s",
        json!({"bead":{"id":"wm-s",
        "metadata":{"gc.outcome":"fail", "gc.root_bead_id":"wm-b"}}}),
    );
    city.again().quiet();
    city.instead.clear();
    city.again().quiet();
    city.again().quiet();
    let list = city.program(&["list"], &[]);
    assert!(String::from_utf8_lossy(&list.stdout).contains("a build failed"));
    // Another rig's part of the feature taken up is not this build's.
    let mut other = city.beads[0].clone();
    other["id"] = json!("wc-demo.p");
    other["started_at"] = json!(at(city.minute));
    city.beads.push(other);
    city.again().quiet();
    let list = city.program(&["list"], &[]);
    assert!(String::from_utf8_lossy(&list.stdout).contains("a build failed"));
    // Taken up, it is over.
    city.beads[0]["started_at"] = json!(at(city.minute));
    city.again().quiet();
    let list = city.program(&["list"], &[]);
    assert!(!String::from_utf8_lossy(&list.stdout).contains("a build failed"));
}

#[test]
fn a_build_taken_up_before_it_is_read_does_not_stay() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.beads[0]["assignee"] = json!("human");
    city.run();
    let mut ended = root("wm-b", "fail", json!({}));
    ended["updated_at"] = json!(at(city.minute + 1));
    city.beads[0]["started_at"] = json!(at(city.minute + 2));
    city.answer_instead(
        &["bd", "--rig", RIG, "show", "wm-b", "--json"],
        json!({"stdout":json!([ended]).to_string()}),
    );
    city.event("bead.closed", "wm-b", ended);
    city.again().tells(&["a build failed"]);
    city.again();
    let list = city.program(&["list"], &[]);
    assert!(!String::from_utf8_lossy(&list.stdout).contains("a build failed"));
}

#[test]
fn a_build_merged_and_one_closed_unmerged_are_told_as_such() {
    let mut city = City::new();
    city.run();
    let merged = root(
        "wm-m",
        "pass",
        json!({"weforge.close.merged_commit":COMMIT}),
    );
    city.event("bead.closed", "wm-m", json!({"bead":merged}));
    city.again().tells(&["demo: a build merged"]);
    city.event(
        "bead.closed",
        "wm-c",
        json!({"bead":root("wm-c", "pass", json!({}))}),
    );
    city.again().tells(&["demo: a build closed unmerged"]);
}

#[test]
fn closes_lost_to_a_gap_in_the_log_are_asked_of_the_stores() {
    let mut city = City::new();
    city.event("bead.updated", "wf-x", json!({}));
    city.run();
    city.lose_events();
    let closed = |rig: Option<&'static str>| {
        let mut args = vec!["bd"];
        args.extend(rig.iter().flat_map(|rig| ["--rig", rig]));
        args.extend([
            "list",
            "--json",
            "-n",
            "0",
            "--include-ephemeral",
            "--status",
            "closed",
            "--closed-after",
        ]);
        args
    };
    // A root that failed, a step that failed beneath an open root, and a publish
    // helper that passed after its build had failed.
    let failed = root("wm-g", "fail", json!({}));
    let open = json!({"id":"wm-o", "status":"open",
        "metadata":{"gc.kind":"workflow", "weforge.publish.slug":"open"}});
    let step = json!({"id":"wm-s", "status":"closed",
        "metadata":{"gc.outcome":"fail", "gc.root_bead_id":"wm-o"}});
    let parked = root("wm-p", "fail", json!({}));
    let helper = root(
        "wm-h",
        "pass",
        json!({"weforge.publish.caller_root":"wm-p",
        "weforge.close.merged_commit":COMMIT}),
    );
    let after = at(360);
    // While the stores cannot say what closed, no run is useful.
    city.blind = Some("build");
    city.again().quiet();
    assert_eq!(city.record()["useful_at"], after.as_str());
    city.blind = None;
    for (rig, rows) in [
        (None, json!([])),
        (Some(RIG), json!([failed, step, helper])),
    ] {
        let mut args = closed(rig);
        args.push(&after);
        city.answer_instead(&args, json!({"stdout":rows.to_string()}));
    }
    for bead in [failed, open, parked] {
        let id = bead["id"].as_str().unwrap().to_owned();
        city.answer_instead(
            &["bd", "--rig", RIG, "show", &id, "--json"],
            json!({"stdout":json!([bead]).to_string()}),
        );
    }
    let run = city.again();
    let lines = run.to("mayor");
    assert_eq!(lines.len(), 3, "{lines:?}");
    for how in ["a build failed", "open: a build failed", "a build merged"] {
        assert!(lines.iter().any(|line| line.contains(how)), "{lines:?}");
    }
}

// Work.

#[test]
fn work_is_told_once_two_runs_find_it_startable_with_nobody_on_it() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.run().quiet();
    city.again()
        .tells(&["demo: work can start in weforge-method, and nobody has it."]);
    city.again().quiet();
    // Held, it is no longer startable.
    let mut held = City::new();
    feature(&mut held, "demo");
    held.beads[0]["assignee"] = json!("human");
    held.run();
    held.again().quiet();
}

#[test]
fn nothing_starting_for_three_hours_is_told_once_until_one_starts() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.run();
    city.again();
    city.after(170).quiet();
    city.after(5).tells(&["no session has started"]);
    city.after(5).quiet();
    // A start ends the spell.
    city.event("session.woke", "weforge-method/core.claude-1", json!({}));
    city.after(5).quiet();
    city.after(180).tells(&["no session has started"]);
    // So does a queue with nothing left to start.
    city.beads[0]["assignee"] = json!("human");
    city.again().quiet();
    let list = city.program(&["list"], &[]);
    assert!(!String::from_utf8_lossy(&list.stdout).contains("no session has started"));

    // With the log unread, or part of it lost, a session may have started.
    let mut unread = City::new();
    feature(&mut unread, "demo");
    unread.run();
    unread.again();
    let log = unread.t.city.join(".gc/events.jsonl");
    fs::rename(&log, log.with_extension("aside")).unwrap();
    fs::create_dir(&log).unwrap();
    unread.blind = Some("event log");
    unread.after(180).quiet();
    fs::remove_dir(&log).unwrap();
    fs::rename(log.with_extension("aside"), &log).unwrap();
    unread.event("bead.updated", "wf-x", json!({}));
    unread.blind = Some("build");
    unread.lose_events();
    unread.again().quiet();
}

#[test]
fn a_part_the_queue_ties_to_no_feature_is_told_whichever_label_it_lacks() {
    for labels in [json!(["demo"]), json!([format!("member:{RIG}")])] {
        let mut city = City::new();
        feature(&mut city, "demo");
        city.beads[0]["assignee"] = json!("human");
        city.beads
            .push(json!({"id":"wm-lost", "issue_type":"epic", "status":"open",
            "labels":labels, "created_at":at(20)}));
        city.run()
            .tells(&["a part in weforge-method is tied to no open feature"]);
    }
}

#[test]
fn what_is_set_aside_for_nothing_and_a_part_with_no_order_are_told() {
    let mut city = City::new();
    feature(&mut city, "demo");
    city.beads[0]["metadata"] = json!({});
    city.run().tells(&["demo: a part has no recorded order"]);
    city.beads[0]["status"] = json!("deferred");
    city.again()
        .tells(&["demo: a part is set aside, and names no wait that can end"]);
    // A date that returns it is a wait that can end.
    let mut dated = City::new();
    feature(&mut dated, "demo");
    dated.beads[0]["status"] = json!("deferred");
    dated.beads[0]["defer_until"] = json!(at(2000));
    dated.run().quiet();
}

#[test]
fn a_blocked_step_is_told_where_no_mail_of_its_lane_says_so() {
    let mut city = City::new();
    city.beads.push(json!({"id":"wm-step", "status":"blocked",
        "metadata":{"gc.root_bead_id":"wm-root", "weforge.park.count":1}}));
    let show = json!({"stdout":json!([{"id":"wm-root", "status":"open",
        "metadata":{"gc.kind":"workflow", "weforge.publish.slug":"demo"}}]).to_string()});
    city.answer_instead(
        &["bd", "--rig", RIG, "show", "wm-root", "--json"],
        show.clone(),
    );
    city.run()
        .tells(&["demo: a step is blocked in weforge-method."]);
    city.again().quiet();

    let mut mailed = City::new();
    mailed.beads = city.beads.clone();
    mailed.mail.push(
        json!({"id":"wf-m", "assignee":"mayor", "created_at":at(350),
        "metadata":{"mail.dedup_key":"weforge.parked:wm-step:1"}}),
    );
    mailed.answer_instead(&["bd", "--rig", RIG, "show", "wm-root", "--json"], show);
    mailed.run().quiet();
}

// Sessions.

#[test]
fn a_session_that_cannot_start_is_told() {
    let mut city = City::new();
    city.records.push(
        json!({"id":"wf-s", "metadata":{"alias":"weforge-method/core.x",
        "sleep_reason":"rate_limit"}}),
    );
    city.run()
        .tells(&["Session weforge-method/core.x is held for a rate limit"]);
    city.records[0]["metadata"]["sleep_reason"] = json!("drained");
    city.again().quiet();
}

#[test]
fn one_stop_is_one_line() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "quarantined");
    city.harness(&alias, "idle", 0, false);
    city.records
        .push(json!({"id":format!("s-{alias}"), "metadata":{"alias":alias,
        "sleep_reason":"quarantine", "quarantined_until":at(2000)}}));
    city.run().tells(&["is in quarantine"]);
    city.again().quiet();
    city.again().quiet();
    // So it is where the bead and its charge name the hand without its rig.
    let short = "weforge-method.demo";
    city.bead("wm-demo")["assignee"] = json!(short);
    city.bead("wm-demo")["comment_count"] = json!(2);
    let charge = city.comments[0].1.to_string().replace(&alias, short);
    city.comments[0].1 = serde_json::from_str(&charge).unwrap();
    city.again().quiet();
    city.again().quiet();
}

#[test]
fn a_piece_that_lost_its_session_is_told_once_with_what_it_waits_for() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "active");
    city.bead("wm-demo")["metadata"]["weforge.wait.on"] = json!("owner");
    city.sessions.clear();
    city.session("mayor", "active");
    city.run().quiet();
    city.again().tells(&[&format!(
        "Hand {alias} has lost its session, and waits on its owner."
    )]);
    city.again().quiet();
}

#[test]
fn a_dead_process_is_a_lost_session() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "active");
    city.harness(&alias, "busy", 300, false);
    city.run().quiet();
    city.again()
        .tells(&["has lost its session, and names no wait."]);
    // With the harness unread, what was told stays.
    let files = city.t.h.root.path().join("claude/sessions");
    fs::rename(&files, files.with_extension("aside")).unwrap();
    fs::write(&files, "").unwrap();
    city.blind = Some("stopped");
    city.again().quiet();
    city.again().quiet();
    fs::remove_file(&files).unwrap();
    fs::rename(files.with_extension("aside"), &files).unwrap();
    city.blind = None;
    city.again().quiet();
    city.again().quiet();
    // So does one file that cannot be read, among others that can.
    let file = files.join(format!("{}.json", city.pid));
    let kept = fs::read(&file).unwrap();
    let other = city.hand("other", "alone", "active");
    city.harness(&other, "busy", 370, true);
    fs::write(&file, "torn").unwrap();
    city.blind = Some("lost");
    city.again().quiet();
    city.again().quiet();
    fs::write(&file, kept).unwrap();
    city.blind = None;
    city.again().quiet();
    city.again().quiet();

    // A death seen once is seen again after a run that read no file.
    let mut once = City::new();
    let alias = once.hand("demo", "alone", "active");
    once.harness(&alias, "busy", 300, false);
    once.run().quiet();
    let files = once.t.h.root.path().join("claude/sessions");
    fs::rename(&files, files.with_extension("aside")).unwrap();
    fs::write(&files, "").unwrap();
    once.blind = Some("stopped");
    once.again().quiet();
    fs::remove_file(&files).unwrap();
    fs::rename(files.with_extension("aside"), &files).unwrap();
    once.blind = None;
    once.again().tells(&["has lost its session"]);

    // A file in a form that is not known shows no death.
    let mut strange = City::new();
    let alias = strange.hand("demo", "alone", "active");
    strange.harness(&alias, "busy", 300, false);
    let file = format!("claude/sessions/{}.json", strange.pid);
    let file = strange.t.h.root.path().join(file);
    let mut fields: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    fields["procStart"] = json!(7);
    fs::write(&file, fields.to_string()).unwrap();
    strange.blind = Some("stopped");
    strange.run().quiet();
    strange.again().quiet();

    // A hand of another harness has no file, and is not lost once it is back.
    let mut other = City::new();
    let alias = other.hand("demo", "alone", "active");
    let back = other.sessions.pop().unwrap();
    other.run().quiet();
    other.again().tells(&["has lost its session"]);
    other.sessions.push(back);
    other.again().quiet();
    other.again().quiet();
    let list = other.program(&["list"], &[]);
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    assert!(!list.contains("has lost"), "{alias}: {list}");

    // While one file cannot be read, a hand called asleep may be running, and
    // what was told of it is not told again.
    let mut asleep = City::new();
    asleep.hand("demo", "alone", "asleep");
    let other = asleep.hand("other", "alone", "active");
    asleep.harness(&other, "busy", 370, true);
    let file = asleep.t.h.root.path().join("claude/sessions/9.json");
    for (text, blind) in [("torn", Some("lost")), ("{}", None)] {
        fs::write(&file, text).unwrap();
        asleep.blind = blind;
        match blind {
            Some(_) => asleep.again().quiet(),
            None => asleep.again().tells(&["can be woken"]),
        }
    }
    for (text, blind) in [("torn", Some("lost")), ("{}", None)] {
        fs::write(&file, text).unwrap();
        asleep.blind = blind;
        asleep.again().quiet();
        asleep.again().quiet();
    }

    // Nor does an older process that died show a death then: the file may be of
    // the one that took its place. The Mayor is told if it stays unread.
    let mut newer = City::new();
    let alias = newer.hand("demo", "alone", "active");
    newer.harness(&alias, "busy", 300, false);
    let other = newer.hand("other", "alone", "active");
    newer.harness(&other, "busy", 370, true);
    let file = newer.t.h.root.path().join("claude/sessions/9.json");
    fs::write(&file, "torn").unwrap();
    newer.blind = Some("lost");
    newer.run().quiet();
    newer.again().quiet();
    newer.after(10).tells(&["cannot judge its case \"lost\""]);

    // One that cannot be read is not called gone.
    let mut unread = City::new();
    let alias = unread.hand("demo", "alone", "active");
    unread.harness(&alias, "busy", 300, false);
    let stat = format!("proc/{}/stat", unread.pid);
    fs::create_dir_all(unread.t.h.root.path().join(stat)).unwrap();
    unread.blind = Some("/stat cannot be read");
    unread.run().quiet();
    unread.again().quiet();
}

#[test]
fn a_suspended_session_is_told_of_only_when_its_wait_is_met() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "suspended");
    city.harness(&alias, "idle", 0, false);
    city.beads
        .push(json!({"id":"wm-first", "status":"open", "assignee":"human"}));
    city.bead("wm-demo")["metadata"]["weforge.wait.for"] = json!("wm-first:closed");
    city.run().quiet();
    city.again().quiet();
    city.beads.pop();
    city.again()
        .tells(&["can be woken: nothing it waits for is left."]);

    // Listed asleep while its process runs, it sleeps nowhere.
    let mut unreached = City::new();
    let alias = unreached.hand("demo", "alone", "asleep");
    unreached.harness(&alias, "busy", 0, true);
    unreached.run().quiet();
    unreached.again().quiet();
}

#[test]
fn a_session_idle_for_fifteen_minutes_has_stopped_and_a_waiting_one_has_not() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "active");
    city.harness(&alias, "idle", 350, true);
    city.run().quiet();
    city.again()
        .tells(&[&format!("Session {alias} holds work and has been idle")]);
    city.again().quiet();

    // A person works in it.
    let mut person = City::new();
    let alias = person.hand("demo", "with a person", "active");
    person.harness(&alias, "idle", 0, true);
    person.run().quiet();

    // It waits for what the store records.
    let mut waits = City::new();
    let alias = waits.hand("demo", "alone", "active");
    waits.harness(&alias, "idle", 0, true);
    waits.bead("wm-demo")["metadata"]["weforge.wait.on"] = json!("owner");
    waits.run().quiet();

    // The harness says that it stands at a prompt, which is told of as such.
    let mut prompt = City::new();
    let alias = prompt.hand("demo", "alone", "active");
    prompt.harness(&alias, "waiting", 0, true);
    prompt.run().quiet();
    prompt.after(13 * 60).quiet();
    let list = prompt.program(&["list"], &[]);
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    assert!(
        list.contains(&format!("session  {alias}  waiting")),
        "{list}"
    );

    // A pool worker's work may be a wisp.
    let mut wisp = City::new();
    let worker = "weforge-method/core.x-1";
    wisp.session(worker, "active");
    wisp.harness(worker, "idle", 0, true);
    wisp.beads.push(
        json!({"id":"wm-step", "status":"in_progress", "assignee":name(worker),
        "ephemeral":true, "metadata":{}}),
    );
    wisp.run()
        .tells(&[&format!("Session {worker} holds work and has been idle")]);
    // It has not stopped while that wisp waits for another, nor for a step that
    // is set aside for it and not claimed.
    let step = wisp.beads.pop().unwrap();
    for (key, value) in [
        (
            "dependencies",
            json!([{"type":"blocks", "depends_on_id":"wm-review"}]),
        ),
        ("status", json!("open")),
    ] {
        let mut rests = City::new();
        rests.session(worker, "active");
        rests.harness(worker, "idle", 0, true);
        rests.beads.push(step.clone());
        rests.beads[0][key] = value;
        rests
            .beads
            .push(json!({"id":"wm-review", "status":"in_progress",
            "ephemeral":true, "metadata":{}}));
        rests.run().quiet();
    }
    // Such a step does not hide that it stopped on the one it claimed. Two
    // workers whose titles are not their places are two notices, by template.
    let mut two = City::new();
    for (pool, since) in [("core.y", 0), ("core.z", 350)] {
        let worker = format!("weforge-method/{pool}-1");
        two.session(&worker, "active");
        two.harness(&worker, "idle", since, true);
        for (id, status, on) in [
            ("now", "in_progress", json!([])),
            (
                "next",
                "open",
                json!([{"type":"blocks", "depends_on_id":"wm-review"}]),
            ),
        ] {
            two.beads
                .push(json!({"id":format!("wm-{pool}-{id}"), "status":status,
                "assignee":name(&worker), "dependencies":on, "metadata":{}}));
        }
    }
    two.beads
        .push(json!({"id":"wm-review", "status":"in_progress", "metadata":{}}));
    for session in &mut two.sessions {
        if session["alias"].is_null() {
            session["title"] = json!("Fix wm-secret");
            session["template"] = json!("weforge-method/core.x");
        }
    }
    let line = "Session weforge-method/core.x holds work and has been idle for over 15 minutes.";
    two.run().tells(&[line]);
    two.after(15).tells(&[line]);

    // With the prompts unread, it may wait in one.
    let mut blind = City::new();
    let alias = blind.hand("demo", "alone", "active");
    blind.harness(&alias, "idle", 0, true);
    blind.t.supervisor.pending_body("city", "not JSON");
    blind.blind = Some("prompt");
    blind.run().quiet();
    blind.again().quiet();
}

#[test]
fn a_long_test_is_quiet_at_nine_hours_and_told_of_at_thirteen() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "active");
    city.harness(&alias, "shell", 360, true);
    city.after(9 * 60).quiet();
    city.after(4 * 60)
        .tells(&["12 hours", "may well be a long test"]);
    // A wait that comes and goes does not tell the one state again.
    city.bead("wm-demo")["metadata"]["weforge.wait.on"] = json!("owner");
    city.again().quiet();
    city.again().quiet();
    city.bead("wm-demo")["metadata"] = json!({});
    city.again().quiet();
}

#[test]
fn a_hand_on_codex_has_stopped_once_its_turn_has_been_over_for_fifteen_minutes() {
    for end in ["task_complete", "turn_aborted"] {
        let mut city = City::new();
        let alias = city.hand("demo", "alone", "active");
        city.codex(&alias, "cli", &[("task_started", 100), (end, 350)]);
        city.run().quiet();
        city.again()
            .tells(&[&format!("Session {alias} holds work and has been idle")]);
        city.again().quiet();
    }

    // Its turn goes on, for hours.
    let mut turn = City::new();
    let alias = turn.hand("demo", "alone", "active");
    let turns = [
        ("task_started", 100),
        ("task_complete", 110),
        ("task_started", 120),
    ];
    turn.codex(&alias, "cli", &turns);
    turn.run().quiet();
    turn.after(5 * 60).quiet();
    turn.after(5 * 60).tells(&["has been in one turn"]);
}

#[test]
fn a_run_of_codex_within_a_session_says_nothing_of_the_session() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "active");
    let over = [("task_started", 0), ("task_complete", 10)];
    // A hand on Claude Code, in its turn, had Codex review something.
    city.harness(&alias, "busy", 300, true);
    city.codex(&alias, "cli", &over);
    // One of its commands is a session of Codex that has had no turn yet.
    let busy = city.hand("busy", "alone", "active");
    city.harness(&busy, "busy", 300, true);
    city.codex(&busy, "cli", &[]);
    // A hand on a harness that is not known did.
    let other = city.hand("other", "alone", "active");
    city.codex(&other, "exec", &over);
    city.run().quiet();
    city.after(20).quiet();
}

#[test]
fn a_hand_on_codex_is_read_though_a_dead_claude_code_left_its_file() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "active");
    city.harness(&alias, "idle", 0, false);
    city.codex(&alias, "cli", &[("task_started", 100)]);
    city.run().quiet();
    city.again().quiet();
}

#[test]
fn a_codex_record_in_an_unknown_form_is_told_as_a_case_not_judged() {
    let over = [("task_started", 0), ("task_complete", 10)];
    for (source, turns) in [("cli", &[("round_over", 0)][..]), ("", &over)] {
        let mut city = City::new();
        let alias = city.hand("demo", "alone", "active");
        city.codex(&alias, source, turns);
        city.blind = Some("stopped");
        city.run().quiet();
        city.again().quiet();
        city.after(10).tells(&["cannot judge its case \"stopped\""]);
    }
}

#[test]
fn a_hand_on_an_unknown_harness_is_never_called_stopped() {
    let mut city = City::new();
    city.hand("demo", "alone", "active");
    city.run().quiet();
    city.after(5 * 60).quiet();
    let list = city.program(&["list"], &[]);
    let list = String::from_utf8_lossy(&list.stdout).into_owned();
    assert!(
        list.contains("session  weforge-method/weforge-method.demo  unknown"),
        "{list}"
    );
}

#[test]
fn a_pool_worker_s_lost_piece_is_told_once_its_lease_has_run_out_at_two_runs() {
    let mut city = City::new();
    city.session("weforge-method/core.x-1", "drained");
    city.beads.push(
        json!({"id":"wm-work", "status":"in_progress", "assignee":name("weforge-method/core.x-1"),
        "labels":["demo"], "lease_expires_at":at(368), "metadata":{}}),
    );
    // The lease of a step it has not claimed says nothing of that work.
    city.beads.push(
        json!({"id":"wm-next", "status":"open", "assignee":name("weforge-method/core.x-1"),
        "lease_expires_at":at(900), "metadata":{}}),
    );
    // A person's claim, which no session holds.
    city.beads
        .push(json!({"id":"wm-mine", "status":"in_progress", "assignee":"someone"}));
    city.run().quiet();
    city.again().quiet();
    city.after(5).quiet();
    city.again()
        .tells(&["Pool worker weforge-method/core.x-1 has lost its session, and names no wait."]);
    city.again().quiet();

    // Where nothing may name the session, its work does.
    let mut nameless = City::new();
    nameless.session("weforge-method/core.x-1", "drained");
    nameless.sessions[0]["title"] = json!("Fix wm-secret");
    nameless.sessions[0]["template"] = json!(null);
    nameless.beads.push(
        json!({"id":"wm-work", "status":"in_progress", "ephemeral":true, "labels":["demo"],
        "assignee":name("weforge-method/core.x-1"), "metadata":{}}),
    );
    nameless.run().quiet();
    nameless
        .again()
        .tells(&["The pool worker on work in weforge-method has lost its session"]);

    // With no session on record, only the step under an assignee is lost.
    let mut unlisted = City::new();
    for (id, metadata) in [
        ("wm-step", json!({"gc.root_bead_id":"wm-root"})),
        ("wm-mine", json!({})),
    ] {
        unlisted.beads.push(
            json!({"id":id, "status":"in_progress", "assignee":"pool-1", "metadata":metadata}),
        );
    }
    unlisted.run();
    assert_eq!(unlisted.again().to("mayor").len(), 1);
    let state = fs::read_to_string(unlisted.state()).unwrap();
    assert!(!state.contains("wm-mine"), "{state}");
    let mut unclaimed = City::new();
    unclaimed
        .beads
        .push(json!({"id":"wm-step", "status":"open", "assignee":"pool-1",
        "metadata":{"gc.root_bead_id":"wm-root"}}));
    unclaimed
        .beads
        .push(json!({"id":"wm-mine", "status":"in_progress", "assignee":"pool-1", "metadata":{}}));
    unclaimed.run().quiet();
    unclaimed.again().quiet();
}

#[test]
fn a_prompt_is_told_to_whoever_owns_it() {
    let mut city = City::new();
    let alone = city.hand("demo", "alone", "active");
    let person = city.hand("other", "with a person", "active");
    let ids = [format!("s-{alone}"), format!("s-{person}")];
    let waits = [(ids[0].as_str(), "r-1"), (ids[1].as_str(), "r-2")];
    city.t.supervisor.pending("city", &waits, PROMPT_MARKER);
    let run = city.run();
    assert_eq!(
        run.to("mayor"),
        [format!("A prompt waits in session {alone}.")]
    );
    assert_eq!(
        run.to("liaison"),
        [format!("A prompt waits in session {person}.")]
    );
    assert!(!city.written().contains(PROMPT_MARKER));

    let mut pool = City::new();
    let worker = "weforge-method/core.x-1";
    pool.session(worker, "active");
    let id = format!("s-{worker}");
    pool.t
        .supervisor
        .pending("city", &[(id.as_str(), "r-1")], PROMPT_MARKER);
    pool.run()
        .tells(&[&format!("A prompt waits in session {worker}.")]);

    // Two that a line can only call by their template are two waits.
    let mut two = City::new();
    let workers = ["weforge-method/core.y-1", "weforge-method/core.z-1"];
    for worker in workers {
        two.session(worker, "active");
        let session = two.sessions.last_mut().unwrap();
        session["title"] = json!("weforge-method/core.x-");
        session["template"] = json!("weforge-method/core.x");
    }
    let ids = workers.map(|worker| format!("s-{worker}"));
    let waits = [(ids[0].as_str(), "r-1"), (ids[1].as_str(), "r-1")];
    let line = "A prompt waits in session weforge-method/core.x.";
    two.t.supervisor.pending("city", &waits[..1], PROMPT_MARKER);
    two.run().tells(&[line]);
    two.t.supervisor.pending("city", &waits, PROMPT_MARKER);
    two.again().tells(&[line]);

    // A wait that names no session is not passed over: it may be anyone's.
    let mut strange = City::new();
    let alone = strange.hand("demo", "alone", "active");
    strange.harness(&alone, "idle", 0, true);
    let row = json!({"items":[{"request_id":"r-1"}]});
    strange.t.supervisor.pending_body("city", &row.to_string());
    strange.blind = Some("prompt");
    strange.run().quiet();
    strange.again().quiet();

    // Nor is a list the supervisor could not fill: what it holds is told, and
    // no idle session is called stopped.
    let mut part = City::new();
    let alone = part.hand("demo", "alone", "active");
    let person = part.hand("other", "with a person", "active");
    part.harness(&alone, "idle", 0, true);
    let row = json!({"items":[{"session_id":format!("s-{person}"), "request_id":"r-2"}],
        "partial":true});
    part.t.supervisor.pending_body("city", &row.to_string());
    part.blind = Some("prompt");
    let run = part.run();
    assert_eq!(
        run.to("liaison"),
        [format!("A prompt waits in session {person}.")]
    );
    assert!(run.to("mayor").is_empty(), "{:?}", run.letters);
    part.again().quiet();
    // The wait it did list counts: the first empty list after it is not yet
    // believed.
    part.t.supervisor.pending("city", &[], PROMPT_MARKER);
    part.again().quiet();

    // Nor one that is empty the first time after it held a wait.
    let mut gone = City::new();
    let alone = gone.hand("demo", "alone", "active");
    gone.harness(&alone, "idle", 0, true);
    let id = format!("s-{alone}");
    gone.t
        .supervisor
        .pending("city", &[(id.as_str(), "r-1")], PROMPT_MARKER);
    gone.run();
    gone.blind = Some("prompt");
    let none = json!({"items":[], "partial":true}).to_string();
    gone.t.supervisor.pending_body("city", &none);
    gone.again().quiet();
    gone.t.supervisor.pending("city", &[], PROMPT_MARKER);
    gone.again().quiet();
    gone.blind = None;
    assert!(!gone.again().to("mayor").is_empty());
}

#[test]
fn a_hand_with_no_record_and_one_long_on_the_liaison_are_told() {
    let mut city = City::new();
    let alias = city.hand("demo", "alone", "active");
    city.comments[0].1 = json!([]);
    city.run()
        .tells(&[&format!("Hand {alias} has no charge's record")]);

    let mut waits = City::new();
    let alias = waits.hand("demo", "alone", "active");
    waits.bead("wm-demo")["metadata"]["weforge.wait.on"] = json!("liaison");
    waits.run().quiet();
    waits.after(115).quiet();
    waits.after(10).tells(&[&format!(
        "Hand {alias} has waited on the liaison for 2 hours."
    )]);
}

// Dates, guards and other projects.

#[test]
fn a_date_that_came_is_told_once_and_again_at_a_new_date() {
    let mut city = City::new();
    city.beads.push(
        json!({"id":"wm-due", "status":"open", "due_at":at(365), "title":"look",
        "labels":["demo"]}),
    );
    city.run().quiet();
    city.again()
        .tells(&["demo: a dated check in weforge-method came due", ": look."]);
    city.again().quiet();
    city.bead("wm-due")["due_at"] = json!(at(366));
    city.again().tells(&["came due"]);
    // A deferred bead's date comes too.
    city.bead("wm-due")["status"] = json!("deferred");
    city.bead("wm-due")["due_at"] = json!(at(367));
    city.again().tells(&["came due"]);
}

#[test]
fn a_check_down_is_told_but_for_the_alarm_s_and_the_proposals() {
    let mut city = City::new();
    city.t.h.link("curl");
    let key = city.t.h.root.path().join("checks-key");
    fs::write(&key, "synthetic-key\n").unwrap();
    city.env
        .push(("WEFORGE_WAKE_CHECKS_KEY", key.display().to_string()));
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
    let checks = json!({"checks":[{"name":"machine", "status":"down"},
        {"name":"site", "status":"down"}, {"name":"city-alarm", "status":"down"},
        {"name":"mayor-escalation", "status":"down"}, {"name":"fine", "status":"up"}]});
    city.t.answers.insert(
        json!(["curl", args]).to_string(),
        json!([{"stdout":checks.to_string()}]),
    );
    assert_eq!(
        city.run().to("mayor"),
        ["machine", "site"].map(|name| format!("Healthchecks says a check is down: {name}."))
    );
}

#[test]
fn a_disk_that_is_full_is_told_once() {
    let mut city = City::new();
    // A file system that reports no blocks reads as full.
    city.settings("[watch]\ndisks = [\"/proc\"]\n");
    city.run().tells(&["The disk of /proc is 100% full."]);
    city.again().quiet();
}

#[test]
fn an_order_that_fails_three_runs_in_a_row_is_told() {
    let mut city = City::new();
    city.run();
    for run in 1..=3 {
        city.event("order.completed", "bridge", json!({}));
        city.event("order.skipped", "bridge", json!({}));
        let told = city.again();
        match run {
            3 => told.tells(&["The order bridge has failed or done only a part"]),
            _ => told.quiet(),
        }
    }
    let mut healed = City::new();
    healed.run();
    for _ in 0..2 {
        healed.event("order.failed", "bridge", json!({}));
    }
    healed.event("order.completed", "bridge", json!({}));
    healed.event("order.failed", "bridge", json!({}));
    healed.again().quiet();

    // A controller that started before the first run has its grace all the same.
    let mut young = City::new();
    young.event("controller.started", "city", json!({}));
    young.run();
    for _ in 0..3 {
        young.event("order.failed", "bridge", json!({}));
    }
    young.again().quiet();
}

#[test]
fn a_public_output_overdue_is_told() {
    let mut city = City::new();
    let mark = city.t.h.root.path().join("mark");
    city.settings(&format!(
        "[watch]\npublished = {{ mark = \"{}\", within = \"1h\" }}\n",
        mark.display()
    ));
    city.run().quiet();
    city.after(55).quiet();
    city.after(10).tells(&[
        "A public output is overdue: ",
        "/mark was not touched in time.",
    ]);
}

#[test]
fn a_slow_controller_is_told() {
    let mut city = City::new();
    let segment = city
        .t
        .city
        .join(".gc/runtime/session-reconciler-trace/segments/2026/11/11");
    fs::create_dir_all(&segment).unwrap();
    let tick = |duration: u64| {
        format!(
            "{}\n",
            json!({"record_type":"cycle_result", "ts":at(355), "duration_ms":duration})
        )
    };
    fs::write(segment.join("segment-1.jsonl"), tick(80_000)).unwrap();
    city.run().quiet();
    fs::write(segment.join("segment-1.jsonl"), tick(95_000)).unwrap();
    city.again().tells(&["The controller is slow"]);
    // An hour with no tick on record is no recovery.
    fs::write(segment.join("segment-1.jsonl"), "").unwrap();
    city.again().quiet();
    city.again().quiet();
    fs::write(segment.join("segment-1.jsonl"), tick(95_000)).unwrap();
    city.again().quiet();
}

#[test]
fn mail_no_session_will_take_is_told_once() {
    let mut city = City::new();
    city.mail.push(
        json!({"id":"wm-mail", "assignee":"gone", "created_at":at(300),
        "metadata":{"from":"mayor"}}),
    );
    city.run()
        .tells(&["Mail stands at an address no open session answers."]);
    city.again().quiet();
    let listed = city.program(&["list", "--json"], &[]);
    let listed: Value = serde_json::from_slice(&listed.stdout).unwrap();
    let row = json!({"id":"wm-mail", "to":"gone", "from":"mayor", "age_seconds":3900});
    assert_eq!(listed["letters"], json!([row]));
    // A new one behind it is news of its own.
    city.mail.push(
        json!({"id":"wm-next", "assignee":"gone", "created_at":at(300),
        "metadata":{"from":"mayor"}}),
    );
    city.again()
        .tells(&["Mail stands at an address no open session answers."]);

    // One found while an older letter is still unsent does not fold into it.
    let mut unsent = City::new();
    let file = unsent.t.state.join("watch-letters.txt");
    fs::create_dir_all(&file).unwrap();
    for id in ["wm-mail", "wm-next"] {
        unsent
            .mail
            .push(json!({"id":id, "assignee":"gone", "created_at":at(300),
            "metadata":{"from":"mayor"}}));
        assert_eq!(unsent.program(&[], &[]).status.code(), Some(1));
        unsent.minute += 5;
    }
    fs::remove_dir(&file).unwrap();
    assert_eq!(unsent.run().to("mayor").len(), 2);
}

#[test]
fn a_settings_file_that_cannot_be_read_empties_nothing_and_is_told() {
    let mut city = City::new();
    let disk = "[watch]\ndisks = [\"/proc\"]\n";
    city.settings(disk);
    city.run().tells(&["The disk of /proc"]);
    city.settings("[watch");
    city.blind = Some("settings");
    city.again().quiet();
    city.after(15)
        .tells(&["cannot judge its case \"settings\""]);
    assert_eq!(city.record()["useful_at"], at(city.minute).as_str());
    city.settings(disk);
    city.blind = None;
    city.again().quiet();
}

#[test]
fn another_project_s_message_is_told_once_and_once_more_after_six_hours() {
    let mut city = City::new();
    let program = city.t.h.root.path().join("messages");
    let messages = city.t.h.root.path().join("messages.jsonl");
    stand_in(&program, &format!("cat {}\n", messages.display()));
    city.settings(&format!("[watch]\nmessages = \"{}\"\n", program.display()));
    let write = |list: &[(&str, bool, bool)]| {
        let lines: String = list
            .iter()
            .map(|(id, mine, read)| format!("{}\n", json!({"id":id, "mine":mine, "read":read})))
            .collect();
        fs::write(&messages, lines).unwrap();
    };
    let called = "Another project wrote, and its message is unread.";
    write(&[("own-1", true, false), ("old-1", false, true)]);
    city.run().quiet();
    write(&[("in-1", false, false), ("in-2", false, false)]);
    assert_eq!(city.again().to("liaison"), [called]);
    // Reading one of two is no arrival.
    write(&[("in-1", false, true), ("in-2", false, false)]);
    city.again().quiet();
    // An arrival while one is unread is.
    write(&[("in-2", false, false), ("in-3", false, false)]);
    assert_eq!(city.again().to("liaison"), [called]);
    assert_eq!(
        city.after(6 * 60).to("liaison"),
        ["A message from another project is still unread after 6 hours."]
    );
    city.again().quiet();
    // A list that is empty once is unread, and keeps since when each was found.
    let since = fs::read_to_string(city.state()).unwrap();
    write(&[]);
    city.blind = Some("other");
    city.again().quiet();
    let state = fs::read_to_string(city.state()).unwrap();
    let kept = |state: &str| serde_json::from_str::<Value>(state).unwrap()["since"].clone();
    assert_eq!(kept(&state), kept(&since));
    assert!(!state.contains("in-2"), "{state}");
}

// Proposals.

/// The city's beads as the watcher lists them, asked of the store itself.
const HELD: [&str; 8] = [
    "list",
    "-n",
    "0",
    "--include-ephemeral",
    "--exclude-type",
    "session,message",
    "--status",
    "open,in_progress,blocked,deferred",
];
/// The line a city sets for silence to pass a proposal.
const LINE: &str = "[autonomy]\nproposal_deadline = \"72h\"\n";
/// The minute of a proposal's deadline, sent at the first run's minute.
const DEADLINE_AT: u64 = 360 + 72 * 60;
/// The minute of its reminder, at two thirds of its time.
const REMINDER_AT: u64 = 360 + 48 * 60;

impl City {
    /// A city that keeps proposals in a store of its own, with the line, a
    /// check that takes its pings and a watcher that is live.
    fn with_proposals() -> Self {
        let mut city = Self::new();
        fs::remove_file(city.t.h.bin.join("bd")).unwrap();
        let real = RealCity::new();
        // A city's list is never empty of all but its proposals.
        real.bd_as(
            "channel-test",
            &["create", "--title", "Keep", "--type", "task"],
        );
        city.t.city = real.path.clone();
        city.t.state = real.path.join(".gc/runtime/packs/weforge-method");
        let gc = real.path.join(".gc");
        fs::create_dir_all(gc.join("runtime/session-reconciler-trace/segments")).unwrap();
        fs::create_dir_all(&city.t.state).unwrap();
        fs::write(gc.join("events.jsonl"), "").unwrap();
        let name = real.path.file_name().unwrap().to_str().unwrap();
        city.t.supervisor.pending(name, &[], PROMPT_MARKER);
        city.env.push(("HOME", real.path.display().to_string()));
        city.env.push(("BEADS_ACTOR", "order:watch".into()));
        for reader in ["mayor", "liaison"] {
            let args = ["mail", "send", reader, "--notify", "--from", "controller"];
            let args = [&args[..], &["--dedup", "*", "-s", "*", "-m", "*"]].concat();
            city.answer_instead(&args, json!({"stdout":""}));
        }
        let check = StubEndpoint::new();
        check.ping_file(&real.path, "escalation");
        city.proposals = Some((real, check));
        city.live(LINE);
        city
    }

    fn store_city(&self) -> &RealCity {
        &self.proposals.as_ref().unwrap().0
    }

    /// The pings the proposals' check has taken.
    fn pings(&self) -> usize {
        self.proposals.as_ref().unwrap().1.requests().len()
    }

    fn ping_file(&self) -> PathBuf {
        let real = self.store_city();
        self.proposals
            .as_ref()
            .unwrap()
            .1
            .ping_file(&real.path, "escalation")
    }

    /// Settings that begin with `autonomy`, name the check and make the
    /// watcher live.
    fn live(&self, autonomy: &str) {
        let file = self.ping_file();
        self.settings(&format!(
            "{autonomy}[channel]\nescalation_ping = \"{}\"\n[watch]\nlive = true\n",
            file.display()
        ));
    }

    /// A proposal of `slug`, recorded now and delivered to no one yet.
    fn propose(&self, slug: &str) -> String {
        let ask = Proposal::from_tool(&json!({
            "slug": slug,
            "position": "Built.",
            "proposal": "Merge it.",
            "options": [
                {"label": "Merge now", "tradeoff": "Unblocks."},
                {"label": "Wait", "tradeoff": "Costs a day."},
            ],
            "reason": "The review found nothing.",
        }))
        .unwrap();
        let real = self.store_city();
        let context = Context {
            city: real.path.clone(),
            ping_file: None,
            env: real.env.clone(),
            now: Utc::parse(&at(self.minute)).unwrap(),
        };
        let carrier = Healthchecks {
            ping_file: self.ping_file(),
            env: real.env.clone(),
            pause: Duration::from_millis(1),
            deadline: None,
        };
        send_with(&ask, &context, &carrier).unwrap().bead
    }

    fn proposal(&self, id: &str) -> Bead {
        let real = self.store_city();
        let store = Store::new(&real.path, &real.env);
        let open = store.open_escalations().unwrap();
        let closed = store.closed_escalations_since(Utc(0)).unwrap();
        let bead = open.into_iter().chain(closed).find(|bead| bead.id == id);
        bead.unwrap()
    }

    fn set(&self, id: &str, key: &str, value: &str) {
        let pair = format!("{key}={value}");
        self.store_city()
            .bd_as("channel-test", &["update", id, "--set-metadata", &pair]);
    }

    /// The lines of the letters a live watcher sent the Mayor at this run.
    #[track_caller]
    fn mayor_hears(&mut self, minutes: u64) -> Vec<String> {
        let before = self.t.calls().len();
        self.minute += minutes;
        let out = self.program(&[], &[]);
        assert_eq!(
            out.status.code(),
            Some(0),
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let calls = self.t.calls();
        calls[before..]
            .iter()
            .filter(|call| call[0] == "mail" && call[2] == "mayor")
            .flat_map(|call| {
                let body = call.last().unwrap();
                let lines = body.lines().take_while(|line| !line.is_empty());
                lines.map(str::to_owned).collect::<Vec<_>>()
            })
            .collect()
    }

    /// Run until the minute `minute`, which must tell the Mayor nothing.
    #[track_caller]
    fn quiet_until(&mut self, minute: u64) {
        let lines = self.mayor_hears(minute - self.minute);
        assert!(lines.is_empty(), "{lines:?}");
    }
}

fn about(lines: &[String]) -> Vec<&str> {
    let proposals = lines.iter().filter(|line| line.starts_with("merge: "));
    proposals.map(String::as_str).collect()
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn a_live_watcher_delivers_reminds_and_passes_a_proposal_once() {
    let mut city = City::with_proposals();
    city.session("liaison", "active");
    let id = city.propose("merge");
    // A running liaison has its quarter hour to take it.
    city.quiet_until(370);
    assert_eq!(city.pings(), 0);
    city.quiet_until(375);
    let bead = city.proposal(&id);
    assert_eq!(bead.meta_text(DELIVERED_BY).as_deref(), Some("watcher"));
    assert_eq!(city.pings(), 2);
    city.quiet_until(REMINDER_AT - 5);
    assert_eq!(city.pings(), 2);
    city.quiet_until(REMINDER_AT);
    assert!(city.proposal(&id).meta_text(REMINDED_AT).is_some());
    assert_eq!(city.pings(), 4);
    let lines = city.mayor_hears(DEADLINE_AT - city.minute);
    assert_eq!(
        about(&lines),
        [format!(
            "merge: the proposal passed by lazy consensus at {}.",
            at(DEADLINE_AT)
        )]
    );
    assert!(city.proposal(&id).meta_text(PASSED_MAILED_AT).is_some());
    city.quiet_until(DEADLINE_AT + 5);
    city.quiet_until(DEADLINE_AT + 24 * 60);
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn a_pass_recorded_before_its_notice_was_saved_is_told_once() {
    let mut city = City::with_proposals();
    let id = city.propose("merge");
    city.quiet_until(375);
    // The run stops between the record of the pass and the save of its notice.
    let staged = city.t.state.join("watch.json.tmp");
    fs::create_dir(&staged).unwrap();
    city.minute = DEADLINE_AT;
    let out = city.program(&[], &[]);
    assert_eq!(out.status.code(), Some(1));
    assert!(city.proposal(&id).meta_text(PASSED_MAILED_AT).is_some());
    fs::remove_dir(&staged).unwrap();
    let lines = city.mayor_hears(5);
    assert_eq!(about(&lines).len(), 1, "{lines:?}");
    city.quiet_until(DEADLINE_AT + 10);
    city.quiet_until(DEADLINE_AT + 15);
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn an_answer_is_told_once_and_holds_the_pass_until_it_is_acknowledged() {
    let mut city = City::with_proposals();
    let id = city.propose("merge");
    city.quiet_until(375);
    // An order's comment and the Mayor's are no answer.
    city.store_city().comment(&id, "order:sweep", "Swept.");
    city.store_city().comment(&id, "mayor", "A note.");
    city.quiet_until(380);
    city.store_city().comment(&id, "pentaxis93", "Why now?");
    let lines = city.mayor_hears(5);
    assert_eq!(
        about(&lines),
        ["merge: pentaxis93 commented on the proposal."]
    );
    city.quiet_until(390);
    city.quiet_until(DEADLINE_AT + 5);
    assert!(city.proposal(&id).meta_text(PASSED_MAILED_AT).is_none());
    let real = city.store_city();
    let comments = Store::new(&real.path, &real.env).comments(&id).unwrap();
    let seen = comments.last().unwrap().created_at.plus(1).to_string();
    city.set(&id, ACKNOWLEDGED_AT, &seen);
    let lines = city.mayor_hears(5);
    assert_eq!(about(&lines).len(), 1, "{lines:?}");
    assert!(
        lines
            .iter()
            .any(|line| line.contains("passed by lazy consensus"))
    );
    city.quiet_until(DEADLINE_AT + 20);
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn a_close_by_another_than_the_mayor_is_told_though_it_came_between_runs() {
    let mut city = City::with_proposals();
    let theirs = city.propose("merge");
    let ours = city.propose("settled");
    city.quiet_until(375);
    city.set(&ours, "weforge.escalation.closed_by", "mayor");
    city.store_city().close(&ours, "Replaced.");
    city.store_city().close(&theirs, "No.");
    let lines = city.mayor_hears(5);
    assert_eq!(
        lines,
        ["merge: the proposal was closed, and not by you."],
        "{lines:?}"
    );
    city.quiet_until(385);
    // It stays in the list past the read's overlap, until it is acknowledged.
    city.quiet_until(3 * 60 + 385);
    let list = city.program(&["list"], &[]);
    assert!(String::from_utf8_lossy(&list.stdout).contains("closed, and not by you"));
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn a_silent_watcher_leaves_proposals_alone_and_tells_their_answers_to_its_file() {
    let mut city = City::with_proposals();
    let file = city.ping_file();
    city.settings(&format!(
        "{LINE}[channel]\nescalation_ping = \"{}\"\n",
        file.display()
    ));
    let id = city.propose("merge");
    city.store_city().comment(&id, "pentaxis93", "Why now?");
    city.run()
        .tells(&["merge: pentaxis93 commented on the proposal."]);
    city.after(DEADLINE_AT - city.minute + 5).quiet();
    assert_eq!(city.pings(), 0);
    let bead = city.proposal(&id);
    for key in [PINGED_AT, REPORTED_THROUGH, PASSED_MAILED_AT] {
        assert!(bead.meta_text(key).is_none(), "{key}");
    }
    // Going live, what only its file held is not yet reported to the Mayor.
    city.instead.retain(|(args, _)| args[2] != "mayor");
    city.live(LINE);
    city.minute += 5;
    assert_eq!(city.program(&[], &[]).status.code(), Some(1));
    assert!(city.proposal(&id).meta_text(REPORTED_THROUGH).is_none());
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn broken_settings_deliver_as_a_proposal_that_waits_and_pass_nothing() {
    let mut city = City::with_proposals();
    city.quiet_until(360);
    // Between proposals the check is kept up.
    assert_eq!(city.pings(), 1);
    city.settings("[watch");
    let id = city.propose("merge");
    city.blind = Some("settings");
    let before = city.pings();
    city.minute += 5;
    let out = city.program(&[], &[]);
    assert!(city.proposal(&id).meta_text(PINGED_AT).is_some(), "{out:?}");
    assert_eq!(city.proposal(&id).meta_bool(WAITS), Some(true));
    assert_eq!(city.pings(), before + 2);
    let lines = city.mayor_hears(15);
    assert!(
        lines.iter().any(|line| line.contains("\"settings\"")),
        "{lines:?}"
    );
    city.mayor_hears(DEADLINE_AT - city.minute + 60);
    assert!(city.proposal(&id).meta_text(PASSED_MAILED_AT).is_none());
    // Mended, it still waits, as it was delivered.
    city.live(LINE);
    city.blind = None;
    city.mayor_hears(5);
    assert!(city.proposal(&id).meta_text(PASSED_MAILED_AT).is_none());
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn a_check_that_takes_no_ping_is_not_a_useful_run_and_is_told() {
    let mut city = City::with_proposals();
    city.proposals.as_ref().unwrap().1.answer_always(500);
    city.blind = Some("proposals");
    city.quiet_until(360);
    assert_eq!(city.record().get("useful_at"), None);
    assert_eq!(city.record()["unjudged"][0]["case"], "proposals");
    let lines = city.mayor_hears(15);
    assert!(
        lines.iter().any(|line| line.contains("\"proposals\"")),
        "{lines:?}"
    );
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn a_watcher_waits_its_turn_and_sends_nothing_that_another_delivered() {
    let mut city = City::with_proposals();
    let id = city.propose("merge");
    let turn = fs::File::create(city.t.state.join("proposals.lock")).unwrap();
    turn.lock().unwrap();
    let mut run = city
        .command(&[], &[])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_secs(5));
    assert!(
        run.try_wait().unwrap().is_none(),
        "it did not wait its turn"
    );
    assert_eq!(city.pings(), 0);
    city.set(&id, PINGED_AT, &at(city.minute));
    drop(turn);
    assert!(run.wait().unwrap().success());
    assert_eq!(city.pings(), 0);
    assert!(city.proposal(&id).meta_text(DELIVERED_BY).is_none());
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn an_answer_on_a_proposal_the_mayor_has_closed_is_told_once() {
    let mut city = City::with_proposals();
    let told = city.propose("merge");
    let unseen = city.propose("settled");
    city.quiet_until(375);
    let answer = |city: &City, id: &str| {
        city.store_city().comment(id, "pentaxis93", "Why now?");
    };
    let close = |city: &City, id: &str| {
        city.set(id, "weforge.escalation.closed_by", "mayor");
        city.store_city().close(id, "Replaced.");
    };
    answer(&city, &told);
    assert_eq!(city.mayor_hears(5).len(), 1);
    // One closed after its answer was told, and one before anyone saw it.
    close(&city, &told);
    answer(&city, &unseen);
    close(&city, &unseen);
    assert_eq!(
        city.mayor_hears(5),
        ["settled: pentaxis93 commented on the proposal."]
    );
    for minute in [390, 395, 400, 405] {
        city.quiet_until(minute);
    }
    let list = city.program(&["list"], &[]);
    let list = String::from_utf8_lossy(&list.stdout);
    assert!(!list.contains("commented"), "{list}");
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn a_proposal_passes_though_the_city_names_no_check() {
    let mut city = City::with_proposals();
    let id = city.propose("merge");
    city.quiet_until(375);
    city.settings(&format!("{LINE}[watch]\nlive = true\n"));
    let lines = city.mayor_hears(DEADLINE_AT - city.minute);
    assert_eq!(about(&lines).len(), 1, "{lines:?}");
    assert!(city.proposal(&id).meta_text(PASSED_MAILED_AT).is_some());
}

#[test]
#[ignore = "needs bd 1.3.2, Dolt and curl on PATH"]
fn an_answer_in_the_acknowledgement_s_second_holds_until_the_mayor_is_told() {
    let mut city = City::with_proposals();
    let id = city.propose("merge");
    city.quiet_until(375);
    city.store_city().comment(&id, "pentaxis93", "Why now?");
    let real = city.store_city();
    let comments = Store::new(&real.path, &real.env).comments(&id).unwrap();
    city.set(&id, ACKNOWLEDGED_AT, &comments[0].created_at.to_string());
    // No letter reaches the Mayor, at this run or at the deadline's.
    let mail = city.instead.clone();
    city.instead.retain(|(args, _)| args[2] != "mayor");
    for minute in [380, 385, DEADLINE_AT] {
        city.minute = minute;
        assert_eq!(city.program(&[], &[]).status.code(), Some(1));
    }
    assert!(city.proposal(&id).meta_text(PASSED_MAILED_AT).is_none());
    city.instead = mail;
    // The letter goes, the next run records the report, and the one after
    // passes.
    assert_eq!(about(&city.mayor_hears(5)).len(), 1);
    city.quiet_until(DEADLINE_AT + 10);
    let lines = city.mayor_hears(5);
    assert!(
        lines.iter().any(|line| line.contains("lazy consensus")),
        "{lines:?}"
    );
}
