//! loop-in-city: derive rearranges the approved plan's text into build inputs.

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::derive::{Context, PartWait, read_part, read_spec, render};

const FIXTURE_PLAN: &str = include_str!("fixtures/derive/plan.md");
const FIXTURE_SPEC: &str = include_str!("fixtures/derive/spec.md");
const ORDERED_PLAN: &str = include_str!("fixtures/derive/ordered-plan.md");
const INVALID_PLAN: &str = include_str!("fixtures/derive/invalid-plan.md");

/// loop-in-city: the command sees one city, a plan repository and a separate rig.
struct CommandFixture {
    h: Harness,
    repo: PathBuf,
    rig: PathBuf,
    city: PathBuf,
    plan: PathBuf,
    script: PathBuf,
    work: PathBuf,
    answers: Map<String, Value>,
    expected_calls: Vec<Value>,
}

impl CommandFixture {
    fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        h.link("python3");
        symlink(
            env!("CARGO_BIN_EXE_weforge-derive"),
            h.bin.join("weforge-derive"),
        )
        .unwrap();
        let repo = h.root.path().join("plan-repo");
        let rig = h.root.path().join("commons");
        let city = h.root.path().join("city");
        fs::create_dir_all(repo.join("tests/fixtures/derive")).unwrap();
        fs::create_dir_all(rig.join("worktrees")).unwrap();
        fs::write(rig.join("AGENTS.md"), "Checks: `cargo test`.\n").unwrap();
        fs::create_dir(&city).unwrap();
        assert!(
            Command::new("git")
                .args(["init", "-q"])
                .arg(&repo)
                .status()
                .unwrap()
                .success()
        );
        let plan = repo.join("tests/fixtures/derive/plan.md");
        fs::write(&plan, FIXTURE_PLAN).unwrap();
        fs::write(repo.join("tests/fixtures/derive/spec.md"), FIXTURE_SPEC).unwrap();
        let pack = h.root.path().join("upstream");
        fs::create_dir_all(pack.join("formulas")).unwrap();
        fs::create_dir_all(pack.join("assets/scripts")).unwrap();
        let script = pack.join("assets/scripts/create_beads_from_tasks.py");
        fs::write(
            &script,
            "# loop-in-city: python3's canned answer models this script.\n",
        )
        .unwrap();
        let work = rig.join("worktrees/weforge-build.loop-in-city.8");
        Self {
            h,
            repo,
            rig,
            city,
            plan,
            script,
            work,
            answers: Map::new(),
            expected_calls: Vec::new(),
        }
    }

    fn answer(&mut self, tool: &str, args: Vec<String>, answer: Value) {
        let key = serde_json::to_string(&json!([tool, args])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(answer);
        self.expected_calls.push(json!([tool, args]));
    }

    fn gc(&mut self, args: &[&str], stdout: Value) {
        let mut full = vec!["--city".to_owned(), self.city.display().to_string()];
        full.extend(args.iter().map(|s| s.to_string()));
        self.answer("gc", full, json!({"stdout": stdout.to_string()}));
    }

    /// What the making of `plan`'s part 8 asks, where its bead is to be `made`.
    fn creation_answers(&mut self, plan: &str, made: &str) {
        self.gc(
            &["rig", "list", "--json"],
            json!({"ok": true, "rigs": [{"name": "weforge-commons", "path": self.rig}]}),
        );
        self.gc(
            &[
                "bd",
                "list",
                "--label",
                "loop-in-city",
                "-t",
                "epic",
                "--no-parent",
                "--json",
            ],
            json!([{"id": "change-epic", "priority": 1}]),
        );
        self.gc(
            &[
                "bd",
                "--rig",
                "weforge-commons",
                "list",
                "--label",
                "loop-in-city",
                "--label",
                "member:weforge-commons",
                "-t",
                "epic",
                "--all",
                "--json",
            ],
            json!([]),
        );
        let part = read_part(plan, 8).unwrap();
        let mut args = vec!["--city".to_owned(), self.city.display().to_string()];
        args.extend(
            [
                "bd",
                "--rig",
                "weforge-commons",
                "create",
                "weforge-commons: carry the plan's text (loop-in-city)",
                "-t",
                "epic",
                "-l",
                "loop-in-city",
                "-l",
                "member:weforge-commons",
                "-p",
                "1",
                "-d",
            ]
            .map(str::to_owned),
        );
        args.push(part.prose);
        args.extend([
            "--metadata".to_owned(),
            json!({"weforge.plan.part": "8"}).to_string(),
            "--silent".to_owned(),
        ]);
        self.answer("gc", args, json!({"stdout": format!("{made}\n")}));
        self.gc(&["formula", "show", "build-from-convoy", "--json"], json!({"search_paths": [self.script.parent().unwrap().parent().unwrap().parent().unwrap().join("formulas")]}));
        let script_args = vec![
            self.script.display().to_string(),
            self.work.join("tasks.md").display().to_string(),
            "--city".into(),
            self.city.display().to_string(),
        ];
        let mut dry = script_args.clone();
        dry.push("--dry-run".into());
        self.answer(
            "python3",
            dry,
            json!({"stdout": "loop-in-city: dry run passed\n"}),
        );
        self.answer("python3", script_args, json!({"created_beads": "## Created Beads\n\n| Key | Kind | Bead ID | Title |\n|---|---|---|---|\n| part-8 | convoy | part-convoy | loop-in-city |\n| 8.1 | bead | task-one | loop-in-city first task |\n| 8.2 | bead | task-two | loop-in-city second task |\n"}));
        let part_meta = format!("weforge.publish.part={made}");
        self.gc(
            &[
                "bd",
                "--rig",
                "weforge-commons",
                "show",
                "part-convoy",
                "--json",
            ],
            json!([{"id": "part-convoy", "status": "open", "labels": [], "metadata": {}}]),
        );
        self.gc(
            &[
                "bd",
                "--rig",
                "weforge-commons",
                "update",
                "part-convoy",
                "--add-label",
                "loop-in-city",
                "--add-label",
                "member:weforge-commons",
                "--set-metadata",
                &part_meta,
            ],
            json!({}),
        );
        for id in ["task-one", "task-two"] {
            self.gc(
                &["bd", "--rig", "weforge-commons", "show", id, "--json"],
                json!([{"id": id, "status": "open", "assignee": "", "parent": null}]),
            );
            self.gc(
                &[
                    "bd",
                    "--rig",
                    "weforge-commons",
                    "update",
                    id,
                    "--parent",
                    made,
                ],
                json!({}),
            );
        }
    }

    fn run(&self, extra: &[&str]) -> Output {
        self.command()
            .arg("--city")
            .arg(&self.city)
            .args(extra)
            .output()
            .unwrap()
    }

    fn command(&self) -> Command {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, serde_json::to_vec(&self.answers).unwrap()).unwrap();
        let mut command = Command::new("sh");
        command
            .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("commands/derive/run.sh"))
            .arg(&self.plan)
            .args(["--part", "8"])
            .current_dir(&self.repo)
            .env_clear()
            .envs(self.h.env())
            .env("STUB_FIXTURE", fixture)
            .env("STUB_LOG", &self.h.log);
        command
    }

    fn replace_gc(&mut self, args: &[&str], stdout: Value) {
        let mut full = vec!["--city".to_owned(), self.city.display().to_string()];
        full.extend(args.iter().map(|s| s.to_string()));
        self.answers
            .remove(&serde_json::to_string(&json!(["gc", full])).unwrap());
        self.gc(args, stdout);
    }

    fn python_answer(&mut self, dry: bool, force: bool, answer: Value) {
        let mut args = vec![
            self.script.display().to_string(),
            self.work.join("tasks.md").display().to_string(),
            "--city".into(),
            self.city.display().to_string(),
        ];
        if dry {
            args.push("--dry-run".into());
        }
        if force {
            args.push("--force".into());
        }
        self.answers
            .remove(&serde_json::to_string(&json!(["python3", args])).unwrap());
        self.answer("python3", args, answer);
    }

    fn existing(&mut self, old: &[(&str, &str)]) {
        self.creation_answers(FIXTURE_PLAN, "part-epic");
        self.replace_gc(
            &[
                "bd",
                "--rig",
                "weforge-commons",
                "list",
                "--label",
                "loop-in-city",
                "--label",
                "member:weforge-commons",
                "-t",
                "epic",
                "--all",
                "--json",
            ],
            json!([{"id": "part-epic", "metadata": {"weforge.plan.part": "8"}}]),
        );
        let mut tasks = fixture_files().tasks_md.replace(
            "status: approved\n",
            "status: created\ncreated_beads_at: 2026-11-01T00:00:00Z\n",
        );
        tasks.push_str("\n## Created Beads\n\n| Key | Kind | Bead ID | Title |\n|---|---|---|---|\n| part-8 | convoy | part-convoy | loop-in-city |\n");
        for (key, id) in old {
            tasks.push_str(&format!("| {key} | bead | {id} | loop-in-city |\n"));
        }
        fs::create_dir_all(&self.work).unwrap();
        fs::write(self.work.join("tasks.md"), tasks).unwrap();
        self.python_answer(true, true, json!({}));
        self.python_answer(false, true, json!({"created_beads": "## Created Beads\n\n| Key | Kind | Bead ID | Title |\n|---|---|---|---|\n| part-8 | convoy | part-convoy | loop-in-city |\n| 8.1 | bead | task-one | loop-in-city |\n| 8.2 | bead | task-two | loop-in-city |\n"}));
        self.replace_gc(
            &["bd", "--rig", "weforge-commons", "show", "part-convoy", "--json"],
            json!([{"id": "part-convoy", "status": "open", "labels": ["loop-in-city", "member:weforge-commons"], "metadata": {"weforge.publish.part": "part-epic"}}]),
        );
        let part = read_part(FIXTURE_PLAN, 8).unwrap();
        for (task, id) in part.tasks.iter().zip(["task-one", "task-two"]) {
            self.replace_gc(
                &["bd", "--rig", "weforge-commons", "show", id, "--json"],
                json!([{"id": id, "status": "open", "assignee": "", "parent": "part-epic", "title": task.title, "description": task.brief}]),
            );
        }
    }

    fn success(&self, extra: &[&str]) -> String {
        let output = self.run(extra);
        assert!(
            output.status.success(),
            "loop-in-city: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).unwrap()
    }

    fn updates(&self) -> Vec<Value> {
        self.h
            .calls()
            .into_iter()
            .filter(|call| {
                call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|word| word == "update" || word == "create")
            })
            .collect()
    }
}

