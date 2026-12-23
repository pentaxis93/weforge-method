//! `gc weforge-method wait` records a proposal that waits for its owner, on the
//! bead the work belongs to. Each scenario runs through the launcher
//! `commands/wait/run.sh`, which finds the program by name, with the test
//! double standing in for `gc` (answers mode) and real `git` on a temporary
//! repository.
//!
//! The store's answers are reduced: `bd show` is the one-element array `bd
//! 1.3.2` prints.

mod support;

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const BEAD: &str = "part-1";
const PROPOSAL: &str = "proposal-1";
const NOW: &str = "2026-11-20T08:00:00Z";
const HEAD: &str = "1111111111111111111111111111111111111111";
const NEXT: &str = "2222222222222222222222222222222222222222";

struct Fixture {
    h: Harness,
    /// The repository the wait is recorded against, on `main`.
    repo: PathBuf,
    answers: Map<String, Value>,
    env: HashMap<String, String>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        h.link("gc");
        let repo = h.root.path().canonicalize().unwrap().join("repo");
        fs::create_dir(&repo).unwrap();
        git(&repo, &["init", "-q", "-b", "main"]);
        let mut f = Fixture {
            h,
            repo,
            answers: Map::new(),
            env: HashMap::new(),
        };
        f.env.insert("WEFORGE_NOW".into(), NOW.into());
        f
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

    /// `gc bd show <bead> --json` answers `metadata` as bd prints it.
    fn show(&mut self, metadata: Value) {
        let shown = json!([{"id": BEAD, "metadata": metadata}]).to_string();
        self.gc(&["bd", "show", BEAD, "--json"], &shown, 0);
    }

    fn run(&self, args: &[&str]) -> Output {
        self.run_in(&self.repo, args)
    }

    fn run_in(&self, cwd: &Path, args: &[&str]) -> Output {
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
        env.extend(self.env.clone());
        Command::new("sh")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/wait/run.sh"))
            .args(args)
            .current_dir(cwd)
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

fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Wait Test", "-c", "user.email=wait@test"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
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

fn call(tool: &str, args: &[&str]) -> (String, Vec<String>) {
    (
        tool.to_string(),
        args.iter().map(|arg| arg.to_string()).collect(),
    )
}

#[test]
fn a_bead_with_no_record_takes_the_proposal_the_repository_the_time_and_the_head() {
    let mut f = Fixture::new();
    f.show(json!({}));
    let repository = format!("weforge.wait.repository={}", f.repo.display());
    f.gc(
        &[
            "bd",
            "update",
            BEAD,
            "--set-metadata",
            &format!("weforge.wait.proposal={PROPOSAL}"),
            "--set-metadata",
            &repository,
            "--set-metadata",
            &format!("weforge.wait.since={NOW}"),
            "--set-metadata",
            &format!("weforge.wait.heads={HEAD}"),
        ],
        "",
        0,
    );
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        PROPOSAL,
        "--head",
        HEAD,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        [
            "recorded: weforge.wait.proposal",
            "recorded: weforge.wait.repository",
            "recorded: weforge.wait.since",
            "recorded: weforge.wait.heads",
        ]
    );
    assert_eq!(
        f.calls(),
        [
            call("gc", &["bd", "show", BEAD, "--json"]),
            call(
                "gc",
                &[
                    "bd",
                    "update",
                    BEAD,
                    "--set-metadata",
                    &format!("weforge.wait.proposal={PROPOSAL}"),
                    "--set-metadata",
                    &format!("weforge.wait.repository={repo}"),
                    "--set-metadata",
                    &format!("weforge.wait.since={NOW}"),
                    "--set-metadata",
                    &format!("weforge.wait.heads={HEAD}"),
                ],
            ),
        ]
    );
}

/// A bead's metadata as the record leaves it after the first run.
fn recorded(repo: &Path, heads: &str) -> Value {
    json!({
        "weforge.wait.proposal": PROPOSAL,
        "weforge.wait.repository": repo.display().to_string(),
        "weforge.wait.since": "2026-11-19T08:00:00Z",
        "weforge.wait.heads": heads,
        "weforge.park.count": "1",
    })
}

#[test]
fn a_second_head_is_added_and_nothing_else_changes() {
    let mut f = Fixture::new();
    f.show(recorded(&f.repo, HEAD));
    f.gc(
        &[
            "bd",
            "update",
            BEAD,
            "--set-metadata",
            &format!("weforge.wait.heads={HEAD} {NEXT}"),
        ],
        "",
        0,
    );
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        PROPOSAL,
        "--head",
        NEXT,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), ["recorded: weforge.wait.heads"]);
    assert_eq!(f.calls().len(), 2);
}

