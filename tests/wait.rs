//! `gc weforge-method wait` records on a bead what it waits for. Each scenario
//! runs through the launcher `commands/wait/run.sh`, which finds the program by
//! name, with the test double standing in for `gc` (answers mode).
//!
//! The store's answers are reduced: `bd show` is the one-element array `bd
//! 1.3.2` prints.

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

struct Fixture {
    h: Harness,
    answers: Map<String, Value>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        h.link("gc");
        Fixture {
            h,
            answers: Map::new(),
        }
    }

    fn expect(&mut self, tool: &str, args: &[String], stdout: &str, code: i64) {
        let key = serde_json::to_string(&json!([tool, args])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout, "code": code}));
    }

    fn gc(&mut self, args: &[&str], stdout: &str, code: i64) {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        self.expect("gc", &args, stdout, code);
    }

    fn run(&self, args: &[&str]) -> Output {
        let fixture = self.h.root.path().join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        // The double's links come first; the directory the crate builds into
        // holds `weforge-wait`, found by the launcher on `PATH`.
        let bin = self.h.bin.display().to_string();
        let rest = std::env::var("PATH").unwrap_or_default();
        let built = option_env!("CARGO_BIN_EXE_weforge-wait")
            .map(|program| Path::new(program).parent().unwrap().display().to_string())
            .unwrap_or_default();
        env.insert("PATH".into(), format!("{bin}:{built}:{rest}"));
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        Command::new("sh")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/wait/run.sh"))
            .args(args)
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    /// The tool and arguments of every call the double logged, in order.
    fn calls(&self) -> Vec<(String, Vec<String>)> {
        self.h
            .calls()
            .iter()
            .map(|call| {
                let argv = call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|arg| arg.as_str().unwrap().to_string())
                    .collect();
                (call["tool"].as_str().unwrap().to_string(), argv)
            })
            .collect()
    }
}

fn stdout(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(String::from)
        .collect()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

// What a bead waits for: `--for` and `--for-none`. The city is one town with two
// rigs, and each bead is answered as `bd show --json` prints it.

const FOR: &str = "weforge.wait.for";

impl Fixture {
    /// `gc bd` for the store of `bead`, by its prefix, answered with `stdout`.
    fn store(&mut self, bead: &str, rest: &[&str], stdout: &str) {
        let city = self.h.root.path().join("city").display().to_string();
        let mut args = vec!["--city", &city, "bd"];
        match &bead[..2] {
            "al" => args.extend(["--rig", "alpha"]),
            "be" => args.extend(["--rig", "beta"]),
            _ => {}
        }
        args.extend(rest);
        self.gc(&args, stdout, 0);
    }

    /// An open bead with a blocking edge to each of `edges`.
    fn bead(&mut self, id: &str, edges: &[&str]) {
        let edges: Vec<Value> = edges
            .iter()
            .map(|on| json!({"id": on, "dependency_type": "blocks"}))
            .collect();
        let shown = json!([{"id": id, "status": "open", "dependencies": edges}]);
        self.store(id, &["show", id, "--json"], &shown.to_string());
    }

    /// Answer the city's rig list, and give `--city` and its path.
    fn town(&mut self) -> [String; 2] {
        let city = self.h.root.path().join("city").display().to_string();
        let rigs = json!({"rigs": [
            {"name": "town", "prefix": "ct", "hq": true},
            {"name": "alpha", "prefix": "al", "hq": false},
            {"name": "beta", "prefix": "be", "hq": false},
        ]});
        let list = ["--city", &city, "rig", "list", "--json"];
        self.gc(&list, &rigs.to_string(), 0);
        ["--city".to_string(), city]
    }

    /// Run `wait <args...>` for the town.
    fn run_in_town(&mut self, args: &[&str]) -> Output {
        let [flag, city] = self.town();
        self.run(&[args, &[&flag, &city]].concat())
    }

    /// The writes a run made, each from its `bd` subcommand on.
    fn writes(&self) -> Vec<String> {
        let calls = self.calls().into_iter().filter_map(|(_, argv)| {
            let write = |arg: &String| arg == "update" || arg == "dep";
            Some(argv[argv.iter().position(write)?..].join(" "))
        });
        calls.collect()
    }

    /// Run `wait al-1 <rest...>` and give its status with the writes it made.
    fn order(&mut self, rest: &[&str]) -> (Option<i32>, Vec<String>) {
        self.store("al-1", &["dep", "add", "al-1", "al-2"], "");
        for value in ["none", "be-1:closed al-2:merged"] {
            let set = format!("{FOR}={value}");
            self.store("al-1", &["update", "al-1", "--set-metadata", &set], "");
        }
        let output = self.run_in_town(&[&["al-1"], rest].concat());
        (output.status.code(), self.writes())
    }

    /// `bd show <id>` in its scope answers `metadata` as bd prints it.
    fn show(&mut self, id: &str, metadata: Value) {
        let shown = json!([{"id": id, "metadata": metadata}]).to_string();
        self.store(id, &["show", id, "--json"], &shown);
    }
}

#[test]
fn a_close_in_the_same_scope_is_an_edge_and_every_other_wait_is_kept_in_the_key() {
    for (edges, waits, writes) in [
        (
            vec![],
            vec!["--for", "be-1:closed", "--for", "al-2:merged"],
            vec![format!(
                "update al-1 --set-metadata {FOR}=be-1:closed al-2:merged"
            )],
        ),
        (
            vec![],
            vec!["--for", "al-2:closed"],
            vec![
                "dep add al-1 al-2".to_string(),
                format!("update al-1 --set-metadata {FOR}=none"),
            ],
        ),
        // The edge is there already, and the order replaces the one before.
        (
            vec!["al-2"],
            vec!["--for", "al-2:closed"],
            vec![format!("update al-1 --set-metadata {FOR}=none")],
        ),
        (
            vec!["al-2"],
            vec!["--for-none"],
            vec![format!("update al-1 --set-metadata {FOR}=none")],
        ),
    ] {
        let mut f = Fixture::new();
        f.bead("al-1", &edges);
        f.bead("al-2", &[]);
        f.bead("be-1", &[]);

        assert_eq!(f.order(&waits), (Some(0), writes), "{waits:?}");
    }
}

#[test]
fn a_wait_that_names_no_other_bead_is_refused_before_any_write() {
    for wait in [
        "al-2",
        "al-2:done",
        "al-2:",
        ":merged",
        "al-1:closed",
        "zz-1:merged",
        "be-9:merged",
    ] {
        let mut f = Fixture::new();
        f.bead("al-1", &[]);
        f.bead("al-2", &[]);
        // bd answers for a part of an ID with the bead it found.
        f.store("be-9", &["show", "be-9", "--json"], r#"[{"id": "be-91"}]"#);

        let done = f.order(&["--for", "al-2:closed", "--for", wait]);

        assert_eq!(done, (Some(2), vec![]), "{wait}");
    }
}

const ON: &str = "weforge.wait.on";

#[test]
fn a_hand_s_wait_writes_only_its_key_in_the_bead_s_own_scope() {
    // A rig's bead is in its rig's store, and the city's in the city's.
    for (bead, on) in [("al-1", "owner"), ("ct-1", "liaison")] {
        let mut f = Fixture::new();
        f.show(bead, json!({"weforge.park.count": "1"}));
        let set = format!("{ON}={on}");
        f.store(bead, &["update", bead, "--set-metadata", &set], "");

        let output = f.run_in_town(&[bead, "--on", on]);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), [format!("recorded: {ON}")]);
        assert_eq!(f.writes(), [format!("update {bead} --set-metadata {set}")]);
    }
}