#[test]
fn derive_runs_upstream_s_script_with_weforge_python() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    let bound = f.h.root.path().join("bound interpreter");
    fs::create_dir(&bound).unwrap();
    let python = bound.join("python3");
    symlink(env!("CARGO_BIN_EXE_weforge-test-double"), &python).unwrap();
    let fallback = f.h.bin.join("python3");
    fs::remove_file(&fallback).unwrap();
    support::stand_in(
        &fallback,
        "#!/bin/sh\necho 'factory-definition: unbound python3 was used' >&2\nexit 97\n",
    );

    let result = f
        .command()
        .arg("--city")
        .arg(&f.city)
        .env("WEFORGE_PYTHON", &python)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "factory-definition: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let calls: Vec<_> =
        f.h.calls()
            .into_iter()
            .filter(|call| call["tool"] == "python3")
            .collect();
    assert_eq!(calls.len(), 2, "dry-run and real creation use bound Python");
    assert!(
        calls[0]["argv"]
            .as_array()
            .unwrap()
            .contains(&json!("--dry-run"))
    );
    assert!(
        !calls[1]["argv"]
            .as_array()
            .unwrap()
            .contains(&json!("--dry-run"))
    );
    assert!(
        fs::read_to_string(f.work.join("tasks.md"))
            .unwrap()
            .contains("| 8.1 | bead | task-one |")
    );
}