#[test]
fn a_second_run_writes_nothing() {
    let mut f = Fixture::new();
    f.show(recorded(&f.repo, &format!("{HEAD} {NEXT}")));
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        PROPOSAL,
        "--head",
        NEXT,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("level: {BEAD}")]);
    assert_eq!(f.calls(), [call("gc", &["bd", "show", BEAD, "--json"])]);
}

#[test]
fn the_repository_defaults_to_the_main_checkout_from_a_worktree() {
    let mut f = Fixture::new();
    git(&f.repo, &["commit", "-q", "--allow-empty", "-m", "First"]);
    let worktree = f.h.root.path().canonicalize().unwrap().join("worktree");
    git(
        &f.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "change",
            worktree.to_str().unwrap(),
        ],
    );
    f.show(json!({}));
    let repository = format!("weforge.wait.repository={}", f.repo.display());
    f.gc(
        &[
            "bd",
            "update",
            BEAD,
            "--set-metadata",
            &format!("weforge.wait.proposal={PROPOSAL}"),
            "--set-metadata",
            &repository,
            "--set-metadata",
            &format!("weforge.wait.since={NOW}"),
            "--set-metadata",
            &format!("weforge.wait.heads={HEAD}"),
        ],
        "",
        0,
    );

    let output = f.run_in(&worktree, &[BEAD, "--proposal", PROPOSAL, "--head", HEAD]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output).len(), 4);
}

#[test]
fn a_record_of_another_proposal_is_refused_and_nothing_is_written() {
    let mut f = Fixture::new();
    f.show(recorded(&f.repo, HEAD));
    let repo = f.repo.display().to_string();

    let output = f.run(&[
        BEAD,
        "--proposal",
        "proposal-2",
        "--head",
        NEXT,
        "--repo",
        &repo,
    ]);

    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert_eq!(stdout(&output), Vec::<String>::new());
    let message = stderr(&output);
    assert!(
        message.contains(PROPOSAL) && message.contains("proposal-2"),
        "{message}"
    );
    assert_eq!(f.calls(), [call("gc", &["bd", "show", BEAD, "--json"])]);
}

#[test]
fn a_short_head_or_a_blank_proposal_is_refused_before_any_write() {
    let f = Fixture::new();
    let repo = f.repo.display().to_string();

    for (proposal, head) in [(PROPOSAL, "abc123"), ("  ", HEAD), ("", HEAD)] {
        let output = f.run(&[
            BEAD,
            "--proposal",
            proposal,
            "--head",
            head,
            "--repo",
            &repo,
        ]);

        assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
        assert_eq!(stdout(&output), Vec::<String>::new());
    }
    assert_eq!(f.calls(), []);
}

// What a bead waits for: `--for` and `--for-none`. The city is one town with two
// rigs, and each bead is answered as `bd show --json` prints it.

const FOR: &str = "weforge.wait.for";

impl Fixture {
    fn city(&self) -> String {
        self.h.root.path().join("city").display().to_string()
    }

    /// The city's rigs: `ct` is the city's own prefix, `al` and `be` rigs'.
    fn rigs(&mut self) {
        let city = self.city();
        let rigs = json!({"rigs": [
            {"name": "town", "prefix": "ct", "hq": true},
            {"name": "alpha", "prefix": "al", "hq": false},
            {"name": "beta", "prefix": "be", "hq": false},
        ]});
        self.gc(
            &["--city", &city, "rig", "list", "--json"],
            &rigs.to_string(),
            0,
        );
    }

    /// `gc --city <city> bd [--rig <rig>] <rest...>` for the store of `bead`.
    fn scoped(&self, bead: &str, rest: &[&str]) -> Vec<String> {
        let mut args = vec!["--city".to_string(), self.city(), "bd".to_string()];
        match &bead[..2] {
            "al" => args.extend(["--rig".into(), "alpha".into()]),
            "be" => args.extend(["--rig".into(), "beta".into()]),
            _ => {}
        }
        args.extend(rest.iter().map(|arg| arg.to_string()));
        args
    }

    fn store(&mut self, bead: &str, rest: &[&str], stdout: &str, code: i64) {
        let args = self.scoped(bead, rest);
        self.expect("gc", &args, stdout, code);
    }

