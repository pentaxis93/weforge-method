//! Repository parts move between independent, embedded bd 1.3.2 stores.
//! Carried from `tests/test_move_parts.py`. Each scenario runs through the
//! launcher `commands/move-parts/run.sh` and directly as the binary.

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::Value;
use tempfile::TempDir;

const MEMBER: &str = "weforge-method";
const BIN: &str = env!("CARGO_BIN_EXE_weforge-move-parts");

#[derive(Clone, Copy, Debug)]
enum Launcher {
    Script,
    Binary,
}

fn store_environment(store: &Path) -> HashMap<String, String> {
    let mut env: HashMap<String, String> = std::env::vars().collect();
    for key in [
        "BEADS_DIR",
        "BEADS_DOLT_SERVER_MODE",
        "BEADS_DOLT_SERVER_PORT",
    ] {
        env.remove(key);
    }
    env.insert("BEADS_DIR".into(), store.display().to_string());
    env.insert("BEADS_ACTOR".into(), "move-parts-test".into());
    env
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn field<'a>(row: &'a Value, key: &str) -> &'a str {
    row[key].as_str().unwrap_or("")
}

fn lines(row: &Value, key: &str) -> Vec<String> {
    field(row, key).lines().map(String::from).collect()
}

struct Fixture {
    _tmp: TempDir,
    root: PathBuf,
    source: PathBuf,
    target: PathBuf,
    launcher: Launcher,
}

impl Fixture {
    fn new(launcher: Launcher) -> Fixture {
        let tmp = tempfile::Builder::new()
            .prefix("move-parts-")
            .tempdir()
            .unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let fixture = Fixture {
            source: root.join("wf/.beads"),
            target: root.join("wc/.beads"),
            root,
            _tmp: tmp,
            launcher,
        };
        for (store, prefix) in [(&fixture.source, "wf"), (&fixture.target, "wc")] {
            let repository = store.parent().unwrap();
            fs::create_dir(repository).unwrap();
            let git = |args: &[&str]| {
                let status = Command::new("git").args(args).status().unwrap();
                assert!(status.success());
            };
            git(&["init", "-q", &repository.display().to_string()]);
            git(&[
                "-C",
                &repository.display().to_string(),
                "config",
                "beads.role",
                "maintainer",
            ]);
            fixture.bd(
                store,
                &["init", "--prefix", prefix, "--skip-hooks", "--skip-agents"],
            );
        }
        fixture
    }

    fn bd(&self, store: &Path, args: &[&str]) -> Option<Value> {
        let output = Command::new("bd")
            .args(args)
            .arg("--json")
            .current_dir(store.parent().unwrap())
            .env_clear()
            .envs(store_environment(store))
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", text(&output));
        if args[0] == "init" {
            // bd 1.3.2 init prints prose even with --json.
            return None;
        }
        let out = stdout(&output);
        if out.trim().is_empty() {
            None
        } else {
            Some(serde_json::from_str(&out).unwrap())
        }
    }

    fn create_in(&self, store: &Path, title: &str, args: &[&str]) -> String {
        let description = format!("{title} details");
        let mut all = vec![
            "create",
            "--title",
            title,
            "--description",
            &description,
            "--priority",
            "1",
            "--no-inherit-labels",
        ];
        all.extend(args);
        let created = self.bd(store, &all).unwrap();
        field(&created, "id").to_string()
    }

    fn create(&self, title: &str, args: &[&str]) -> String {
        self.create_in(&self.source, title, args)
    }

    /// An epic with a part, and the part's two tasks; `first` is blocked by `second`.
    fn graph(&self) -> (String, String, String, String) {
        let epic = self.create("Change", &["--type", "epic", "--notes", "Existing note"]);
        let part = self.create(
            "Repository part",
            &[
                "--type",
                "epic",
                "--parent",
                &epic,
                "--labels",
                "member:weforge-method,gascity-pilot",
                "--external-ref",
                "weforge-method issue 123",
            ],
        );
        let first = self.create(
            "First task",
            &["--parent", &part, "--labels", "gascity-pilot"],
        );
        let second = self.create("Second task", &["--parent", &part, "--priority", "0"]);
        // Closing in creation order would hit the live blocker: second must close first.
        self.bd(
            &self.source,
            &["dep", "add", &first, &second, "--type", "blocks"],
        );
        (epic, part, first, second)
    }