#[test]
fn it_makes_the_part_runs_the_script_twice_and_reparents() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    let result = f.run(&[]);
    assert!(
        result.status.success(),
        "loop-in-city derive failed: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    let calls: Vec<_> =
        f.h.calls()
            .iter()
            .map(|call| json!([call["tool"], call["argv"]]))
            .collect();
    assert_eq!(calls, f.expected_calls);
    let tasks = fs::read_to_string(f.work.join("tasks.md")).unwrap();
    let rendered = payload(&tasks);
    assert_eq!(rendered["target_rig"], "weforge-commons");
    assert_eq!(rendered["convoys"][0]["beads"][0]["priority"], 1);
    assert_eq!(
        rendered["convoys"][0]["beads"][1]["dependencies"],
        json!(["8.1"])
    );
    assert!(f.work.join("requirements.md").is_file());
    assert!(f.work.join("implementation-plan.md").is_file());
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(
        stdout.starts_with("part: part-epic\nconvoy: part-convoy\n"),
        "{stdout}"
    );
    assert!(stdout.contains("made: 8.1 task-one\n"), "{stdout}");
    assert!(stdout.contains("made: 8.2 task-two\n"), "{stdout}");
    assert!(
        stdout.contains(&format!("var: artifact_root={}/\n", f.work.display())),
        "{stdout}"
    );
}

#[test]
fn a_rerun_reuses_the_part_and_makes_only_the_new() {
    let mut f = CommandFixture::new();
    f.existing(&[("8.1", "task-one")]);
    let stdout = f.success(&[]);
    assert!(!stdout.contains("made: 8.1"), "{stdout}");
    assert!(stdout.contains("made: 8.2 task-two\n"), "{stdout}");
    assert!(f.updates().is_empty());
    let calls: Vec<_> =
        f.h.calls()
            .into_iter()
            .filter(|call| call["tool"] == "python3")
            .collect();
    assert_eq!(calls.len(), 2);
    for call in &calls {
        assert!(
            call["argv"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s == "--force")
        );
        let carried = call["tasks_md"].as_str().unwrap();
        assert!(carried.contains("status: created\n"));
        assert!(carried.contains("created_beads_at: 2026-11-01T00:00:00Z\n"));
        assert!(carried.contains("| 8.1 | bead | task-one |"));
    }
}

#[test]
fn two_parts_of_one_rig_are_told_apart_by_their_number() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    f.replace_gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "list",
            "--label",
            "loop-in-city",
            "--label",
            "member:weforge-commons",
            "-t",
            "epic",
            "--all",
            "--json",
        ],
        json!([
            {"id": "different-part", "metadata": {"weforge.plan.part": "7"}},
            {"id": "legacy-part", "metadata": {}},
            {"id": "part-epic", "metadata": {"weforge.plan.part": "8"}}
        ]),
    );
    let stdout = f.success(&[]);
    assert!(stdout.starts_with("part: part-epic\n"));
    assert!(!f.h.calls().iter().any(|call| {
        call["argv"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "create")
    }));
}

#[test]
fn a_part_number_stored_as_a_number_is_found() {
    // bd keeps `--set-metadata weforge.plan.part=8` as the number 8, so a part
    // made by hand at a plan's approval carries no string.
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    f.replace_gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "list",
            "--label",
            "loop-in-city",
            "--label",
            "member:weforge-commons",
            "-t",
            "epic",
            "--all",
            "--json",
        ],
        json!([
            {"id": "different-part", "metadata": {"weforge.plan.part": 7}},
            {"id": "part-epic", "metadata": {"weforge.plan.part": 8}}
        ]),
    );
    let stdout = f.success(&["--dry-run"]);
    assert!(stdout.starts_with("part: part-epic\n"), "{stdout}");
    let stdout = f.success(&[]);
    assert!(stdout.starts_with("part: part-epic\n"), "{stdout}");
    assert!(!f.h.calls().iter().any(|call| {
        call["argv"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "create")
    }));
}

#[test]
fn a_dry_run_writes_nothing_in_the_store() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    let stdout = f.success(&["--dry-run"]);
    assert!(stdout.contains("part: would be made\n"), "{stdout}");
    assert!(f.updates().is_empty());
    let calls: Vec<_> =
        f.h.calls()
            .into_iter()
            .filter(|call| call["tool"] == "python3")
            .collect();
    assert!(calls.is_empty());
    assert!(!f.work.exists());
    assert!(
        stdout.ends_with(&format!(
            "rig: weforge-commons\nvar: artifact_root={0}/\nvar: requirements_path={0}/requirements.md\nvar: plan_path={0}/implementation-plan.md\nvar: decomposition_path={0}/tasks.md\nvar: interaction_mode=autonomous\nvar: push=true\nvar: open_pr=true\n",
            f.work.display()
        )),
        "{stdout}"
    );
}

#[test]
fn a_dry_run_leaves_existing_artifacts_byte_for_byte_unchanged() {
    let mut f = CommandFixture::new();
    f.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    fs::write(
        f.work.join("requirements.md"),
        b"existing requirements\0\xff",
    )
    .unwrap();
    fs::write(f.work.join("implementation-plan.md"), b"existing plan\r\n").unwrap();
    fs::write(f.work.join("keep.txt"), b"unrelated artifact").unwrap();
    let snapshot = || {
        fs::read_dir(&f.work)
            .unwrap()
            .map(|entry| {
                let path = entry.unwrap().path();
                let bytes = fs::read(&path).unwrap();
                (path, bytes)
            })
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let before = snapshot();
    let stdout = f.success(&["--dry-run"]);
    assert_eq!(snapshot(), before);
    assert!(stdout.contains(&format!("var: artifact_root={}/\n", f.work.display())));
    assert!(f.updates().is_empty());
    assert!(!f.h.calls().iter().any(|call| call["tool"] == "python3"));
}

#[test]
fn a_changed_brief_is_rewritten_while_unclaimed() {
    let mut f = CommandFixture::new();
    f.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    let task = read_part(FIXTURE_PLAN, 8).unwrap().tasks.remove(0);
    f.replace_gc(
        &["bd", "--rig", "weforge-commons", "show", "task-one", "--json"],
        json!([{"id": "task-one", "status": "open", "assignee": "", "parent": "part-epic", "title": task.title, "description": "loop-in-city: old brief"}]),
    );
    f.gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "update",
            "task-one",
            "--description",
            &task.brief,
        ],
        json!({}),
    );
    assert!(f.success(&[]).contains("rewrote: 8.1 task-one\n"));
    assert_eq!(f.updates().len(), 1);
}