    /// An open bead with `order` as its recorded wait and an edge to each of
    /// `edges`, given with the status of the bead at the other end.
    fn bead(&mut self, id: &str, order: Option<&str>, edges: &[(&str, &str)]) {
        let metadata = order.map_or_else(|| json!({}), |order| json!({FOR: order}));
        let dependencies: Vec<Value> = edges
            .iter()
            .map(|(id, status)| json!({"id": id, "status": status, "dependency_type": "blocks"}))
            .collect();
        let shown = json!([{
            "id": id,
            "status": "open",
            "metadata": metadata,
            "dependencies": dependencies,
        }]);
        self.store(id, &["show", id, "--json"], &shown.to_string(), 0);
    }

    fn key(&mut self, bead: &str, value: &str, code: i64) {
        let set = format!("{FOR}={value}");
        self.store(bead, &["update", bead, "--set-metadata", &set], "", code);
    }

    fn link_to(&mut self, bead: &str, on: &str, code: i64) {
        self.store(bead, &["dep", "add", bead, on], "", code);
    }

    fn order(&self, bead: &str, rest: &[&str]) -> Output {
        let city = self.city();
        let mut args = vec![bead];
        args.extend(rest);
        args.extend(["--city", &city]);
        self.run(&args)
    }

    /// The store's writes among the calls so far, without the leading
    /// `--city <city> bd [--rig <rig>]`.
    fn writes(&self) -> Vec<Vec<String>> {
        self.calls()
            .into_iter()
            .filter_map(|(_, argv)| {
                let at = argv
                    .iter()
                    .position(|arg| arg == "update" || arg == "dep")?;
                Some(argv[at..].to_vec())
            })
            .collect()
    }
}

fn words(line: &str) -> Vec<String> {
    line.split(' ').map(String::from).collect()
}

#[test]
fn entries_across_scopes_are_written_as_one_value_in_the_order_given() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("be-2", None, &[]);
    f.bead("ct-3", None, &[]);
    f.key("al-1", "be-2:merged ct-3:closed", 0);

    let output = f.order("al-1", &["--for", "be-2:merged", "--for", "ct-3:closed"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("recorded: {FOR}")]);
    assert_eq!(
        f.writes(),
        [vec![
            "update".to_string(),
            "al-1".into(),
            "--set-metadata".into(),
            format!("{FOR}=be-2:merged ct-3:closed"),
        ]]
    );
}

#[test]
fn a_close_in_the_same_scope_adds_the_edge_and_then_writes_the_entry() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("al-2", None, &[]);
    f.link_to("al-1", "al-2", 0);
    f.key("al-1", "al-2:closed", 0);

    let output = f.order("al-1", &["--for", "al-2:closed"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ["linked: al-2".to_string(), format!("recorded: {FOR}")]
    );
    assert_eq!(f.writes()[0], words("dep add al-1 al-2"));
    assert_eq!(f.writes()[1][0], "update");
}

#[test]
fn an_edge_that_is_there_is_not_added_again() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[("al-2", "open")]);
    f.bead("al-2", None, &[]);
    f.key("al-1", "al-2:closed", 0);

    let output = f.order("al-1", &["--for", "al-2:closed"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("recorded: {FOR}")]);
    assert_eq!(f.writes().len(), 1);
}

#[test]
fn for_none_writes_none() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.key("al-1", "none", 0);

    let output = f.order("al-1", &["--for-none"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("recorded: {FOR}")]);
}

#[test]
fn a_run_over_what_is_already_recorded_is_level() {
    for (order, edges, rest) in [
        ("none", vec![], vec!["--for-none"]),
        ("be-2:merged", vec![], vec!["--for", "be-2:merged"]),
        (
            "al-3:closed",
            vec![("al-3", "open")],
            vec!["--for", "al-3:closed"],
        ),
    ] {
        let mut f = Fixture::new();
        f.rigs();
        f.bead("al-1", Some(order), &edges);
        f.bead("be-2", None, &[]);
        f.bead("al-3", None, &[]);

        let output = f.order("al-1", &rest);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), ["level: al-1"]);
        assert!(f.writes().is_empty(), "{:?}", f.writes());
    }
}

#[test]
fn a_second_order_replaces_the_first_and_says_which_edge_stays() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", Some("al-2:closed be-3:merged"), &[("al-2", "open")]);
    f.bead("be-4", None, &[]);
    f.key("al-1", "be-4:merged", 0);

    let output = f.order("al-1", &["--for", "be-4:merged"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ["still linked: al-2".to_string(), format!("recorded: {FOR}")]
    );
    assert_eq!(f.writes().len(), 1, "no edge is removed: {:?}", f.writes());
}

