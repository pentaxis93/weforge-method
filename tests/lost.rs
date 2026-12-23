//! `gc weforge-method lost` lists the mail no session will take and the waits
//! that name nothing. Each scenario runs the program, `weforge-wake lost`, with
//! the test double linked as `gc` and a temporary city. The judgment itself is
//! tested beside it, in `src/wake/lost.rs`.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const NOW: &str = "2026-11-11T06:00:00Z";
const BEADS: &str = "open,in_progress,blocked,deferred";

struct LostTest {
    h: Harness,
    city: PathBuf,
    answers: Map<String, Value>,
}

impl LostTest {
    /// A city with one rig, whose store holds `beads`, and the open `mail`.
    fn new(beads: Value, mail: Value) -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        let mut t = Self {
            h,
            city,
            answers: Map::new(),
        };
        t.answer(
            &["rig", "list", "--json"],
            json!({"rigs": [{"name": "weforge", "prefix": "wf", "hq": true},
                {"name": "weforge-method", "prefix": "wm", "hq": false}]}),
        );
        t.answer(
            &[
                "bd",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--exclude-type",
                "session,message",
                "--status",
                BEADS,
            ],
            json!([]),
        );
        t.answer(
            &[
                "bd",
                "--rig",
                "weforge-method",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--exclude-type",
                "session,message",
                "--status",
                BEADS,
            ],
            beads.clone(),
        );
        // The queue is read as the card reads it: the rigs again, every bead
        // of each scope, and the sessions.
        t.again(&["rig", "list", "--json"]);
        t.answer(&["bd", "list", "--all", "--json", "-n", "0"], json!([]));
        t.answer(
            &[
                "bd",
                "--rig",
                "weforge-method",
                "list",
                "--all",
                "--json",
                "-n",
                "0",
            ],
            beads,
        );
        t.answer(&["session", "list", "--json"], json!({"sessions": []}));
        t.answer(
            &[
                "bd", "list", "--json", "-n", "0", "--type", "message", "--status", "open",
            ],
            mail,
        );
        t.answer(
            &sessions("open", None),
            json!([{"id": "wf-wisp-new", "metadata": {"alias": "rig/weforge-method.change",
                "session_name": "s-wf-wisp-new"}}]),
        );
        t
    }

    fn answer(&mut self, args: &[&str], rows: Value) {
        let mut full = vec!["--city", self.city.to_str().unwrap()];
        full.extend_from_slice(args);
        self.answers.insert(
            json!(["gc", full]).to_string(),
            json!([{"stdout": rows.to_string()}]),
        );
    }

    /// Answer the call of `args` once more, as it was answered.
    fn again(&mut self, args: &[&str]) {
        let mut full = vec!["--city", self.city.to_str().unwrap()];
        full.extend_from_slice(args);
        let key = json!(["gc", full]).to_string();
        let answers = self.answers[&key].as_array().unwrap().clone();
        self.answers[&key] = json!([answers[0], answers[0]]);
    }

    fn run(&self, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("WEFORGE_NOW".into(), NOW.into());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        Command::new(
            Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-wake"),
        )
        .arg("lost")
        .args(args)
        .current_dir(&self.city)
        .env_clear()
        .envs(env)
        .output()
        .unwrap()
    }
}

/// The read of the session beads in `status`, of `ids` alone where it names any.
fn sessions<'a>(status: &'a str, ids: Option<&'a str>) -> Vec<&'a str> {
    let mut args = vec![
        "bd",
        "list",
        "--json",
        "-n",
        "0",
        "--include-ephemeral",
        "--type",
        "session",
        "--status",
        status,
    ];
    args.extend(ids.into_iter().flat_map(|ids| ["--id", ids]));
    args
}