#[test]
fn a_changed_title_is_rewritten_while_unclaimed_and_left_when_claimed() {
    let task = read_part(FIXTURE_PLAN, 8).unwrap().tasks.remove(0);

    // Title and brief both changed: one update writes both.
    let mut both = CommandFixture::new();
    both.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    both.replace_gc(
        &["bd", "--rig", "weforge-commons", "show", "task-one", "--json"],
        json!([{"id": "task-one", "status": "open", "assignee": "", "parent": "part-epic", "title": "old title", "description": "loop-in-city: old brief"}]),
    );
    both.gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "update",
            "task-one",
            "--title",
            &task.title,
            "--description",
            &task.brief,
        ],
        json!({}),
    );
    assert!(both.success(&[]).contains("rewrote: 8.1 task-one\n"));
    assert_eq!(both.updates().len(), 1);

    // Title alone changed: updates only the title, and dry-run previews without writing.
    let mut title_only = CommandFixture::new();
    title_only.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    title_only.replace_gc(
        &["bd", "--rig", "weforge-commons", "show", "task-one", "--json"],
        json!([{"id": "task-one", "status": "open", "assignee": "", "parent": "part-epic", "title": "old title", "description": task.brief}]),
    );
    assert!(
        title_only
            .success(&["--dry-run"])
            .contains("rewrote: 8.1 task-one would rewrite\n")
    );
    assert!(title_only.updates().is_empty());

    let mut title_write = CommandFixture::new();
    title_write.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    title_write.replace_gc(
        &["bd", "--rig", "weforge-commons", "show", "task-one", "--json"],
        json!([{"id": "task-one", "status": "open", "assignee": "", "parent": "part-epic", "title": "old title", "description": task.brief}]),
    );
    title_write.gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "update",
            "task-one",
            "--title",
            &task.title,
        ],
        json!({}),
    );
    assert!(title_write.success(&[]).contains("rewrote: 8.1 task-one\n"));
    assert_eq!(title_write.updates().len(), 1);

    // Claimed, in-progress, or closed tasks keep their old title.
    for (status, assignee) in [("open", "hand"), ("in_progress", ""), ("closed", "")] {
        let mut claimed = CommandFixture::new();
        claimed.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
        claimed.replace_gc(
            &["bd", "--rig", "weforge-commons", "show", "task-one", "--json"],
            json!([{"id": "task-one", "status": status, "assignee": assignee, "parent": "part-epic", "title": "old title", "description": task.brief}]),
        );
        assert!(
            claimed
                .success(&[])
                .contains("left: 8.1 task-one claimed\n")
        );
        assert!(claimed.updates().is_empty());
    }
}

#[test]
fn a_claimed_task_is_left() {
    for (status, assignee) in [("open", "hand"), ("in_progress", ""), ("closed", "")] {
        let mut f = CommandFixture::new();
        f.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
        f.replace_gc(&["bd", "--rig", "weforge-commons", "show", "task-one", "--json"], json!([{"id": "task-one", "status": status, "assignee": assignee, "parent": "part-epic", "description": "loop-in-city: old brief"}]));
        assert!(f.success(&[]).contains("left: 8.1 task-one claimed\n"));
        assert!(f.updates().is_empty());
    }
}

#[test]
fn a_convoy_is_labeled_and_linked_to_its_part_without_overwriting_existing_records() {
    // An older convoy without labels or part metadata gains all three on rerun.
    let mut missing = CommandFixture::new();
    missing.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    missing.replace_gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "show",
            "part-convoy",
            "--json",
        ],
        json!([{"id": "part-convoy", "status": "open", "labels": [], "metadata": {}}]),
    );
    missing.success(&[]);
    assert_eq!(missing.updates().len(), 1);
    assert_eq!(
        missing.updates()[0]["argv"],
        json!([
            "--city",
            missing.city.display().to_string(),
            "bd",
            "--rig",
            "weforge-commons",
            "update",
            "part-convoy",
            "--add-label",
            "loop-in-city",
            "--add-label",
            "member:weforge-commons",
            "--set-metadata",
            "weforge.publish.part=part-epic",
        ])
    );

    // A convoy that already has a slug label and another recorded part keeps
    // that part and gains only the missing member label.
    let mut partial = CommandFixture::new();
    partial.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    partial.replace_gc(
        &["bd", "--rig", "weforge-commons", "show", "part-convoy", "--json"],
        json!([{"id": "part-convoy", "status": "open", "labels": ["loop-in-city"], "metadata": {"weforge.publish.part": "other-part"}}]),
    );
    partial.gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "update",
            "part-convoy",
            "--add-label",
            "member:weforge-commons",
        ],
        json!({}),
    );
    partial.success(&[]);
    assert_eq!(partial.updates().len(), 1);

    // A closed convoy is left alone even when unlabeled.
    let mut closed = CommandFixture::new();
    closed.existing(&[("8.1", "task-one"), ("8.2", "task-two")]);
    closed.replace_gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "show",
            "part-convoy",
            "--json",
        ],
        json!([{"id": "part-convoy", "status": "closed", "labels": [], "metadata": {}}]),
    );
    closed.success(&[]);
    assert!(closed.updates().is_empty());
}

#[test]
fn a_removed_task_is_named_and_left() {
    let mut f = CommandFixture::new();
    f.existing(&[
        ("8.1", "task-one"),
        ("8.2", "task-two"),
        ("8.3", "removed-task"),
    ]);
    assert!(f.success(&[]).contains("removed: 8.3 removed-task\n"));
    assert!(f.updates().is_empty());
    assert!(!f.h.calls().iter().any(|call| {
        call["argv"]
            .as_array()
            .unwrap()
            .iter()
            .any(|s| s == "removed-task")
    }));
}

#[test]
fn a_repository_that_is_not_a_rig_is_refused_with_2() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    f.replace_gc(&["rig", "list", "--json"], json!({"rigs": []}));
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(2));
    let error = String::from_utf8(output.stderr).unwrap();
    assert!(
        error.contains("weforge-commons") && error.contains("upstream") && error.contains("rig"),
        "{error}"
    );
    assert!(f.updates().is_empty());
}

#[test]
fn no_change_epic_is_refused_with_2() {
    for epics in [
        json!([]),
        json!([{"id": "one", "priority": 1}, {"id": "two", "priority": 1}]),
    ] {
        let mut f = CommandFixture::new();
        f.creation_answers(FIXTURE_PLAN, "part-epic");
        f.replace_gc(
            &[
                "bd",
                "list",
                "--label",
                "loop-in-city",
                "-t",
                "epic",
                "--no-parent",
                "--json",
            ],
            epics,
        );
        let output = f.run(&[]);
        assert_eq!(output.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&output.stderr).contains("epic"));
        assert!(f.updates().is_empty());
    }
}