#[test]
fn a_run_cut_short_at_an_edge_keeps_the_old_key_and_the_next_run_ends_level() {
    let rest = ["--for", "al-2:closed", "--for", "al-3:closed"];
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", Some("none"), &[]);
    f.bead("al-2", None, &[]);
    f.bead("al-3", None, &[]);
    f.link_to("al-1", "al-2", 0);
    f.link_to("al-1", "al-3", 1);

    let output = f.order("al-1", &rest);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), ["linked: al-2"]);
    assert_eq!(
        f.writes(),
        [words("dep add al-1 al-2"), words("dep add al-1 al-3")]
    );

    // The store as that run left it.
    let mut g = Fixture::new();
    g.rigs();
    g.bead("al-1", Some("none"), &[("al-2", "open")]);
    g.bead("al-2", None, &[]);
    g.bead("al-3", None, &[]);
    g.link_to("al-1", "al-3", 0);
    g.key("al-1", "al-2:closed al-3:closed", 0);

    let output = g.order("al-1", &rest);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        stdout(&output),
        ["linked: al-3".to_string(), format!("recorded: {FOR}")]
    );
}

#[test]
fn a_run_cut_short_at_the_key_keeps_the_old_key_and_the_next_run_ends_level() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("al-2", None, &[]);
    f.link_to("al-1", "al-2", 0);
    f.key("al-1", "al-2:closed", 1);

    let output = f.order("al-1", &["--for", "al-2:closed"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert_eq!(stdout(&output), ["linked: al-2"]);

    let mut g = Fixture::new();
    g.rigs();
    g.bead("al-1", None, &[("al-2", "open")]);
    g.bead("al-2", None, &[]);
    g.key("al-1", "al-2:closed", 0);

    let output = g.order("al-1", &["--for", "al-2:closed"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("recorded: {FOR}")]);
}

fn refused(f: &Fixture, output: &Output, names: &str) {
    assert_eq!(output.status.code(), Some(2), "{}", stderr(output));
    assert_eq!(stdout(output), Vec::<String>::new());
    assert!(stderr(output).contains(names), "{}", stderr(output));
    assert!(f.writes().is_empty(), "{:?}", f.writes());
}

#[test]
fn a_malformed_entry_or_the_bead_itself_is_refused_before_any_read() {
    let f = Fixture::new();
    for (entry, names) in [
        ("al-2", "al-2"),
        ("al-2:done", "done"),
        (":merged", ":merged"),
        ("al 2:merged", "al 2"),
        ("al-1:merged", "al-1"),
    ] {
        let output = f.order("al-1", &["--for", entry]);

        refused(&f, &output, names);
    }
    let output = f.order("al-1", &["--for", "al-2:merged", "--for", "al-2:merged"]);
    refused(&f, &output, "al-2");
    assert_eq!(f.calls(), []);
}

#[test]
fn a_bead_the_store_does_not_return_is_refused() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.store("be-9", &["show", "be-9", "--json"], "", 1);

    let output = f.order("al-1", &["--for", "be-9:merged"]);

    refused(&f, &output, "be-9");
}

#[test]
fn a_prefix_no_scope_has_is_refused() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);

    let output = f.order("al-1", &["--for", "zz-9:merged"]);

    refused(&f, &output, "zz-9");
}

#[test]
fn a_circle_of_two_is_refused() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("be-2", Some("al-1:merged"), &[]);

    let output = f.order("al-1", &["--for", "be-2:merged"]);

    refused(&f, &output, "be-2");
}

#[test]
fn a_circle_of_three_across_scopes_is_refused() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("be-2", Some("ct-3:merged"), &[]);
    f.bead("ct-3", Some("al-1:closed"), &[]);

    let output = f.order("al-1", &["--for", "be-2:merged"]);

    refused(&f, &output, "ct-3");
}

#[test]
fn a_circle_through_a_blocking_edge_is_refused() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("be-2", Some("al-3:closed"), &[]);
    f.bead("al-3", None, &[("al-1", "open")]);

    let output = f.order("al-1", &["--for", "be-2:merged"]);

    refused(&f, &output, "al-3");
}