/// A letter to a closed session whose alias another session now holds, one to
/// an alias no session holds, and a mail the open session can take.
fn standing() -> LostTest {
    let mail = |id: &str, to: &str, at: &str| json!({"id": id, "assignee": to, "created_at": at, "metadata": {"from": "mayor"}});
    let mut t = LostTest::new(
        json!([{"id": "wm-bare", "status": "blocked", "issue_type": "task",
            "labels": ["a-change", "member:weforge-method"],
            "updated_at": "2026-11-11T03:00:00Z"}]),
        json!([
            mail("wf-m1", "wf-wisp-old", "2026-11-09T05:00:00Z"),
            mail("wf-m2", "weforge-method.gone", "2026-11-11T05:00:00Z"),
            mail("wf-m3", "rig/weforge-method.change", "2026-11-01T05:00:00Z"),
        ]),
    );
    t.answer(
        &sessions("closed", Some("wf-wisp-old")),
        json!([{"id": "wf-wisp-old", "metadata": {"alias": "rig/weforge-method.change"}}]),
    );
    t
}

fn success(output: &Output) -> String {
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stderr.is_empty());
    String::from_utf8(output.stdout.clone()).unwrap()
}

#[test]
fn each_letter_and_wait_is_listed_with_its_facts() {
    let t = standing();
    let out = success(&t.run(&[]));
    let lines: Vec<Vec<&str>> = out
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();
    assert_eq!(
        lines,
        [
            vec![
                "letter",
                "wf-m1",
                "to",
                "wf-wisp-old",
                "from",
                "mayor",
                "2d",
                "now",
                "rig/weforge-method.change"
            ],
            vec![
                "letter",
                "wf-m2",
                "to",
                "weforge-method.gone",
                "from",
                "mayor",
                "1h"
            ],
            vec![
                "wait",
                "weforge-method",
                "wm-bare",
                "blocked",
                "3h",
                "a-change",
                "blocked"
            ],
        ]
    );
    // It reads, and writes nothing: no mail, no nudge, no state of the wake.
    for call in t.h.calls() {
        let args = call["argv"].as_array().unwrap();
        assert!(
            args[2] == "rig" || args.iter().any(|arg| arg == "list"),
            "{call}"
        );
    }
    assert!(!t.city.join(".gc").exists());
}

#[test]
fn the_list_is_json_with_its_flag() {
    let t = standing();
    let out = success(&t.run(&["--json"]));
    assert_eq!(
        serde_json::from_str::<Value>(&out).unwrap(),
        json!({
            "letters": [
                {"id": "wf-m1", "to": "wf-wisp-old", "from": "mayor",
                 "age_seconds": 176_400, "now": "rig/weforge-method.change"},
                {"id": "wf-m2", "to": "weforge-method.gone", "from": "mayor",
                 "age_seconds": 3_600, "now": null},
            ],
            "waits": [
                {"scope": "weforge-method", "id": "wm-bare", "status": "blocked",
                 "age_seconds": 10_800, "slug": "a-change", "class": "blocked"},
            ],
            "changes": [],
            "epics": [],
        })
    );
}

#[test]
fn a_letter_is_listed_where_the_closed_session_cannot_be_read() {
    let mut t = standing();
    let mut full = vec!["--city", t.city.to_str().unwrap()];
    let read = sessions("closed", Some("wf-wisp-old"));
    full.extend(&read);
    let key = json!(["gc", full]).to_string();
    t.answers
        .insert(key, json!([{"code": 1, "stderr": "store unavailable"}]));
    let output = t.run(&[]);
    assert_eq!(output.status.code(), Some(0));
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(
        out.contains("wf-m1") && !out.contains("rig/weforge-method.change"),
        "{out}"
    );
}

#[test]
fn a_letter_names_only_a_session_that_holds_the_alias_now() {
    // The closed session's alias is among another's earlier ones alone.
    let mut t = standing();
    t.answer(
        &sessions("open", None),
        json!([{"id": "wf-wisp-new", "metadata": {"alias": "rig/weforge-method.other",
            "alias_history": "rig/weforge-method.change"}}]),
    );
    let out = success(&t.run(&["--json"]));
    let listed: Value = serde_json::from_str(&out).unwrap();
    assert_eq!(listed["letters"][0]["id"], "wf-m1");
    assert_eq!(listed["letters"][0]["now"], Value::Null);
}

