//! `gc weforge-method stop` closes a build whole: its root, its publish helper
//! and its item workflows, then releases the tasks the drain had reserved. Each
//! scenario runs through the launcher `commands/stop/run.sh`, which finds the
//! program by name, with the test double standing in for `gc` (answers mode).

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const RIG: &str = "rig";
const ROOT: &str = "wf-root";
const DRAIN: &str = "wf-drain";
const HELPER: &str = "wf-help";
const ITEMS: [&str; 3] = ["wf-i1", "wf-i2", "wf-i3"];
const MEMBERS: [&str; 3] = ["wf-t1", "wf-t2", "wf-t3"];
const RESERVATION: &str = "gc.exclusive_drain_reservation";
const STOPPED: &str = "Stopped with its build by weforge-stop";

fn bead(id: &str, status: &str, metadata: Value) -> Value {
    json!({"id": id, "title": id, "status": status, "metadata": metadata})
}

/// A bead the sweep finds, in the status and with the metadata given.
fn swept(id: &str, status: &str, metadata: Value) -> Value {
    bead(id, status, metadata)
}

/// What the city holds: the build, its helper, its item workflows, the tasks
/// and what the sweep finds. A test changes the fields it cares about.
struct Fixture {
    h: Harness,
    city: String,
    /// The status of the helper root; `None` when the build has no helper.
    helper: Option<&'static str>,
    helper_session: Option<&'static str>,
    items: [&'static str; 3],
    /// What each task's `gc.exclusive_drain_reservation` names, if anything.
    reservations: [Option<&'static str>; 3],
    /// Beads the sweep lists, by the `--metadata-field` that finds them.
    sweep: Vec<(String, Value)>,
    /// Beads that are open under a root before its delete, by the
    /// `--metadata-field` that finds them. The delete closes them: the sweep
    /// lists them closed.
    children: Vec<(String, Value)>,
    /// The drain's `gc.drain_manifest.v1`, when it is not the three-row one.
    manifest: Option<String>,
    /// The rigs `gc rig list --json` answers.
    rigs: Value,
    /// The root's kind; a build root is a `workflow`.
    root_kind: &'static str,
    /// Whether the build holds a drain bead.
    drain: bool,
    /// A call that fails, by the arguments after `--city <city>`, with stderr.
    failing: Option<(Vec<String>, &'static str)>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        Fixture {
            h,
            city: city.display().to_string(),
            helper: Some("open"),
            helper_session: None,
            items: ["open"; 3],
            reservations: [Some(DRAIN); 3],
            sweep: Vec::new(),
            children: Vec::new(),
            manifest: None,
            rigs: json!([{"name": RIG, "prefix": "wf"}]),
            root_kind: "workflow",
            drain: true,
            failing: None,
        }
    }

    /// The canned answers: the build as the city holds it before the stop,
    /// and what each list finds afterwards.
    fn answers(&self) -> Map<String, Value> {
        let mut answers = Map::new();
        let mut put = |args: &[&str], stdout: String, stderr: &str, code: i64| {
            let mut full = vec!["--city".to_string(), self.city.clone()];
            full.extend(args.iter().map(|arg| arg.to_string()));
            let key = serde_json::to_string(&json!(["gc", full])).unwrap();
            answers
                .entry(key)
                .or_insert_with(|| json!([]))
                .as_array_mut()
                .unwrap()
                .push(json!({"stdout": stdout, "stderr": stderr, "code": code}));
        };
        let bd = |rest: &[&str]| {
            let mut args = vec!["bd", "--rig", RIG];
            args.extend(rest);
            args.into_iter().map(String::from).collect::<Vec<_>>()
        };

        put(
            &["rig", "list", "--json"],
            json!({"ok": true, "rigs": self.rigs}).to_string(),
            "",
            0,
        );
        let mut root = json!({"gc.kind": self.root_kind});
        if self.helper.is_some() {
            root["weforge.publish.helper_root"] = json!(HELPER);
        }
        put(
            &strs(&bd(&["show", ROOT, "--json"])),
            json!([bead(ROOT, "open", root)]).to_string(),
            "",
            0,
        );

        let rows: Vec<Value> = ITEMS
            .iter()
            .zip(MEMBERS)
            .enumerate()
            .map(|(index, (item, member))| {
                json!({"index": index, "member_id": member, "item_root_id": item, "status": "wired"})
            })
            .collect();
        let manifest = self
            .manifest
            .clone()
            .unwrap_or_else(|| json!({"version": 1, "rows": rows}).to_string());
        let drain = bead(
            DRAIN,
            "open",
            json!({
                "gc.kind": "drain",
                "gc.root_bead_id": ROOT,
                "gc.drain_manifest.v1": manifest,
            }),
        );
        let step = bead(
            "wf-step",
            "open",
            json!({"gc.kind": "scope", "gc.root_bead_id": ROOT}),
        );
        let under_root = if self.drain {
            json!([step, drain])
        } else {
            json!([step])
        };
        let field = |name: &str, id: &str| format!("{name}={id}");
        // The children of a root that are open before its delete, and closed
        // by it.
        let open_children = |field: &str| -> Vec<Value> {
            self.children
                .iter()
                .filter(|(wanted, _)| wanted == field)
                .map(|(_, bead)| bead.clone())
                .collect()
        };
        let closed_children = |field: &str| -> Vec<Value> {
            open_children(field)
                .into_iter()
                .map(|mut bead| {
                    bead["status"] = json!("closed");
                    bead
                })
                .collect()
        };
        let list = |field: &str| {
            bd(&[
                "list",
                "--all",
                "--json",
                "-n",
                "0",
                "--metadata-field",
                field,
            ])
        };
        // The build root is listed three times: before the stop, to find the
        // drain; just before its delete, for what is open under it; and after
        // the delete, for the sweep, when the drain is closed.
        let root_field = field("gc.root_bead_id", ROOT);
        let mut before_delete = under_root.as_array().unwrap().clone();
        before_delete.extend(open_children(&root_field));
        put(&strs(&list(&root_field)), under_root.to_string(), "", 0);
        put(
            &strs(&list(&root_field)),
            json!(before_delete).to_string(),
            "",
            0,
        );
        let closed_drain = bead(
            DRAIN,
            "closed",
            json!({"gc.kind": "drain", "gc.root_bead_id": ROOT, "gc.outcome": "skipped"}),
        );
        let mut after_delete = vec![closed_drain];
        after_delete.extend(closed_children(&root_field));
        put(
            &strs(&list(&root_field)),
            json!(after_delete).to_string(),
            "",
            0,
        );

        if let Some(status) = self.helper {
            let mut metadata = json!({"gc.kind": "workflow"});
            if let Some(session) = self.helper_session {
                metadata["gc.session_name"] = json!(session);
            }
            put(
                &strs(&bd(&["show", HELPER, "--json"])),
                json!([bead(HELPER, status, metadata)]).to_string(),
                "",
                0,
            );
        }
        for (item, status) in ITEMS.iter().zip(self.items) {
            put(
                &strs(&bd(&["show", item, "--json"])),
                json!([bead(item, status, json!({"gc.kind": "workflow"}))]).to_string(),
                "",
                0,
            );
        }
        for (member, reservation) in MEMBERS.iter().zip(self.reservations) {
            let mut metadata = json!({"gc.input_convoy_id": "wf-convoy"});
            if let Some(control) = reservation {
                metadata[RESERVATION] = json!(control);
            }
            put(
                &strs(&bd(&["show", member, "--json"])),
                json!([bead(member, "open", metadata)]).to_string(),
                "",
                0,
            );
        }

        // Every list a root's delete may make before it, for what is open
        // under the root.
        let mut roots = Vec::new();
        roots.extend(
            self.helper
                .filter(|status| *status != "closed")
                .map(|_| HELPER),
        );
        roots.extend(
            ITEMS
                .iter()
                .zip(self.items)
                .filter(|(_, status)| *status != "closed")
                .map(|(item, _)| *item),
        );
        for root in &roots {
            let wanted = field("gc.root_bead_id", root);
            put(
                &strs(&list(&wanted)),
                json!(open_children(&wanted)).to_string(),
                "",
                0,
            );
        }

        // Every list the sweep may make, with what it finds.
        let mut roots = vec![HELPER];
        roots.extend(ITEMS);
        let mut fields = vec![field("gc.drain_control_id", DRAIN)];
        fields.extend(roots.iter().map(|root| field("gc.root_bead_id", root)));
        for field in fields {
            let found: Vec<Value> = self
                .sweep
                .iter()
                .filter(|(wanted, _)| *wanted == field)
                .map(|(_, bead)| bead.clone())
                .chain(closed_children(&field))
                .collect();
            put(&strs(&list(&field)), json!(found).to_string(), "", 0);
        }

        let mut deletes = vec![ROOT];
        deletes.extend(self.helper.map(|_| HELPER));
        deletes.extend(ITEMS.iter().rev());
        for id in deletes {
            put(
                &["convoy", "--rig", RIG, "delete", "--force", id],
                String::new(),
                "",
                0,
            );
        }
        for id in self
            .sweep
            .iter()
            .map(|(_, bead)| bead["id"].as_str().unwrap().to_string())
        {
            put(
                &strs(&bd(&[
                    "update",
                    &id,
                    "--set-metadata",
                    "gc.outcome=skipped",
                ])),
                String::new(),
                "",
                0,
            );
            put(
                &strs(&bd(&["close", &id, "--reason", STOPPED])),
                String::new(),
                "",
                0,
            );
        }
        for member in MEMBERS {
            put(
                &strs(&bd(&["update", member, "--unset-metadata", RESERVATION])),
                String::new(),
                "",
                0,
            );
        }

        if let Some((args, stderr)) = &self.failing {
            let mut full = vec!["--city".to_string(), self.city.clone()];
            full.extend(args.iter().cloned());
            let key = serde_json::to_string(&json!(["gc", full])).unwrap();
            answers.insert(key, json!([{"stdout": "", "stderr": stderr, "code": 1}]));
        }
        answers
    }

    /// Run the command from the build's rig with `GC_CITY` set.
    fn run(&self, args: &[&str]) -> Output {
        self.run_with(args, true)
    }

    fn run_with(&self, args: &[&str], city_in_env: bool) -> Output {
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers()).to_string()).unwrap();
        let mut env = self.h.env();
        // The double's links come first; the built directory holds the
        // program under test.
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-test-double"))
            .parent()
            .unwrap();
        let bin = self.h.bin.display().to_string();
        let rest = std::env::var("PATH").unwrap_or_default();
        env.insert("PATH".into(), format!("{bin}:{}:{rest}", built.display()));
        if city_in_env {
            env.insert("GC_CITY".into(), self.city.clone());
        }
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        Command::new("sh")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/stop/run.sh"))
            .args(args)
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    /// The arguments of every `gc` call the double logged, in order, after the
    /// `--city <city>` each one must begin with.
    fn calls(&self) -> Vec<Vec<String>> {
        self.h
            .calls()
            .iter()
            .map(|call| {
                assert_eq!(call["tool"], "gc", "{call}");
                let argv: Vec<String> = call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_string())
                    .collect();
                assert_eq!(
                    argv[..2],
                    ["--city".to_string(), self.city.clone()],
                    "{argv:?}"
                );
                argv[2..].to_vec()
            })
            .collect()
    }

    /// The IDs `convoy delete --force` was called on, in order.
    fn deletes(&self) -> Vec<String> {
        self.calls()
            .iter()
            .filter(|args| args[0] == "convoy")
            .map(|args| {
                assert_eq!(args[..5], ["convoy", "--rig", RIG, "delete", "--force"]);
                args[5].clone()
            })
            .collect()
    }
}