#[test]
fn an_edge_to_a_closed_bead_makes_no_circle() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("al-3", None, &[("al-1", "closed")]);
    f.key("al-1", "al-3:merged", 0);

    let output = f.order("al-1", &["--for", "al-3:merged"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_bead_further_along_the_chain_that_cannot_be_read_fails_and_writes_nothing() {
    let mut f = Fixture::new();
    f.rigs();
    f.bead("al-1", None, &[]);
    f.bead("be-2", Some("ct-9:merged"), &[]);
    f.store("ct-9", &["show", "ct-9", "--json"], "", 1);

    let output = f.order("al-1", &["--for", "be-2:merged"]);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(f.writes().is_empty(), "{:?}", f.writes());
}

#[test]
fn a_mix_of_the_forms_is_refused() {
    let f = Fixture::new();
    for rest in [
        vec!["--for", "be-2:merged", "--for-none"],
        vec![
            "--for",
            "be-2:merged",
            "--proposal",
            PROPOSAL,
            "--head",
            HEAD,
        ],
        vec!["--for-none", "--proposal", PROPOSAL, "--head", HEAD],
        vec!["--for-none", "--head", HEAD],
        vec!["--proposal", PROPOSAL],
        vec![],
    ] {
        let output = f.order("al-1", &rest);

        assert_eq!(
            output.status.code(),
            Some(2),
            "{rest:?}: {}",
            stderr(&output)
        );
        assert_eq!(stdout(&output), Vec::<String>::new());
    }
    assert_eq!(f.calls(), []);
}

const ON: &str = "weforge.wait.on";

#[test]
fn a_hand_s_wait_writes_only_its_key() {
    for on in ["owner", "liaison"] {
        let mut f = Fixture::new();
        f.show(json!({"weforge.park.count": "1"}));
        let set = format!("{ON}={on}");
        f.gc(&["bd", "update", BEAD, "--set-metadata", &set], "", 0);

        let output = f.run(&[BEAD, "--on", on]);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), [format!("recorded: {ON}")]);
        assert_eq!(
            f.calls(),
            [
                call("gc", &["bd", "show", BEAD, "--json"]),
                call("gc", &["bd", "update", BEAD, "--set-metadata", &set]),
            ]
        );
    }
}

#[test]
fn a_hand_s_wait_ends_by_removing_only_its_key() {
    let mut f = Fixture::new();
    f.show(json!({ON: "owner", "weforge.park.count": "1"}));
    f.gc(&["bd", "update", BEAD, "--unset-metadata", ON], "", 0);

    let output = f.run(&[BEAD, "--off"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("removed: {ON}")]);
    assert_eq!(
        f.calls(),
        [
            call("gc", &["bd", "show", BEAD, "--json"]),
            call("gc", &["bd", "update", BEAD, "--unset-metadata", ON]),
        ]
    );
}

#[test]
fn a_hand_s_wait_said_again_writes_nothing() {
    for (metadata, args) in [
        (json!({ON: "owner"}), vec![BEAD, "--on", "owner"]),
        (json!({}), vec![BEAD, "--off"]),
    ] {
        let mut f = Fixture::new();
        f.show(metadata);

        let output = f.run(&args);

        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        assert_eq!(stdout(&output), [format!("level: {BEAD}")]);
        assert_eq!(f.calls(), [call("gc", &["bd", "show", BEAD, "--json"])]);
    }
}

#[test]
fn an_ill_formed_wait_reads_as_absent_and_is_reported_once() {
    let mut f = Fixture::new();
    f.show(json!({ON: "somebody"}));
    let set = format!("{ON}=owner");
    f.gc(&["bd", "update", BEAD, "--set-metadata", &set], "", 0);

    let output = f.run(&[BEAD, "--on", "owner"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(stdout(&output), [format!("recorded: {ON}")]);
    let errors = stderr(&output);
    assert_eq!(errors.lines().count(), 1, "{errors}");
    assert!(errors.contains(ON), "{errors}");
}

#[test]
fn a_hand_s_wait_refuses_every_other_form_before_any_call() {
    for args in [
        vec![BEAD, "--on", "owner", "--off"],
        vec![BEAD, "--on", "owner", "--proposal", PROPOSAL],
        vec![BEAD, "--on", "owner", "--head", HEAD],
        vec![BEAD, "--off", "--proposal", PROPOSAL, "--head", HEAD],
        vec![BEAD, "--off", "--head", HEAD],
        vec![BEAD, "--on", "owner", "--for-none"],
        vec![BEAD, "--off", "--repo", "/repository"],
        vec![BEAD, "--on", "mayor"],
    ] {
        let f = Fixture::new();

        let output = f.run(&args);

        assert_eq!(output.status.code(), Some(2), "{args:?}");
        assert!(f.calls().is_empty(), "{args:?}: {:?}", f.calls());
    }
}