#[test]
fn a_row_that_cannot_be_judged_fails_once_the_rest_is_listed() {
    let mut t = standing();
    t.answer(
        &[
            "bd", "list", "--json", "-n", "0", "--type", "message", "--status", "open",
        ],
        json!([{"id": "wf-m2", "assignee": "gone", "created_at": "2026-11-11T05:00:00Z"},
            {"id": "wf-m4", "assignee": "gone"}]),
    );
    let output = t.run(&[]);
    assert_eq!(output.status.code(), Some(1));
    let out = String::from_utf8_lossy(&output.stdout);
    assert!(out.contains("wf-m2") && out.contains("wm-bare"), "{out}");
}

#[test]
fn the_limit_is_the_one_the_city_gives_the_sweep() {
    // The younger letter is an hour old, and the wait three.
    let t = standing();
    fs::write(
        t.city.join("city.toml"),
        "[[orders.overrides]]\nname = \"wake-sweep\"\ninterval = \"4m\"\n\
         [[orders.overrides]]\nname = \"wake-sweep\"\n\
         [orders.overrides.env]\nWEFORGE_WAKE_QUIET = \"5m\"\n\
         [[orders.overrides]]\nname = \"wake-sweep\"\n\
         [orders.overrides.env]\nWEFORGE_WAKE_QUIET = \"120m\"\n",
    )
    .unwrap();
    let out = success(&t.run(&[]));
    assert!(
        out.contains("wf-m1") && out.contains("wm-bare") && !out.contains("wf-m2"),
        "{out}"
    );
}

#[test]
fn the_limit_is_the_settings_file_s_where_no_variable_is_set() {
    // The younger letter is an hour old, and the wait three.
    let t = standing();
    fs::write(t.city.join("weforge.toml"), "[wake]\nquiet = \"2h\"\n").unwrap();
    let out = success(&t.run(&[]));
    assert!(
        out.contains("wf-m1") && out.contains("wm-bare") && !out.contains("wf-m2"),
        "{out}"
    );
    // What `city.toml` gives the sweep's order is a variable that is set.
    fs::write(
        t.city.join("city.toml"),
        "[[orders.overrides]]\nname = \"wake-sweep\"\n\
         [orders.overrides.env]\nWEFORGE_WAKE_QUIET = \"5m\"\n",
    )
    .unwrap();
    assert!(success(&t.run(&[])).contains("wf-m2"));
}

#[test]
fn a_city_with_nothing_lost_lists_nothing() {
    let t = LostTest::new(json!([]), json!([]));
    assert_eq!(success(&t.run(&[])).lines().count(), 1);
    let t = LostTest::new(json!([]), json!([]));
    assert_eq!(
        serde_json::from_str::<Value>(&success(&t.run(&["--json"]))).unwrap(),
        json!({"letters": [], "waits": [], "changes": [], "epics": []})
    );
}

/// A city with a change whose part records no order, one whose epic has two
/// plain labels, and an epic that is outside the loop.
fn stranded() -> LostTest {
    let epic = |id: &str, labels: Value| {
        json!({"id": id, "status": "open", "issue_type": "epic", "priority": 2,
            "title": "a title", "labels": labels})
    };
    let build = |of: &str| {
        json!({"id": format!("{of}.1"), "status": "open", "issue_type": "task",
            "labels": ["phase:build"], "parent": of})
    };
    let part = json!({"id": "wm-p", "status": "open", "issue_type": "epic", "priority": 2,
        "labels": ["a-change", "member:weforge-method"],
        "metadata": {"weforge.plan.part": "1"},
        "updated_at": "2026-11-11T05:59:00Z"});
    let mut t = LostTest::new(json!([part]), json!([]));
    t.answer(
        &["bd", "list", "--all", "--json", "-n", "0"],
        json!([
            epic("wf-a", json!(["a-change"])),
            build("wf-a"),
            epic("wf-two", json!(["one-slug", "another"])),
            build("wf-two"),
            epic("wf-out", json!(["outside-it"])),
        ]),
    );
    t
}