#[test]
fn the_checkout_gains_no_file() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    for args in [
        vec!["add", "."],
        vec![
            "-c",
            "user.name=loop-in-city",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-q",
            "-m",
            "Start loop-in-city fixture",
        ],
    ] {
        assert!(
            Command::new("git")
                .current_dir(&f.repo)
                .args(args)
                .status()
                .unwrap()
                .success()
        );
    }
    f.success(&[]);
    let status = Command::new("git")
        .current_dir(&f.repo)
        .args(["status", "--porcelain"])
        .output()
        .unwrap();
    assert!(status.status.success());
    assert!(
        status.stdout.is_empty(),
        "{}",
        String::from_utf8_lossy(&status.stdout)
    );
}

#[test]
fn it_prints_the_part_the_convoy_and_the_sling() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    let stdout = f.success(&[]);
    let expected = format!(
        "part: part-epic\nconvoy: part-convoy\nmade: 8.1 task-one\nmade: 8.2 task-two\nrig: weforge-commons\nvar: artifact_root={0}/\nvar: requirements_path={0}/requirements.md\nvar: plan_path={0}/implementation-plan.md\nvar: decomposition_path={0}/tasks.md\nvar: interaction_mode=autonomous\nvar: push=true\nvar: open_pr=true\n",
        f.work.display()
    );
    assert_eq!(stdout, expected);
}

#[test]
fn a_failing_script_exits_1() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    f.python_answer(
        true,
        false,
        json!({"code": 9, "stderr": "loop-in-city: script failed\n"}),
    );
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("loop-in-city: script failed"));
    assert_eq!(
        f.h.calls()
            .iter()
            .filter(|call| call["tool"] == "python3")
            .count(),
        1
    );
}

#[test]
fn a_closed_part_is_refused_before_reusing_its_tasks() {
    for extra in [&["--dry-run"][..], &[]] {
        let mut f = CommandFixture::new();
        f.existing(&[("8.1", "task-one")]);
        f.replace_gc(
            &[
                "bd",
                "--rig",
                "weforge-commons",
                "list",
                "--label",
                "loop-in-city",
                "--label",
                "member:weforge-commons",
                "-t",
                "epic",
                "--all",
                "--json",
            ],
            json!([{"id":"part-epic","status":"closed","metadata":{"weforge.plan.part":8}}]),
        );
        let tasks = f.work.join("tasks.md");
        let before = fs::read(&tasks).unwrap();
        let output = f.run(extra);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(String::from_utf8_lossy(&output.stderr).contains("part 8 is closed"));
        assert_eq!(fs::read(tasks).unwrap(), before);
        assert!(!f.work.join("requirements.md").exists());
        assert!(f.updates().is_empty());
        assert!(f.h.calls().iter().all(|call| call["tool"] != "python3"));
    }
}

#[test]
fn two_matching_parts_are_refused() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    f.replace_gc(
        &[
            "bd",
            "--rig",
            "weforge-commons",
            "list",
            "--label",
            "loop-in-city",
            "--label",
            "member:weforge-commons",
            "-t",
            "epic",
            "--all",
            "--json",
        ],
        json!([
            {"id": "part-one", "metadata": {"weforge.plan.part": "8"}},
            {"id": "part-two", "metadata": {"weforge.plan.part": "8"}}
        ]),
    );
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(f.updates().is_empty());
}

#[test]
fn missing_worktrees_or_upstream_script_is_refused() {
    for missing in ["worktrees", "script"] {
        let mut f = CommandFixture::new();
        f.creation_answers(FIXTURE_PLAN, "part-epic");
        if missing == "worktrees" {
            fs::remove_dir(f.rig.join("worktrees")).unwrap();
        } else {
            fs::remove_file(&f.script).unwrap();
        }
        let output = f.run(&[]);
        assert_eq!(output.status.code(), Some(2));
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(missing),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}

#[test]
fn symlinked_worktrees_resolve_to_absolute_build_paths() {
    let mut f = CommandFixture::new();
    fs::remove_dir(f.rig.join("worktrees")).unwrap();
    let resolved = f.h.root.path().join("resolved-worktrees");
    fs::create_dir(&resolved).unwrap();
    symlink(&resolved, f.rig.join("worktrees")).unwrap();
    f.work = resolved.join("weforge-build.loop-in-city.8");
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    let stdout = f.success(&[]);
    assert!(stdout.contains(&format!("var: artifact_root={}/\n", f.work.display())));
    let tasks = fs::read_to_string(f.work.join("tasks.md")).unwrap();
    assert!(tasks.contains(&f.work.join("requirements.md").display().to_string()));
}

#[test]
fn the_city_comes_from_gc_city_or_is_required() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    let missing = f.command().output().unwrap();
    assert_eq!(missing.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&missing.stderr).contains("GC_CITY"));
    assert!(f.h.calls().is_empty());
    let supplied = f.command().env("GC_CITY", &f.city).output().unwrap();
    assert!(
        supplied.status.success(),
        "{}",
        String::from_utf8_lossy(&supplied.stderr)
    );
}

#[test]
fn a_rig_without_an_agents_checks_line_is_refused_before_any_write() {
    for extra in [&["--dry-run"][..], &[]] {
        let mut f = CommandFixture::new();
        f.creation_answers(FIXTURE_PLAN, "part-epic");
        fs::remove_file(f.rig.join("AGENTS.md")).unwrap();
        let output = f.run(extra);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("AGENTS.md") && stderr.contains("Checks:"),
            "{stderr}"
        );
        assert!(f.updates().is_empty());
        assert!(!f.work.exists());
    }

    for invalid in [
        "# Project instructions\n\nNo check command here.\n",
        "Checks:\n",
        "Checks:   \n",
        "```markdown\nChecks: `cargo test`\n```\n",
        "The project's `Checks:` line is read at publish.\n",
    ] {
        let mut f = CommandFixture::new();
        f.creation_answers(FIXTURE_PLAN, "part-epic");
        fs::write(f.rig.join("AGENTS.md"), invalid).unwrap();
        let output = f.run(&[]);
        assert_eq!(output.status.code(), Some(2), "{invalid:?}: {output:?}");
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(stderr.contains("Checks:"), "{invalid:?}: {stderr}");
        assert!(f.updates().is_empty());
        assert!(!f.work.exists());
    }

    for valid in [
        "Checks: `cargo test`.\n",
        "- Checks: `cargo test`.\n",
        "* Checks: `cargo test`.\n",
        "**Checks:** `cargo test`.\n",
        "- **Checks:** `cargo test`.\n",
    ] {
        let mut f = CommandFixture::new();
        f.creation_answers(FIXTURE_PLAN, "part-epic");
        fs::write(f.rig.join("AGENTS.md"), valid).unwrap();
        f.success(&["--dry-run"]);
    }
}