fn strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

fn lines(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// The lines that begin with `prefix`.
fn starting(output: &Output, prefix: &str) -> Vec<String> {
    lines(output)
        .into_iter()
        .filter(|line| line.starts_with(prefix))
        .collect()
}

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| arg.to_string()).collect()
}

/// The `bd` call that sets `gc.outcome=skipped` on `id`, and the one that
/// closes it.
fn skip_and_close(id: &str) -> [Vec<String>; 2] {
    [
        strings(&[
            "bd",
            "--rig",
            RIG,
            "update",
            id,
            "--set-metadata",
            "gc.outcome=skipped",
        ]),
        strings(&["bd", "--rig", RIG, "close", id, "--reason", STOPPED]),
    ]
}

fn release(member: &str) -> Vec<String> {
    strings(&[
        "bd",
        "--rig",
        RIG,
        "update",
        member,
        "--unset-metadata",
        RESERVATION,
    ])
}

#[test]
fn it_closes_the_build_root_then_the_helper_then_item_roots_in_reverse() {
    let f = Fixture::new();

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(f.deletes(), [ROOT, HELPER, "wf-i3", "wf-i2", "wf-i1"]);
    assert_eq!(
        starting(&output, "closed:"),
        [
            "closed: wf-root build-root",
            "closed: wf-help helper-root",
            "closed: wf-i3 item-root",
            "closed: wf-i2 item-root",
            "closed: wf-i1 item-root",
        ]
    );
    let list = strings(&[
        "bd",
        "--rig",
        RIG,
        "list",
        "--all",
        "--json",
        "-n",
        "0",
        "--metadata-field",
        "gc.root_bead_id=wf-root",
    ]);
    assert!(f.calls().contains(&list), "{:?}", f.calls());
}

