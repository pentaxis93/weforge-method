//! `weforge-packet`'s frame: the command line, its `packets.toml` reader and the
//! launcher `commands/packet/run.sh`. Every scenario runs the built program or
//! the launcher over a city of its own in a temporary directory; none reads the
//! operator's home or runs a model. The repositories' names are invented.

mod support;

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use support::{Harness, stand_in};
use weforge_method::packet::config::{Config, Repo, sha256_hex};
use weforge_method::packet::inventory::{Pinned, Reach};
use weforge_method::packet::privacy::{self, Admitted, Resolved};
use weforge_method::packet::redact::Redactor;
use weforge_method::packet::selection::Selection;
use weforge_method::packet::{Env, PacketError};

/// The arguments of `bd` that read the standing decisions, the open epics of a
/// rig and the beads of the slug `demo`, as the plan's Decisions give them.
const DECISIONS: [&str; 8] = [
    "list",
    "--label",
    "standing-decision",
    "--json",
    "-n",
    "0",
    "--status",
    "open",
];
const SITE_EPICS: [&str; 8] = [
    "list", "--type", "epic", "--status", "open", "--json", "-n", "0",
];
const DEMO_BEADS: [&str; 7] = ["list", "--label", "demo", "--json", "-n", "0", "--all"];

/// The names the incoming-reader tests search for. The first is read by
/// `site`, `pkgs` and `infra`; the second by `workings`'s allow-listed
/// `working.toml` and its `AGENTS.md`; the third by `workings`'s `AGENTS.md`
/// alone.
const READ_BY_MANY: &str = "oldname_alpha";
const READ_IN_WORKINGS: &str = "oldname_beta";
const READ_OUTSIDE_THE_ALLOW_LIST: &str = "oldname_gamma";

/// The city's `capacity.toml`, with the middleweight models the selector's
/// tests name.
const CAPACITY_TABLE: &str = r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "none"
[providers.codex]
reader = "none"

[classes.middleweight]
claude = { id = "model-mid", name = "Mid", effort = "medium" }
codex = { id = "codex-mid", name = "CodexMid", effort = "low" }

[policy]
speed = "standard"
second = "none"

[kinds.research]
tier = "middleweight"
why = "Reading and reporting."
"#;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// A city with a `packets.toml`, and a place to run the program from.
struct Cut {
    harness: Harness,
    city: PathBuf,
    question: PathBuf,
}

impl Cut {
    fn new(packets_toml: &str) -> Cut {
        let harness = Harness::new();
        let city = harness.root.path().join("city");
        fs::create_dir(&city).unwrap();
        fs::write(city.join("packets.toml"), packets_toml).unwrap();
        let question = harness.root.path().join("question.md");
        fs::write(&question, "How should the site's pages be named?\n").unwrap();
        Cut {
            harness,
            city,
            question,
        }
    }

    /// The program with the test's own `HOME`, no `XDG_STATE_HOME`, and the
    /// harness's environment, so that nothing of the operator's is read.
    fn command(&self) -> Command {
        let home = self.harness.root.path().join("home");
        fs::create_dir_all(&home).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-packet"));
        command
            .current_dir(self.harness.root.path())
            .env_clear()
            .envs(self.harness.env())
            .env("HOME", home)
            .env_remove("XDG_STATE_HOME");
        command
    }

    /// `scan` over the invented `site` repository, whatever `packets.toml` says.
    fn scan(&self) -> Output {
        self.command()
            .arg("--city")
            .arg(&self.city)
            .args(["scan", "--kind", "design-change", "--dest", "site"])
            .args(["--repo", "site", "--question"])
            .arg(&self.question)
            .output()
            .unwrap()
    }
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

const SITE: &str = r#"
dir = "/unused/ledger"

[repos.site]
path = "/unused/site"
public = true
"#;

#[test]
fn packets_toml_refuses_unknown_keys_and_model_keys() {
    for extra in [
        "model = \"model-mid\"\n",
        "unknown_key = true\n",
        "[selector]\nmodel = \"model-mid\"\n",
    ] {
        let cut = Cut::new(&format!("{extra}{SITE}"));
        let output = cut.scan();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{extra:?}: {}",
            stderr(&output)
        );
        assert!(output.stdout.is_empty(), "{extra:?}");
        assert!(stderr(&output).contains("packets.toml"), "{extra:?}");
    }
    // A repository's table refuses unknown keys too.
    let cut = Cut::new(&SITE.replace("public = true", "public = true\nmodel = \"model-mid\""));
    assert_eq!(cut.scan().status.code(), Some(2));
}