#[test]
fn a_rig_without_a_path_is_refused() {
    let mut f = CommandFixture::new();
    f.creation_answers(FIXTURE_PLAN, "part-epic");
    f.replace_gc(
        &["rig", "list", "--json"],
        json!({"rigs": [{"name": "weforge-commons"}]}),
    );
    let output = f.run(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("resolve"));
    assert!(!f.work.exists());
}

fn fixture_context() -> Context {
    Context {
        slug: "loop-in-city".into(),
        rig: "weforge-commons".into(),
        rig_root: "/workspace/commons".into(),
        work_dir: "/builds/loop-in-city/part-8".into(),
        spec_path: "/workspace/method/tests/fixtures/derive/spec.md".into(),
        plan_path: "/workspace/method/tests/fixtures/derive/plan.md".into(),
        priority: 1,
        time: "2026-11-12T00:00:00Z".into(),
    }
}

fn fixture_files() -> weforge_method::derive::Files {
    render(
        &read_part(FIXTURE_PLAN, 8).unwrap(),
        &read_spec(FIXTURE_SPEC).unwrap(),
        &fixture_context(),
    )
}

#[test]
fn the_plan_header_supplies_the_slug_and_spec_path() {
    let part = read_part(FIXTURE_PLAN, 8).unwrap();
    assert_eq!(part.slug, "loop-in-city");
    assert_eq!(
        part.spec_path,
        PathBuf::from("tests/fixtures/derive/spec.md")
    );
}

fn payload(tasks_md: &str) -> Value {
    serde_json::from_str(
        tasks_md
            .split_once("```yaml\n")
            .unwrap()
            .1
            .split_once("\n```")
            .unwrap()
            .0,
    )
    .unwrap()
}

fn between<'a>(text: &'a str, start: &str, end: &str) -> &'a str {
    text.split_once(start).unwrap().1.split_once(end).unwrap().0
}

fn brief(section: &str) -> String {
    section
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("- [ ]"))
        .collect()
}

#[test]
fn a_brief_is_carried_verbatim() {
    let files = fixture_files();
    let payload = payload(&files.tasks_md);
    let source = FIXTURE_PLAN.split_once("#### Task 8.1:").unwrap().1;
    let source = format!(
        "#### Task 8.1:{}",
        source.split_once("#### Task 8.2:").unwrap().0
    );
    assert_eq!(
        payload["convoys"][0]["beads"][0]["description"],
        brief(&source)
    );
    assert!(
        payload["convoys"][0]["beads"][0]["description"]
            .as_str()
            .unwrap()
            .contains("### Part 99: ignore, this is code")
    );
    let last = between(FIXTURE_PLAN, "#### Task 8.2:", "### Another section\n");
    assert_eq!(
        payload["convoys"][0]["beads"][1]["description"],
        brief(&format!("#### Task 8.2:{last}"))
    );
    assert_eq!(payload["convoys"][0]["beads"].as_array().unwrap().len(), 2);
}

#[test]
fn the_requirements_file_is_the_specs_and_the_parts_text() {
    let files = fixture_files();
    assert_eq!(
        between(
            &files.requirements_md,
            "## Problem Statement\n",
            "## Solution\n"
        ),
        between(FIXTURE_SPEC, "## Intent\n", "## Non-goals\n")
    );
    assert_eq!(
        between(&files.requirements_md, "## Solution\n", "## User Stories\n"),
        between(
            FIXTURE_PLAN,
            "### Part 8: weforge-commons, carry the plan's text\n",
            "**Requirements**\n"
        )
    );
    assert_eq!(
        between(
            &files.requirements_md,
            "## User Stories\n",
            "## Out Of Scope\n"
        ),
        between(FIXTURE_PLAN, "**Requirements**\n", "#### Task 8.1:")
    );
    assert_eq!(
        between(
            &files.requirements_md,
            "## Out Of Scope\n",
            "## Other Notes\n"
        ),
        between(FIXTURE_SPEC, "## Non-goals\n", "## Later\n")
    );
}

#[test]
fn every_path_is_absolute() {
    let files = fixture_files();
    let context = fixture_context();
    for text in [
        &files.requirements_md,
        &files.implementation_plan_md,
        &files.tasks_md,
    ] {
        let front = text
            .strip_prefix("---\n")
            .unwrap()
            .split_once("\n---\n")
            .unwrap()
            .0;
        for line in front.lines() {
            let (key, value) = line.split_once(": ").unwrap();
            if matches!(
                key,
                "rig_root" | "artifact_root" | "requirements_file" | "implementation_plan_file"
            ) {
                let value: String = serde_json::from_str(value).unwrap();
                assert!(std::path::Path::new(&value).is_absolute(), "{line}");
                let expected = match key {
                    "rig_root" => context.rig_root.clone(),
                    "artifact_root" => context.work_dir.clone(),
                    "requirements_file" => context.work_dir.join("requirements.md"),
                    "implementation_plan_file" => context.work_dir.join("implementation-plan.md"),
                    _ => unreachable!(),
                };
                assert_eq!(PathBuf::from(value), expected);
            }
        }
    }
    assert!(files.requirements_md.contains(&format!(
        "Spec: {}. Plan: {}, Part 8.",
        context.spec_path.display(),
        context.plan_path.display()
    )));
}