#[test]
fn a_build_without_a_helper_deletes_the_root_then_the_items() {
    let mut f = Fixture::new();
    f.helper = None;

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(f.deletes(), [ROOT, "wf-i3", "wf-i2", "wf-i1"]);
}

#[test]
fn a_closed_item_root_is_left_and_not_deleted() {
    let mut f = Fixture::new();
    f.items = ["open", "closed", "open"];

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(f.deletes(), [ROOT, HELPER, "wf-i3", "wf-i1"]);
    assert_eq!(
        starting(&output, "left:"),
        ["left: wf-i2 item-root already closed"]
    );
    assert!(!lines(&output).contains(&"closed: wf-i2 item-root".to_string()));
    // A root it did not close has nothing swept under it.
    assert!(
        !f.calls()
            .iter()
            .any(|args| args.contains(&"gc.root_bead_id=wf-i2".to_string())),
        "{:?}",
        f.calls()
    );
}

#[test]
fn the_sweep_closes_what_the_deletes_left_open() {
    let mut f = Fixture::new();
    f.sweep = vec![
        (
            "gc.drain_control_id=wf-drain".into(),
            swept("wf-s1", "open", json!({"gc.drain_control_id": DRAIN})),
        ),
        (
            "gc.root_bead_id=wf-i2".into(),
            swept("wf-s2", "blocked", json!({"gc.root_bead_id": "wf-i2"})),
        ),
        (
            "gc.root_bead_id=wf-i1".into(),
            swept("wf-s3", "in_progress", json!({"gc.root_bead_id": "wf-i1"})),
        ),
        (
            "gc.root_bead_id=wf-i1".into(),
            swept("wf-s4", "closed", json!({"gc.root_bead_id": "wf-i1"})),
        ),
    ];

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        starting(&output, "closed: wf-s"),
        [
            "closed: wf-s1 swept",
            "closed: wf-s2 swept",
            "closed: wf-s3 swept",
        ]
    );
    let calls = f.calls();
    let last_delete = calls.iter().rposition(|args| args[0] == "convoy").unwrap();
    for id in ["wf-s1", "wf-s2", "wf-s3"] {
        let [set, close] = skip_and_close(id);
        let at = calls.iter().position(|args| *args == set).unwrap();
        assert!(at > last_delete, "{id} is swept after the deletes");
        assert_eq!(
            calls[at + 1],
            close,
            "{id} is closed right after its outcome"
        );
    }
    // A bead that is already closed is not rewritten.
    assert!(
        !calls.iter().any(|args| args.contains(&"wf-s4".to_string())),
        "{calls:?}"
    );
}