#[test]
fn each_change_with_a_finding_is_listed_with_its_remedy() {
    let out = success(&stranded().run(&[]));
    let mut lines: Vec<&str> = out.lines().collect();
    lines.sort_unstable();
    assert_eq!(
        lines,
        [
            "feature  a-change  order  part 1, weforge-method  record it from the plan, `wait --for` or `--for-none`",
            "feature  wf-two  slug-label  -  leave the epic one plain label, its slug",
        ]
    );
}

#[test]
fn the_json_gives_each_finding_and_where_each_epic_stands() {
    let t = stranded();
    let listed: Value = serde_json::from_str(&success(&t.run(&["--json"]))).unwrap();
    let mut changes = listed["changes"].as_array().unwrap().clone();
    changes.sort_by_key(|change| change["epic"].as_str().unwrap().to_owned());
    assert_eq!(
        json!(changes),
        json!([
            {"slug": "a-change", "epic": "wf-a", "class": "order",
             "parts": ["part 1, weforge-method"],
             "remedy": "record it from the plan, `wait --for` or `--for-none`"},
            {"slug": null, "epic": "wf-two", "class": "slug-label", "parts": [],
             "remedy": "leave the epic one plain label, its slug"},
        ])
    );
    let mut epics = listed["epics"].as_array().unwrap().clone();
    epics.sort_by_key(|epic| epic["id"].as_str().unwrap().to_owned());
    assert_eq!(
        json!(epics),
        json!([
            {"id": "wf-a", "place": "change"},
            {"id": "wf-out", "place": "outside"},
            {"id": "wf-two", "place": "change"},
        ])
    );
    // It reads, and writes nothing.
    assert!(!t.city.join(".gc").exists());
    for call in t.h.calls() {
        let args = call["argv"].as_array().unwrap();
        assert!(
            args[2] == "rig" || args.iter().any(|arg| arg == "list"),
            "{call}"
        );
    }
}

#[test]
fn a_bead_that_waits_on_one_that_can_still_end_is_not_listed() {
    let waiting = |id: &str, on: &str| {
        json!({"id": id, "status": "blocked", "issue_type": "task",
            "metadata": {"weforge.wait.for": on}, "updated_at": "2026-11-11T03:00:00Z"})
    };
    let open = json!({"id": "wm-open", "status": "open", "issue_type": "task",
        "updated_at": "2026-11-11T03:00:00Z"});
    let beads = json!([
        waiting("wm-waits", "wm-open:closed"),
        // Closed without a merge, and in no store: neither can be met.
        waiting("wm-broken", "wm-shut:merged"),
        waiting("wm-nowhere", "wm-absent:closed"),
        open,
    ]);
    let mut t = LostTest::new(beads.clone(), json!([]));
    let mut all = beads.as_array().unwrap().clone();
    all.push(
        json!({"id": "wm-shut", "status": "closed", "issue_type": "task",
        "close_reason": "Withdrawn"}),
    );
    t.answer(
        &[
            "bd",
            "--rig",
            "weforge-method",
            "list",
            "--all",
            "--json",
            "-n",
            "0",
        ],
        json!(all),
    );
    let out = success(&t.run(&[]));
    let mut ids: Vec<&str> = out
        .lines()
        .filter_map(|line| line.split_whitespace().nth(2))
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, ["wm-broken", "wm-nowhere"], "{out}");
}

#[test]
fn a_read_that_fails_exits_1_and_no_city_exits_2() {
    let mut t = LostTest::new(json!([]), json!([]));
    t.answers.clear();
    assert_eq!(t.run(&[]).status.code(), Some(1));
    let output = Command::new(
        Path::new(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-wake"),
    )
    .arg("lost")
    .env_clear()
    .envs(t.h.env())
    .output()
    .unwrap();
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn the_command_has_its_help_and_its_launcher() {
    let command = Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/lost");
    let help = fs::read_to_string(command.join("help.md")).expect("commands/lost/help.md");
    assert!(!help.trim().is_empty());
    let launcher = fs::read_to_string(command.join("run.sh")).expect("commands/lost/run.sh");
    assert!(launcher.contains("weforge-wake lost"), "{launcher}");
}