#[test]
fn nothing_is_composed() {
    let files = fixture_files();
    let requirements = files.requirements_md.split_once("\n---\n").unwrap().1;
    let context = fixture_context();
    let prose = between(
        FIXTURE_PLAN,
        "### Part 8: weforge-commons, carry the plan's text\n",
        "**Requirements**\n",
    );
    let list = between(FIXTURE_PLAN, "**Requirements**\n", "#### Task 8.1:");
    let intent = between(FIXTURE_SPEC, "## Intent\n", "## Non-goals\n");
    let non_goals = between(FIXTURE_SPEC, "## Non-goals\n", "## Later\n");
    assert_eq!(
        requirements,
        format!(
            "\n# Requirements: carry the plan's text\n\n## Problem Statement\n{intent}## Solution\n{prose}## User Stories\n{list}## Out Of Scope\n{non_goals}## Other Notes\n\nSpec: {}. Plan: {}, Part 8.\n",
            context.spec_path.display(),
            context.plan_path.display()
        )
    );
    let implementation = files
        .implementation_plan_md
        .split_once("\n---\n")
        .unwrap()
        .1;
    assert_eq!(
        implementation,
        format!(
            "\n# Implementation Plan: carry the plan's text\n\n## Summary\n{prose}## Current System\n\nAs each task's brief describes it.\n\n## Proposed Implementation\n\nTask 8.1: carry `text: # literal` (requirements 1)\nTask 8.2: chain the second task (requirements 2)\n\n## Testing\n\nTask 8.1:\n\nVerify: `cargo test --test derive`\nwith the fixture's exact text.\n\nTask 8.2:\n\nVerify: `cargo test --test derive`.\n\n## Rollout\n\nOne convoy of the part's tasks in order, slung through the city's continuation; publish merges it through the forge.\n\n## Open Questions\n\nThe approved plan, {}, Part 8, leaves none open.\n",
            context.plan_path.display()
        )
    );
    let (front, tasks) = files.tasks_md.split_once("\n---\n").unwrap();
    assert!(
        front.lines().any(|line| line == "status: approved"),
        "the upstream creation script requires approved tasks"
    );
    assert!(
        tasks.starts_with(
            "\n# Tasks: carry the plan's text\n\n## Bead Creation Payload\n\n```yaml\n"
        )
    );
    assert!(tasks.ends_with("\n```\n"));
    let payload = payload(&files.tasks_md);
    assert_eq!(payload["labels"], json!(["loop-in-city"]));
    assert_eq!(payload["convoys"].as_array().unwrap().len(), 1);
    assert_eq!(payload["convoys"][0]["key"], "part-8");
    assert_eq!(
        payload["convoys"][0]["title"],
        "weforge-commons: carry the plan's text (loop-in-city)"
    );
    let beads: Vec<Value> = payload["convoys"][0]["beads"]
        .as_array()
        .unwrap()
        .iter()
        .map(|bead| {
            json!([
                bead["key"],
                bead["type"],
                bead["priority"],
                bead["dependencies"]
            ])
        })
        .collect();
    assert_eq!(
        beads,
        [
            json!(["8.1", "task", 1, []]),
            json!(["8.2", "task", 1, ["8.1"]])
        ]
    );
    assert_eq!(payload["convoys"][0]["description"], prose);
    assert_eq!(
        payload["convoys"][0]["beads"][0]["title"],
        "carry `text: # literal`"
    );
    assert_eq!(
        payload["convoys"][0]["beads"][1]["title"],
        "chain the second task"
    );
}

#[test]
fn a_missing_part_is_named() {
    assert_eq!(
        read_part(FIXTURE_PLAN, 7).unwrap_err().to_string(),
        "no part 7"
    );
}

#[test]
fn a_spec_with_numbered_headings_reads_as_a_plain_one_does() {
    let numbered = FIXTURE_SPEC
        .replace("## Intent\n", "## 1. Intent\n")
        .replace("## Non-goals\n", "## 9. Non-goals\n");
    assert_eq!(
        read_spec(&numbered).unwrap(),
        read_spec(FIXTURE_SPEC).unwrap()
    );

    let shifted = FIXTURE_SPEC
        .replace("## Intent\n", "## 1. Intent\n")
        .replace("## Non-goals\n", "## 10. Non-goals\n");
    assert_eq!(
        read_spec(&shifted).unwrap(),
        read_spec(FIXTURE_SPEC).unwrap()
    );

    let duplicate = format!("{FIXTURE_SPEC}\n## 1. Intent\n\nSecond intent.\n");
    assert_eq!(
        read_spec(&duplicate).unwrap_err().to_string(),
        "spec has more than one ## Intent section"
    );

    let non_matching = FIXTURE_SPEC.replace("## Intent\n", "## 0. Intent\n");
    assert_eq!(
        read_spec(&non_matching).unwrap_err().to_string(),
        "spec has no ## Intent section"
    );
}

#[test]
fn a_missing_requirements_list_is_named() {
    assert_eq!(
        read_part(INVALID_PLAN, 8).unwrap_err().to_string(),
        "part 8 has no **Requirements** list"
    );
}

#[test]
fn a_missing_covers_line_is_named() {
    let plan = FIXTURE_PLAN.replace("**Covers:** 2\n", "");
    assert_eq!(
        read_part(&plan, 8).unwrap_err().to_string(),
        "task 8.2 names no **Covers:**"
    );
}

#[test]
fn an_unknown_requirement_is_named() {
    let plan = FIXTURE_PLAN.replace("**Covers:** 2", "**Covers:** 3");
    assert_eq!(
        read_part(&plan, 8).unwrap_err().to_string(),
        "task 8.2 covers 3, which the part does not list"
    );
}

#[test]
fn task_numbers_must_be_in_order() {
    let plan = FIXTURE_PLAN.replace("#### Task 8.2:", "#### Task 8.3:");
    assert_eq!(
        read_part(&plan, 8).unwrap_err().to_string(),
        "task numbers are not 8.1, 8.2, … in order"
    );
}

// A part's place in its plan's order. The city's prefix is `ct`, the part's
// rig's `al` and another rig's `be`.