#[test]
fn it_names_the_sessions_that_held_claims() {
    let mut f = Fixture::new();
    f.helper_session = Some("s-help");
    f.sweep = vec![
        (
            "gc.drain_control_id=wf-drain".into(),
            json!({
                "id": "wf-s1", "status": "in_progress", "assignee": "a-ignored",
                "metadata": {"gc.session_name": "s-one", "gc.session_id": "id-ignored"},
            }),
        ),
        (
            "gc.drain_control_id=wf-drain".into(),
            json!({"id": "wf-s2", "status": "open", "assignee": "a-two", "metadata": {}}),
        ),
        (
            "gc.drain_control_id=wf-drain".into(),
            json!({
                "id": "wf-s3", "status": "open",
                "metadata": {"gc.session_id": "id-three"},
            }),
        ),
        (
            "gc.drain_control_id=wf-drain".into(),
            json!({"id": "wf-s4", "status": "open", "metadata": {}}),
        ),
    ];

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        starting(&output, "session:"),
        [
            "session: s-help held wf-help",
            "session: s-one held wf-s1",
            "session: a-two held wf-s2",
            "session: id-three held wf-s3",
        ]
    );
}

#[test]
fn it_names_the_sessions_of_claims_that_a_forced_delete_closed() {
    let mut f = Fixture::new();
    f.items = ["open", "closed", "open"];
    f.children = vec![
        (
            "gc.root_bead_id=wf-root".into(),
            json!({
                "id": "wf-b1", "status": "in_progress",
                "metadata": {"gc.root_bead_id": ROOT, "gc.session_name": "s-build"},
            }),
        ),
        (
            "gc.root_bead_id=wf-help".into(),
            json!({
                "id": "wf-h1", "status": "in_progress", "assignee": "a-help",
                "metadata": {"gc.root_bead_id": HELPER},
            }),
        ),
        (
            "gc.root_bead_id=wf-i3".into(),
            json!({
                "id": "wf-c1", "status": "in_progress",
                "metadata": {"gc.root_bead_id": "wf-i3", "gc.session_id": "id-item"},
            }),
        ),
        (
            "gc.root_bead_id=wf-i3".into(),
            json!({
                "id": "wf-c2", "status": "open",
                "metadata": {"gc.root_bead_id": "wf-i3"},
            }),
        ),
    ];
    // A child that was closed before the deletes held a claim once; it is
    // not reported, nor is it closed again.
    f.sweep = vec![(
        "gc.root_bead_id=wf-i3".into(),
        json!({
            "id": "wf-c3", "status": "closed",
            "metadata": {"gc.root_bead_id": "wf-i3", "gc.session_name": "s-done"},
        }),
    )];

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        starting(&output, "session:"),
        [
            "session: s-build held wf-b1",
            "session: a-help held wf-h1",
            "session: id-item held wf-c1",
        ]
    );
    // The delete closed them: nothing is closed twice.
    let calls = f.calls();
    for id in ["wf-b1", "wf-h1", "wf-c1", "wf-c2", "wf-c3"] {
        assert!(
            !calls.iter().any(|args| args.contains(&id.to_string())),
            "{id} is not closed again: {calls:?}"
        );
    }
}