    fn rows(&self, store: &Path) -> Vec<Value> {
        match self.bd(store, &["list", "--all", "--limit", "0"]) {
            Some(Value::Array(rows)) => rows,
            _ => vec![],
        }
    }

    fn show(&self, store: &Path, bead: &str) -> Value {
        self.bd(store, &["show", bead]).unwrap()[0].clone()
    }

    fn mv(&self, args: &[&str], stop: Option<usize>) -> Output {
        let mut env = store_environment(&self.source);
        env.remove("MOVE_PARTS_STOP_AFTER_CREATES");
        if let Some(stop) = stop {
            env.insert("MOVE_PARTS_STOP_AFTER_CREATES".into(), stop.to_string());
        }
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut command = match self.launcher {
            Launcher::Script => {
                let mut command = Command::new("sh");
                command.arg(manifest.join("commands/move-parts/run.sh"));
                command
            }
            Launcher::Binary => Command::new(BIN),
        };
        // The launcher runs from outside the checkout.
        command
            .args(["--from", &self.source.display().to_string()])
            .args(["--to", &self.target.display().to_string()])
            .args(["--member", MEMBER])
            .args(args)
            .current_dir(&self.root)
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    fn migrated(&self) -> HashMap<String, Value> {
        let mut found = HashMap::new();
        for row in self.rows(&self.target) {
            for line in lines(&row, "description") {
                if let Some(old) = line.strip_prefix("migrated-from: ") {
                    assert!(
                        found.insert(old.to_string(), row.clone()).is_none(),
                        "duplicate migration marker"
                    );
                }
            }
        }
        found
    }

    fn assert_moved(&self, ids: &[&String]) -> HashMap<String, Value> {
        let migrated = self.migrated();
        let moved: BTreeSet<&str> = migrated.keys().map(String::as_str).collect();
        let expected: BTreeSet<&str> = ids.iter().map(|id| id.as_str()).collect();
        assert_eq!(moved, expected);
        for old in ids {
            let original = self.show(&self.source, old);
            let new = &migrated[old.as_str()];
            assert_eq!(field(&original, "status"), "closed");
            assert_eq!(
                field(&original, "close_reason"),
                format!("migrated-to: {}", field(new, "id"))
            );
            assert_eq!(field(new, "status"), "open");
            assert_eq!(field(new, "assignee"), "");
        }
        migrated
    }
}

/// Run `scenario` against a fresh fixture for each way of launching the command.
fn each_launcher(scenario: impl Fn(&Fixture)) {
    for launcher in [Launcher::Script, Launcher::Binary] {
        eprintln!("launcher: {launcher:?}");
        scenario(&Fixture::new(launcher));
    }
}

fn ok(output: &Output) {
    assert_eq!(output.status.code(), Some(0), "{}", text(output));
}

fn code(output: &Output, expected: i32) {
    assert_eq!(output.status.code(), Some(expected), "{}", text(output));
}

fn pair(row: &Value) -> (String, String, String) {
    (
        field(row, "issue_id").into(),
        field(row, "depends_on_id").into(),
        field(row, "type").into(),
    )
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn moves_an_open_part_with_its_open_tasks_and_their_edges() {
    // Catches omitted metadata, reversed blocks, missing parents and per-part preflight.
    each_launcher(|t| {
        let (epic, part, first, second) = t.graph();
        let other = t.create(
            "Second part",
            &[
                "--type",
                "epic",
                "--parent",
                &epic,
                "--labels",
                "member:weforge-method",
                "--status",
                "in_progress",
            ],
        );
        t.bd(&t.source, &["update", &second, "--status", "blocked"]);
        t.bd(
            &t.source,
            &["dep", "add", &second, &other, "--type", "blocks"],
        );
        let before: HashMap<String, Value> = t
            .rows(&t.source)
            .into_iter()
            .map(|r| (field(&r, "id").to_string(), r))
            .collect();
        ok(&t.mv(&[], None));
        let moved = t.assert_moved(&[&part, &first, &second, &other]);
        for (old, new) in &moved {
            for key in ["title", "priority", "issue_type", "external_ref"] {
                assert_eq!(new.get(key), before[old].get(key), "{key} of {old}");
            }
            assert_eq!(
                new.get("labels").cloned().unwrap_or(Value::Array(vec![])),
                before[old]
                    .get("labels")
                    .cloned()
                    .unwrap_or(Value::Array(vec![]))
            );
            assert_eq!(
                field(new, "description"),
                format!(
                    "{}\nmigrated-from: {old}",
                    field(&before[old], "description")
                )
            );
        }
        assert!(moved[&part].get("parent").is_none());
        assert!(moved[&other].get("parent").is_none());
        for task in [&first, &second] {
            assert_eq!(moved[task]["parent"], moved[&part]["id"]);
        }
        let ids: Vec<&str> = moved.values().map(|r| field(r, "id")).collect();
        let mut args = vec!["dep", "list"];
        args.extend(ids);
        let edges = t.bd(&t.target, &args).unwrap();
        let actual: BTreeSet<_> = edges.as_array().unwrap().iter().map(pair).collect();
        let id = |old: &String| field(&moved[old], "id").to_string();
        let expected = BTreeSet::from([
            (id(&first), id(&part), "parent-child".to_string()),
            (id(&second), id(&part), "parent-child".to_string()),
            (id(&first), id(&second), "blocks".to_string()),
            (id(&second), id(&other), "blocks".to_string()),
        ]);
        assert_eq!(actual, expected);
        let mut sorted = [&part, &other];
        sorted.sort();
        let mut want = vec!["Existing note".to_string()];
        want.extend(
            sorted
                .iter()
                .map(|p| format!("{MEMBER}: part moved to the rig's scope as {}", id(p))),
        );
        assert_eq!(lines(&t.show(&t.source, &epic), "notes"), want);
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn leaves_closed_tasks_in_place_and_drops_edges_to_them() {
    // Catches migrating closed work or retaining references to it.
    each_launcher(|t| {
        let (_epic, part, first, second) = t.graph();
        t.bd(&t.source, &["close", &second, "--reason", "Already done"]);
        let related = t.create(
            "Closed related task",
            &["--parent", &part, "--status", "closed"],
        );
        t.bd(
            &t.source,
            &["dep", "add", &first, &related, "--type", "related"],
        );
        let pick = |rows: Vec<Value>| -> Vec<Value> {
            rows.into_iter()
                .filter(|r| [&second, &related].contains(&&field(r, "id").to_string()))
                .collect()
        };
        let closed_before = pick(t.rows(&t.source));
        ok(&t.mv(&[], None));
        let moved = t.assert_moved(&[&part, &first]);
        assert_eq!(pick(t.rows(&t.source)), closed_before);
        let description = field(&moved[&first], "description");
        assert!(!description.contains(second.as_str()));
        assert!(!description.contains(related.as_str()));
        let deps: Vec<(String, String)> = moved[&first]["dependencies"]
            .as_array()
            .map(|d| {
                d.iter()
                    .map(|e| (field(e, "depends_on_id").into(), field(e, "type").into()))
                    .collect()
            })
            .unwrap_or_default();
        assert_eq!(
            deps,
            vec![(
                field(&moved[&part], "id").to_string(),
                "parent-child".into()
            )]
        );
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn refuses_an_open_edge_leaving_the_part() {
    // Catches partial writes, missed incoming blockers and stopping at the first refusal.
    each_launcher(|t| {
        let (_epic, _part, first, second) = t.graph();
        let outside = t.create("Outside blocker", &[]);
        let incoming = t.create("Outside dependent", &["--status", "deferred"]);
        t.bd(
            &t.source,
            &["dep", "add", &first, &outside, "--type", "blocks"],
        );
        t.bd(
            &t.source,
            &["dep", "add", &incoming, &second, "--type", "blocks"],
        );
        let before = t.rows(&t.source);
        let result = t.mv(&[], None);
        code(&result, 2);
        let out = stdout(&result);
        for (a, b) in [(&first, &outside), (&incoming, &second)] {
            assert!(
                out.lines().any(|l| l.contains(a.as_str())
                    && l.contains(b.as_str())
                    && l.contains("blocks")),
                "{out}"
            );
        }
        assert_eq!(t.rows(&t.target), Vec::<Value>::new());
        assert_eq!(t.rows(&t.source), before);
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn a_rerun_after_an_interruption_creates_nothing_twice() {
    // Catches duplicate creates, duplicate edges and duplicate epic notes on replay.
    each_launcher(|t| {
        let (epic, part, first, second) = t.graph();
        let before = t.rows(&t.source);
        code(&t.mv(&[], Some(2)), 1);
        assert_eq!(t.rows(&t.target).len(), 2);
        assert_eq!(t.rows(&t.source), before);
        ok(&t.mv(&[], None));
        let moved = t.assert_moved(&[&part, &first, &second]);
        let note = format!(
            "{MEMBER}: part moved to the rig's scope as {}",
            field(&moved[&part], "id")
        );
        let count = lines(&t.show(&t.source, &epic), "notes")
            .iter()
            .filter(|l| **l == note)
            .count();
        assert_eq!(count, 1);
        let (before_source, before_target) = (t.rows(&t.source), t.rows(&t.target));
        ok(&t.mv(&[], None));
        assert_eq!(t.rows(&t.source), before_source);
        assert_eq!(t.rows(&t.target), before_target);
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn releases_claims() {
    // Catches copying an assignee or in_progress status into the rig.
    each_launcher(|t| {
        let (_epic, part, first, second) = t.graph();
        for bead in [&part, &first, &second] {
            t.bd(&t.source, &["update", bead, "--claim"]);
        }
        ok(&t.mv(&[], None));
        t.assert_moved(&[&part, &first, &second]);
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn dry_run_writes_nothing() {
    // Catches creates, closes or note appends before the dry-run boundary.
    each_launcher(|t| {
        let (_epic, part, first, second) = t.graph();
        let before = t.rows(&t.source);
        let result = t.mv(&["--dry-run"], None);
        ok(&result);
        for bead in [&part, &first, &second] {
            assert!(stdout(&result).contains(bead.as_str()), "{}", text(&result));
        }
        assert_eq!(t.rows(&t.source), before);
        assert_eq!(t.rows(&t.target), Vec::<Value>::new());
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn nothing_to_move_exits_zero() {
    // Catches selecting other repositories, closed parts or blocked parts.
    each_launcher(|t| {
        t.create(
            "Other repository",
            &["--type", "epic", "--labels", "member:other"],
        );
        t.create(
            "Finished part",
            &[
                "--type",
                "epic",
                "--labels",
                "member:weforge-method",
                "--status",
                "closed",
            ],
        );
        t.create(
            "Blocked part",
            &[
                "--type",
                "epic",
                "--labels",
                "member:weforge-method",
                "--status",
                "blocked",
            ],
        );
        let before = t.rows(&t.source);
        ok(&t.mv(&[], None));
        assert_eq!(t.rows(&t.source), before);
        assert_eq!(t.rows(&t.target), Vec::<Value>::new());
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn records_other_external_edges_in_the_moved_description() {
    // Catches silently losing either direction of nonblocking external relationships.
    each_launcher(|t| {
        let (_epic, part, first, second) = t.graph();
        let outside = t.create("Related open work", &[]);
        t.bd(
            &t.source,
            &["dep", "add", &first, &outside, "--type", "discovered-from"],
        );
        t.bd(
            &t.source,
            &["dep", "add", &outside, &second, "--type", "tracks"],
        );
        ok(&t.mv(&[], None));
        let moved = t.assert_moved(&[&part, &first, &second]);
        assert!(
            lines(&moved[&first], "description").contains(&format!("discovered-from: {outside}"))
        );
        assert!(lines(&moved[&second], "description").contains(&format!("tracks: {outside}")));
        assert_eq!(field(&t.show(&t.source, &outside), "status"), "open");
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn does_not_append_an_epic_note_that_already_exists() {
    // Catches a substring check mistaking a similar note, or an unconditional append.
    each_launcher(|t| {
        let (epic, part, first, second) = t.graph();
        let target_part = t.create_in(
            &t.target,
            "Existing copy",
            &[
                "--type",
                "epic",
                "--description",
                &format!("migrated-from: {part}"),
            ],
        );
        let note = format!("{MEMBER}: part moved to the rig's scope as {target_part}");
        t.bd(&t.source, &["update", &epic, "--append-notes", &note]);
        ok(&t.mv(&[], None));
        t.assert_moved(&[&part, &first, &second]);
        assert_eq!(
            lines(&t.show(&t.source, &epic), "notes"),
            vec!["Existing note".to_string(), note]
        );
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn finishes_the_epic_note_after_the_original_part_was_closed() {
    // Catches losing the final note if interrupted between closing and appending.
    each_launcher(|t| {
        let (epic, part, first, second) = t.graph();
        code(&t.mv(&[], Some(3)), 1);
        let moved = t.migrated();
        for old in [&second, &first, &part] {
            let reason = format!("migrated-to: {}", field(&moved[old], "id"));
            t.bd(&t.source, &["close", old, "--reason", &reason]);
        }
        ok(&t.mv(&[], None));
        assert_eq!(t.rows(&t.target).len(), 3);
        let note = format!(
            "{MEMBER}: part moved to the rig's scope as {}",
            field(&moved[&part], "id")
        );
        assert_eq!(
            lines(&t.show(&t.source, &epic), "notes"),
            vec!["Existing note".to_string(), note]
        );
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn migration_markers_match_whole_lines() {
    // Catches reusing a different bead whose marker only shares an ID prefix.
    each_launcher(|t| {
        let (_epic, part, first, _second) = t.graph();
        let decoy = t.create_in(
            &t.target,
            "Unrelated copy",
            &["--description", &format!("migrated-from: {part}suffix")],
        );
        ok(&t.mv(&[], None));
        let moved = t.migrated();
        assert_eq!(t.rows(&t.target).len(), 4);
        assert_ne!(field(&moved[&part], "id"), decoy);
        assert_eq!(moved[&first]["parent"], moved[&part]["id"]);
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn refuses_the_same_store_without_writing() {
    // Catches a mistaken path copying and closing work in its original scope.
    each_launcher(|t| {
        t.graph();
        let before = t.rows(&t.source);
        let alias = t.root.join("same-store");
        std::os::unix::fs::symlink(&t.source, &alias).unwrap();
        code(&t.mv(&["--to", &alias.display().to_string()], None), 2);
        assert_eq!(t.rows(&t.source), before);
    });
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn refuses_duplicate_migration_markers_before_writing() {
    // Catches guessing which copy to use and closing originals against the wrong one.
    each_launcher(|t| {
        let (_epic, part, _first, _second) = t.graph();
        for title in ["One possible copy", "Another possible copy"] {
            t.create_in(
                &t.target,
                title,
                &[
                    "--type",
                    "epic",
                    "--description",
                    &format!("migrated-from: {part}"),
                ],
            );
        }
        let (before_source, before_target) = (t.rows(&t.source), t.rows(&t.target));
        let result = t.mv(&[], None);
        code(&result, 2);
        assert!(stdout(&result).contains(part.as_str()));
        assert_eq!(t.rows(&t.source), before_source);
        assert_eq!(t.rows(&t.target), before_target);
    });
}