#[test]
fn a_configuration_error_exits_2_whichever_subcommand_was_asked() {
    let cut = Cut::new(&format!("model = \"model-mid\"\n{SITE}"));
    let question = cut.question.to_string_lossy().into_owned();
    for args in [
        vec![
            "scan",
            "--kind",
            "design-change",
            "--dest",
            "site",
            "--repo",
            "site",
            "--question",
            question.as_str(),
        ],
        vec!["deps", "--repo", "site", "pattern"],
    ] {
        let output = cut
            .command()
            .arg("--city")
            .arg(&cut.city)
            .args(&args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains("packets.toml"),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_name_in_repos_and_app_reachable_is_refused() {
    let cut = Cut::new(&format!(
        "{SITE}\n[privacy.app_reachable.site]\npath = \"/unused/site\"\n"
    ));
    let output = cut.scan();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("site"), "{}", stderr(&output));
}

#[test]
fn a_missing_city_or_packets_toml_is_a_usage_error() {
    let cut = Cut::new(SITE);
    // No --city and no GC_CITY.
    let output = cut
        .command()
        .args([
            "scan",
            "--kind",
            "design-change",
            "--dest",
            "site",
            "--repo",
            "site",
            "--question",
        ])
        .arg(&cut.question)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("GC_CITY"), "{}", stderr(&output));
    // A city without a packets.toml.
    fs::remove_file(cut.city.join("packets.toml")).unwrap();
    assert_eq!(cut.scan().status.code(), Some(2));
    // --config names the file, wherever it is.
    let elsewhere = cut.harness.root.path().join("elsewhere.toml");
    fs::write(&elsewhere, "unknown_key = true\n").unwrap();
    let output = cut
        .command()
        .arg("--city")
        .arg(&cut.city)
        .arg("--config")
        .arg(&elsewhere)
        .args(["deps", "--repo", "site", "pattern"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn the_help_names_every_subcommand_and_exit_code() {
    let help = fs::read_to_string(root().join("commands/packet/help.md")).unwrap();
    for name in ["scan", "deps", "build", "assemble"] {
        assert!(help.contains(name), "help.md names {name}");
    }
    for code in ["`0`", "`1`", "`2`", "`3`"] {
        assert!(help.contains(code), "help.md names the exit code {code}");
    }
}

#[test]
fn the_program_reports_its_version_and_lists_its_subcommands() {
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-packet"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout);
    for name in ["scan", "deps", "build", "assemble"] {
        assert!(help.contains(name), "--help names {name}: {help}");
    }
    for flag in ["--city", "--config"] {
        assert!(help.contains(flag), "--help names {flag}: {help}");
    }
}

#[test]
fn the_prompt_points_to_the_packet_skill() {
    let prompt = fs::read_to_string(root().join("agents/liaison/prompt.template.md")).unwrap();
    assert_eq!(
        prompt.matches("weforge-method.packet").count(),
        1,
        "the liaison's prompt names weforge-method.packet once"
    );
}

// Task 1.3: the scan. `Repos::new()` is the fixture every later task reuses:
// four git repositories under one temporary directory and a city naming them.

/// Run `git` in `dir` with a configuration of its own, and give its output.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=Tester",
            "-c",
            "user.email=tester@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", stderr(&output));
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn put(repo: &Path, path: &str, text: &str) {
    let file = repo.join(path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn commit_all(repo: &Path, message: &str) {
    git(repo, &["add", "-A"]);
    git(repo, &["commit", "-q", "-m", message]);
}

/// Four repositories and a city. `site` is public and the usual target;
/// `commons` is public and rides every cut; `infra` is private and a
/// destination; `workings` is app-reachable behind an allow-list.
struct Repos {
    harness: Harness,
    city: PathBuf,
    site: PathBuf,
    commons: PathBuf,
    workings: PathBuf,
    question: PathBuf,
    /// The answers the `bd` and `gc` stand-ins give, popped per call.
    fixture: PathBuf,
}

impl Repos {
    fn new() -> Repos {
        let harness = Harness::new();
        harness.link("bd");
        harness.link("gc");
        let base = harness.root.path().to_path_buf();
        let city = base.join("city");
        fs::create_dir(&city).unwrap();
        let [site, commons, infra, pkgs, workings] =
            ["site", "commons", "infra", "pkgs", "workings"].map(|name| {
                let repo = base.join(name);
                fs::create_dir(&repo).unwrap();
                git(&repo, &["init", "-q"]);
                repo
            });

        put(
            &site,
            "AGENTS.md",
            "Read `docs/site.md` and `craft/voice/voice-passages.md`.\n\
             History is in `docs/superpowers/old.md`.\n",
        );
        put(
            &site,
            "docs/site.md",
            "The glossary is `site/glossary.toml`. The voice is `craft/voice/voice.md`.\n",
        );
        put(
            &site,
            "craft/glossary/glossary-pass/SKILL.md",
            "---\nname: glossary-pass\n---\nCheck `site/glossary.toml`.\n",
        );
        put(
            &site,
            "docs/superpowers/old.md",
            "An old plan that names `site/legacy.toml`.\n",
        );
        put(&site, "craft/voice/voice.md", "Plain words.\n");
        put(&site, "craft/voice/voice-passages.md", "Passages.\n");
        put(&site, "site/glossary.toml", "[terms]\n");
        put(&site, "site/legacy.toml", "[terms]\n");
        put(
            &site,
            "tools/site/src/check.rs",
            "const VOICE: &str = \"craft/voice/voice.md\";\n\
             const GLOSSARY: &str = \"site/glossary.toml\";\n",
        );
        put(
            &site,
            "tools/site/src/voice.rs",
            "//! Reads craft/voice/voice.md.\npub fn voice() {}\n",
        );
        put(
            &site,
            "tools/site/src/glossary.rs",
            "pub fn glossary() {}\n",
        );
        put(&site, "tools/site/src/other.rs", "pub fn other() {}\n");
        put(
            &site,
            "docs/adr/0001-a.md",
            "# Record a\n\n## Status\n\nAccepted\n",
        );
        put(
            &site,
            "docs/adr/0002-b.md",
            "# Change b\n\n## Status\n\nAccepted\n\n\
             Amended 2026-12-16 by\n[ADR 0001](0001-a.md) for its rule.\n",
        );
        put(
            &site,
            "tools/take.sh",
            &format!("#!/bin/sh\nexec take {READ_BY_MANY}\n"),
        );
        put(&site, ".gitignore", ".beads/\n");
        let outside = base.join("outside.md");
        fs::write(&outside, "Not in the repository.\n").unwrap();
        symlink(&outside, site.join("outside-link.md")).unwrap();
        commit_all(&site, "Start the site");
        put(&site, ".beads/state.json", "{}\n");
        put(&site, "scratch.md", "Untracked.\n");

        put(&commons, "AGENTS.md", "Shared rules.\n");
        put(
            &commons,
            "docs/adr/0001-shared.md",
            "# Share\n\n## Status\n\nAccepted\n",
        );
        commit_all(&commons, "Start commons");

        put(&infra, "ops.md", "Operations.\n");
        put(
            &infra,
            "deploy.nix",
            &format!("{{ name = \"{READ_BY_MANY}\"; }}\n"),
        );
        commit_all(&infra, "Start infra");

        put(
            &pkgs,
            "module.nix",
            &format!("{{ import = \"{READ_BY_MANY}\"; }}\n"),
        );
        commit_all(&pkgs, "Start pkgs");

        put(
            &workings,
            "AGENTS.md",
            &format!("Rules of the workings: {READ_IN_WORKINGS}, {READ_OUTSIDE_THE_ALLOW_LIST}.\n"),
        );
        put(&workings, "research/r.md", "Research.\n");
        for (name, stage) in [("published-one", "published"), ("draft-one", "built")] {
            put(
                &workings,
                &format!("workings/{name}/working.toml"),
                &format!("stage = \"{stage}\"\n"),
            );
            if name == "draft-one" {
                put(
                    &workings,
                    "workings/draft-one/working.toml",
                    &format!("stage = \"{stage}\"\nreads = \"{READ_IN_WORKINGS}\"\n"),
                );
            }
            put(
                &workings,
                &format!("workings/{name}/entry/function.md"),
                "Function.\n",
            );
        }
        put(
            &workings,
            "workings/published-one/crafting-notes.md",
            "Notes.\n",
        );
        put(&workings, "workings/draft-one/intent.md", "Intent.\n");
        put(
            &workings,
            "workings/draft-one/placement-notes.md",
            "Placement.\n",
        );
        put(
            &workings,
            "workings/draft-one/crafting-notes.md",
            "Notes.\n",
        );
        put(&workings, "workings/fresh-one/intent.md", "Intent.\n");
        commit_all(&workings, "Start the workings");

        fs::write(
            base.join("question.md"),
            "How should the site's pages be named?\n",
        )
        .unwrap();
        let repos = Repos {
            question: base.join("question.md"),
            fixture: base.join("answers.json"),
            harness,
            city,
            site,
            commons,
            workings,
        };
        repos.write_config("docs/site.md");
        fs::write(repos.city.join("capacity.toml"), CAPACITY_TABLE).unwrap();
        repos.write_stores();
        repos
    }

    /// The city's store files, which give `rigs::listing` two rows, the city's
    /// own (prefix `hq`) and the rig `site` (prefix `ab`), and the default
    /// answers of `bd`: the standing decisions of `DECISIONS` and the open
    /// epics of `site`, and the beads of the slug `demo`.
    fn write_stores(&self) {
        let site = &self.site;
        fs::create_dir_all(self.city.join(".gc")).unwrap();
        fs::create_dir_all(self.city.join(".beads")).unwrap();
        fs::write(
            self.city.join("city.toml"),
            "[workspace]\nprovider = \"claude\"\n\n[[rigs]]\nname = \"site\"\nprefix = \"ab\"\n",
        )
        .unwrap();
        fs::write(
            self.city.join(".gc/site.toml"),
            format!(
                "workspace_name = \"town\"\nworkspace_prefix = \"hq\"\n\n\
                 [[rig]]\nname = \"site\"\npath = \"{}\"\n",
                site.display()
            ),
        )
        .unwrap();
        fs::write(&self.fixture, "{}").unwrap();

        let list = |rows: Value| json!({ "stdout": rows.to_string() });
        self.answer_bd(
            &DECISIONS,
            list(json!([
                {"id": "hq-d1a2b", "title": "Name pages by kind", "status": "open"},
                {"id": "hq-d3c4d", "title": "Keep the voice plain", "status": "open"},
                {"id": "hq-d5e6f", "title": "A thought", "status": "open"},
            ])),
        );
        let comment = |author: &str, at: &str, text: &str| json!({"author": author, "created_at": at, "text": text});
        // Answered newest first, so that only `created_at` can put them in order.
        self.answer_bd(
            &["comments", "hq-d1a2b", "--json"],
            list(json!([
                comment(
                    "liaison",
                    "2026-12-11T09:30:00Z",
                    "Addition: also see ab-x9y8z.3 and hq-wisp-q1w2e3."
                ),
                comment(
                    "pentaxis93",
                    "2026-12-10T10:00:00Z",
                    "kind: naming-rule \u{b7} given 2026-12-10\nPages are named by kind, as in hq-12ab."
                ),
            ])),
        );
        self.answer_bd(
            &["comments", "hq-d3c4d", "--json"],
            list(json!([
                comment(
                    "liaison",
                    "2026-12-12T08:00:00Z",
                    "kind: voice-rule \u{b7} given 2026-12-12\nKeep lia-7h6g5 plain."
                ),
                comment(
                    "pentaxis93",
                    "2026-12-13T08:00:00Z",
                    "Withdrawn: the rule above no longer holds."
                ),
            ])),
        );
        self.answer_bd(
            &["comments", "hq-d5e6f", "--json"],
            list(json!([comment(
                "pentaxis93",
                "2026-12-14T07:00:00Z",
                "Just a thought, no header. hq-ok and foo-12ab stay as written."
            )])),
        );
        self.answer_bd(
            &SITE_EPICS,
            list(json!([
                {"id": "ab-e1f2g", "title": "Rename the pages", "status": "open"}
            ])),
        );
        self.answer_bd(
            &DEMO_BEADS,
            list(json!([
                {"id": "hq-s1a2b", "title": "Demo epic", "status": "open",
                 "description": "The demo change, tracked in hq-s1a2b."},
                {"id": "hq-s1a2b.1", "title": "Demo child", "status": "closed",
                 "description": "One part of the demo change."}
            ])),
        );
    }

    /// Give `answer` to every call (six, one popped per call) of `tool` with
    /// `args`, in place of any answer given before.
    fn answer(&self, tool: &str, args: &[&str], answer: Value) {
        let text = fs::read_to_string(&self.fixture).unwrap();
        let mut fixture: serde_json::Map<String, Value> = serde_json::from_str(&text).unwrap();
        fixture.insert(
            json!([tool, args]).to_string(),
            Value::Array(vec![answer; 6]),
        );
        fs::write(&self.fixture, Value::Object(fixture).to_string()).unwrap();
    }

    fn answer_bd(&self, args: &[&str], answer: Value) {
        self.answer("bd", args, answer);
    }

    /// The standing decisions' file a scan named in its `scan.json`, beside it.
    fn decisions(&self, scan: &Value) -> String {
        let name = scan["decisions"].as_str().expect("a `decisions` field");
        assert_eq!(name, "scan-out.standing-decisions.md");
        fs::read_to_string(self.out().with_file_name(name)).unwrap()
    }

    /// `packets.toml` naming the repositories, with `site`'s `formulation`
    /// reading list holding `entry`.
    fn write_config(&self, entry: &str) {
        let base = self.harness.root.path();
        let text = format!(
            r#"dir = "{base}/ledger"

[repos.site]
path = "{base}/site"
public = true

[repos.site.reading_lists]
formulation = ["{entry}"]

[repos.commons]
path = "{base}/commons"
public = true
always = true

[repos.pkgs]
path = "{base}/pkgs"
public = true

[repos.infra]
path = "{base}/infra"
public = false

[privacy.app_reachable.workings]
path = "{base}/workings"
stage_boundary = "circle-opening"
allow = [
  {{ pattern = "research/**", kind = "research note" }},
  {{ pattern = "workings/*/working.toml", kind = "working record" }},
  {{ pattern = "workings/*/entry/function.md", kind = "working entry" }},
  {{ pattern = "workings/*/entry/synthesis.md", kind = "working entry" }},
  {{ pattern = "workings/*/entry/formulation.md", kind = "working entry" }},
  {{ pattern = "workings/*/entry/placement.toml", kind = "working entry" }},
  {{ pattern = "workings/*/intent.md", kind = "working intent" }},
  {{ pattern = "workings/*/placement-notes.md", kind = "placement notes" }},
]
"#,
            base = base.display()
        );
        fs::write(self.city.join("packets.toml"), text).unwrap();
    }

    fn env(&self) -> Env {
        self.harness
            .env()
            .into_iter()
            .map(|(key, value)| (OsString::from(key), OsString::from(value)))
            .collect()
    }

    /// The program with the test's own `HOME` and no `XDG_STATE_HOME`.
    fn command(&self) -> Command {
        let home = self.harness.root.path().join("home");
        fs::create_dir_all(&home).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-packet"));
        command
            .current_dir(self.harness.root.path())
            .env_clear()
            .envs(self.harness.env())
            .env("HOME", home)
            .env_remove("XDG_STATE_HOME")
            .env("STUB_FIXTURE", &self.fixture)
            .env("STUB_LOG", &self.harness.log)
            .arg("--city")
            .arg(&self.city);
        command
    }

    fn out(&self) -> PathBuf {
        self.harness.root.path().join("scan-out.json")
    }

    /// `scan` of `kind` landing in `dest`, over `targets`, with `extra`
    /// arguments, writing to `out()`.
    fn scan(&self, kind: &str, dest: &str, targets: &[&str], extra: &[&str]) -> Output {
        let mut command = self.command();
        command.args(["scan", "--kind", kind, "--dest", dest]);
        for target in targets {
            command.args(["--repo", target]);
        }
        command
            .arg("--question")
            .arg(&self.question)
            .arg("--out")
            .arg(self.out())
            .args(extra)
            .output()
            .unwrap()
    }

    /// The `scan.json` of a scan that must succeed.
    fn scanned(&self, kind: &str, dest: &str, targets: &[&str], extra: &[&str]) -> Value {
        let output = self.scan(kind, dest, targets, extra);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        serde_json::from_slice(&fs::read(self.out()).unwrap()).unwrap()
    }

    /// `deps` over `targets` with `extra` arguments, searching for `patterns`.
    fn deps(&self, targets: &[&str], extra: &[&str], patterns: &[&str]) -> Output {
        let mut command = self.command();
        command.arg("deps");
        for target in targets {
            command.args(["--repo", target]);
        }
        command.args(extra).args(patterns).output().unwrap()
    }

    fn question(&self, text: &str) {
        fs::write(&self.question, text).unwrap();
    }
}

/// The `direct` hits of `repo` as `(path, slice, why)`.
fn direct(scan: &Value, repo: &str) -> BTreeSet<(String, String, String)> {
    scan["direct"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|hit| hit["repo"] == repo)
        .map(|hit| {
            let text = |key: &str| hit[key].as_str().unwrap().to_string();
            (text("path"), text("slice"), text("why"))
        })
        .collect()
}

fn direct_paths(scan: &Value, repo: &str, slice: &str) -> BTreeSet<String> {
    direct(scan, repo)
        .into_iter()
        .filter(|(_, got, _)| got == slice)
        .map(|(path, _, _)| path)
        .collect()
}

fn hit(path: &str, slice: &str, why: &str) -> (String, String, String) {
    (path.to_string(), slice.to_string(), why.to_string())
}

fn paths(pinned: &Pinned) -> BTreeSet<&str> {
    pinned
        .files
        .iter()
        .map(|entry| entry.path.as_str())
        .collect()
}

fn strings(values: &[&str]) -> BTreeSet<String> {
    values.iter().map(|value| value.to_string()).collect()
}

#[test]
fn scan_pins_every_repository() {
    let repos = Repos::new();
    fs::write(
        repos.site.join("docs/site.md"),
        "A tracked file, changed.\n",
    )
    .unwrap();
    let output = repos
        .command()
        .args(["scan", "--kind", "design-change", "--dest", "site"])
        .args(["--repo", "site", "--question"])
        .arg(&repos.question)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    // The default home of the file, named on standard output.
    let printed = PathBuf::from(String::from_utf8(output.stdout).unwrap().trim());
    assert_eq!(
        printed.parent().unwrap(),
        repos.city.join(".gc/tmp/weforge-packet")
    );
    let name = printed.file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        name.starts_with("scan-") && name.ends_with(".json"),
        "{name}"
    );
    let scan: Value = serde_json::from_slice(&fs::read(&printed).unwrap()).unwrap();

    assert_eq!(scan["schema"], 1);
    assert_eq!(scan["kind"], "design-change");
    assert_eq!(scan["dest"], "site");
    assert_eq!(scan["dest_public"], true);
    assert_eq!(scan["city_commit"], "none", "the city is not a repository");
    assert_eq!(
        scan["packets_toml_sha256"],
        sha256_hex(&fs::read(repos.city.join("packets.toml")).unwrap())
    );

    let pinned = scan["repos"].as_array().unwrap();
    let names: BTreeSet<&str> = pinned.iter().map(|r| r["name"].as_str().unwrap()).collect();
    assert_eq!(names, BTreeSet::from(["commons", "site"]));
    for repo in pinned {
        let name = repo["name"].as_str().unwrap();
        let path = if name == "site" {
            &repos.site
        } else {
            &repos.commons
        };
        assert_eq!(repo["commit"], git(path, &["rev-parse", "HEAD"]), "{name}");
        assert_eq!(repo["public"], true, "{name}");
    }
    let site = pinned.iter().find(|r| r["name"] == "site").unwrap();
    assert_eq!(site["target"], true);
    // Tracked files that are not symbolic links or submodules.
    let tracked = git(&repos.site, &["ls-files", "-s"])
        .lines()
        .filter(|line| !line.starts_with("120000") && !line.starts_with("160000"))
        .count();
    assert_eq!(site["files"], tracked);
}

#[test]
fn the_inventory_holds_tracked_files_alone() {
    let repos = Repos::new();
    let pinned = Pinned::read(&repos.env(), "site", &repos.site, &Reach::Public).unwrap();
    assert_eq!(pinned.commit, git(&repos.site, &["rev-parse", "HEAD"]));

    let held = paths(&pinned);
    for tracked in [
        "AGENTS.md",
        ".gitignore",
        "docs/adr/0002-b.md",
        "tools/site/src/check.rs",
    ] {
        assert!(held.contains(tracked), "{tracked} is tracked");
    }
    for absent in [".beads/state.json", "scratch.md", "outside-link.md"] {
        assert!(
            !held.contains(absent),
            "{absent} is ignored, untracked or a link"
        );
    }
    let agents = pinned.files.iter().find(|e| e.path == "AGENTS.md").unwrap();
    assert_eq!(agents.mode, "100644");
    assert_eq!(
        agents.blob,
        git(&repos.site, &["rev-parse", "HEAD:AGENTS.md"])
    );
}

#[test]
fn the_boundary_keeps_what_circle_opening_allows() {
    let repos = Repos::new();
    let config = Config::load(&repos.city, None).unwrap();
    let entry = &config.app_reachable["workings"];
    let read = |active: Option<&str>| {
        Pinned::read(
            &repos.env(),
            "workings",
            &repos.workings,
            &Reach::AppReachable {
                entry,
                active_working: active,
            },
        )
        .unwrap()
    };

    let pinned = read(None);
    let held = paths(&pinned);
    assert_eq!(
        held,
        BTreeSet::from([
            "research/r.md",
            "workings/draft-one/entry/function.md",
            "workings/draft-one/working.toml",
            "workings/fresh-one/intent.md",
            "workings/published-one/working.toml",
        ])
    );

    // The active working's own notes are kept too.
    let active = read(Some("draft-one"));
    let held = paths(&active);
    assert_eq!(
        held,
        BTreeSet::from([
            "research/r.md",
            "workings/draft-one/entry/function.md",
            "workings/draft-one/intent.md",
            "workings/draft-one/placement-notes.md",
            "workings/draft-one/working.toml",
            "workings/fresh-one/intent.md",
            "workings/published-one/working.toml",
        ])
    );
}

#[test]
fn a_private_destination_cut_applies_the_boundary_and_the_active_working() {
    let repos = Repos::new();
    let kept = |scan: &Value| -> BTreeSet<String> {
        direct(scan, "workings")
            .into_iter()
            .map(|(path, _, _)| path)
            .collect()
    };
    repos.question(
        "Look at `research/r.md`, `workings/draft-one/entry/function.md`, \
         `workings/published-one/entry/function.md`, `workings/draft-one/intent.md` \
         and `workings/draft-one/placement-notes.md`, `workings/draft-one/crafting-notes.md`, \
         `workings/draft-one/working.toml`.\n",
    );

    let scan = repos.scanned(
        "design-change",
        "infra",
        &["site"],
        &["--allow-private", "workings"],
    );
    assert_eq!(
        kept(&scan),
        BTreeSet::from([
            "research/r.md".to_string(),
            "workings/draft-one/entry/function.md".to_string(),
            "workings/draft-one/working.toml".to_string(),
        ])
    );
    let files = |scan: &Value| {
        scan["repos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|repo| repo["name"] == "workings")
            .unwrap()["files"]
            .clone()
    };
    assert_eq!(files(&scan), 5);

    let scan = repos.scanned(
        "design-change",
        "infra",
        &["site"],
        &[
            "--allow-private",
            "workings",
            "--active-working",
            "draft-one",
        ],
    );
    assert_eq!(
        kept(&scan),
        BTreeSet::from([
            "research/r.md".to_string(),
            "workings/draft-one/entry/function.md".to_string(),
            "workings/draft-one/intent.md".to_string(),
            "workings/draft-one/placement-notes.md".to_string(),
            "workings/draft-one/working.toml".to_string(),
        ])
    );
    assert_eq!(files(&scan), 7);
}

#[test]
fn a_direct_hit_in_an_app_reachable_repository_has_the_templated_reason() {
    let repos = Repos::new();
    repos.question(
        "Look at `research/r.md`, `workings/draft-one/entry/function.md` and \
         `workings/draft-one/working.toml`, and at `docs/adr/0001-a.md` of the site.\n",
    );
    let scan = repos.scanned(
        "design-change",
        "infra",
        &["site"],
        &["--allow-private", "workings"],
    );
    assert_eq!(
        direct(&scan, "workings"),
        BTreeSet::from([
            (
                "research/r.md".to_string(),
                "changed-target".to_string(),
                "changed-target: research note".to_string()
            ),
            (
                "workings/draft-one/entry/function.md".to_string(),
                "changed-target".to_string(),
                "changed-target: working entry".to_string()
            ),
            (
                "workings/draft-one/working.toml".to_string(),
                "changed-target".to_string(),
                "changed-target: working record".to_string()
            ),
        ])
    );
    // A public repository keeps the program's own short text.
    let site = direct(&scan, "site");
    assert!(
        site.iter()
            .any(|(path, _, why)| path == "docs/adr/0001-a.md" && why == "named by the question"),
        "{site:?}"
    );
}

#[test]
fn rules_pair_in_two_hops() {
    let repos = Repos::new();
    let scan = repos.scanned("design-change", "site", &["site"], &[]);

    let rules = direct_paths(&scan, "site", "rules");
    for rule in [
        "AGENTS.md",
        "docs/site.md",
        "craft/voice/voice-passages.md",
        "craft/voice/voice.md",
        "site/glossary.toml",
        "craft/glossary/glossary-pass/SKILL.md",
        "docs/adr/0001-a.md",
    ] {
        assert!(rules.contains(rule), "{rule} is a rule document: {rules:?}");
    }
    let all: BTreeSet<String> = direct(&scan, "site")
        .into_iter()
        .map(|(p, _, _)| p)
        .collect();
    for left_out in [
        "site/legacy.toml",
        "docs/superpowers/old.md",
        "tools/site/src/other.rs",
    ] {
        assert!(!all.contains(left_out), "{left_out} is not a direct hit");
    }

    let direct = direct(&scan, "site");
    assert!(direct.contains(&hit("docs/site.md", "rules", "rule document")));
    assert!(direct.contains(&hit(
        "tools/site/src/check.rs",
        "enforcing-code",
        "enforcer (hop 1)"
    )));
    assert!(direct.contains(&hit(
        "tools/site/src/voice.rs",
        "enforcing-code",
        "enforcer (hop 1)"
    )));
    assert!(direct.contains(&hit(
        "tools/site/src/glossary.rs",
        "enforcing-code",
        "enforcer (hop 2)"
    )));

    let pairs = scan["rule_pairs"].as_array().unwrap();
    let enforcers = |rule: &str| -> BTreeSet<String> {
        pairs
            .iter()
            .filter(|pair| pair["repo"] == "site" && pair["rule"] == rule)
            .flat_map(|pair| pair["enforcers"].as_array().unwrap())
            .map(|path| path.as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(
        enforcers("craft/voice/voice.md"),
        strings(&["tools/site/src/check.rs", "tools/site/src/voice.rs"])
    );
    assert_eq!(
        enforcers("site/glossary.toml"),
        strings(&["tools/site/src/check.rs", "tools/site/src/glossary.rs"])
    );
    assert!(enforcers("site/legacy.toml").is_empty());
    assert!(
        pairs.iter().all(|pair| !pair["enforcers"]
            .to_string()
            .contains("tools/site/src/other.rs")),
        "other.rs pairs with nothing"
    );
}

#[test]
fn adrs_are_indexed_with_their_chains() {
    let repos = Repos::new();
    let scan = repos.scanned("design-change", "site", &["site"], &[]);
    let adrs: Vec<&Value> = scan["adrs"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|adr| adr["repo"] == "site")
        .collect();
    assert_eq!(adrs.len(), 2);
    assert_eq!(adrs[0]["number"], 1);
    assert_eq!(adrs[0]["path"], "docs/adr/0001-a.md");
    assert_eq!(adrs[0]["title"], "Record a");
    assert_eq!(adrs[0]["status"], "Accepted");
    assert_eq!(adrs[0]["links"], serde_json::json!([]));
    // The reference is wrapped onto the line after "Amended 2026-12-16 by",
    // and the digits of the date are not a number.
    assert_eq!(adrs[1]["number"], 2);
    assert_eq!(adrs[1]["title"], "Change b");
    assert_eq!(adrs[1]["links"], serde_json::json!([1]));
}

#[test]
fn the_question_is_read_from_a_file_or_standard_input() {
    let repos = Repos::new();
    let brief = "Rename `tools/site/src/other.rs` and read site/*.toml together.\n";
    repos.question(brief);
    let from_file = repos.scanned("design-change", "site", &["site"], &[]);

    let mut child = repos
        .command()
        .args(["scan", "--kind", "design-change", "--dest", "site"])
        .args(["--repo", "site", "--question", "-", "--out"])
        .arg(repos.out())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(brief.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let from_stdin: Value = serde_json::from_slice(&fs::read(repos.out()).unwrap()).unwrap();

    assert!(!from_file["direct"].as_array().unwrap().is_empty());
    assert_eq!(from_file["direct"], from_stdin["direct"]);
}

#[test]
fn the_question_names_its_paths() {
    let repos = Repos::new();
    repos.question(
        "Change `tools/site/src/other.rs`, the files in site/*.toml, `scratch.md`,\n\
         `nope/missing.rs` and, either way, and/or both.\n",
    );
    let scan = repos.scanned("design-change", "site", &["site"], &[]);
    assert_eq!(
        direct_paths(&scan, "site", "changed-target"),
        strings(&[
            "site/glossary.toml",
            "site/legacy.toml",
            "tools/site/src/other.rs"
        ])
    );
    assert!(direct(&scan, "site").contains(&hit(
        "tools/site/src/other.rs",
        "changed-target",
        "named by the question"
    )));
}

#[test]
fn reading_list_entry_points_are_attached() {
    let repos = Repos::new();
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    assert_eq!(
        scan["reading_lists"],
        serde_json::json!([{"repo": "site", "path": "docs/site.md"}])
    );
    assert!(direct(&scan, "site").contains(&hit(
        "docs/site.md",
        "reading-list",
        "reading-list entry point"
    )));

    // An entry point that is not tracked at HEAD is refused, and nothing is
    // written.
    put(&repos.site, "docs/untracked.md", "Not committed.\n");
    repos.write_config("docs/untracked.md");
    fs::remove_file(repos.out()).unwrap();
    let output = repos.scan("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("reading-list entry point not tracked"),
        "{}",
        stderr(&output)
    );
    assert!(!repos.out().exists());

    // A formulation whose targets configure none is refused.
    let output = repos.scan("formulation", "site", &["commons"], &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(!repos.out().exists());
}

#[test]
fn commons_rides_every_cut() {
    let repos = Repos::new();
    let scan = repos.scanned("design-change", "site", &["site"], &[]);
    let commons = direct(&scan, "commons");
    assert!(commons.contains(&hit("AGENTS.md", "rules", "rule document")));
    assert!(commons.contains(&hit("docs/adr/0001-shared.md", "rules", "rule document")));
    assert!(
        scan["adrs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|adr| adr["repo"] == "commons" && adr["number"] == 1)
    );
}

/// The lines of standard output, as a set.
fn lines(output: &Output) -> BTreeSet<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn deps_finds_every_public_reader() {
    let repos = Repos::new();
    // A path no cut may read is no reader.
    let secret = format!("{READ_BY_MANY}=1\n");
    put(&repos.site, "secrets/.env", &secret);
    commit_all(&repos.site, "Add a secret");
    let output = repos.deps(&["site"], &[], &[READ_BY_MANY]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // The readers in `site` and `pkgs`, one `<repo>:<path>` line each, and
    // nothing of `infra`, which is not public.
    assert_eq!(
        lines(&output),
        strings(&["pkgs:module.nix", "site:tools/take.sh"])
    );
}

#[test]
fn a_repository_the_cut_may_not_read_is_not_searched() {
    let repos = Repos::new();
    let rename = |dest: &str, extra: &[&str]| {
        repos.write_stores();
        repos.scanned("rename-or-cutover", dest, &["site"], extra)
    };
    // A public cut: nothing of the private or the app-reachable repository is
    // in what it prints or writes.
    let output = repos.deps(&["site"], &[], &[READ_IN_WORKINGS]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines(&output), strings(&[]));
    let scan = rename("site", &["--rename", READ_BY_MANY]);
    let written = scan.to_string() + &repos.decisions(&scan);
    for secret in ["infra", "deploy.nix", "Start infra", "workings"] {
        assert!(!written.contains(secret), "the cut names {secret}");
    }

    // A private cut with `workings` authorized: the allow-listed reader is
    // recorded, with its templated reason.
    let private_cut = ["--dest", "workings", "--allow-private", "workings"];
    let output = repos.deps(&["site"], &private_cut, &[READ_IN_WORKINGS]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(lines(&output).contains("workings:workings/draft-one/working.toml"));
    let scan = rename(
        "workings",
        &["--allow-private", "workings", "--rename", READ_IN_WORKINGS],
    );
    assert!(direct(&scan, "workings").contains(&hit(
        "workings/draft-one/working.toml",
        "outside-readers",
        "outside-readers: working record"
    )));

    // A reader outside the allow-list is not there at all.
    let output = repos.deps(&["site"], &private_cut, &[READ_OUTSIDE_THE_ALLOW_LIST]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines(&output), strings(&[]));
}
#[test]
fn a_rename_cut_requires_a_name() {
    let repos = Repos::new();
    let output = repos.scan("rename-or-cutover", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(!repos.out().exists(), "nothing was written");

    // A symbol is a name too, and a kind that only looks for names if given
    // any runs without them.
    repos.scanned(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--symbol", "take"],
    );
    repos.scanned("design-change", "site", &["site"], &[]);
    // A formulation changes no name, so it searches for none it is given.
    repos.write_stores();
    let scan = repos.scanned(
        "formulation",
        "site",
        &["site"],
        &["--rename", READ_BY_MANY],
    );
    assert!(direct_paths(&scan, "site", "outside-readers").is_empty());

    // A pattern that would match everything is refused.
    let output = repos.scan("rename-or-cutover", "site", &["site"], &["--rename", ""]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn history_is_recorded_for_a_rename() {
    let repos = Repos::new();
    let scan = repos.scanned(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--rename", READ_BY_MANY],
    );
    let history = scan["history"].as_array().unwrap();
    let commits = |repo: &str| -> Vec<String> {
        history
            .iter()
            .filter(|entry| entry["repo"] == repo)
            .flat_map(|entry| entry["lines"].as_array().unwrap())
            .map(|line| line.as_str().unwrap().to_string())
            .collect()
    };
    // The hits' paths, in the repository that is no target as well.
    assert!(commits("pkgs")[0].ends_with(" Start pkgs"), "{history:?}");
    assert!(
        commits("site")[0].ends_with(" Start the site"),
        "{history:?}"
    );
    assert_eq!(history.len(), 2);

    // `pkgs` is no target but holds a hit, so it is pinned at the commit the
    // hit was read at; the cut's own repositories keep their entries.
    let pinned: Vec<(&str, bool, bool)> = scan["repos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|repo| {
            (
                repo["name"].as_str().unwrap(),
                repo["public"].as_bool().unwrap(),
                repo["target"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        pinned,
        [
            ("commons", true, false),
            ("pkgs", true, false),
            ("site", true, true)
        ]
    );
    let pkgs = scan["repos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|repo| repo["name"] == "pkgs")
        .unwrap();
    let pkgs_path = repos.harness.root.path().join("pkgs");
    assert_eq!(
        pkgs["commit"].as_str().unwrap(),
        git(&pkgs_path, &["rev-parse", "HEAD"]).trim()
    );
    assert_eq!(pkgs["files"], 1);

    // The hits are also direct hits, with the program's own reason.
    assert!(direct(&scan, "pkgs").contains(&hit(
        "module.nix",
        "outside-readers",
        &format!("incoming reader of {READ_BY_MANY}")
    )));
}

#[test]
fn the_history_of_the_questions_paths_is_recorded_when_the_kind_reads_history() {
    let repos = Repos::new();
    repos.question("Rename the function in `tools/site/src/other.rs`.\n");
    let scan = repos.scanned(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--rename", "read_by_nobody"],
    );
    let history = scan["history"].as_array().unwrap();
    assert_eq!(history.len(), 1);
    assert_eq!(history[0]["repo"], "site");
    let lines = history[0]["lines"].as_array().unwrap();
    assert_eq!(lines.len(), 1);
    assert!(lines[0].as_str().unwrap().ends_with(" Start the site"));

    // A kind that does not take the log records none.
    let scan = repos.scanned("design-change", "site", &["site"], &[]);
    assert_eq!(scan["history"], serde_json::json!([]));
}

#[test]
fn a_cut_reads_only_public_repositories_and_authorized_app_reachable_ones() {
    let repos = Repos::new();
    let refused = |output: Output| {
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(!repos.out().exists());
    };
    // A private destination is needed for --allow-private.
    refused(repos.scan(
        "design-change",
        "site",
        &["site"],
        &["--allow-private", "workings"],
    ));
    // A private repository is not a target.
    refused(repos.scan("design-change", "infra", &["infra"], &[]));
    // An app-reachable one is a target only when it is authorized.
    refused(repos.scan("design-change", "infra", &["workings"], &[]));
    // An authorized one is read, within its allow-list.
    let scan = repos.scanned(
        "design-change",
        "infra",
        &["site"],
        &["--allow-private", "workings"],
    );
    assert_eq!(scan["dest_public"], false);
    let workings = scan["repos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|repo| repo["name"] == "workings")
        .unwrap();
    assert_eq!(workings["public"], false);
    assert_eq!(workings["files"], 5);
}

// Task 1.4: the standing decisions, the beads context and redaction.

#[test]
fn the_standing_decisions_are_carried_whole() {
    let repos = Repos::new();
    let scan = repos.scanned("design-change", "site", &["site"], &[]);
    let text = repos.decisions(&scan);

    // Every comment, with its date and author, in `created_at` order within its
    // decision and in the list's order across them: the addition, the
    // withdrawal and the one with no `kind:` line included.
    let mut last = 0;
    for (header, body) in [
        (
            "### 2026-12-10T10:00:00Z by pentaxis93",
            "kind: naming-rule",
        ),
        ("### 2026-12-11T09:30:00Z by liaison", "Addition: also see"),
        ("### 2026-12-12T08:00:00Z by liaison", "kind: voice-rule"),
        (
            "### 2026-12-13T08:00:00Z by pentaxis93",
            "Withdrawn: the rule above no longer holds.",
        ),
        (
            "### 2026-12-14T07:00:00Z by pentaxis93",
            "Just a thought, no header.",
        ),
    ] {
        let at = text
            .find(header)
            .unwrap_or_else(|| panic!("{header:?} missing from:\n{text}"));
        assert!(at >= last, "{header:?} is out of order in:\n{text}");
        let body_at = text
            .find(body)
            .unwrap_or_else(|| panic!("{body:?} missing from:\n{text}"));
        assert!(body_at > at, "{body:?} does not follow its header:\n{text}");
        last = body_at;
    }
    assert!(text.contains("Pages are named by kind, as in"), "{text}");
    assert!(text.contains("Keep [store-id] plain."), "{text}");
}

#[test]
fn no_store_id_survives() {
    let repos = Repos::new();
    let scan = repos.scanned("design-change", "site", &["site"], &["--slug", "demo"]);
    let text = repos.decisions(&scan);

    for id in ["hq-12ab", "ab-x9y8z.3", "hq-wisp-q1w2e3", "lia-7h6g5"] {
        assert!(!text.contains(id), "{id} survives in:\n{text}");
        // `foo-12ab` keeps the first id's word, so it is not looked for alone.
        let stem = id.rsplit('-').next().unwrap();
        if stem != "12ab" {
            assert!(!text.contains(stem), "{stem} survives in:\n{text}");
        }
    }
    assert!(text.matches("[store-id]").count() >= 4, "{text}");
    // Two characters after the dash, and a prefix no store uses: left as written.
    assert!(text.contains("hq-ok"), "{text}");
    assert!(text.contains("foo-12ab"), "{text}");
    // No bead's own id is rendered either.
    for id in ["hq-d1a2b", "hq-d3c4d", "hq-d5e6f", "hq-s1a2b", "ab-e1f2g"] {
        assert!(!text.contains(id), "{id} is rendered in:\n{text}");
    }
}

#[test]
fn redaction_fails_closed() {
    let repos = Repos::new();
    // The city's files do not give its rigs, and nothing answers for `gc`.
    fs::remove_file(repos.city.join(".gc/site.toml")).unwrap();
    let output = repos.scan("design-change", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(!repos.out().exists());

    // `gc rig list --json` is asked and exits `1`.
    let city = repos.city.to_str().unwrap().to_string();
    let failed = json!({"code": 1, "stderr": "no listing"});
    repos.answer("gc", &["rig", "list", "--json"], failed.clone());
    repos.answer("gc", &["--city", &city, "rig", "list", "--json"], failed);
    let output = repos.scan("design-change", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(!repos.out().exists());
    assert!(
        !repos
            .out()
            .with_file_name("scan-out.standing-decisions.md")
            .exists()
    );
}

#[test]
fn a_remaining_id_is_refused() {
    let redactor = Redactor::new(&["hq".to_string(), "ab".to_string(), "lia".to_string()]);

    let error = redactor
        .check("A decision from hq-12ab remains.")
        .unwrap_err();
    assert_eq!(error.exit_code(), 3);
    assert!(redactor.check("Clean: hq-ok and foo-12ab.").is_ok());
    assert_eq!(
        redactor.redact("see hq-12ab, ab-x9y8z.3 and hq-wisp-q1w2e3."),
        "see [store-id], [store-id] and [store-id]."
    );
}

#[test]
fn the_slug_brings_its_beads_and_the_rig_its_open_epics() {
    let repos = Repos::new();
    let calls = |repos: &Repos| -> Vec<Value> {
        repos
            .harness
            .calls()
            .into_iter()
            .filter(|call| call["tool"] == "bd")
            .map(|call| call["argv"].clone())
            .collect()
    };

    // Without a slug the rig's open epics are there, and the slug's beads are not.
    let scan = repos.scanned("design-change", "site", &["site"], &[]);
    let text = repos.decisions(&scan);
    assert!(text.contains("Rename the pages"), "{text}");
    assert!(!text.contains("Demo epic"), "{text}");
    assert!(!calls(&repos).contains(&json!(DEMO_BEADS)));

    let scan = repos.scanned("design-change", "site", &["site"], &["--slug", "demo"]);
    let text = repos.decisions(&scan);
    // The epic and its child by label, each with title, status and description.
    for line in [
        "Demo epic",
        "The demo change, tracked in",
        "Demo child",
        "One part of the demo change.",
        "Rename the pages",
    ] {
        assert!(text.contains(line), "{line:?} missing from:\n{text}");
    }
    assert!(text.contains("closed"), "{text}");
    for id in ["hq-s1a2b", "ab-e1f2g"] {
        assert!(!text.contains(id), "{id} is rendered in:\n{text}");
    }
    assert!(calls(&repos).contains(&json!(DEMO_BEADS)));
    assert!(calls(&repos).contains(&json!(SITE_EPICS)));
}

#[test]
fn an_unreadable_store_fails_the_scan() {
    let repos = Repos::new();
    repos.answer_bd(
        &DECISIONS,
        json!({"code": 1, "stderr": "the store cannot be read"}),
    );
    let output = repos.scan("design-change", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(!repos.out().exists());
}

// Task 1.5: the privacy gate.

fn site_files(scan: &Value) -> u64 {
    scan["repos"]
        .as_array()
        .unwrap()
        .iter()
        .find(|repo| repo["name"] == "site")
        .unwrap()["files"]
        .as_u64()
        .unwrap()
}

#[test]
fn unconditional_paths_never_reach_the_scan() {
    let repos = Repos::new();
    let before = site_files(&repos.scanned("design-change", "site", &["site"], &[]));

    // Tracked files the secret patterns refuse, whatever the configuration
    // says, and one ordinary file beside them.
    let secrets = [
        ".env",
        "config/.env.local",
        "keys/id.key",
        "keys/server.pem",
        "keys/deploy_rsa",
        "state/antigravity-oauth-token",
    ];
    for path in secrets {
        put(&repos.site, path, "secret\n");
    }
    put(&repos.site, "docs/extra.md", "Ordinary.\n");
    // The fixture leaves an untracked file, which `commit_all` would track.
    fs::remove_file(repos.site.join("scratch.md")).unwrap();
    commit_all(&repos.site, "Track secrets and an ordinary file");

    // The question names two of them, so that a path the gate did not refuse
    // would become a direct hit.
    repos.question("Rename the pages. Touch `.env` and `keys/id.key` too.\n");
    let scan = repos.scanned("design-change", "site", &["site"], &[]);

    // Only the ordinary file entered the inventory.
    assert_eq!(site_files(&scan), before + 1);
    let text = scan.to_string();
    for path in secrets {
        assert!(!text.contains(path), "{path} is in scan.json:\n{text}");
    }
    assert!(!text.contains("antigravity-oauth-token"), "{text}");

    // The inventory `scan` keeps does not hold them either.
    let pinned = Pinned::read(&repos.env(), "site", &repos.site, &Reach::Public).unwrap();
    let held = paths(&pinned);
    for path in secrets {
        assert!(!held.contains(path), "{path} is inventoried");
    }
    assert!(held.contains("docs/extra.md"));
}

/// The program's environment for a gate call: the test's own `HOME`, no
/// `XDG_STATE_HOME`, and the notebook where `notebook` says, if it does.
fn gate_env(repos: &Repos, notebook: Option<&Path>) -> Env {
    let mut env = repos.env();
    env.insert("HOME".into(), repos.harness.root.path().join("home").into());
    env.remove(OsStr::new("XDG_STATE_HOME"));
    env.remove(OsStr::new("WEFORGE_LIAISON_NOTEBOOK"));
    if let Some(notebook) = notebook {
        env.insert("WEFORGE_LIAISON_NOTEBOOK".into(), notebook.into());
    }
    env
}

/// The plan a selector would give for `dest`, one item per `(repo, path)`.
fn plan(dest: &str, items: &[(&str, &str)]) -> Selection {
    let items: Vec<Value> = items
        .iter()
        .map(|(repo, path)| {
            json!({"repo": repo, "path": path, "slice": "domain-concept",
                   "rank": 2, "reason": "Why the question needs it."})
        })
        .collect();
    let text = json!({"schema": 1, "dest": dest, "items": items}).to_string();
    Selection::parse(text.as_bytes()).unwrap()
}

/// `privacy::admit` for the arguments of a cut; `dest` is `None` as `deps` gives it.
fn admit(
    repos: &Repos,
    config: &Config,
    env: &Env,
    dest: Option<&str>,
    targets: &[&str],
    allow_private: &[&str],
) -> Result<Admitted, PacketError> {
    let dest = dest.map(|name| config.dest(name));
    let targets: Vec<Repo> = targets
        .iter()
        .map(|target| config.target(target))
        .collect::<Result<_, _>>()?;
    let allow: Vec<String> = allow_private.iter().map(|name| name.to_string()).collect();
    privacy::admit(env, &repos.city, config, dest.as_ref(), &targets, &allow)
}

/// `admit`, pin and `resolve`: the whole gate, for one plan.
fn gate(
    repos: &Repos,
    config: &Config,
    env: &Env,
    dest: &str,
    targets: &[&str],
    allow_private: &[&str],
    plan: &Selection,
) -> Result<Vec<Resolved>, PacketError> {
    let admitted = admit(repos, config, env, Some(dest), targets, allow_private)?;
    let pinned = admitted.pin(env, config, None)?;
    privacy::resolve(config, &admitted, &pinned, plan).map(|resolution| resolution.items)
}

/// `packets.toml` as `write_config` gives it, with `top` after its first line
/// (top-level keys) and `tail` at its end (more tables).
fn reconfigure(repos: &Repos, top: &str, tail: &str) -> Config {
    repos.write_config("docs/site.md");
    let path = repos.city.join("packets.toml");
    let text = fs::read_to_string(&path).unwrap();
    let (first, rest) = text.split_once('\n').unwrap();
    fs::write(&path, format!("{first}\n{top}\n{rest}\n{tail}\n")).unwrap();
    Config::load(&repos.city, None).unwrap()
}

/// The fixture with what the gate refuses tracked in it: the secret patterns
/// and a never-included place in `site`, the notebook's default place in
/// `home`, and the liaison's store in `cityrepo`. Returns the configuration
/// that names them, and its `never_include` is `site`'s `vault/`.
fn gate_fixture() -> (Repos, Config) {
    let repos = Repos::new();
    for path in [
        ".env",
        "keys/id.key",
        "state/antigravity-oauth-token",
        "notebook/n.md",
        "vault/v.md",
    ] {
        put(&repos.site, path, "kept\n");
    }
    fs::remove_file(repos.site.join("scratch.md")).unwrap();
    commit_all(&repos.site, "Track what the gate refuses");
    put(&repos.site, "scratch.md", "Untracked.\n");

    let home = repos.harness.root.path().join("home");
    fs::create_dir_all(&home).unwrap();
    git(&home, &["init", "-q"]);
    put(
        &home,
        ".local/state/weforge-method/city/liaison-notebook/n.md",
        "kept\n",
    );
    commit_all(&home, "Start home");
    git(&repos.city, &["init", "-q"]);
    put(&repos.city, ".gc/weforge-liaison/x.md", "kept\n");
    commit_all(&repos.city, "Start the city");

    let tail = format!(
        "[repos.home]\npath = \"{home}\"\npublic = true\n\n\
         [repos.cityrepo]\npath = \"{city}\"\npublic = true\n\n\
         [privacy]\nnever_include = [\"{vault}\"]\n",
        home = home.display(),
        city = repos.city.display(),
        vault = repos.site.join("vault").display(),
    );
    let config = reconfigure(&repos, "", &tail);
    (repos, config)
}

/// The refusal in `result`, which must be one, and say nothing a private path
/// or a private repository's file name would give away.
fn refusal(
    repos: &Repos,
    label: &str,
    result: Result<impl std::fmt::Debug, PacketError>,
) -> String {
    match result {
        Err(PacketError::Refused(message)) => {
            let base = repos.harness.root.path().to_string_lossy().into_owned();
            for private in [
                base.as_str(),
                "crafting-notes",
                "function.md",
                "placement-notes",
            ] {
                assert!(
                    !message.contains(private),
                    "{label}: the refusal names {private}: {message}"
                );
            }
            message
        }
        other => panic!("{label}: expected a refusal, got {other:?}"),
    }
}

#[test]
fn every_refusal_is_decided_by_the_gate() {
    let (repos, config) = gate_fixture();
    let env = gate_env(&repos, None);
    let by_variable = gate_env(&repos, Some(&repos.site.join("notebook")));
    let everywhere = ["site", "home", "cityrepo"];
    let site_plan = |items: &[(&str, &str)]| plan("site", items);
    let on_site = |env: &Env, items: &[(&str, &str)]| {
        gate(
            &repos,
            &config,
            env,
            "site",
            &everywhere,
            &[],
            &site_plan(items),
        )
    };
    let on_infra = |items: &[(&str, &str)]| {
        gate(
            &repos,
            &config,
            &env,
            "infra",
            &["site"],
            &["workings"],
            &plan("infra", items),
        )
    };

    let mut rows: Vec<(&str, &str, String)> = Vec::new();
    let mut row = |label: &'static str, expect: &'static str, message: String| {
        assert!(message.contains(expect), "{label}: {message}");
        rows.push((label, expect, message));
    };

    // (a) The destination decides whether a private repository may be read.
    for (label, dest) in [
        ("allow-private with a public destination", Some("site")),
        (
            "allow-private with an unconfigured destination",
            Some("not-configured"),
        ),
        ("allow-private with no destination", None),
    ] {
        let result = admit(&repos, &config, &env, dest, &["site"], &["workings"]);
        row(
            label,
            "--allow-private is refused",
            refusal(&repos, label, result),
        );
    }
    let mismatch = gate(
        &repos,
        &config,
        &env,
        "site",
        &["site"],
        &[],
        &plan("infra", &[]),
    );
    row(
        "a plan for another destination",
        "plan's dest",
        refusal(&repos, "dest", mismatch),
    );

    // (b) Only the repositories packets.toml names and the cut authorizes.
    for (label, expect, repo, path) in [
        ("a private repository", "not admitted", "infra", "ops.md"),
        ("an unlisted repository", "not admitted", "unlisted", "a.md"),
        (
            "an app-reachable one not authorized",
            "not admitted",
            "workings",
            "research/r.md",
        ),
    ] {
        row(
            label,
            expect,
            refusal(&repos, label, on_site(&env, &[(repo, path)])),
        );
    }

    // (c) Only tracked files at the commit read.
    for (label, path) in [
        ("an untracked file", "scratch.md"),
        ("an ignored file", ".beads/state.json"),
        ("a symbolic link", "outside-link.md"),
    ] {
        row(
            label,
            "no tracked file",
            refusal(&repos, label, on_site(&env, &[("site", path)])),
        );
    }

    // (d) An app-reachable repository's files outside its allow-list and boundary.
    for (label, path) in [
        ("the repository's rules", "AGENTS.md"),
        (
            "a published working's entry",
            "workings/published-one/entry/function.md",
        ),
        (
            "a working's crafting notes",
            "workings/draft-one/crafting-notes.md",
        ),
    ] {
        row(
            label,
            "no tracked file",
            refusal(&repos, label, on_infra(&[("workings", path)])),
        );
    }

    // (e) What is never read, whatever the configuration says.
    for (label, env, repo, path, expect) in [
        (
            "a never_include path",
            &env,
            "site",
            "vault/v.md",
            "never-included place",
        ),
        ("an .env file", &env, "site", ".env", "secret pattern"),
        ("a .key file", &env, "site", "keys/id.key", "secret pattern"),
        (
            "a token file",
            &env,
            "site",
            "state/antigravity-oauth-token",
            "secret pattern",
        ),
        (
            "the notebook by its variable",
            &by_variable,
            "site",
            "notebook/n.md",
            "never-included place",
        ),
        (
            "the notebook by its default",
            &env,
            "home",
            ".local/state/weforge-method/city/liaison-notebook/n.md",
            "never-included place",
        ),
        (
            "the liaison's store",
            &env,
            "cityrepo",
            ".gc/weforge-liaison/x.md",
            "never-included place",
        ),
    ] {
        row(
            label,
            expect,
            refusal(&repos, label, on_site(env, &[(repo, path)])),
        );
    }

    // Further rows.
    let result = admit(&repos, &config, &env, Some("site"), &["infra"], &[]);
    row(
        "a private repository as a target",
        "not a public repository",
        refusal(&repos, "infra", result),
    );
    let result = admit(&repos, &config, &env, Some("infra"), &["site"], &["infra"]);
    row(
        "allow-private of a repository that is not app-reachable",
        "not an app-reachable repository",
        refusal(&repos, "infra allow", result),
    );
    row(
        "a glob that names no tracked file",
        "no tracked file",
        refusal(
            &repos,
            "glob",
            on_site(&env, &[("site", "docs/nothing-*.md")]),
        ),
    );

    // A configured repository inside a never-included place.
    let inside = reconfigure(
        &repos,
        "",
        &format!(
            "[privacy]\nnever_include = [\"{}\"]\n",
            repos.commons.display()
        ),
    );
    let result = admit(&repos, &inside, &env, Some("site"), &["site"], &[]);
    row(
        "a repository under never_include",
        "never-included place",
        refusal(&repos, "inside", result),
    );

    assert_eq!(rows.len(), 24, "every row of the table ran: {rows:#?}");
}

#[test]
fn no_way_of_writing_a_place_lets_its_file_out() {
    let (repos, _) = gate_fixture();
    let site = repos.site.canonicalize().unwrap();
    let root = site.parent().unwrap();
    let worktree = root.join("site-worktree");
    put(&site, "sub/vault/s.md", "kept\n");
    commit_all(&site, "Track a second vault");
    git(
        &site,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            worktree.to_str().unwrap(),
        ],
    );
    // `into` enters the repository below its root, and what it names there is
    // a link to elsewhere in the working tree.
    symlink(site.join("sub"), root.join("into")).unwrap();
    fs::rename(site.join("sub"), root.join("moved-sub")).unwrap();
    symlink(root.join("moved-sub"), site.join("sub")).unwrap();

    let under = |path: PathBuf| path.display().to_string();
    let mut relative = gate_env(&repos, None);
    relative.insert("WEFORGE_LIAISON_NOTEBOOK".into(), "vault".into());
    let plain = gate_env(&repos, None);
    for (label, env, place, repo, file, expect) in [
        (
            "a link to a link",
            &plain,
            under(root.join("into/vault")),
            &site,
            "sub/vault/s.md",
            "never_include entry 1 ",
        ),
        (
            "`..` past a directory that is not there",
            &plain,
            under(site.join("missing/../vault")),
            &site,
            "vault/v.md",
            "never_include entry 1 ",
        ),
        (
            "a link to elsewhere, with a slash after it",
            &plain,
            under(site.join("sub")) + "/",
            &site,
            "sub/vault/s.md",
            "never_include entry 1 ",
        ),
        (
            "a notebook that is not absolute",
            &relative,
            under(root.join("elsewhere")),
            &site,
            "vault/v.md",
            "WEFORGE_LIAISON_NOTEBOOK",
        ),
        (
            "a place in the main checkout, read from a linked worktree",
            &plain,
            under(site.join("vault")),
            &worktree,
            "vault/v.md",
            "never-included place",
        ),
        (
            "a place in a linked worktree, read from the main checkout",
            &plain,
            under(worktree.join("vault")),
            &site,
            "vault/v.md",
            "never-included place",
        ),
        (
            "a never-included repository, read from a linked worktree",
            &plain,
            under(site.clone()),
            &worktree,
            "vault/v.md",
            "never-included place",
        ),
        (
            "a repository's path below its root",
            &plain,
            under(site.join("vault")),
            &site.join("docs"),
            "vault/v.md",
            "repos.site.path",
        ),
    ] {
        repos.write_config("docs/site.md");
        let written = repos.city.join("packets.toml");
        let text = fs::read_to_string(&written).unwrap();
        let text = text.replace(
            &format!("path = \"{}\"", repos.site.display()),
            &format!("path = \"{}\"", repo.display()),
        );
        fs::write(
            &written,
            format!("{text}\n[privacy]\nnever_include = [\"{place}\"]\n"),
        )
        .unwrap();
        let config = Config::load(&repos.city, None).unwrap();
        let result = gate(
            &repos,
            &config,
            env,
            "site",
            &["site"],
            &[],
            &plan("site", &[("site", file)]),
        );
        let message = refusal(&repos, label, result);
        assert!(message.contains(expect), "{label}: {message}");
    }

    // The liaison's store is a place like any other.
    repos.write_config("docs/site.md");
    let config = Config::load(&repos.city, None).unwrap();
    symlink(
        root.join("elsewhere"),
        repos.city.join(".gc/weforge-liaison-moved"),
    )
    .unwrap();
    fs::remove_dir_all(repos.city.join(".gc/weforge-liaison")).unwrap();
    fs::rename(
        repos.city.join(".gc/weforge-liaison-moved"),
        repos.city.join(".gc/weforge-liaison"),
    )
    .unwrap();
    let result = admit(&repos, &config, &plain, Some("site"), &["site"], &[]);
    let message = refusal(&repos, "a linked store", result);
    assert!(message.contains("the liaison's store"), "{message}");
}

#[test]
fn a_plan_resolves_what_the_gate_admits() {
    let (repos, config) = gate_fixture();
    let env = gate_env(&repos, None);
    let resolved = gate(
        &repos,
        &config,
        &env,
        "site",
        &["site"],
        &[],
        &plan(
            "site",
            &[
                ("site", "docs/adr/*.md"),
                ("commons", "AGENTS.md"),
                ("site", "notebook/n.md"),
            ],
        ),
    )
    .unwrap();
    let got: Vec<(&str, &str)> = resolved
        .iter()
        .map(|item| (item.repo.as_str(), item.path.as_str()))
        .collect();
    assert_eq!(
        got,
        [
            ("site", "docs/adr/0001-a.md"),
            ("site", "docs/adr/0002-b.md"),
            ("commons", "AGENTS.md"),
            // Not a never-included place unless the notebook is put there.
            ("site", "notebook/n.md"),
        ]
    );
    // A public repository keeps the selector's reason.
    assert_eq!(resolved[0].reason, "Why the question needs it.");
    assert_eq!(resolved[0].rank, 2);
}

#[test]
fn a_private_destination_admits_the_allow_list() {
    let repos = Repos::new();
    let config = Config::load(&repos.city, None).unwrap();
    let env = gate_env(&repos, None);
    let boundary = [
        "research/r.md",
        "workings/draft-one/entry/function.md",
        "workings/draft-one/working.toml",
        "workings/fresh-one/intent.md",
        "workings/published-one/working.toml",
    ];
    for dest in ["workings", "infra"] {
        let resolved = gate(
            &repos,
            &config,
            &env,
            dest,
            &["site"],
            &["workings"],
            &plan(dest, &[("workings", "**")]),
        )
        .unwrap_or_else(|error| panic!("{dest}: {error}"));
        let got: Vec<&str> = resolved.iter().map(|item| item.path.as_str()).collect();
        assert_eq!(got, boundary, "{dest}");
    }
    // The destination's own files stay refused.
    let result = gate(
        &repos,
        &config,
        &env,
        "infra",
        &["site"],
        &["workings"],
        &plan("infra", &[("infra", "ops.md")]),
    );
    refusal(&repos, "infra's own files", result);
}

#[test]
fn private_reasons_are_templates() {
    let repos = Repos::new();
    let config = Config::load(&repos.city, None).unwrap();
    let env = gate_env(&repos, None);
    let mut quoted = plan(
        "infra",
        &[("workings", "research/r.md"), ("site", "docs/site.md")],
    );
    quoted.items[0].slice = weforge_method::packet::selection::Slice::ReadingList;
    quoted.items[0].reason = "quotes the draft".into();
    quoted.items[1].reason = "Names the site's voice.".into();
    let resolved = gate(
        &repos,
        &config,
        &env,
        "infra",
        &["site"],
        &["workings"],
        &quoted,
    )
    .unwrap();
    assert_eq!(resolved[0].reason, "reading-list: research note");
    assert_eq!(resolved[1].reason, "Names the site's voice.");
}

#[test]
fn naming_a_destination_reads_nothing_of_it() {
    let repos = Repos::new();
    let config = Config::load(&repos.city, None).unwrap();
    let env = gate_env(&repos, None);
    let admitted = admit(&repos, &config, &env, Some("workings"), &["site"], &[]).unwrap();
    assert!(admitted.member("workings").is_none());
    assert!(admitted.member("infra").is_none());
    let pinned = admitted.pin(&env, &config, None).unwrap();
    assert!(pinned.iter().all(|repo| repo.name != "workings"));

    let scan = repos.scanned("design-change", "workings", &["site"], &[]);
    let names: Vec<&str> = scan["repos"]
        .as_array()
        .unwrap()
        .iter()
        .map(|repo| repo["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, ["commons", "site"]);
    assert_eq!(scan["dest_public"], false);
}

#[test]
fn the_selection_rules_give_the_schema_the_program_reads() {
    let rules = fs::read_to_string(root().join("skills/packet/selection-rules.md")).unwrap();
    let block = rules
        .split("```json\n")
        .nth(1)
        .and_then(|rest| rest.split("```").next())
        .expect("a fenced json block");
    let selection = Selection::parse(block.as_bytes()).unwrap();
    assert_eq!(selection.schema, 1);
    assert_eq!(selection.items.len(), 1);
}

#[test]
fn a_malformed_glob_reads_nothing() {
    let repos = Repos::new();
    let config = Config::load(&repos.city, None).unwrap();
    let env = gate_env(&repos, None);
    let secret = "workings/secret-name/{unclosed";

    // The reply reads; the pattern itself is left aside at the gate, by name,
    // and reads nothing.
    let text = json!({"schema": 1, "dest": "infra", "items": [
        {"repo": "workings", "path": secret, "slice": "domain-concept",
         "rank": 2, "reason": "Why the question needs it."}]})
    .to_string();
    let read = Selection::parse(text.as_bytes()).unwrap();
    let resolved = gate(
        &repos,
        &config,
        &env,
        "infra",
        &["site"],
        &["workings"],
        &read,
    )
    .unwrap();
    assert!(resolved.is_empty(), "{resolved:?}");
}

impl Repos {
    /// `build --no-model` of `kind` landing in `dest`, over `targets`, with
    /// `extra` arguments.
    fn build(&self, kind: &str, dest: &str, targets: &[&str], extra: &[&str]) -> Output {
        let mut command = self.command();
        command.args(["build", "--no-model", "--kind", kind, "--dest", dest]);
        for target in targets {
            command.args(["--repo", target]);
        }
        command
            .env("WEFORGE_NOW", CUT_AT)
            .arg("--question")
            .arg(&self.question)
            .args(extra)
            .output()
            .unwrap()
    }

    /// `assemble` of the plan `plan` (written to a file) over the scan `scan`,
    /// landing in `dest`, with `extra` arguments.
    fn assemble(&self, scan: &Path, plan: &Value, dest: &str, extra: &[&str]) -> Output {
        self.assemble_with(scan, plan, dest, extra, None)
    }

    /// `assemble`, with the liaison's notebook where `notebook` says, if it does.
    fn assemble_with(
        &self,
        scan: &Path,
        plan: &Value,
        dest: &str,
        extra: &[&str],
        notebook: Option<&Path>,
    ) -> Output {
        let plan_file = self.harness.root.path().join("plan.json");
        fs::write(&plan_file, plan.to_string()).unwrap();
        let mut command = self.command();
        if let Some(notebook) = notebook {
            command.env("WEFORGE_LIAISON_NOTEBOOK", notebook);
        }
        command
            .env("WEFORGE_NOW", CUT_AT)
            .args(["assemble", "--plan"])
            .arg(&plan_file)
            .arg("--scan")
            .arg(scan)
            .args(["--dest", dest, "--question"])
            .arg(&self.question)
            .args(extra)
            .output()
            .unwrap()
    }

    fn ledger(&self) -> PathBuf {
        self.harness.root.path().join("ledger")
    }

    /// A refused cut left no ledger, no manifest, no packet and nothing of
    /// its own in the city's temporary directory.
    fn assert_nothing_written(&self, label: &str) {
        assert!(!self.ledger().exists(), "{label}: the ledger directory");
        let temporary = self.city.join(".gc/tmp/weforge-packet");
        let left = fs::read_dir(&temporary).map_or(0, |entries| entries.count());
        assert_eq!(left, 0, "{label}: {} was left", temporary.display());
    }
}

/// The instant every cut of these tests is made at.
const CUT_AT: &str = "2026-12-18T15:00:00Z";

/// The text after `label` on the line of `output` that starts with it.
fn labeled(output: &Output, label: &str) -> String {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .find_map(|line| line.strip_prefix(label))
        .unwrap_or_else(|| {
            panic!(
                "no {label} line in {}",
                String::from_utf8_lossy(&output.stdout)
            )
        })
        .trim()
        .to_string()
}

#[test]
fn build_without_a_model_carries_every_direct_hit() {
    let repos = Repos::new();
    let scan = repos.scanned("schema-and-rules", "site", &["site"], &[]);

    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(&output, "manifest:")).unwrap()).unwrap();

    // Every direct item of the scan is a file of the manifest, at rank 1,
    // with what the packet embedded of it.
    let commit_of = |repo: &str| -> String {
        scan["repos"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["name"] == repo)
            .unwrap()["commit"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let files = manifest["files"].as_array().unwrap();
    let hits = scan["direct"].as_array().unwrap();
    assert!(!hits.is_empty());
    for hit in hits {
        let (repo, path, slice) = (
            hit["repo"].as_str().unwrap(),
            hit["path"].as_str().unwrap(),
            hit["slice"].as_str().unwrap(),
        );
        let file = files
            .iter()
            .find(|file| file["repo"] == repo && file["path"] == path && file["slice"] == slice)
            .unwrap_or_else(|| panic!("{repo}:{path} [{slice}] is not in the manifest"));
        let bytes = fs::read(repos.harness.root.path().join(repo).join(path)).unwrap();
        assert_eq!(file["commit"], commit_of(repo).as_str());
        assert_eq!(file["sha256"], sha256_hex(&bytes).as_str());
        assert_eq!(file["bytes"], bytes.len());
        assert_eq!(file["est_tokens"], bytes.len().div_ceil(4));
        assert_eq!(file["rank"], 1);
    }
}

/// The packet of the cut `output` summarized.
fn packet_of(output: &Output) -> String {
    fs::read_to_string(labeled(output, "path:")).unwrap()
}

fn manifest_of(output: &Output) -> Value {
    serde_json::from_slice(&fs::read(labeled(output, "manifest:")).unwrap()).unwrap()
}

const SLICES: [&str; 8] = [
    "reading-list",
    "rules",
    "enforcing-code",
    "changed-target",
    "outside-readers",
    "decision-history",
    "domain-concept",
    "live-state",
];

#[test]
fn the_packet_has_its_sections_in_order() {
    let repos = Repos::new();
    let scan = repos.scanned("schema-and-rules", "site", &["site"], &[]);
    let standing = repos.decisions(&scan);
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = packet_of(&output);

    let headings = [
        "## 1. Packet Header",
        "## 2. Question and Operator Decisions",
        "## 3. Method",
        "## 4. Manifest",
        "## 5. Standing Decisions and Beads Context",
        "## 6. Repository Files",
        "## 7. Scope Boundary Note",
    ];
    let mut at = 0;
    for heading in headings {
        assert_eq!(text.matches(heading).count(), 1, "{heading}");
        let found = text.find(heading).unwrap();
        assert!(found >= at, "{heading} is out of order");
        at = found;
    }
    // The decisions section is the scan's file, carried whole.
    let section = text
        .split("## 5. Standing Decisions and Beads Context")
        .nth(1)
        .and_then(|rest| rest.split("## 6. Repository Files").next())
        .unwrap();
    assert!(section.contains(standing.trim()), "{section}");

    // Files are grouped in slice order, each between its delimiters.
    let manifest = manifest_of(&output);
    let mut last_slice = 0;
    let mut seen = 0;
    let lines: Vec<&str> = text.lines().collect();
    for (number, line) in lines.iter().enumerate() {
        let Some(rest) = line.strip_prefix("=== FILE: ") else {
            continue;
        };
        let (name, tail) = rest.split_once(" @ ").unwrap();
        let slice = tail.split_once('[').unwrap().1.split_once(']').unwrap().0;
        let index = SLICES.iter().position(|known| *known == slice).unwrap();
        assert!(index >= last_slice, "{slice} follows a later slice");
        last_slice = index;
        let end = format!("=== END FILE: {name} ===");
        assert!(
            lines[number + 1..].iter().any(|line| *line == end),
            "{name} has no end"
        );
        seen += 1;
    }
    assert_eq!(seen, manifest["files"].as_array().unwrap().len());
    assert!(seen > 0);
}

#[test]
fn the_cli_prints_a_short_summary_without_the_body() {
    let repos = Repos::new();
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(stdout.lines().count() < 10, "{stdout}");
    for body in ["## ", "=== ", "Plain words."] {
        assert!(!stdout.contains(body), "the body is printed: {stdout}");
    }
    assert_eq!(labeled(&output, "selector:"), "none (--no-model)");
    assert_eq!(labeled(&output, "warnings:"), "none");
    assert!(labeled(&output, "packet:").starts_with("pkt-20261218-schema-and-rules-"));
    labeled(&output, "files:");
    labeled(&output, "repos:");
}

#[test]
fn the_command_runs_the_program() {
    let program = Path::new(env!("CARGO_BIN_EXE_weforge-packet"));
    let output = Command::new(Path::new(env!("CARGO_MANIFEST_DIR")).join("commands/packet/run.sh"))
        .arg("--version")
        .env("PATH", program.parent().unwrap())
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("weforge-packet "));
}
#[test]
fn a_design_packet_carries_the_shipped_method_whole() {
    let repos = Repos::new();
    let method = fs::read_to_string(root().join("skills/derivation/SKILL.md")).unwrap();
    for (kind, extra) in [
        ("design-change", vec![]),
        ("schema-and-rules", vec![]),
        ("rename-or-cutover", vec!["--rename", READ_BY_MANY]),
    ] {
        repos.write_stores();
        let output = repos.build(kind, "site", &["site"], &extra);
        assert_eq!(output.status.code(), Some(0), "{kind}: {}", stderr(&output));
        assert!(packet_of(&output).contains(&method), "{kind}");
    }
    // A formulation is not derived, so it carries none.
    repos.write_stores();
    let output = repos.build("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!packet_of(&output).contains("## 3. Method"));
}
#[test]
fn the_packet_holds_the_committed_text_whatever_the_working_tree_holds() {
    let repos = Repos::new();
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    assert!(direct_paths(&scan, "site", "reading-list").contains("docs/site.md"));
    let committed = fs::read_to_string(repos.site.join("docs/site.md")).unwrap();

    // An uncommitted line; a tracked file that became a link out of the
    // repository; and a tracked directory that became a link to another.
    let outside = repos.harness.root.path().join("outside.md");
    fs::write(repos.site.join("docs/site.md"), "An uncommitted line.\n").unwrap();
    fs::remove_file(repos.site.join("AGENTS.md")).unwrap();
    symlink(&outside, repos.site.join("AGENTS.md")).unwrap();
    fs::rename(repos.site.join("craft"), repos.site.join("craft-moved")).unwrap();
    let elsewhere = repos.harness.root.path().join("elsewhere");
    fs::create_dir_all(elsewhere.join("voice")).unwrap();
    fs::write(elsewhere.join("voice/voice.md"), "Not in the repository.\n").unwrap();
    symlink(&elsewhere, repos.site.join("craft")).unwrap();

    repos.write_stores();
    let output = repos.build("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = packet_of(&output);
    assert!(text.contains(&committed), "{text}");
    assert!(text.contains("Plain words."), "{text}");
    for uncommitted in ["An uncommitted line.", "Not in the repository."] {
        assert!(!text.contains(uncommitted), "{uncommitted}: {text}");
    }
}
#[test]
fn ids_count_up_under_the_lock() {
    let repos = Repos::new();
    let slug = ["--slug", "demo"];
    let first = repos.build("schema-and-rules", "site", &["site"], &slug);
    let second = repos.build("schema-and-rules", "site", &["site"], &slug);
    assert_eq!(labeled(&first, "packet:"), "pkt-20261218-demo-01");
    assert_eq!(labeled(&second, "packet:"), "pkt-20261218-demo-02");

    // Two cuts at once, as two runs of the program.
    let both: Vec<Output> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..2)
            .map(|_| scope.spawn(|| repos.build("schema-and-rules", "site", &["site"], &slug)))
            .collect();
        runs.into_iter().map(|run| run.join().unwrap()).collect()
    });
    for output in &both {
        assert_eq!(output.status.code(), Some(0), "{}", stderr(output));
    }
    let ids: BTreeSet<String> = both
        .iter()
        .map(|output| labeled(output, "packet:"))
        .collect();
    assert_eq!(
        ids,
        strings(&["pkt-20261218-demo-03", "pkt-20261218-demo-04"])
    );
    let ledger = fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap();
    let lines: Vec<Value> = ledger
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines.len(), 4);
    for output in both.iter().chain([&first, &second]) {
        assert!(Path::new(&labeled(output, "manifest:")).is_file());
        assert!(Path::new(&labeled(output, "path:")).is_file());
    }
}

#[test]
fn a_repository_that_moved_since_the_scan_is_refused() {
    let repos = Repos::new();
    repos.scanned("formulation", "site", &["site"], &[]);
    put(&repos.site, "docs/later.md", "Made after the scan.\n");
    commit_all(&repos.site, "Move on");
    let output = repos.assemble(
        &repos.out(),
        &json!({"schema": 1, "dest": "site", "items": []}),
        "site",
        &[],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(stderr(&output).contains("moved since the scan"));
    repos.assert_nothing_written("moved");
}

#[test]
fn a_store_id_in_a_commit_subject_is_redacted_in_the_history() {
    let repos = Repos::new();
    repos.question("Rename the function in `tools/site/src/other.rs`.\n");
    repos.write_stores();
    put(&repos.site, "tools/site/src/other.rs", "// changed\n");
    commit_all(&repos.site, "Fix the thing hq-12ab left");
    let scan = repos.scanned(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--rename", "read_by_nobody"],
    );
    let text = scan["history"].to_string();
    assert!(text.contains("Fix the thing [store-id] left"), "{text}");
    assert!(!text.contains("hq-12ab"), "{text}");
}

#[test]
fn the_commit_chronology_is_in_the_decisions_section_when_the_kind_reads_history() {
    let repos = Repos::new();
    repos.write_stores();
    let rename = ["--rename", READ_BY_MANY];
    let output = repos.build("rename-or-cutover", "site", &["site"], &rename);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = packet_of(&output);
    let section = text
        .split("## 5. Standing Decisions and Beads Context")
        .nth(1)
        .and_then(|rest| rest.split("## 6. Repository Files").next())
        .unwrap();
    assert_eq!(text.matches("### Commit chronology").count(), 1, "{text}");
    assert!(section.contains("### Commit chronology"), "{section}");
    assert!(section.contains("#### site\n"), "{section}");
    assert!(section.contains("#### pkgs\n"), "{section}");
    assert!(section.contains(" Start the site\n"), "{section}");
    assert!(section.contains(" Start pkgs\n"), "{section}");

    // A kind that does not take the log has no chronology.
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!packet_of(&output).contains("Commit chronology"));
}

#[test]
fn a_store_id_in_the_commit_chronology_is_refused() {
    let repos = Repos::new();
    repos.write_stores();
    let rename = ["--rename", READ_BY_MANY];
    let scan = repos.scanned("rename-or-cutover", "site", &["site"], &rename);
    let mut tampered = scan.clone();
    tampered["history"][0]["lines"][0] = json!("abc1234 2026-12-18T00:00:00Z Fix hq-12ab");
    fs::write(repos.out(), tampered.to_string()).unwrap();
    let output = repos.assemble(
        &repos.out(),
        &json!({"schema": 1, "dest": "site", "items": []}),
        "site",
        &[],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("a store ID remains"),
        "{}",
        stderr(&output)
    );
    assert!(!stderr(&output).contains("hq-12ab"), "{}", stderr(&output));
    repos.assert_nothing_written("a store ID in the history");
}

#[test]
fn a_file_named_by_a_path_and_by_a_glob_is_in_the_packet_once() {
    let repos = Repos::new();
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    let path = "docs/adr/0002-b.md";
    let output = repos.assemble(
        &repos.out(),
        &json!({"schema": 1, "dest": "site", "items": [
            {"repo": "site", "path": path, "slice": "decision-history", "rank": 1,
             "reason": "Named."},
            {"repo": "site", "path": "docs/adr/*.md", "slice": "decision-history", "rank": 2,
             "reason": "Globbed."}
        ]}),
        "site",
        &[],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest = manifest_of(&output);
    let files = manifest["files"].as_array().unwrap();
    let in_history = |wanted: &str| {
        files
            .iter()
            .filter(|file| file["path"] == wanted && file["slice"] == "decision-history")
            .collect::<Vec<_>>()
    };
    // The other file of the glob is carried once too, under whichever slice.
    let other = files
        .iter()
        .filter(|file| file["path"] == "docs/adr/0001-a.md")
        .count();
    assert_eq!(other, 1);
    let named = in_history(path);
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0]["rank"], 1);
    assert_eq!(named[0]["restored"], false);
    let text = packet_of(&output);
    let blocks = text
        .lines()
        .filter(|line| {
            line.starts_with(&format!("=== FILE: site:{path} @ "))
                && line.ends_with("[decision-history] ===")
        })
        .count();
    assert_eq!(blocks, 1);

    // A direct hit the plan lacks is restored, and says so.
    let hit = direct_paths(&scan, "site", "reading-list")
        .into_iter()
        .next()
        .unwrap();
    let restored = files
        .iter()
        .find(|file| file["path"] == hit.as_str() && file["slice"] == "reading-list")
        .unwrap();
    assert_eq!(restored["restored"], true);
}

#[test]
fn a_scan_that_misstates_a_repository_class_is_refused() {
    let repos = Repos::new();
    repos.scanned("formulation", "site", &["site"], &[]);
    let mut scan: Value = serde_json::from_slice(&fs::read(repos.out()).unwrap()).unwrap();
    for repo in scan["repos"].as_array_mut().unwrap() {
        let public = repo["public"].as_bool().unwrap();
        repo["public"] = json!(!public);
    }
    fs::write(repos.out(), scan.to_string()).unwrap();
    let output = repos.assemble(
        &repos.out(),
        &json!({"schema": 1, "dest": "site", "items": []}),
        "site",
        &[],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("classification"),
        "{}",
        stderr(&output)
    );
    repos.assert_nothing_written("stale class");
}

#[test]
fn the_boundary_note_asks_for_unverified_marks_and_asks() {
    let repos = Repos::new();
    let output = repos.build("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = packet_of(&output);
    let note = text.split("## 7. Scope Boundary Note").nth(1).unwrap();
    assert!(note.contains("[unverified]"));
    assert!(note.contains("\"Mid-session asks\""));
}

#[test]
fn the_ledger_names_each_cuts_packet_and_manifest() {
    let repos = Repos::new();
    let output = repos.build("schema-and-rules", "site", &["site"], &["--slug", "demo"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let ledger = fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap();
    assert_eq!(ledger.lines().count(), 1);
    let line: Value = serde_json::from_str(ledger.lines().next().unwrap()).unwrap();
    assert_eq!(
        line,
        json!({"packet": labeled(&output, "packet:"),
               "manifest": labeled(&output, "manifest:"),
               "path": labeled(&output, "path:")})
    );
    assert_eq!(manifest_of(&output)["packet"], line["packet"]);
}
#[test]
fn the_boundary_note_withholds_names() {
    let repos = Repos::new();
    let output = repos.build(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--rename", READ_BY_MANY],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = packet_of(&output);
    let note = text.split("## 7. Scope Boundary Note").nth(1).unwrap();
    for private in ["infra", "workings", "deploy.nix"] {
        assert!(!note.contains(private), "{private}");
    }
}

#[test]
fn every_refusal_writes_nothing() {
    let (repos, _config) = gate_fixture();
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    let plan_of = |dest: &str, items: &[(&str, &str)]| {
        let items: Vec<Value> = items
            .iter()
            .map(|(repo, path)| {
                json!({"repo": repo, "path": path, "slice": "domain-concept",
                       "rank": 2, "reason": "Why."})
            })
            .collect();
        json!({"schema": 1, "dest": dest, "items": items})
    };
    assert_eq!(scan["dest"], "site");

    // The rows of the gate that need a plan, run through `assemble`.
    let rows = [
        ("a private repository", "infra", "ops.md"),
        ("an unlisted repository", "unlisted", "a.md"),
        (
            "an app-reachable one not authorized",
            "workings",
            "research/r.md",
        ),
        ("an untracked file", "site", "scratch.md"),
        ("an ignored file", "site", ".beads/state.json"),
        ("a symbolic link", "site", "outside-link.md"),
        ("a never_include path", "site", "vault/v.md"),
        ("an .env file", "site", ".env"),
        ("a .key file", "site", "keys/id.key"),
        ("a token file", "site", "state/antigravity-oauth-token"),
        (
            "a glob that names no tracked file",
            "site",
            "docs/nothing-*.md",
        ),
    ];
    for (label, repo, path) in rows {
        let output = repos.assemble(&repos.out(), &plan_of("site", &[(repo, path)]), "site", &[]);
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
        repos.assert_nothing_written(label);
    }
    let output = repos.assemble(&repos.out(), &plan_of("infra", &[]), "site", &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    repos.assert_nothing_written("a plan for another destination");

    // (d) An app-reachable repository's files outside its allow-list and
    // boundary, on a private destination that authorizes it.
    repos.scanned(
        "formulation",
        "infra",
        &["site"],
        &["--allow-private", "workings"],
    );
    for (label, path) in [
        ("the repository's rules", "AGENTS.md"),
        (
            "a published working's entry",
            "workings/published-one/entry/function.md",
        ),
        (
            "a working's crafting notes",
            "workings/draft-one/crafting-notes.md",
        ),
    ] {
        let output = repos.assemble(
            &repos.out(),
            &plan_of("infra", &[("workings", path)]),
            "infra",
            &["--allow-private", "workings"],
        );
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
        repos.assert_nothing_written(label);
    }

    // A never-included directory that the working tree has turned into a link
    // refuses the cut, which would read the committed files under it.
    let vault = repos.site.join("vault");
    fs::rename(&vault, repos.site.join("vault-moved")).unwrap();
    symlink("vault-moved", &vault).unwrap();
    for (label, output) in [
        (
            "a never_include path behind a link, by scan",
            repos.scan("formulation", "site", &["site"], &[]),
        ),
        (
            "a never_include path behind a link, by build",
            repos.build("formulation", "site", &["site"], &[]),
        ),
    ] {
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
        assert!(stderr(&output).contains("never_include entry 1 "));
        repos.assert_nothing_written(label);
    }
    fs::remove_file(&vault).unwrap();
    fs::rename(repos.site.join("vault-moved"), &vault).unwrap();

    // (e) What is never read: the liaison's notebook and store.
    repos.scanned("formulation", "site", &["site", "home", "cityrepo"], &[]);
    let notebook = repos.site.join("notebook");
    for (label, notebook, repo, path) in [
        (
            "the notebook by its variable",
            Some(notebook.as_path()),
            "site",
            "notebook/n.md",
        ),
        (
            "the notebook by its default",
            None,
            "home",
            ".local/state/weforge-method/city/liaison-notebook/n.md",
        ),
        (
            "the liaison's store",
            None,
            "cityrepo",
            ".gc/weforge-liaison/x.md",
        ),
    ] {
        let output = repos.assemble_with(
            &repos.out(),
            &plan_of("site", &[(repo, path)]),
            "site",
            &[],
            notebook,
        );
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
        repos.assert_nothing_written(label);
    }

    // (f) A store ID in the standing decisions, which `assemble` reads from a
    // file beside the scan.
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    let standing = repos
        .out()
        .with_file_name(scan["decisions"].as_str().unwrap());
    let mut text = fs::read_to_string(&standing).unwrap();
    text += "\nA decision from hq-12ab remains.\n";
    fs::write(&standing, text).unwrap();
    let output = repos.assemble(&repos.out(), &plan_of("site", &[]), "site", &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("a store ID remains"),
        "{}",
        stderr(&output)
    );
    assert!(!stderr(&output).contains("hq-12ab"), "{}", stderr(&output));
    repos.assert_nothing_written("a store ID in the standing decisions");

    // The rows that refuse before a plan exists, through `scan`, `deps` and
    // `build`.
    let runs: Vec<(&str, Output)> = vec![
        (
            "allow-private with a public destination",
            repos.scan(
                "formulation",
                "site",
                &["site"],
                &["--allow-private", "workings"],
            ),
        ),
        (
            "allow-private with an unconfigured destination",
            repos.scan(
                "formulation",
                "not-configured",
                &["site"],
                &["--allow-private", "workings"],
            ),
        ),
        (
            "a private repository as a target",
            repos.scan("formulation", "site", &["infra"], &[]),
        ),
        (
            "an unlisted repository as a target",
            repos.scan("formulation", "site", &["unlisted"], &[]),
        ),
        (
            "allow-private of a repository that is not app-reachable",
            repos.scan(
                "formulation",
                "infra",
                &["site"],
                &["--allow-private", "infra"],
            ),
        ),
        (
            "allow-private of a built cut",
            repos.build(
                "formulation",
                "site",
                &["site"],
                &["--allow-private", "workings"],
            ),
        ),
        (
            "deps with allow-private and no destination",
            repos.deps(&["site"], &["--allow-private", "workings"], &[READ_BY_MANY]),
        ),
    ];
    for (label, output) in runs {
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
        repos.assert_nothing_written(label);
    }

    // A configured repository inside a never-included place, through `scan`
    // and `build`.
    reconfigure(
        &repos,
        "",
        &format!(
            "[privacy]\nnever_include = [\"{}\"]\n",
            repos.commons.display()
        ),
    );
    for (label, output) in [
        (
            "a repository under never_include, by scan",
            repos.scan("formulation", "site", &["site"], &[]),
        ),
        (
            "a repository under never_include, by build",
            repos.build("formulation", "site", &["site"], &[]),
        ),
    ] {
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
        assert!(stderr(&output).contains("never-included place"));
        repos.assert_nothing_written(label);
    }
}

#[test]
fn build_reads_a_question_from_standard_input_once() {
    let repos = Repos::new();
    let brief = "Does the packet carry this very brief, read from standard input?\n";
    let mut child = repos
        .command()
        .env("WEFORGE_NOW", CUT_AT)
        .args(["build", "--no-model", "--kind", "schema-and-rules"])
        .args(["--dest", "site", "--repo", "site", "--question", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(brief.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    let text = packet_of(&output);
    let section = text
        .split("## 2. Question and Operator Decisions")
        .nth(1)
        .unwrap()
        .split("## 3.")
        .next()
        .unwrap();
    assert!(
        section.contains(&format!("=== QUESTION ===\n{brief}=== END QUESTION ===")),
        "{section}"
    );
    // The staged copy of the brief is gone with the rest of the cut's files.
    let temporary = repos.city.join(".gc/tmp/weforge-packet");
    assert_eq!(
        fs::read_dir(&temporary).map_or(0, |entries| entries.count()),
        0
    );
}

/// The reply of the planning run the Decisions' command was verified by, as
/// the `claude` stand-in prints it.
fn claude_reply() -> PathBuf {
    root().join("tests/fixtures/packet/claude-reply.json")
}

impl Repos {
    /// `build` of `kind` landing in `dest`, over `targets`, with the selector
    /// on, and `extra` arguments.
    fn selected_command(
        &self,
        kind: &str,
        dest: &str,
        targets: &[&str],
        extra: &[&str],
    ) -> Command {
        let mut command = self.command();
        command.args(["build", "--kind", kind, "--dest", dest]);
        for target in targets {
            command.args(["--repo", target]);
        }
        command
            .env("WEFORGE_NOW", CUT_AT)
            .arg("--question")
            .arg(&self.question)
            .args(extra);
        command
    }

    fn build_selected(&self, kind: &str, dest: &str, targets: &[&str], extra: &[&str]) -> Output {
        self.selected_command(kind, dest, targets, extra)
            .output()
            .unwrap()
    }

    /// Make `claude` a stand-in that records its arguments (one per line, to
    /// `claude.args`), its working directory, the `CLAUDE_CODE_*` keys of its
    /// environment and its standard input, lists every file under its working
    /// directory (to `claude.files`), and prints the fixture reply.
    fn claude_prints_the_fixture_reply(&self) {
        self.claude_runs(&format!("cat '{}'\n", claude_reply().display()));
    }

    /// `claude` as a stand-in that logs as above and then runs `ending`.
    fn claude_runs(&self, ending: &str) {
        let log = self.harness.root.path().join("claude");
        let script = format!(
            "printf '%s\\n' \"$@\" > '{log}.args'\n\
             pwd > '{log}.cwd'\n\
             env | sed -n 's/^\\(CLAUDE_CODE_[A-Z_]*\\)=.*/\\1/p' | sort > '{log}.env'\n\
             cat > '{log}.stdin'\n\
             find . -type f -o -type l | sort > '{log}.files'\n\
             rm -rf '{log}.tree'\n\
             cp -R . '{log}.tree'\n\
             {ending}",
            log = log.display()
        );
        stand_in(&self.harness.bin.join("claude"), &script);
    }

    /// What the `claude` stand-in recorded under `suffix`.
    fn claude_log(&self, suffix: &str) -> String {
        fs::read_to_string(self.harness.root.path().join(format!("claude.{suffix}")))
            .unwrap_or_else(|error| panic!("claude.{suffix}: {error}"))
    }
}

#[test]
fn the_selector_runs_read_confined_in_the_staged_workspace() {
    let repos = Repos::new();
    repos.claude_prints_the_fixture_reply();

    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    // The arguments are the Decisions' list with the table's model, and the
    // prompt last; no directory is added to what the harness may read.
    let arguments: Vec<String> = repos
        .claude_log("args")
        .lines()
        .map(str::to_owned)
        .collect();
    let (prompt, flags) = arguments
        .split_last()
        .expect("the harness was given arguments");
    assert_eq!(
        flags,
        [
            "--print",
            "--restricted",
            "--strict-mcp-config",
            "--permission-mode",
            "plan",
            "--tools",
            "Read,Glob,Grep",
            "--no-session-persistence",
            "--output-format",
            "json",
            "--model",
            "model-mid",
            "--effort",
            "medium",
        ]
    );
    assert!(!arguments.iter().any(|argument| argument == "--add-dir"));
    assert!(prompt.contains("_packet/README.md"), "{prompt}");
    assert!(prompt.contains("_packet/selection-rules.md"), "{prompt}");

    // It runs in a directory of the cut's own under the city's temporary one,
    // with nothing on its standard input and both policy variables set.
    let cwd = repos.claude_log("cwd");
    let staging = repos.city.join(".gc/tmp/weforge-packet");
    assert!(
        Path::new(cwd.trim()).starts_with(staging.canonicalize().unwrap()),
        "{cwd}"
    );
    assert_eq!(repos.claude_log("stdin"), "");
    let keys = repos.claude_log("env");
    for key in [
        "CLAUDE_CODE_DISABLE_FAST_MODE",
        "CLAUDE_CODE_DISABLE_ADVISOR_TOOL",
    ] {
        assert!(keys.contains(key), "{key} was not set: {keys}");
    }

    // The workspace is gone once the cut ends.
    assert!(!Path::new(cwd.trim()).exists(), "{cwd} was left");
    assert_eq!(
        fs::read_dir(&staging).map_or(0, |entries| entries.count()),
        0,
        "the cut's staging was left"
    );
}

/// The harness's reply for `selection`, as the stand-in prints it: the models
/// that ran are the keys of `modelUsage`.
fn canned(selection: &Value, ran: &[&str]) -> String {
    let usage: serde_json::Map<String, Value> = ran
        .iter()
        .map(|model| {
            (
                model.to_string(),
                json!({"inputTokens": 4, "outputTokens": 1}),
            )
        })
        .collect();
    json!({
        "type": "result", "subtype": "success", "is_error": false,
        "result": format!("The selection:\n\n```json\n{selection}\n```"),
        "modelUsage": usage,
    })
    .to_string()
}

/// A selection for `site` over `items`, each `(repo, path, slice)` at rank 1.
fn selecting(items: &[(&str, &str, &str)]) -> Value {
    json!({
        "schema": 1, "dest": "site", "extra_dep_patterns": [],
        "items": items.iter().map(|(repo, path, slice)| json!({
            "repo": repo, "path": path, "slice": slice, "rank": 1,
            "reason": "The question needs it.",
        })).collect::<Vec<_>>(),
    })
}

impl Repos {
    /// `claude` as a stand-in that logs as `claude_runs` does and prints `reply`.
    fn claude_prints(&self, reply: &str) {
        let file = self.harness.root.path().join("claude.reply");
        fs::write(&file, reply).unwrap();
        self.claude_runs(&format!("cat '{}'\n", file.display()));
    }

    /// The tree the `claude` stand-in saw as its working directory.
    fn staged(&self) -> Vec<(String, bool)> {
        fn walk(dir: &Path, base: &Path, found: &mut Vec<(String, bool)>) {
            for entry in fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                let name = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned();
                let kind = fs::symlink_metadata(&path).unwrap().file_type();
                if kind.is_dir() {
                    walk(&path, base, found);
                } else {
                    found.push((name, kind.is_file()));
                }
            }
        }
        let root = self.harness.root.path().join("claude.tree");
        let mut found = Vec::new();
        walk(&root, &root, &mut found);
        found.sort();
        found
    }

    /// The tracked files of `repo` that are not links.
    fn tracked(&self, repo: &Path) -> BTreeSet<String> {
        git(repo, &["ls-files", "-s"])
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .filter(|(meta, _)| !meta.starts_with("120000"))
            .map(|(_, path)| path.to_string())
            .collect()
    }
}

#[test]
fn the_workspace_holds_authorized_tracked_files_alone() {
    let repos = Repos::new();
    // A tracked file with a change not committed: the workspace holds the
    // committed bytes. `scratch.md` and `.beads/` are untracked, and
    // `outside-link.md` is a tracked link.
    fs::write(repos.site.join("docs/site.md"), "A dirty line.\n").unwrap();
    repos.claude_prints_the_fixture_reply();

    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let staged = repos.staged();
    assert!(
        staged.iter().all(|(_, regular)| *regular),
        "a link was staged: {staged:?}"
    );
    let paths: BTreeSet<String> = staged.into_iter().map(|(path, _)| path).collect();
    // What the stand-in listed is what it held.
    let listed: BTreeSet<String> = repos
        .claude_log("files")
        .lines()
        .map(|line| line.trim_start_matches("./").to_string())
        .collect();
    assert_eq!(listed, paths);

    // `_packet/` holds the program's inputs, and every other file is one of
    // `site`'s and `commons`'s tracked files at its pinned commit.
    let inputs: BTreeSet<String> = [
        "README.md",
        "question.md",
        "scan.json",
        "selection-rules.md",
    ]
    .iter()
    .map(|name| format!("_packet/{name}"))
    .collect();
    let mut expected = inputs;
    for (name, repo) in [("site", &repos.site), ("commons", &repos.commons)] {
        for path in repos.tracked(repo) {
            let staged = fs::read(
                repos
                    .harness
                    .root
                    .path()
                    .join("claude.tree")
                    .join(name)
                    .join(&path),
            )
            .unwrap();
            let committed = Command::new("git")
                .arg("-C")
                .arg(repo)
                .args(["show", &format!("HEAD:{path}")])
                .output()
                .unwrap()
                .stdout;
            assert_eq!(staged, committed, "{name}:{path}");
            expected.insert(format!("{name}/{path}"));
        }
    }
    assert_eq!(paths, expected);
    for absent in [
        "site/scratch.md",
        "site/.beads/state.json",
        "site/outside-link.md",
    ] {
        assert!(!paths.contains(absent), "{absent}");
    }
    assert!(
        paths.iter().all(|path| !path.starts_with("infra/")
            && !path.starts_with("pkgs/")
            && !path.starts_with("workings/")),
        "{paths:?}"
    );

    // On a private-destination cut, the app-reachable repository gives the
    // files its allow-list and its boundary keep, and nothing else.
    repos.claude_prints(&canned(
        &json!({"schema": 1, "dest": "infra", "items": []}),
        &["model-mid"],
    ));
    let output = repos.build_selected(
        "design-change",
        "infra",
        &["site"],
        &[
            "--allow-private",
            "workings",
            "--active-working",
            "draft-one",
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let held: BTreeSet<String> = repos
        .staged()
        .into_iter()
        .map(|(path, _)| path)
        .filter_map(|path| path.strip_prefix("workings/").map(str::to_string))
        .collect();
    assert_eq!(
        held,
        strings(&[
            "research/r.md",
            "workings/draft-one/working.toml",
            "workings/draft-one/entry/function.md",
            "workings/draft-one/intent.md",
            "workings/draft-one/placement-notes.md",
            "workings/published-one/working.toml",
            "workings/fresh-one/intent.md",
        ])
    );
}

/// A policy table. `research` is tied to `tie` when it is given.
fn policy_table(tie: Option<&str>) -> String {
    let tie = tie.map_or(String::new(), |provider| {
        format!("provider = \"{provider}\"\n")
    });
    format!(
        r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "none"
[providers.codex]
reader = "none"

[classes.premium]
claude = {{ id = "claude-premium", name = "Premium", effort = "high" }}
codex = {{ id = "codex-premium", name = "CodexPremium", effort = "high" }}
[classes.heavyweight]
claude = {{ id = "claude-heavy", name = "Heavy", effort = "high" }}
codex = {{ id = "codex-heavy", name = "CodexHeavy", effort = "high" }}
[classes.middleweight]
claude = {{ id = "claude-mid", name = "Mid", effort = "medium" }}
codex = {{ id = "codex-mid", name = "CodexMid", effort = "low" }}
[classes.lightweight]
claude = {{ id = "claude-light", name = "Light", effort = "low" }}
codex = {{ id = "codex-light", name = "CodexLight", effort = "low" }}

[policy]
speed = "standard"
second = "none"

[kinds.research]
tier = "middleweight"
why = "Reading and reporting."
{tie}"#
    )
}

impl Repos {
    /// Write `text` as the city's `capacity.toml`.
    fn capacity(&self, text: &str) {
        fs::write(self.city.join("capacity.toml"), text).unwrap();
    }

    /// Set the city's own provider.
    fn city_provider(&self, provider: &str) {
        let path = self.city.join("city.toml");
        let text = fs::read_to_string(&path).unwrap();
        fs::write(
            &path,
            text.replace(
                "provider = \"claude\"",
                &format!("provider = \"{provider}\""),
            ),
        )
        .unwrap();
    }

    /// Answer the stores again, as the city's provider `provider` with `table`
    /// as its `capacity.toml`: each cut uses up the answers of the last.
    fn restart(&self, provider: &str, table: &str) {
        self.write_stores();
        self.city_provider(provider);
        self.capacity(table);
    }

    /// The arguments the `claude` stand-in was run with.
    fn claude_args(&self) -> Vec<String> {
        self.claude_log("args").lines().map(str::to_owned).collect()
    }

    /// A cut with the selector on and the fixture's selection printed.
    fn selected_cut(&self) -> Output {
        self.claude_prints_the_fixture_reply();
        self.build_selected("schema-and-rules", "site", &["site"], &[])
    }
}

#[test]
fn the_model_comes_from_capacity_toml_alone() {
    let repos = Repos::new();
    let model_of = |repos: &Repos| {
        let arguments = repos.claude_args();
        let at = arguments.iter().position(|a| a == "--model").unwrap();
        arguments[at + 1].clone()
    };

    // The model and effort the `research` kind resolves to, and both settings
    // in the harness's environment. A move waiting in `moves.jsonl` is neither
    // applied nor consumed.
    repos.restart("claude", &policy_table(None));
    let moves = repos.city.join("state/moves.jsonl");
    fs::create_dir_all(moves.parent().unwrap()).unwrap();
    let pending = format!(
        "{}\n",
        json!({"event": "made", "id": 1, "at": CUT_AT, "kind": "research",
               "direction": "up", "reason": "a test", "provider": "claude"})
    );
    fs::write(&moves, &pending).unwrap();
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(model_of(&repos), "claude-mid");
    let arguments = repos.claude_args();
    let at = arguments.iter().position(|a| a == "--effort").unwrap();
    assert_eq!(arguments[at + 1], "medium");
    let keys = repos.claude_log("env");
    for key in [
        "CLAUDE_CODE_DISABLE_FAST_MODE",
        "CLAUDE_CODE_DISABLE_ADVISOR_TOOL",
    ] {
        assert!(keys.contains(key), "{key} is not set: {keys}");
    }
    assert_eq!(fs::read_to_string(&moves).unwrap(), pending);

    // A kind tied to a provider other than the city's takes the tie when
    // `--provider` is not given; without a tie the city's provider decides.
    repos.restart("codex", &policy_table(Some("claude")));
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(model_of(&repos), "claude-mid");
    repos.restart("codex", &policy_table(None));
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("codex has no read confinement"),
        "{}",
        stderr(&output)
    );

    // `--provider codex` is refused.
    repos.restart("claude", &policy_table(Some("claude")));
    repos.claude_prints_the_fixture_reply();
    let output = repos.build_selected(
        "schema-and-rules",
        "site",
        &["site"],
        &["--provider", "codex"],
    );
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("codex has no read confinement"));

    // A provider with no middleweight model fails the cut.
    repos.restart(
        "claude",
        &CAPACITY_TABLE.replace(
            "claude = { id = \"model-mid\", name = \"Mid\", effort = \"medium\" }\n",
            "",
        ),
    );
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("has no model on claude"),
        "{}",
        stderr(&output)
    );

    // A table that cannot be read is a configuration error.
    repos.restart("claude", CAPACITY_TABLE);
    fs::remove_file(repos.city.join("capacity.toml")).unwrap();
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn the_reply_parses_canned_and_recorded() {
    use weforge_method::packet::selector::parse_reply;

    // The recorded reply, reduced to the fields the parser reads.
    let recorded = fs::read_to_string(claude_reply()).unwrap();
    let (selection, ran) = parse_reply(&recorded).unwrap();
    assert_eq!(selection.dest, "site");
    assert_eq!(selection.items.len(), 1);
    assert_eq!(selection.items[0].path, "site/glossary.toml");
    assert_eq!(ran, ["model-mid"]);

    // The replies the other tests give the stand-in are of the same shape.
    for (items, models) in [
        (selecting(&[]), vec!["model-mid"]),
        (
            selecting(&[("site", "docs/site.md", "domain-concept")]),
            vec!["model-other"],
        ),
        (
            selecting(&[
                ("site", "docs/*.md", "rules"),
                ("commons", "AGENTS.md", "rules"),
            ]),
            vec!["model-mid", "model-other"],
        ),
    ] {
        let (parsed, ran) = parse_reply(&canned(&items, &models)).unwrap();
        assert_eq!(
            parsed,
            Selection::parse(items.to_string().as_bytes()).unwrap()
        );
        assert_eq!(ran, models);
    }
}

#[test]
fn direct_hits_survive_the_selection() {
    let repos = Repos::new();
    // A kind that reads the reading list and the dependency search, so the scan
    // holds a rule, an enforcer, a dependency hit and a reading-list document.
    let path = repos.city.join("packets.toml");
    let text = fs::read_to_string(&path).unwrap();
    let marker = "formulation = [\"docs/site.md\"]";
    assert!(text.contains(marker), "{text}");
    fs::write(
        &path,
        text.replace(
            marker,
            &format!("{marker}\nrename-or-cutover = [\"docs/site.md\"]"),
        ),
    )
    .unwrap();
    let rename = ["--rename", READ_BY_MANY];
    let scan = repos.scanned("rename-or-cutover", "site", &["site"], &rename);
    let hits: Vec<(String, String, String)> = scan["direct"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| {
            let text = |key: &str| hit[key].as_str().unwrap().to_string();
            (text("repo"), text("path"), text("slice"))
        })
        .collect();
    // The scan has more to keep than the one file the selection names, and it
    // holds all four kinds of direct hit.
    for slice in ["rules", "enforcing-code", "outside-readers", "reading-list"] {
        assert!(
            hits.iter().any(|(_, _, got)| got == slice),
            "no {slice} hit in {hits:?}"
        );
    }
    repos.claude_prints(&canned(
        &selecting(&[("site", "site/glossary.toml", "rules")]),
        &["model-mid"],
    ));

    let output = repos.build_selected("rename-or-cutover", "site", &["site"], &rename);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(&output, "manifest:")).unwrap()).unwrap();
    let files = manifest["files"].as_array().unwrap();
    // Every direct hit of every repository is in the manifest, once, under
    // whichever of its slices.
    for (repo, path, _) in &hits {
        let file = files
            .iter()
            .find(|file| file["repo"] == repo.as_str() && file["path"] == path.as_str())
            .unwrap_or_else(|| panic!("{repo}:{path} was lost to the selection"));
        // What the selector named is its own; every other hit was restored.
        let named = repo == "site" && path == "site/glossary.toml";
        assert_eq!(file["restored"], !named, "{repo}:{path}");
    }
}

#[test]
fn the_model_is_read_back() {
    let repos = Repos::new();
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        labeled(&output, "selector:"),
        "model-mid (verified: model-mid, via claude)"
    );
    assert_eq!(labeled(&output, "warnings:"), "none");
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(&output, "manifest:")).unwrap()).unwrap();
    assert_eq!(
        manifest["selector"],
        json!({"provider": "claude", "requested": "model-mid",
               "actual": ["model-mid"], "verified": true})
    );

    // The table asks for the long window with `[1m]`, and the harness's
    // record names the model that ran without it: the model asked for.
    let table = fs::read_to_string(repos.city.join("capacity.toml")).unwrap();
    repos.capacity(&table.replace("\"model-mid\"", "\"model-mid[1m]\""));
    repos.claude_prints(&canned(
        &selecting(&[("site", "site/glossary.toml", "rules")]),
        &["model-mid"],
    ));
    let output = repos.build_selected("schema-and-rules", "site", &["site"], &["--strict-model"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        labeled(&output, "selector:"),
        "model-mid[1m] (verified: model-mid, via claude)"
    );
    // Another model beside it, or none named, is not the model asked for.
    for ran in [&["model-mid", "model-other"][..], &[]] {
        repos.claude_prints(&canned(
            &selecting(&[("site", "site/glossary.toml", "rules")]),
            ran,
        ));
        let output =
            repos.build_selected("schema-and-rules", "site", &["site"], &["--strict-model"]);
        assert_eq!(
            output.status.code(),
            Some(1),
            "{ran:?}: {}",
            stderr(&output)
        );
    }
    repos.capacity(&table);

    // Another model ran: the summary warns and the manifest says so.
    let wrong = canned(
        &selecting(&[("site", "site/glossary.toml", "rules")]),
        &["model-other"],
    );
    repos.claude_prints(&wrong);
    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        labeled(&output, "selector:"),
        "model-mid (unverified: model-other, via claude)"
    );
    let warnings = labeled(&output, "warnings:");
    assert!(
        warnings.contains("model-mid was requested and model-other ran"),
        "{warnings}"
    );
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(&output, "manifest:")).unwrap()).unwrap();
    assert_eq!(manifest["selector"]["verified"], false);
    assert_eq!(manifest["selector"]["actual"], json!(["model-other"]));

    // `--strict-model` fails the cut, and nothing is written for it.
    let before = fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap();
    let output = repos.build_selected("schema-and-rules", "site", &["site"], &["--strict-model"]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("--strict-model"));
    assert_eq!(
        fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap(),
        before
    );
    assert_eq!(
        fs::read_dir(repos.city.join(".gc/tmp/weforge-packet"))
            .unwrap()
            .count(),
        0
    );
}

#[test]
fn selector_failures_fail_the_cut() {
    let repos = Repos::new();
    reconfigure(&repos, "selector_timeout_seconds = 1", "");
    let fails = |repos: &Repos, label: &str, code: i32, why: &str, output: Output| {
        assert_eq!(
            output.status.code(),
            Some(code),
            "{label}: {}",
            stderr(&output)
        );
        assert!(
            stderr(&output).contains(why),
            "{label}: {}",
            stderr(&output)
        );
        // A failure of the selector says how to cut without it.
        if code == 1 {
            assert!(
                stderr(&output).contains("--no-model"),
                "{label}: {}",
                stderr(&output)
            );
        }
        // Where the harness answered, the answer is kept; nothing else is made.
        let kept = repos.ledger().join("refused-replies");
        if kept.exists() {
            assert_eq!(fs::read_dir(&kept).unwrap().count(), 1, "{label}");
            assert!(stderr(&output).contains("refused-replies"), "{label}");
            for made in ["packets.jsonl", "manifests", "packets"] {
                assert!(!repos.ledger().join(made).exists(), "{label}: {made}");
            }
            fs::remove_dir_all(repos.ledger()).unwrap();
        }
        repos.assert_nothing_written(label);
    };

    // No `claude` on `PATH`: only `git`, `bd` and `gc` are.
    repos.restart("claude", CAPACITY_TABLE);
    let only = repos.harness.root.path().join("only");
    fs::create_dir(&only).unwrap();
    for tool in ["bd", "gc"] {
        symlink(env!("CARGO_BIN_EXE_weforge-test-double"), only.join(tool)).unwrap();
    }
    let git_path = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|path| path.is_file())
        .expect("git on PATH");
    symlink(git_path, only.join("git")).unwrap();
    let output = repos
        .selected_command("formulation", "site", &["site"], &[])
        .env("PATH", &only)
        .output()
        .unwrap();
    fails(&repos, "no claude", 1, "the selector did not run", output);

    let selected = |items: &[(&str, &str, &str)]| canned(&selecting(items), &["model-mid"]);
    let cases: Vec<(&str, i32, &str, Reply)> = vec![
        (
            "a harness that sleeps past the timeout",
            1,
            "timed out after 1s",
            Reply::Script("sleep 30\n"),
        ),
        (
            "a harness that exits 1",
            1,
            "it exited 1",
            Reply::Script("exit 1\n"),
        ),
        (
            "a harness that prints nothing",
            1,
            "it is not JSON",
            Reply::Script("true\n"),
        ),
        (
            "an error reply",
            1,
            "the harness reported an error",
            Reply::Text(r#"{"type": "result", "is_error": true, "result": "overloaded"}"#.into()),
        ),
        (
            "a result with no JSON",
            1,
            "selection.json is not valid",
            Reply::Text(
                r#"{"is_error": false, "result": "I could not decide.", "modelUsage": {}}"#.into(),
            ),
        ),
        (
            "an unknown slice",
            1,
            "selection.json is not valid",
            Reply::Text(selected(&[("site", "docs/site.md", "elsewhere")])),
        ),
        (
            "a path outside its repository",
            3,
            "names no tracked file",
            Reply::Text(selected(&[("site", "../infra/deploy.nix", "rules")])),
        ),
    ];
    for (label, code, why, reply) in cases {
        repos.restart("claude", CAPACITY_TABLE);
        match reply {
            Reply::Script(script) => repos.claude_runs(script),
            Reply::Text(text) => repos.claude_prints(&text),
        }
        let started = std::time::Instant::now();
        let output = repos.build_selected("formulation", "site", &["site"], &[]);
        assert!(started.elapsed().as_secs() < 20, "{label} was not bounded");
        fails(&repos, label, code, why, output);
    }
}

/// What a `claude` stand-in does in a failure case.
enum Reply {
    Script(&'static str),
    Text(String),
}

#[test]
fn extra_patterns_are_searched_mechanically() {
    let repos = Repos::new();
    let mut selection = selecting(&[("site", "site/glossary.toml", "rules")]);
    selection["extra_dep_patterns"] = json!([READ_BY_MANY]);
    repos.claude_prints(&canned(&selection, &["model-mid"]));

    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(&output, "manifest:")).unwrap()).unwrap();
    // `pkgs` is no target, and its reader is carried as a restored direct item.
    let files = manifest["files"].as_array().unwrap();
    let reader = files
        .iter()
        .find(|file| file["repo"] == "pkgs" && file["path"] == "module.nix")
        .expect("the reader in pkgs");
    assert_eq!(reader["slice"], "outside-readers");
    assert_eq!(reader["restored"], true);
    assert_eq!(reader["rank"], 1);
    assert!(manifest["repos"]["pkgs"]["commit"].is_string());
    assert!(
        files
            .iter()
            .any(|file| file["repo"] == "site" && file["path"] == "tools/take.sh")
    );
    // `infra` holds a reader too, and is not searched.
    let packet = packet_of(&output);
    assert!(!packet.contains("deploy.nix"));

    // A name nobody reads adds nothing.
    repos.restart("claude", CAPACITY_TABLE);
    selection["extra_dep_patterns"] = json!(["a_name_nobody_reads"]);
    repos.claude_prints(&canned(&selection, &["model-mid"]));
    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(&output, "manifest:")).unwrap()).unwrap();
    assert!(manifest["repos"].get("pkgs").is_none());
}

/// The estimate the program holds a packet to: a token for every four bytes of
/// ASCII and one for every other character.
fn estimated(packet: &str) -> u64 {
    let ascii = packet.bytes().filter(u8::is_ascii).count() as u64;
    ascii.div_ceil(4) + packet.chars().filter(|c| !c.is_ascii()).count() as u64
}

/// The `(repo, path)` pairs under `key` of the manifest.
fn named_under(manifest: &Value, key: &str) -> Vec<(String, String)> {
    manifest[key]
        .as_array()
        .unwrap_or_else(|| panic!("no {key} in {manifest}"))
        .iter()
        .map(|file| {
            (
                file["repo"].as_str().unwrap().to_string(),
                file["path"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn site_file(path: &str) -> (String, String) {
    ("site".to_string(), path.to_string())
}

/// A plan that lands in `site` and takes `items` as domain concepts, each with
/// its rank.
fn ranked(items: &[(&str, u8)]) -> Value {
    let items: Vec<Value> = items
        .iter()
        .map(|(path, rank)| {
            json!({"repo": "site", "path": path, "slice": "domain-concept",
                   "rank": rank, "reason": "Named."})
        })
        .collect();
    json!({"schema": 1, "dest": "site", "items": items})
}

#[test]
fn a_cut_past_200_000_tokens_is_held_to_it_and_says_what_it_left_out() {
    let repos = Repos::new();
    put(&repos.site, "site/big.md", &"word ".repeat(180_000));
    commit_all(&repos.site, "Add a large file");
    repos.question("What does `site/big.md` decide?\n");

    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = packet_of(&output);
    assert!(estimated(&text) <= 200_000, "{}", estimated(&text));

    let manifest = manifest_of(&output);
    let big = site_file("site/big.md");
    assert!(!named_under(&manifest, "files").contains(&big));
    let left = manifest["left_out"].as_array().unwrap();
    assert_eq!(named_under(&manifest, "left_out"), [big]);
    assert_eq!(left[0]["est_tokens"], 225_000);
    assert_eq!(left[0]["slice"], "changed-target");

    // The designer is told, and so is who cut it.
    assert!(text.contains("### Left out"), "{text}");
    assert!(
        text.contains("- site:site/big.md [changed-target]"),
        "{text}"
    );
    assert!(!text.contains("=== FILE: site:site/big.md"));
    // What did fit is carried: the small files after the large one too.
    assert!(named_under(&manifest, "files").contains(&site_file("AGENTS.md")));
    let warnings = labeled(&output, "warnings:");
    for words in ["200000 tokens", "1 file(s) of est. 225000"] {
        assert!(warnings.contains(words), "{words}: {warnings}");
    }
}

#[test]
fn the_size_takes_the_direct_hits_first_and_then_the_plans_order() {
    let repos = Repos::new();
    // About 60,000 tokens each: three fit, four do not.
    for name in ["a", "b", "c", "d"] {
        put(
            &repos.site,
            &format!("big/{name}.md"),
            &"word ".repeat(48_000),
        );
    }
    commit_all(&repos.site, "Add four files");
    repos.question("What does `big/b.md` decide?\n");
    let scan = repos.scanned("schema-and-rules", "site", &["site"], &[]);
    repos.write_stores();
    // The direct hit first, whatever its rank; then rank 2, then the plan's
    // first at rank 3.
    let mut plan = ranked(&[
        ("big/d.md", 3),
        ("big/a.md", 2),
        ("big/c.md", 3),
        ("big/b.md", 3),
    ]);
    plan["items"][3]["slice"] = "changed-target".into();

    let cut = repos.assemble(&repos.out(), &plan, "site", &[]);
    assert_eq!(cut.status.code(), Some(0), "{}", stderr(&cut));
    let manifest = manifest_of(&cut);
    assert_eq!(named_under(&manifest, "left_out"), [site_file("big/c.md")]);
    let files = named_under(&manifest, "files");
    let hits = scan["direct"].as_array().unwrap();
    assert!(!hits.is_empty());
    for hit in hits {
        let hit = (
            hit["repo"].as_str().unwrap().to_string(),
            hit["path"].as_str().unwrap().to_string(),
        );
        assert!(files.contains(&hit), "{hit:?}");
    }
    assert!(estimated(&packet_of(&cut)) <= 200_000);
}

#[test]
fn a_file_two_slices_name_is_carried_once_and_never_also_left_out() {
    let repos = Repos::new();
    // About 150,000 tokens: room for it once, and not twice.
    put(&repos.site, "big/a.md", &"word ".repeat(120_000));
    commit_all(&repos.site, "Add a file");
    repos.question("What does `big/a.md` decide?\n");
    repos.scanned("schema-and-rules", "site", &["site"], &[]);
    repos.write_stores();
    // The scan holds the file as a direct hit under another slice.
    let mut plan = ranked(&[("big/a.md", 1)]);
    plan["items"].as_array_mut().unwrap().push(json!(
        {"repo": "site", "path": "big/a.md", "slice": "reading-list", "rank": 1,
         "reason": "Named."}
    ));

    let cut = repos.assemble(&repos.out(), &plan, "site", &[]);
    assert_eq!(cut.status.code(), Some(0), "{}", stderr(&cut));
    let manifest = manifest_of(&cut);
    let carried: Vec<&Value> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|file| file["path"] == "big/a.md")
        .collect();
    assert_eq!(carried.len(), 1, "{manifest}");
    // The copy kept is the one the taking order reaches first: the plan's.
    assert_eq!(carried[0]["slice"], "domain-concept");
    assert_eq!(named_under(&manifest, "left_out"), []);
    let text = packet_of(&cut);
    assert_eq!(text.matches("=== FILE: site:big/a.md").count(), 1);
    assert!(!text.contains("### Left out"));
}

#[test]
fn the_size_counts_a_character_that_is_not_ascii_as_a_token() {
    let repos = Repos::new();
    // 250,000 characters of three bytes: 187,500 tokens by the bytes.
    put(&repos.site, "site/sanskrit.md", &"ॐ".repeat(250_000));
    commit_all(&repos.site, "Add a text");
    repos.question("Read `site/sanskrit.md`.\n");
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest = manifest_of(&output);
    assert_eq!(
        named_under(&manifest, "left_out"),
        [site_file("site/sanskrit.md")]
    );
    assert_eq!(manifest["left_out"][0]["est_tokens"], 250_000);
}

#[test]
fn a_size_that_cannot_be_kept_is_refused() {
    let repos = Repos::new();
    // About 212,500 tokens of question, before any file.
    repos.question(&"word ".repeat(170_000));
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    for words in ["200000", "before any file"] {
        assert!(
            stderr(&output).contains(words),
            "{words}: {}",
            stderr(&output)
        );
    }
    repos.assert_nothing_written("a size under the front matter");
}

#[test]
fn a_pattern_the_matcher_cannot_read_is_named_and_the_rest_of_the_reply_is_used() {
    let repos = Repos::new();
    repos.claude_prints(&canned(
        &selecting(&[
            ("site", "site/wheel/[1-4]-*.toml", "domain-concept"),
            ("site", "site/{unclosed", "domain-concept"),
            ("site", "tools/site/src/other.rs", "domain-concept"),
        ]),
        &["model-mid"],
    ));

    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest = manifest_of(&output);
    assert!(named_under(&manifest, "files").contains(&site_file("tools/site/src/other.rs")));
    let warnings = labeled(&output, "warnings:");
    for pattern in ["site:site/wheel/[1-4]-*.toml", "site:site/{unclosed"] {
        assert!(warnings.contains(pattern), "{pattern}: {warnings}");
    }
}

#[test]
fn a_reply_the_cut_refuses_is_kept_beside_the_ledger() {
    let repos = Repos::new();
    let reply = canned(
        &selecting(&[("site", "docs/nothing.md", "rules")]),
        &["model-mid"],
    );
    repos.claude_prints(&reply);

    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    let kept: Vec<PathBuf> = fs::read_dir(repos.ledger().join("refused-replies"))
        .unwrap_or_else(|error| panic!("no reply was kept ({error}): {}", stderr(&output)))
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(fs::read_to_string(&kept[0]).unwrap(), reply);
    assert_eq!(
        fs::metadata(&kept[0]).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert!(
        stderr(&output).contains(&kept[0].display().to_string()),
        "{}",
        stderr(&output)
    );
    assert!(!repos.ledger().join("packets.jsonl").exists());
}

/// `text` without the files it carries, which are public already.
fn outside_the_files(text: &str) -> String {
    let mut kept = String::new();
    let mut inside = false;
    for line in text.lines() {
        inside |= line.starts_with("=== FILE: ");
        if !inside {
            kept.push_str(line);
            kept.push('\n');
        }
        inside &= !line.starts_with("=== END FILE: ");
    }
    kept
}

#[test]
fn a_public_cut_names_no_private_repository_whoever_brought_the_name() {
    let repos = Repos::new();
    // A public file that reads the private repository's name.
    put(&repos.site, "tools/push.sh", "#!/bin/sh\nexec push infra\n");
    commit_all(&repos.site, "Add a push");
    repos.question("How should the site reach Infra and the infrastructure?\n");
    let mut selection = selecting(&[("site", "site/glossary.toml", "rules")]);
    selection["items"][0]["reason"] = json!("It is what workings reads.");
    selection["items"].as_array_mut().unwrap().push(
        json!({"repo": "site", "path": "infra/[1-3].md", "slice": "domain-concept",
                     "rank": 2, "reason": "Named."}),
    );
    selection["extra_dep_patterns"] = json!(["infra"]);
    selection["notes"] = json!("Read infra and workings as well.");
    repos.claude_prints(&canned(&selection, &["model-mid"]));

    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest = manifest_of(&output);
    assert_eq!(manifest["dest_public"], true);
    // The reader the selector's own pattern found is carried, without the name.
    let reader = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == "tools/push.sh")
        .unwrap_or_else(|| panic!("{manifest}"));
    assert_eq!(reader["reason"], "incoming reader of [private repository]");

    let told = format!(
        "{}{}{}",
        String::from_utf8_lossy(&output.stdout),
        outside_the_files(&packet_of(&output)),
        fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap()
    );
    let mut written = manifest.clone();
    for file in written["files"].as_array_mut().unwrap() {
        file.as_object_mut().unwrap().remove("path");
    }
    for (label, text) in [("told", told), ("manifest", written.to_string())] {
        // The temporary directory's own path is no name of a repository.
        let text = text
            .replace(&repos.harness.root.path().display().to_string(), "")
            .to_lowercase()
            .replace("infrastructure", "");
        for name in ["infra", "workings"] {
            assert!(!text.contains(name), "{label} names {name}: {text}");
        }
    }
    // A longer word that only holds the name is left as it is.
    assert!(packet_of(&output).contains("the infrastructure?"));
}

#[test]
fn a_private_name_in_the_slug_is_refused_and_a_private_cut_keeps_names() {
    let repos = Repos::new();
    let output = repos.build(
        "schema-and-rules",
        "site",
        &["site"],
        &["--slug", "infra-move"],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(!repos.ledger().exists());

    repos.write_stores();
    repos.question("How should the site reach infra?\n");
    let output = repos.build("schema-and-rules", "infra", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(packet_of(&output).contains("reach infra?"));
}

#[test]
fn a_scan_and_its_standing_decisions_name_no_private_repository_on_a_public_cut() {
    let repos = Repos::new();
    put(&repos.site, "tools/push.sh", "#!/bin/sh\nexec push infra\n");
    commit_all(&repos.site, "Add a push");
    // A branch may be named for the private repository too.
    git(&repos.site, &["checkout", "-q", "-b", "move-to-infra"]);
    let scan = repos.scanned(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--rename", "infra"],
    );
    let whys: Vec<&str> = scan["direct"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["why"].as_str().unwrap())
        .collect();
    assert!(
        whys.contains(&"incoming reader of [private repository]"),
        "{whys:?}"
    );
    assert!(!scan.to_string().contains("infra"), "{scan}");

    // A decisions file that names it, as a scan made by hand might give.
    let standing = repos
        .harness
        .root
        .path()
        .join(scan["decisions"].as_str().unwrap());
    let mut text = fs::read_to_string(&standing).unwrap();
    text.push_str("\nMove it to infra.\n");
    fs::write(&standing, text).unwrap();
    repos.write_stores();
    let output = repos.assemble(&repos.out(), &ranked(&[("docs/site.md", 1)]), "site", &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let packet = packet_of(&output);
    assert!(
        packet.contains("Move it to [private repository]."),
        "{packet}"
    );
}

#[test]
fn a_bracket_or_an_open_brace_does_not_get_a_path_past_the_gate() {
    let (repos, config) = gate_fixture();
    let env = gate_env(&repos, None);
    for path in [
        ".env/{unclosed",
        "a/.env/[0-9]*",
        "keys/[a-z]*.pem",
        "vault/[a-z]*",
        "docs/[draft].md",
    ] {
        let asked = plan("site", &[("site", path)]);
        match gate(&repos, &config, &env, "site", &["site"], &[], &asked) {
            Err(error @ PacketError::Refused(_)) => {
                assert_eq!(error.exit_code(), 3, "{path}: {error}");
            }
            other => panic!("{path}: expected a refusal, got {other:?}"),
        }
    }
}

#[test]
fn a_private_name_is_not_hidden_by_a_longer_one_or_made_by_an_id() {
    let repos = Repos::new();
    let base = repos.harness.root.path().display().to_string();
    reconfigure(
        &repos,
        "",
        &format!(
            "[repos.secret-ops]\npath = \"{base}/secret-ops\"\npublic = false\n\
             [repos.infra-config]\npath = \"{base}/infra-config\"\npublic = false\n"
        ),
    );
    // `infra-config` does not end at a word here, `infra` does.
    repos.question("What of infra-configs?\n");
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let packet = packet_of(&output);
    assert!(
        packet.contains("What of [private repository]-configs?"),
        "{packet}"
    );

    // A slug that the packet's id would spell as a private name.
    for slug in ["secret_ops", "secret ops"] {
        repos.write_stores();
        let output = repos.build("schema-and-rules", "site", &["site"], &["--slug", slug]);
        assert_eq!(output.status.code(), Some(3), "{slug}: {}", stderr(&output));
    }
    // A destination nothing classifies counts as public, and names it.
    repos.write_stores();
    let output = repos.scan("schema-and-rules", "my-infra-dest", &["site"], &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
}

#[test]
fn a_scans_history_of_a_repository_outside_the_cut_is_refused() {
    let repos = Repos::new();
    let mut scan = repos.scanned("schema-and-rules", "site", &["site"], &[]);
    scan["history"] = json!([{"repo": "infra", "lines": ["abc1234 Fix the layout"]}]);
    fs::write(repos.out(), scan.to_string()).unwrap();
    repos.write_stores();
    let output = repos.assemble(&repos.out(), &ranked(&[("docs/site.md", 1)]), "site", &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(!repos.ledger().exists());
}