#[test]
fn it_releases_the_reservations_that_name_the_drain() {
    let mut f = Fixture::new();
    f.sweep = vec![(
        "gc.drain_control_id=wf-drain".into(),
        swept("wf-s1", "open", json!({"gc.drain_control_id": DRAIN})),
    )];

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        starting(&output, "released:"),
        [
            "released: wf-t1 wf-drain",
            "released: wf-t2 wf-drain",
            "released: wf-t3 wf-drain",
        ]
    );
    let calls = f.calls();
    let [_, last_close] = skip_and_close("wf-s1");
    let swept_at = calls.iter().position(|args| *args == last_close).unwrap();
    let released: Vec<usize> = MEMBERS
        .iter()
        .map(|member| {
            calls
                .iter()
                .position(|args| *args == release(member))
                .unwrap()
        })
        .collect();
    assert!(
        released.windows(2).all(|pair| pair[0] < pair[1]),
        "{released:?}"
    );
    assert!(released[0] > swept_at, "the release follows the sweep");
    // Each release is of a task just read.
    for member in MEMBERS {
        let shown = strings(&["bd", "--rig", RIG, "show", member, "--json"]);
        let shown_at = calls.iter().position(|args| *args == shown).unwrap();
        let released_at = calls
            .iter()
            .position(|args| *args == release(member))
            .unwrap();
        assert!(
            shown_at < released_at,
            "{member} is read before its release"
        );
    }
}