#[test]
fn the_parts_a_part_waits_on_are_read_from_its_line() {
    let wait = |slug: &str, part, merged| PartWait {
        slug: slug.into(),
        part,
        merged,
    };
    let part = read_part(ORDERED_PLAN, 8).unwrap();
    assert_eq!(
        part.waits_on,
        Some(vec![
            wait("loop-in-city", 6, true),
            wait("loop-in-city", 7, false),
            wait("other-change", 2, false),
        ])
    );
    assert!(part.prose.contains("**Waits on:** Part 6 merged"));
    assert_eq!(read_part(FIXTURE_PLAN, 8).unwrap().waits_on, None);

    let nothing = ORDERED_PLAN.replace(WAITS, "**Waits on:** nothing\n");
    assert_eq!(read_part(&nothing, 8).unwrap().waits_on, Some(Vec::new()));
    for wrong in [
        "**Waits on:** Part 6\n",
        "**Waits on:** Part 6 delivered\n",
        "**Waits on:** Part six merged\n",
        "**Waits on:** Part 6 merged and Part 7 closed\n",
        "**Waits on:** Part 6 merged,\n",
        "**Waits on:** nothing, Part 6 merged\n",
        "**Waits on:**\n",
        "**Waits on:** nothing\n\n**Waits on:** Part 6 merged\n",
    ] {
        let plan = ORDERED_PLAN.replace(WAITS, wrong);
        assert!(read_part(&plan, 8).is_err(), "{wrong:?}");
    }
}

const WAITS: &str = "**Waits on:** Part 6 merged, Part 7 closed,\nother-change Part 2 closed\n";

impl CommandFixture {
    /// The ordered plan, over stores that hold the parts it waits on, and its
    /// own part 8 where `part` gives that one's metadata.
    fn ordered(part: Option<Value>, others: &[(&str, &str)]) -> Self {
        let mut f = Self::new();
        fs::write(&f.plan, ORDERED_PLAN).unwrap();
        f.creation_answers(ORDERED_PLAN, "al-8");
        f.replace_gc(
            &["rig", "list", "--json"],
            json!({"rigs": [
                {"name": "town", "prefix": "ct", "hq": true, "path": f.city},
                {"name": "weforge-commons", "prefix": "al", "path": f.rig},
                {"name": "beta", "prefix": "be", "path": f.rig},
            ]}),
        );
        let rig = ["bd", "--rig", "weforge-commons"];
        let own = [
            "list",
            "--label",
            "loop-in-city",
            "--label",
            "member:weforge-commons",
        ];
        let made: Vec<Value> = part
            .iter()
            .map(|metadata| json!({"id": "al-8", "metadata": metadata}))
            .collect();
        let made_list = [&rig[..], &own, &["-t", "epic", "--all", "--json"]].concat();
        f.replace_gc(&made_list, json!(made));
        // The fixture answers a call once, and two of the waits are on this change.
        for slug in ["loop-in-city", "loop-in-city", "other-change"] {
            for (scope, prefix) in [
                (vec!["bd"], "ct"),
                (rig.to_vec(), "al"),
                (vec!["bd", "--rig", "beta"], "be"),
            ] {
                let rows: Vec<Value> = others
                    .iter()
                    .filter(|(id, of)| id.starts_with(prefix) && *of == slug)
                    // One made by hand holds its number as bd stored it.
                    .map(|(id, _)| (id, id[3..].parse::<u32>().unwrap()))
                    .map(|(id, n)| json!({"id": id, "metadata": {"weforge.plan.part": n}}))
                    .collect();
                let rest = ["list", "--label", slug, "--all", "--json", "-n", "0"];
                f.gc(&[&scope[..], &rest].concat(), json!(rows));
            }
        }
        for (scope, id) in [
            (vec!["bd"], "ct-6"),
            (rig.to_vec(), "al-7"),
            (rig.to_vec(), "al-8"),
            (vec!["bd", "--rig", "beta"], "be-2"),
        ] {
            f.gc(
                &[&scope[..], &["show", id, "--json"]].concat(),
                json!([{"id": id}]),
            );
        }
        for write in [
            &["dep", "add", "al-8", "al-7"][..],
            &["update", "al-8", "--set-metadata", ORDER],
        ] {
            f.gc(&[&rig[..], write].concat(), json!({}));
        }
        f
    }

    /// Each write of the part so far, as its words from the verb on.
    fn writes(&self) -> Vec<String> {
        let calls = self.h.calls();
        let writes = calls.iter().filter_map(|call| {
            let argv = call["argv"].as_array()?;
            let words: Vec<&str> = argv.iter().filter_map(Value::as_str).collect();
            let verb = |word: &&str| ["create", "update", "dep"].contains(word);
            Some(words[words.iter().position(verb)?..].join(" "))
        });
        writes
            .filter(|line| !line.contains("--parent") && !line.starts_with("update part-convoy "))
            .collect()
    }
}

const ORDER: &str = "weforge.wait.for=ct-6:merged be-2:closed";
const OTHERS: [(&str, &str); 3] = [
    ("ct-6", "loop-in-city"),
    ("al-7", "loop-in-city"),
    ("be-2", "other-change"),
];

#[test]
fn a_part_takes_its_order_as_it_is_made_or_at_the_next_run_and_keeps_the_one_it_has() {
    let order = [
        "dep add al-8 al-7".to_owned(),
        format!("update al-8 --set-metadata {ORDER}"),
    ];
    let new = CommandFixture::ordered(None, &OTHERS);
    new.success(&[]);
    let writes = new.writes();
    assert!(writes[0].starts_with("create "), "{writes:?}");
    assert_eq!(writes[1..], order);

    // A run that ended between the two left the part with no order.
    let cut = CommandFixture::ordered(Some(json!({"weforge.plan.part": "8"})), &OTHERS);
    cut.success(&[]);
    assert_eq!(cut.writes(), order);

    let held = json!({"weforge.plan.part": "8", "weforge.wait.for": "none"});
    let held = CommandFixture::ordered(Some(held), &OTHERS);
    held.success(&[]);
    assert_eq!(held.writes(), Vec::<String>::new());
}

#[test]
fn a_part_that_no_one_bead_is_is_refused_before_any_write() {
    let twice = [&OTHERS[..], &[("be-6", "loop-in-city")]].concat();
    for (others, named) in [
        (&OTHERS[..2], "other-change part 2"),
        (&twice, "loop-in-city part 6"),
    ] {
        let f = CommandFixture::ordered(None, others);

        let output = f.run(&[]);

        assert_eq!(output.status.code(), Some(2), "{output:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(error.contains(named), "{error}");
        assert_eq!(f.writes(), Vec::<String>::new());
    }
}