#[test]
fn a_hand_s_wait_ends_by_removing_only_its_key() {
    let mut f = Fixture::new();
    f.show("al-1", json!({ON: "owner", "weforge.park.count": "1"}));
    f.store("al-1", &["update", "al-1", "--unset-metadata", ON], "");

    let output = f.run_in_town(&["al-1", "--off"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("removed: {ON}")]);
    assert_eq!(f.writes(), [format!("update al-1 --unset-metadata {ON}")]);
}

#[test]
fn a_hand_s_wait_said_again_writes_nothing() {
    for (metadata, args) in [
        (json!({ON: "owner"}), vec!["al-1", "--on", "owner"]),
        (json!({}), vec!["al-1", "--off"]),
    ] {
        let mut f = Fixture::new();
        f.show("al-1", metadata);

        let output = f.run_in_town(&args);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), ["level: al-1"]);
        assert!(f.writes().is_empty(), "{:?}", f.writes());
    }
}

#[test]
fn an_ill_formed_wait_reads_as_absent_and_is_reported_once() {
    let mut f = Fixture::new();
    f.show("al-1", json!({ON: "somebody"}));
    let set = format!("{ON}=owner");
    f.store("al-1", &["update", "al-1", "--set-metadata", &set], "");

    let output = f.run_in_town(&["al-1", "--on", "owner"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("recorded: {ON}")]);
    let errors = stderr(&output);
    assert_eq!(errors.lines().count(), 1, "{errors}");
    assert!(errors.contains(ON), "{errors}");
}

#[test]
fn a_hand_s_wait_refuses_every_other_form_before_any_call() {
    for args in [
        vec!["al-1", "--on", "owner", "--off"],
        vec!["al-1", "--on", "owner", "--for-none"],
        vec!["al-1", "--on", "mayor"],
    ] {
        let f = Fixture::new();

        let output = f.run(&args);

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(f.calls().is_empty(), "{args:?}: {:?}", f.calls());
    }
}