#[test]
fn a_reservation_naming_another_drain_is_left() {
    let mut f = Fixture::new();
    f.reservations = [Some(DRAIN), Some("wf-other"), None];

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(starting(&output, "released:"), ["released: wf-t1 wf-drain"]);
    let calls = f.calls();
    assert!(calls.contains(&release("wf-t1")));
    for member in ["wf-t2", "wf-t3"] {
        assert!(
            !calls
                .iter()
                .any(|args| args[0] == "bd" && args[3] == "update" && args[4] == member),
            "{member}: {calls:?}"
        );
    }
}

#[test]
fn it_touches_a_task_only_to_release_its_reservation() {
    let f = Fixture::new();

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    for member in MEMBERS {
        let naming: Vec<Vec<String>> = f
            .calls()
            .into_iter()
            .filter(|args| args.contains(&member.to_string()))
            .collect();
        assert_eq!(
            naming,
            [
                strings(&["bd", "--rig", RIG, "show", member, "--json"]),
                release(member),
            ],
            "{member}"
        );
    }
    assert!(
        !f.calls()
            .iter()
            .flatten()
            .any(|arg| arg.contains("gc.input_convoy_id") || arg.contains("wf-convoy")),
        "{:?}",
        f.calls()
    );
}

#[test]
fn a_bead_that_is_not_a_build_root_is_refused_with_2() {
    let mut f = Fixture::new();
    f.root_kind = "task";

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains(ROOT), "{}", stderr(&output));
    assert!(f.deletes().is_empty());
    assert!(lines(&output).is_empty());
}

#[test]
fn a_build_root_with_no_drain_is_refused_with_2() {
    let mut f = Fixture::new();
    f.drain = false;

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(f.deletes().is_empty());
}

/// The calls that change the store: every one but a `show`, a `list` and the
/// rig list.
fn mutations(f: &Fixture) -> Vec<Vec<String>> {
    f.calls()
        .into_iter()
        .filter(|args| {
            args[0] == "convoy"
                || (args[0] == "bd"
                    && matches!(args.get(3).map(String::as_str), Some("update" | "close")))
        })
        .collect()
}

#[test]
fn a_manifest_without_a_rows_array_fails_before_any_mutation() {
    for manifest in [
        json!({"version": 1}),
        json!({"version": 1, "rows": {}}),
        json!({"version": 1, "rows": "wf-i1"}),
    ] {
        let mut f = Fixture::new();
        f.manifest = Some(manifest.to_string());

        let output = f.run(&[ROOT, "--rig", RIG]);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{manifest}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("gc.drain_manifest.v1"),
            "{manifest}: {}",
            stderr(&output)
        );
        assert!(mutations(&f).is_empty(), "{manifest}: {:?}", f.calls());
        assert!(lines(&output).is_empty(), "{manifest}");
    }
}

#[test]
fn a_manifest_with_no_rows_closes_the_root_and_the_helper_only() {
    let mut f = Fixture::new();
    f.manifest = Some(json!({"version": 1, "rows": []}).to_string());

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(f.deletes(), [ROOT, HELPER]);
    assert_eq!(
        starting(&output, "closed:"),
        ["closed: wf-root build-root", "closed: wf-help helper-root"]
    );
    assert!(starting(&output, "released:").is_empty());
}

#[test]
fn a_failed_gc_call_exits_1() {
    let mut f = Fixture::new();
    f.failing = Some((
        strings(&["convoy", "--rig", RIG, "delete", "--force", HELPER]),
        "convoy: the store is locked",
    ));

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("convoy: the store is locked"),
        "{}",
        stderr(&output)
    );
    // It stops at the command that failed.
    assert_eq!(f.deletes(), [ROOT, HELPER]);
    assert_eq!(lines(&output), ["closed: wf-root build-root"]);
}

#[test]
fn run_from_the_city_it_finds_the_rig_by_prefix_and_names_it_in_every_call() {
    let mut f = Fixture::new();
    f.rigs = json!([
        {"name": "hq", "prefix": "hq"},
        {"name": RIG, "prefix": "wf"},
        {"name": "other", "prefix": "wo"},
    ]);
    f.sweep = vec![(
        "gc.drain_control_id=wf-drain".into(),
        swept("wf-s1", "open", json!({"gc.drain_control_id": DRAIN})),
    )];
    let city = f.city.clone();

    let output = f.run_with(&[ROOT, "--city", &city], false);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let calls = f.calls();
    assert_eq!(calls[0], ["rig", "list", "--json"]);
    let named: Vec<&Vec<String>> = calls
        .iter()
        .filter(|args| args[0] == "bd" || args[0] == "convoy")
        .collect();
    assert!(named.len() > 10, "{calls:?}");
    for args in named {
        assert_eq!(args[1], "--rig", "{args:?}");
        assert_eq!(args[2], RIG, "{args:?}");
    }
    assert_eq!(
        f.deletes(),
        [ROOT, HELPER, "wf-i3", "wf-i2", "wf-i1"],
        "the same build is stopped"
    );
}

#[test]
fn an_unknown_prefix_is_refused_with_2() {
    let mut f = Fixture::new();
    f.rigs = json!([{"name": "hq", "prefix": "hq"}, {"name": "other", "prefix": "wo"}]);

    let output = f.run(&[ROOT]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("wf"), "{}", stderr(&output));
    assert_eq!(f.calls(), [["rig", "list", "--json"]]);
}

#[test]
fn two_rigs_with_the_prefix_are_refused_with_2() {
    let mut f = Fixture::new();
    f.rigs = json!([{"name": "a", "prefix": "wf"}, {"name": "b", "prefix": "wf"}]);

    let output = f.run(&[ROOT]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(f.calls(), [["rig", "list", "--json"]]);
}

#[test]
fn without_a_city_it_is_refused_with_2() {
    let f = Fixture::new();

    let output = f.run_with(&[ROOT, "--rig", RIG], false);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(f.h.calls().is_empty());
}

/// A manifest of the three tasks with the rows given, each `(item root, status)`;
/// a row with no item root is one gc has not yet materialized.
fn manifest_of(rows: [(Option<&str>, &str); 3]) -> String {
    let rows: Vec<Value> = rows
        .iter()
        .zip(MEMBERS)
        .enumerate()
        .map(|(index, ((item, status), member))| {
            let mut row = json!({"index": index, "member_id": member, "status": status});
            if let Some(item) = item {
                row["item_root_id"] = json!(item);
            }
            row
        })
        .collect();
    json!({"version": 1, "rows": rows}).to_string()
}

/// No call names `id` as the bead to read or to change.
fn untouched(f: &Fixture, id: &str) -> bool {
    !f.calls().iter().any(|args| {
        args.iter()
            .any(|arg| arg == id || arg.ends_with(&format!("={id}")))
    })
}

#[test]
fn a_separate_drain_part_way_through_expansion_closes_what_exists_and_releases_every_task() {
    let mut f = Fixture::new();
    f.manifest = Some(manifest_of([
        (Some("wf-i1"), "wired"),
        (None, "pending"),
        (None, "pending"),
    ]));

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(f.deletes(), [ROOT, HELPER, "wf-i1"]);
    assert_eq!(
        starting(&output, "released:"),
        [
            "released: wf-t1 wf-drain",
            "released: wf-t2 wf-drain",
            "released: wf-t3 wf-drain",
        ]
    );
    assert!(
        untouched(&f, "wf-i2") && untouched(&f, "wf-i3"),
        "{:?}",
        f.calls()
    );
    assert!(
        !f.calls()
            .iter()
            .any(|args| args.iter().any(String::is_empty)),
        "{:?}",
        f.calls()
    );
}

#[test]
fn a_shared_drain_with_rows_not_yet_materialized_closes_the_roots_it_has() {
    let mut f = Fixture::new();
    f.items = ["closed", "open", "open"];
    f.manifest = Some(manifest_of([
        (Some("wf-i1"), "succeeded"),
        (Some("wf-i2"), "root-created"),
        (None, "pending"),
    ]));

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(f.deletes(), [ROOT, HELPER, "wf-i2"]);
    assert_eq!(
        starting(&output, "left:"),
        ["left: wf-i1 item-root already closed"]
    );
    assert_eq!(starting(&output, "released:").len(), 3);
    assert!(untouched(&f, "wf-i3"), "{:?}", f.calls());
}

#[test]
fn a_pending_task_reserved_to_another_drain_is_left() {
    let mut f = Fixture::new();
    f.reservations = [Some(DRAIN), Some("wf-other"), Some(DRAIN)];
    f.manifest = Some(manifest_of([
        (Some("wf-i1"), "wired"),
        (None, "pending"),
        (None, "pending"),
    ]));

    let output = f.run(&[ROOT, "--rig", RIG]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        starting(&output, "released:"),
        ["released: wf-t1 wf-drain", "released: wf-t3 wf-drain"]
    );
    assert!(!f.calls().contains(&release("wf-t2")), "{:?}", f.calls());
}

#[test]
fn a_row_without_an_item_root_that_claims_one_fails_before_any_mutation() {
    for status in ["wired", "root-created", "succeeded"] {
        let mut f = Fixture::new();
        f.manifest = Some(manifest_of([
            (Some("wf-i1"), "wired"),
            (None, status),
            (None, "pending"),
        ]));

        let output = f.run(&[ROOT, "--rig", RIG]);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{status}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("item_root_id"),
            "{status}: {}",
            stderr(&output)
        );
        assert!(mutations(&f).is_empty(), "{status}: {:?}", f.calls());
        assert!(lines(&output).is_empty(), "{status}");
    }
}

#[test]
fn a_row_with_an_invalid_item_root_or_member_fails_before_any_mutation() {
    for (field, value) in [
        ("item_root_id", json!("")),
        ("item_root_id", json!(7)),
        ("item_root_id", json!(["wf-i2"])),
        ("member_id", json!("")),
        ("member_id", Value::Null),
    ] {
        let mut f = Fixture::new();
        let mut manifest: Value = serde_json::from_str(&manifest_of([
            (Some("wf-i1"), "wired"),
            (None, "pending"),
            (None, "pending"),
        ]))
        .unwrap();
        manifest["rows"][1][field] = value.clone();
        f.manifest = Some(manifest.to_string());

        let output = f.run(&[ROOT, "--rig", RIG]);

        assert_eq!(
            output.status.code(),
            Some(1),
            "{field}={value}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(field),
            "{field}={value}: {}",
            stderr(&output)
        );
        assert!(mutations(&f).is_empty(), "{field}={value}: {:?}", f.calls());
        assert!(lines(&output).is_empty(), "{field}={value}");
    }
}
