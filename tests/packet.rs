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
use weforge_method::packet::matrix::{Deps, Kind, Matrix, Method, ReadingLists, Rules};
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

/// The city's `capacity.toml` in today's shape, with the middleweight models
/// the selector's tests name.
const GROUPS_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
groups = {}

[providers.claude]
reader = "none"
[providers.codex]
reader = "none"

[classes.middleweight]
claude = { id = "model-mid", name = "Mid" }
codex = { id = "codex-mid", name = "CodexMid" }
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
            .env("WEFORGE_PACK_DIR", env!("CARGO_MANIFEST_DIR"))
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
fn the_sha256_matches_known_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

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
        vec!["audit", "pkt-1", "--spec", "spec.md"],
        vec!["miss", "list"],
        vec!["stats"],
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
        "{SITE}\n[privacy.app_reachable.site]\npath = \"/unused/site\"\nlocal_dep_scan = true\n"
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
        .args(["stats"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
}

#[test]
fn every_subcommand_is_built() {
    let cut = Cut::new(SITE);
    for args in [&["stats"][..], &["miss", "list"]] {
        let output = cut
            .command()
            .arg("--city")
            .arg(&cut.city)
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(0),
            "{args:?}: {}",
            stderr(&output)
        );
        assert!(!stderr(&output).contains("not built yet"), "{args:?}");
    }
}

#[test]
fn the_command_passes_the_pack_root() {
    let harness = Harness::new();
    stand_in(
        &harness.bin.join("weforge-packet"),
        "printf '%s\\n' \"$WEFORGE_PACK_DIR\"\n",
    );
    let launcher = root().join("commands/packet/run.sh");
    let run = |pack_dir: Option<&str>| {
        let mut command = Command::new("sh");
        command
            .arg(&launcher)
            .current_dir(harness.root.path())
            .env_clear()
            .envs(harness.env());
        if let Some(dir) = pack_dir {
            command.env("WEFORGE_PACK_DIR", dir);
        }
        let output = command.output().unwrap();
        assert!(output.status.success(), "{}", stderr(&output));
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    };

    // Unset, the launcher prints the repository's own root.
    let printed = fs::canonicalize(run(None)).unwrap();
    assert_eq!(printed, fs::canonicalize(root()).unwrap());
    // Set, it keeps the value it was given.
    assert_eq!(run(Some("/given/pack/dir")), "/given/pack/dir");

    let mode = fs::metadata(&launcher).unwrap().permissions().mode();
    assert_eq!(mode & 0o111, 0o111, "run.sh is executable: {mode:o}");
    let text = fs::read_to_string(&launcher).unwrap();
    assert!(text.starts_with("#!/bin/sh\n"));
    assert!(text.trim_end().ends_with("exec weforge-packet \"$@\""));
}

#[test]
fn the_help_names_every_subcommand_and_exit_code() {
    let help = fs::read_to_string(root().join("commands/packet/help.md")).unwrap();
    for name in [
        "scan",
        "deps",
        "build",
        "assemble",
        "audit",
        "miss add",
        "miss close",
        "miss list",
        "stats",
    ] {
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
    for name in [
        "scan", "deps", "build", "assemble", "audit", "miss", "stats",
    ] {
        assert!(help.contains(name), "--help names {name}: {help}");
    }
    for flag in ["--city", "--config"] {
        assert!(help.contains(flag), "--help names {flag}: {help}");
    }
}

/// The shipped matrix, read from the pack the way the program reads it.
fn shipped_matrix() -> Matrix {
    Matrix::load(&root()).expect("the shipped skills/packet/matrix.toml reads")
}

#[test]
fn the_matrix_parses_and_has_every_kind() {
    let text = fs::read_to_string(root().join("skills/packet/matrix.toml")).unwrap();
    let raw: toml::Value = toml::from_str(&text).unwrap();
    let mut names: Vec<&str> = raw["kinds"]
        .as_table()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "design-change",
            "formulation",
            "rename-or-cutover",
            "schema-and-rules"
        ],
        "the matrix holds exactly the four kinds"
    );

    let matrix = shipped_matrix();
    for kind in Kind::ALL {
        // Every kind has a row, and the four kinds are the only ones.
        let _ = matrix.row(kind);
    }
    assert_eq!(Kind::ALL.len(), 4);

    let formulation = matrix.row(Kind::Formulation);
    assert_eq!(formulation.rules, Rules::Required);
    assert_eq!(formulation.reading_lists, ReadingLists::Required);
    assert_eq!(formulation.deps, Deps::Off);
    assert!(!formulation.git_log);
    assert_eq!(formulation.method, Method::Off);

    let rename = matrix.row(Kind::RenameOrCutover);
    assert_eq!(rename.rules, Rules::Required);
    assert_eq!(rename.reading_lists, ReadingLists::IfConfigured);
    assert_eq!(rename.deps, Deps::Required);
    assert!(rename.git_log);
    assert_eq!(rename.method, Method::Required);

    for kind in [Kind::DesignChange, Kind::SchemaAndRules] {
        let row = matrix.row(kind);
        assert_eq!(row.rules, Rules::Required);
        assert_eq!(row.reading_lists, ReadingLists::IfConfigured);
        assert_eq!(row.deps, Deps::IfNamed);
        assert!(!row.git_log);
        assert_eq!(row.method, Method::Required);
    }
}

#[test]
fn an_unknown_matrix_key_or_value_is_a_usage_error() {
    // Every case starts from the complete shipped matrix and changes one thing,
    // so each rejection is the change's own and not a missing kind's.
    let valid = fs::read_to_string(root().join("skills/packet/matrix.toml")).unwrap();
    Matrix::parse(&valid).expect("the shipped matrix is complete and valid");

    let first_row = "[kinds.design-change]\n";
    let last_row = valid.find("[kinds.formulation]").expect("the last row");
    for (what, text, says) in [
        (
            "an unknown value",
            valid.replacen("\"if-configured\"", "\"sometimes\"", 1),
            "sometimes",
        ),
        (
            "an unknown key in a row",
            valid.replacen(first_row, &format!("{first_row}repo = \"site\"\n"), 1),
            "repo",
        ),
        (
            "an unknown top-level key",
            format!("stray = 1\n{valid}"),
            "stray",
        ),
        (
            "an unknown kind",
            format!(
                "{valid}\n[kinds.weekly-digest]\n{}",
                &valid[valid.find(first_row).unwrap() + first_row.len()
                    ..valid.find("[kinds.schema-and-rules]").unwrap()]
            ),
            "weekly-digest",
        ),
        (
            "a missing kind",
            valid[..last_row].to_string(),
            "formulation",
        ),
    ] {
        let error = Matrix::parse(&text).expect_err(what);
        assert_eq!(error.exit_code(), 2, "{what}: {error}");
        assert!(error.to_string().contains(says), "{what}: {error}");
    }
}

#[test]
fn the_matrix_names_no_repository_and_no_file() {
    // The fixture's repositories, as `packets.toml` names them.
    let config: toml::Value = toml::from_str(&format!(
        "{SITE}\n[repos.commons]\npath = \"/unused/commons\"\npublic = true\n\
         [repos.infra]\npath = \"/unused/infra\"\npublic = false\n\
         [repos.workings]\npath = \"/unused/workings\"\npublic = false\n"
    ))
    .unwrap();
    let repos: Vec<String> = config["repos"]
        .as_table()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    assert!(
        repos.len() >= 4,
        "the fixture names repositories: {repos:?}"
    );

    let enum_strings = ["required", "off", "if-configured", "if-named"];
    let text = fs::read_to_string(root().join("skills/packet/matrix.toml")).unwrap();
    let raw: toml::Value = toml::from_str(&text).unwrap();
    for (kind, row) in raw["kinds"].as_table().unwrap() {
        for (key, value) in row.as_table().unwrap() {
            for word in [kind.as_str(), key.as_str()] {
                assert!(!word.contains('/'), "{word} holds a path");
                assert!(
                    !repos.iter().any(|name| name == word),
                    "{word} names a repository"
                );
            }
            match value {
                toml::Value::Boolean(_) => {}
                toml::Value::String(text) => {
                    assert!(
                        enum_strings.contains(&text.as_str()),
                        "{kind}.{key} = {text:?} is not one of the enum strings"
                    );
                    assert!(!text.contains('/'));
                    assert!(!repos.iter().any(|name| name == text));
                }
                other => panic!("{kind}.{key} is {other:?}, neither a string nor a boolean"),
            }
        }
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
        fs::write(repos.city.join("capacity.toml"), GROUPS_TABLE).unwrap();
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
local_dep_scan = true

[privacy.app_reachable.workings]
path = "{base}/workings"
local_dep_scan = true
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
            .env("WEFORGE_PACK_DIR", env!("CARGO_MANIFEST_DIR"))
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
    assert_eq!(site["dirty"], serde_json::json!(["docs/site.md"]));
    let commons = pinned.iter().find(|r| r["name"] == "commons").unwrap();
    assert_eq!(commons["dirty"], serde_json::json!([]));
    // Tracked files that are not symbolic links or submodules.
    let tracked = git(&repos.site, &["ls-files", "-s"])
        .lines()
        .filter(|line| !line.starts_with("120000") && !line.starts_with("160000"))
        .count();
    assert_eq!(site["files"], tracked);
}

#[test]
fn a_staged_rename_leaves_the_head_path_dirty() {
    let repos = Repos::new();
    git(
        &repos.site,
        &[
            "mv",
            "tools/site/src/check.rs",
            "tools/site/src/check_moved.rs",
        ],
    );
    let pinned = Pinned::read(&repos.env(), "site", &repos.site, &Reach::Public).unwrap();
    assert!(
        pinned
            .dirty
            .contains(&"tools/site/src/check.rs".to_string()),
        "the path at HEAD is no longer in the working tree: {:?}",
        pinned.dirty
    );
}

#[test]
fn the_inventory_holds_tracked_files_alone() {
    let repos = Repos::new();
    let pinned = Pinned::read(&repos.env(), "site", &repos.site, &Reach::Public).unwrap();
    assert_eq!(pinned.commit, git(&repos.site, &["rev-parse", "HEAD"]));
    assert!(pinned.dirty.is_empty());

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

/// What `deps` prints when some repository out of reach holds a reader.
const OUT_OF_REACH: &str = "out-of-reach: readers detected";

#[test]
fn deps_finds_every_public_reader() {
    let repos = Repos::new();
    let output = repos.deps(&["site"], &[], &[READ_BY_MANY]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    // The readers in `site` and `pkgs`, one `<repo>:<path>` line each, and
    // nothing of `infra`, which is not public: its reader is only said to exist.
    let mut printed = lines(&output);
    assert!(printed.remove(OUT_OF_REACH));
    assert_eq!(printed, strings(&["pkgs:module.nix", "site:tools/take.sh"]));
}

/// Every file under `dir`, with its text.
fn texts_under(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        for entry in fs::read_dir(&next).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                pending.push(path);
            } else {
                found.push((
                    path.clone(),
                    String::from_utf8_lossy(&fs::read(&path).unwrap()).into_owned(),
                ));
            }
        }
    }
    found
}

#[test]
fn readers_out_of_reach_are_only_said_to_exist() {
    let repos = Repos::new();
    let out = repos.harness.root.path().join("scan-dir/scan.json");
    let mut command = repos.command();
    command
        .args([
            "scan",
            "--kind",
            "rename-or-cutover",
            "--dest",
            "site",
            "--repo",
            "site",
            "--rename",
            READ_BY_MANY,
        ])
        .arg("--question")
        .arg(&repos.question)
        .arg("--out")
        .arg(&out);
    let scan_output = command.output().unwrap();
    assert_eq!(
        scan_output.status.code(),
        Some(0),
        "{}",
        stderr(&scan_output)
    );
    let deps_output = repos.deps(&["site"], &[], &[READ_BY_MANY]);
    assert_eq!(
        deps_output.status.code(),
        Some(0),
        "{}",
        stderr(&deps_output)
    );

    // The run says only that readers exist.
    assert!(lines(&deps_output).contains(OUT_OF_REACH));
    let scan: Value = serde_json::from_slice(&fs::read(&out).unwrap()).unwrap();
    assert_eq!(scan["out_of_reach_readers_detected"], true);

    // Nothing of `infra` is in what either run printed or wrote.
    let mut everything: Vec<(String, String)> = vec![
        (
            "scan standard output".into(),
            String::from_utf8_lossy(&scan_output.stdout).into_owned(),
        ),
        ("scan standard error".into(), stderr(&scan_output)),
        (
            "deps standard output".into(),
            String::from_utf8_lossy(&deps_output.stdout).into_owned(),
        ),
        ("deps standard error".into(), stderr(&deps_output)),
    ];
    for (path, text) in texts_under(out.parent().unwrap()) {
        everything.push((path.display().to_string(), text));
    }
    assert!(
        everything.len() > 4,
        "scan.json and the decisions were written"
    );
    for (place, text) in &everything {
        let line = format!("{{ name = \"{READ_BY_MANY}\"; }}");
        for secret in ["infra", "deploy.nix", "Start infra", line.as_str()] {
            assert!(!text.contains(secret), "{place} names {secret}");
        }
    }
}

#[test]
fn an_unauthorized_app_reachable_repository_is_scanned_whole() {
    let repos = Repos::new();
    // A public cut: the hit in the allow-listed `working.toml` sets the flag
    // and names nothing.
    let output = repos.deps(&["site"], &[], &[READ_IN_WORKINGS]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines(&output), strings(&[OUT_OF_REACH]));

    // A private cut with `workings` authorized: the allow-listed hit is
    // recorded, with its templated reason in `scan.json`.
    let output = repos.deps(
        &["site"],
        &["--dest", "workings", "--allow-private", "workings"],
        &[READ_IN_WORKINGS],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(lines(&output).contains("workings:workings/draft-one/working.toml"));
    let scan = repos.scanned(
        "rename-or-cutover",
        "workings",
        &["site"],
        &["--allow-private", "workings", "--rename", READ_IN_WORKINGS],
    );
    assert!(direct(&scan, "workings").contains(&hit(
        "workings/draft-one/working.toml",
        "outside-readers",
        "outside-readers: working record"
    )));

    // The third name is read only outside the allow-list: the flag alone.
    let output = repos.deps(
        &["site"],
        &["--dest", "workings", "--allow-private", "workings"],
        &[READ_OUTSIDE_THE_ALLOW_LIST],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines(&output), strings(&[OUT_OF_REACH]));
    let scan = repos.scanned(
        "rename-or-cutover",
        "workings",
        &["site"],
        &[
            "--allow-private",
            "workings",
            "--rename",
            READ_OUTSIDE_THE_ALLOW_LIST,
        ],
    );
    assert_eq!(scan["out_of_reach_readers_detected"], true);
    assert!(
        scan["direct"]
            .as_array()
            .unwrap()
            .iter()
            .all(|item| item["slice"] != "outside-readers")
    );
}

#[test]
fn without_local_dep_scan_nothing_out_of_reach_is_read() {
    let repos = Repos::new();
    let config = repos.city.join("packets.toml");
    let text = fs::read_to_string(&config).unwrap();
    let on = "public = false\nlocal_dep_scan = true\n";
    assert!(text.contains(on));
    fs::write(
        &config,
        text.replace(on, "public = false\nlocal_dep_scan = false\n"),
    )
    .unwrap();

    let output = repos.deps(&["site"], &[], &[READ_BY_MANY]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(
        lines(&output),
        strings(&["pkgs:module.nix", "site:tools/take.sh"])
    );
}

#[test]
fn an_authorized_repository_without_local_dep_scan_sets_no_flag() {
    let repos = Repos::new();
    let config = repos.city.join("packets.toml");
    let text = fs::read_to_string(&config).unwrap();
    let on = "\nlocal_dep_scan = true\nstage_boundary";
    assert!(text.contains(on));
    let private_cut = ["--dest", "workings", "--allow-private", "workings"];

    // With the search set, a reader outside the allow-list is only said to exist.
    let output = repos.deps(&["site"], &private_cut, &[READ_OUTSIDE_THE_ALLOW_LIST]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines(&output), strings(&[OUT_OF_REACH]));

    // With it unset, the authorized repository is read for its inventory alone.
    fs::write(
        &config,
        text.replace(on, "\nlocal_dep_scan = false\nstage_boundary"),
    )
    .unwrap();
    let output = repos.deps(&["site"], &private_cut, &[READ_OUTSIDE_THE_ALLOW_LIST]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines(&output), strings(&[]));
    let scan = repos.scanned(
        "rename-or-cutover",
        "workings",
        &["site"],
        &[
            "--allow-private",
            "workings",
            "--rename",
            READ_OUTSIDE_THE_ALLOW_LIST,
        ],
    );
    assert_eq!(scan["out_of_reach_readers_detected"], false);

    // The allow-listed reader is still recorded.
    let output = repos.deps(&["site"], &private_cut, &[READ_IN_WORKINGS]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(lines(&output).contains("workings:workings/draft-one/working.toml"));
}

#[test]
fn a_path_the_gate_refuses_is_no_reader_out_of_reach() {
    let repos = Repos::new();
    let secret = "oldname_delta";
    put(
        &repos.workings,
        "workings/draft-one/.env",
        &format!("{secret}=1\n"),
    );
    commit_all(&repos.workings, "Add a secret");
    let private_cut = ["--dest", "workings", "--allow-private", "workings"];

    // A path no cut may read, in an authorized repository whose search is set,
    // is neither recorded nor counted, as in a public repository.
    let output = repos.deps(&["site"], &private_cut, &[secret]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(lines(&output), strings(&[]));
}

#[test]
fn a_searched_repository_inside_a_never_included_place_is_refused() {
    let repos = Repos::new();
    let config = repos.city.join("packets.toml");
    let text = fs::read_to_string(&config).unwrap();
    let infra = repos.harness.root.path().join("infra");
    fs::write(
        &config,
        text.replace(
            "[privacy.app_reachable.workings]",
            &format!(
                "[privacy]\nnever_include = [\"{}\"]\n\n[privacy.app_reachable.workings]",
                infra.display()
            ),
        ),
    )
    .unwrap();

    // `infra` is searched beyond reach (`local_dep_scan`), so the cut that would
    // search it is refused, whatever it finds and whether or not an earlier
    // repository already found a reader. Nothing of `infra` is said.
    for patterns in [&[READ_BY_MANY][..], &[READ_IN_WORKINGS][..]] {
        let output = repos.deps(&["site"], &[], patterns);
        assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
        assert!(!stderr(&output).contains("infra"), "{}", stderr(&output));
        assert!(lines(&output).is_empty());
    }
    let output = repos.scan(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--rename", READ_BY_MANY],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(!stderr(&output).contains("infra"), "{}", stderr(&output));
    assert!(!repos.out().exists(), "nothing was written");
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
fn the_history_of_the_questions_paths_is_recorded_when_the_row_asks() {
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

    // A kind whose row does not ask for the log records none.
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

    // The derivation method's file.
    let methods = [
        (
            "a method file in a private repository",
            repos.harness.root.path().join("infra/ops.md"),
        ),
        (
            "a method file in no configured repository",
            repos.harness.root.path().join("elsewhere/m.md"),
        ),
        ("a method file that is a secret", repos.site.join(".env")),
    ];
    for (label, file) in methods {
        let config = reconfigure(
            &repos,
            &format!("derivation_method_file = \"{}\"", file.display()),
            "",
        );
        let admitted = admit(&repos, &config, &env, Some("site"), &["site"], &[]).unwrap();
        let message = refusal(&repos, label, privacy::method(&config, &admitted));
        row(label, "derivation method not configured", message);
    }

    assert_eq!(rows.len(), 27, "every row of the table ran: {rows:#?}");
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

    // The method's file, in an admitted repository.
    let with_method = reconfigure(
        &repos,
        &format!(
            "derivation_method_file = \"{}\"",
            repos.site.join("docs/site.md").display()
        ),
        "",
    );
    let admitted = admit(&repos, &with_method, &env, Some("site"), &["site"], &[]).unwrap();
    let method = privacy::method(&with_method, &admitted).unwrap().unwrap();
    assert_eq!(
        (method.repo.as_str(), method.path.as_str()),
        ("site", "docs/site.md")
    );
    let admitted = admit(&repos, &config, &env, Some("site"), &["site"], &[]).unwrap();
    assert!(privacy::method(&config, &admitted).unwrap().is_none());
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
    assert!(selection.items[0].lines.is_some());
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

#[test]
fn the_methods_file_keeps_to_the_allow_list_and_the_deepest_repository() {
    let repos = Repos::new();
    let env = gate_env(&repos, None);
    let base = repos.harness.root.path().to_path_buf();
    // `aaa` sorts before `workings` and its directory holds it.
    let enclosing = format!(
        "[repos.aaa]\npath = \"{}\"\npublic = true\n",
        base.display()
    );
    for (label, file, outcome) in [
        ("a file the allow-list names", "research/r.md", true),
        (
            "a file it does not name",
            "workings/draft-one/crafting-notes.md",
            false,
        ),
    ] {
        let file = repos.workings.join(file);
        let config = reconfigure(
            &repos,
            &format!("derivation_method_file = \"{}\"", file.display()),
            &enclosing,
        );
        let admitted = admit(
            &repos,
            &config,
            &env,
            Some("infra"),
            &["site"],
            &["workings"],
        )
        .unwrap();
        let result = privacy::method(&config, &admitted);
        if outcome {
            let method = result.unwrap().unwrap();
            assert_eq!(method.repo, "workings", "{label}");
        } else {
            let message = refusal(&repos, label, result);
            assert!(
                message.contains("outside its allow-list"),
                "{label}: {message}"
            );
        }
    }
}

/// The text the fixture's derivation method holds.
const METHOD_TEXT: &str = "The derivation method, in plain words.\n";

impl Repos {
    /// Track a derivation method file in `pkgs` (public, so admitted on every
    /// cut) and name it in `packets.toml`.
    fn with_method(&self) {
        let base = self.harness.root.path();
        put(&self.harness_pkgs(), "method/derivation.md", METHOD_TEXT);
        commit_all(&self.harness_pkgs(), "Add the method");
        reconfigure(
            self,
            &format!(
                "derivation_method_file = \"{}\"",
                base.join("pkgs/method/derivation.md").display()
            ),
            "",
        );
    }

    fn harness_pkgs(&self) -> PathBuf {
        self.harness.root.path().join("pkgs")
    }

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
    repos.with_method();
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

/// The packet's parts, in order, of the cut `output` summarized.
fn parts_of(output: &Output) -> Vec<String> {
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(output, "manifest:")).unwrap()).unwrap();
    let dir = Path::new(&labeled(output, "path:"))
        .parent()
        .unwrap()
        .to_path_buf();
    manifest["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| fs::read_to_string(dir.join(name.as_str().unwrap())).unwrap())
        .collect()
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
    repos.with_method();
    let scan = repos.scanned("schema-and-rules", "site", &["site"], &[]);
    let standing = repos.decisions(&scan);
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = parts_of(&output).concat();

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
fn the_summary_is_eight_lines() {
    let repos = Repos::new();
    repos.with_method();
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let lines: Vec<&str> = stdout.lines().collect();
    let labels: Vec<&str> = lines
        .iter()
        .map(|line| line.split_once(':').unwrap().0)
        .collect();
    assert_eq!(
        labels,
        [
            "packet", "path", "manifest", "files", "repos", "selector", "boundary", "warnings"
        ]
    );
    assert_eq!(labeled(&output, "selector:"), "none (--no-model)");
    assert_eq!(labeled(&output, "boundary:"), "none");
    assert_eq!(labeled(&output, "warnings:"), "none");
    assert!(labeled(&output, "packet:").starts_with("pkt-20261218-schema-and-rules-"));
}

#[test]
fn design_kinds_refuse_without_the_method() {
    let repos = Repos::new();
    let kinds = [
        ("design-change", vec![]),
        ("schema-and-rules", vec![]),
        ("rename-or-cutover", vec!["--rename", READ_BY_MANY]),
    ];
    // With no derivation_method_file, and with one naming an untracked file.
    put(
        &repos.harness_pkgs(),
        "method/untracked.md",
        "Not committed.\n",
    );
    for configured in [false, true] {
        if configured {
            reconfigure(
                &repos,
                &format!(
                    "derivation_method_file = \"{}\"",
                    repos.harness_pkgs().join("method/untracked.md").display()
                ),
                "",
            );
        }
        for (kind, extra) in &kinds {
            repos.write_stores();
            let output = repos.build(kind, "site", &["site"], extra);
            assert_eq!(output.status.code(), Some(3), "{kind}: {}", stderr(&output));
            assert!(
                stderr(&output).contains("derivation method not configured"),
                "{kind}: {}",
                stderr(&output)
            );
            repos.assert_nothing_written(kind);
        }
    }

    // A formulation has no method, and succeeds without one.
    repos.write_stores();
    let output = repos.build("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = parts_of(&output).concat();
    assert!(!text.contains("## 3. Method"));
    assert!(manifest_of(&output)["method"].is_null());

    // A formulation does not look at the configured file at all: it succeeds
    // with one the gate refuses for a design kind, and with none.
    for file in [
        Some(repos.harness.root.path().join("infra/ops.md")),
        Some(repos.harness.root.path().join("elsewhere/m.md")),
        Some(repos.site.join(".env")),
        None,
    ] {
        let top = file.map_or(String::new(), |file| {
            format!("derivation_method_file = \"{}\"", file.display())
        });
        reconfigure(&repos, &top, "");
        repos.write_stores();
        let output = repos.build("formulation", "site", &["site"], &[]);
        assert_eq!(output.status.code(), Some(0), "{top}: {}", stderr(&output));
        assert!(manifest_of(&output)["method"].is_null(), "{top}");
    }

    // With a tracked method file, a design packet carries it verbatim and its
    // manifest names the commit.
    repos.write_stores();
    repos.with_method();
    let output = repos.build("design-change", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = parts_of(&output).concat();
    assert!(text.contains(METHOD_TEXT));
    let method = &manifest_of(&output)["method"];
    assert_eq!(method["repo"], "pkgs");
    assert_eq!(method["path"], "method/derivation.md");
    assert_eq!(
        method["commit"],
        git(&repos.harness_pkgs(), &["rev-parse", "HEAD"])
    );
    assert_eq!(method["sha256"], sha256_hex(METHOD_TEXT.as_bytes()));
}

#[test]
fn a_dirty_file_is_marked_or_refused() {
    let repos = Repos::new();
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    let path = "docs/site.md";
    assert!(direct_paths(&scan, "site", "reading-list").contains(path));
    let mut changed = fs::read_to_string(repos.site.join(path)).unwrap();
    changed += "An uncommitted line.\n";
    fs::write(repos.site.join(path), &changed).unwrap();

    let output = repos.build("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest = manifest_of(&output);
    let file = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == path)
        .unwrap();
    assert_eq!(file["dirty"], true);
    assert_eq!(file["sha256"], sha256_hex(changed.as_bytes()).as_str());
    let text = parts_of(&output).concat();
    assert!(text.contains("An uncommitted line."));
    assert!(text.contains(&format!("{path} [dirty working tree]")));
    assert!(labeled(&output, "warnings:").contains("dirty working tree"));

    // Under --strict-clean the cut is refused, and nothing is written.
    let other = Repos::new();
    other.scanned("formulation", "site", &["site"], &[]);
    fs::write(other.site.join(path), &changed).unwrap();
    let output = other.build("formulation", "site", &["site"], &["--strict-clean"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    other.assert_nothing_written("strict-clean");
}

#[test]
fn parts_split_at_file_boundaries() {
    let repos = Repos::new();
    repos.with_method();
    let whole = parts_of(&repos.build("schema-and-rules", "site", &["site"], &[]));
    assert_eq!(whole.len(), 1);
    let front = whole[0].find("## 6. Repository Files").unwrap();
    let limit = front + 400;
    assert!(
        whole[0].len() > limit + 200,
        "the fixture packet is too small"
    );

    let output = repos.build(
        "schema-and-rules",
        "site",
        &["site"],
        &["--max-file-bytes", &limit.to_string()],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let parts = parts_of(&output);
    assert!(parts.len() > 1);
    assert!(parts[0].contains("## 1. Packet Header") && parts[0].contains("## 4. Manifest"));
    let files = manifest_of(&output)["files"].as_array().unwrap().len();
    let mut starts = 0;
    for (number, part) in parts.iter().enumerate() {
        assert!(part.starts_with(&format!("Part {} of {}", number + 1, parts.len())));
        let opened = part.matches("=== FILE: ").count();
        assert_eq!(
            opened,
            part.matches("=== END FILE: ").count(),
            "a file is split"
        );
        assert!(part.len() <= limit || opened <= 1, "part {}", number + 1);
        starts += opened;
    }
    assert_eq!(starts, files);
}

#[test]
fn ids_count_up_under_the_lock() {
    let repos = Repos::new();
    repos.with_method();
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
fn a_tracked_file_replaced_by_a_link_is_refused() {
    let repos = Repos::new();
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    let path = "docs/site.md";
    assert!(direct_paths(&scan, "site", "reading-list").contains(path));
    fs::remove_file(repos.site.join(path)).unwrap();
    let outside = repos.harness.root.path().join("outside.md");
    symlink(&outside, repos.site.join(path)).unwrap();

    let output = repos.assemble(
        &repos.out(),
        &json!({"schema": 1, "dest": "site", "items": []}),
        "site",
        &[],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    repos.assert_nothing_written("link");
    let output = repos.build("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    repos.assert_nothing_written("link, built");
    assert!(
        texts_under(repos.harness.root.path())
            .iter()
            .filter(|(file, _)| file.starts_with(repos.ledger()))
            .all(|(_, text)| !text.contains("Not in the repository"))
    );
}

#[test]
fn a_tracked_file_under_a_linked_directory_is_refused_though_the_link_stays_inside() {
    let repos = Repos::new();
    let scan = repos.scanned("formulation", "site", &["site"], &[]);
    let path = "docs/site.md";
    assert!(direct_paths(&scan, "site", "reading-list").contains(path));
    // `docs` becomes a link to another directory of the same repository, which
    // holds a regular file at the same name.
    fs::rename(repos.site.join("docs"), repos.site.join("docs-moved")).unwrap();
    symlink("docs-moved", repos.site.join("docs")).unwrap();
    assert!(repos.site.join(path).is_file());

    let output = repos.assemble(
        &repos.out(),
        &json!({"schema": 1, "dest": "site", "items": []}),
        "site",
        &[],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    repos.assert_nothing_written("a linked directory");
    let output = repos.build("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    repos.assert_nothing_written("a linked directory, built");
}

#[test]
fn a_relative_method_file_is_a_usage_error() {
    let repos = Repos::new();
    repos.write_config("docs/site.md");
    let path = repos.city.join("packets.toml");
    let text = fs::read_to_string(&path).unwrap();
    let (first, rest) = text.split_once('\n').unwrap();
    fs::write(
        &path,
        format!("{first}\nderivation_method_file = \"method/derivation.md\"\n{rest}"),
    )
    .unwrap();
    let output = repos.scan("formulation", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("derivation_method_file is not an absolute path"),
        "{}",
        stderr(&output)
    );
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
fn a_dirty_method_file_is_marked_or_refused() {
    let repos = Repos::new();
    repos.with_method();
    let file = repos.harness_pkgs().join("method/derivation.md");
    let changed = format!("{METHOD_TEXT}An uncommitted line.\n");
    fs::write(&file, &changed).unwrap();

    // Under --strict-clean the cut is refused, and nothing is written.
    let output = repos.build("schema-and-rules", "site", &["site"], &["--strict-clean"]);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("--strict-clean"),
        "{}",
        stderr(&output)
    );
    repos.assert_nothing_written("strict-clean, method");

    // Without it the method is carried and marked.
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = parts_of(&output).concat();
    assert!(text.contains("An uncommitted line."));
    assert!(text.contains("[dirty working tree] ==="), "{text}");
    let method = &manifest_of(&output)["method"];
    assert_eq!(method["dirty"], true);
    assert_eq!(method["sha256"], sha256_hex(changed.as_bytes()).as_str());
    assert!(labeled(&output, "warnings:").contains("dirty working tree"));

    // A method as committed is not marked, and passes --strict-clean.
    fs::write(&file, METHOD_TEXT).unwrap();
    let output = repos.build("schema-and-rules", "site", &["site"], &["--strict-clean"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(manifest_of(&output)["method"]["dirty"], false);
}

#[test]
fn the_commit_chronology_is_in_the_decisions_section_when_the_row_asks() {
    let repos = Repos::new();
    repos.with_method();
    repos.write_stores();
    let rename = ["--rename", READ_BY_MANY];
    let output = repos.build("rename-or-cutover", "site", &["site"], &rename);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = parts_of(&output).concat();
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

    // A kind whose row does not ask for the log has no chronology.
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!parts_of(&output).concat().contains("Commit chronology"));
}

#[test]
fn a_store_id_in_the_commit_chronology_is_refused() {
    let repos = Repos::new();
    repos.with_method();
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

/// What the packet embeds of `repo:path` under `slice`.
fn block_of<'a>(text: &'a str, repo: &str, path: &str, slice: &str) -> &'a str {
    let start = format!("=== FILE: {repo}:{path} @ ");
    text.split(&start)
        .skip(1)
        .find(|rest| {
            rest.split_once('\n')
                .is_some_and(|(head, _)| head.contains(&format!("[{slice}]")))
        })
        .and_then(|rest| rest.split_once('\n').map(|(_, rest)| rest))
        .and_then(|rest| {
            rest.split(&format!("=== END FILE: {repo}:{path} ==="))
                .next()
        })
        .unwrap()
}

#[test]
fn a_line_range_embeds_those_lines_alone() {
    let repos = Repos::new();
    repos.scanned("formulation", "site", &["site"], &[]);
    let path = "docs/adr/0002-b.md";
    let plan = |lines: &str| {
        json!({"schema": 1, "dest": "site", "items": [
            {"repo": "site", "path": path, "slice": "decision-history", "rank": 2,
             "reason": "Why.", "lines": lines}
        ]})
    };

    let output = repos.assemble(&repos.out(), &plan("3-5"), "site", &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = parts_of(&output).concat();
    let block = block_of(&text, "site", path, "decision-history");
    assert_eq!(block, "## Status\n\nAccepted\n");
    let manifest = manifest_of(&output);
    let file = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|file| file["path"] == path && file["slice"] == "decision-history")
        .unwrap();
    assert_eq!(file["lines"], "3-5");
    assert_eq!(file["bytes"], "## Status\n\nAccepted\n".len());

    // A `to` past the end is clipped.
    let output = repos.assemble(&repos.out(), &plan("7-999"), "site", &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let text = parts_of(&output).concat();
    assert_eq!(
        block_of(&text, "site", path, "decision-history"),
        "Amended 2026-12-16 by\n[ADR 0001](0001-a.md) for its rule.\n"
    );

    // The rest are failures, and write nothing more.
    let before = fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap();
    for bad in ["0-2", "3-2", "x", "99-100"] {
        let output = repos.assemble(&repos.out(), &plan(bad), "site", &[]);
        assert_eq!(output.status.code(), Some(1), "{bad}: {}", stderr(&output));
    }
    assert_eq!(
        fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap(),
        before
    );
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
    // The other file of the glob sorts between the two ranks of the named one.
    assert_eq!(in_history("docs/adr/0001-a.md").len(), 1);
    let named = in_history(path);
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0]["rank"], 1);
    assert_eq!(named[0]["restored"], false);
    let text = parts_of(&output).concat();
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
    let text = parts_of(&output).concat();
    let note = text.split("## 7. Scope Boundary Note").nth(1).unwrap();
    assert!(note.contains("[unverified]"));
    assert!(note.contains("\"Mid-session asks\""));
    assert!(!note.contains("Incoming readers of the changed names exist"));
}

#[test]
fn the_ledger_line_matches_the_manifest() {
    let repos = Repos::new();
    repos.with_method();
    let output = repos.build("schema-and-rules", "site", &["site"], &["--slug", "demo"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest = manifest_of(&output);
    let ledger = fs::read_to_string(repos.ledger().join("packets.jsonl")).unwrap();
    assert_eq!(ledger.lines().count(), 1);
    let line: Value = serde_json::from_str(ledger.lines().next().unwrap()).unwrap();
    for key in [
        "packet",
        "cut_at",
        "kind",
        "slug",
        "dest",
        "pack_commit",
        "binary_commit",
        "city_commit",
        "packets_toml_sha256",
        "repos",
        "parts",
    ] {
        assert_eq!(line[key], manifest[key], "{key}");
    }
    assert_eq!(
        line["files_count"],
        manifest["files"].as_array().unwrap().len()
    );
    assert_eq!(line["status"], "cut");
    assert!(line.get("files").is_none());
    assert_eq!(line["manifest"], labeled(&output, "manifest:").as_str());
    assert_eq!(line["path"], labeled(&output, "path:").as_str());
    assert_eq!(line["private_repos"], json!([]));
}

#[test]
fn the_boundary_note_withholds_names() {
    let repos = Repos::new();
    repos.with_method();
    let output = repos.build(
        "rename-or-cutover",
        "site",
        &["site"],
        &["--rename", READ_BY_MANY],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(labeled(&output, "boundary:").contains("details withheld"));
    assert_eq!(manifest_of(&output)["out_of_reach_readers_detected"], true);
    let text = parts_of(&output).concat();
    let note = text.split("## 7. Scope Boundary Note").nth(1).unwrap();
    assert!(note.contains(
        "Incoming readers of the changed names exist in repositories or paths outside this packet's reach; paths and contents are withheld, and the cross-family review against the live repositories covers them"
    ));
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

    // The derivation method's file, through `build`.
    for (label, file) in [
        (
            "a method file in a private repository",
            repos.harness.root.path().join("infra/ops.md"),
        ),
        (
            "a method file in no configured repository",
            repos.harness.root.path().join("elsewhere/m.md"),
        ),
        ("a method file that is a secret", repos.site.join(".env")),
    ] {
        reconfigure(
            &repos,
            &format!("derivation_method_file = \"{}\"", file.display()),
            "",
        );
        repos.write_stores();
        let output = repos.build("design-change", "site", &["site"], &[]);
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
        assert!(stderr(&output).contains("derivation method not configured"));
        repos.assert_nothing_written(label);
    }
}

#[test]
fn build_reads_a_question_from_standard_input_once() {
    let repos = Repos::new();
    repos.with_method();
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

    let text = parts_of(&output).concat();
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
    repos.with_method();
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
        ]
    );
    assert!(!arguments.iter().any(|argument| argument == "--add-dir"));
    assert!(prompt.contains("_packet/README.md"), "{prompt}");
    assert!(prompt.contains("_packet/selection-rules.md"), "{prompt}");

    // It runs in a directory of the cut's own under the city's temporary one,
    // with nothing on its standard input and neither policy variable set (the
    // Groups shape names no policy).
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
        assert!(!keys.contains(key), "{key} was set: {keys}");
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
    repos.with_method();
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
        "matrix-row.toml",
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

/// A table in the new shape. `research` is tied to `tie` when it is given.
fn policy_table(tie: Option<&str>) -> String {
    let tie = tie.map_or(String::new(), |provider| {
        format!("provider = \"{provider}\"\n")
    });
    format!(
        r#"dir = "state"
target = 95
ahead = 97
behind = 90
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
    repos.with_method();
    let model_of = |repos: &Repos| {
        let arguments = repos.claude_args();
        let at = arguments.iter().position(|a| a == "--model").unwrap();
        arguments[at + 1].clone()
    };

    // Groups shape: the middleweight model of the city's provider, no effort.
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(model_of(&repos), "model-mid");
    assert!(
        !repos
            .claude_args()
            .iter()
            .any(|argument| argument == "--effort")
    );

    // Policy shape: the model and effort the `research` kind resolves to, and
    // both settings in the harness's environment. A move waiting in
    // `moves.jsonl` is neither applied nor consumed.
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

    // `--provider codex` is refused on either shape.
    for table in [policy_table(Some("claude")), GROUPS_TABLE.to_string()] {
        repos.restart("claude", &table);
        repos.claude_prints_the_fixture_reply();
        let output = repos.build_selected(
            "schema-and-rules",
            "site",
            &["site"],
            &["--provider", "codex"],
        );
        assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
        assert!(stderr(&output).contains("codex has no read confinement"));
    }

    // A provider with no middleweight model fails the cut.
    repos.restart(
        "claude",
        &GROUPS_TABLE.replace("claude = { id = \"model-mid\", name = \"Mid\" }\n", ""),
    );
    let output = repos.selected_cut();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("no middleweight model for claude"),
        "{}",
        stderr(&output)
    );

    // A table that cannot be read is a configuration error.
    repos.restart("claude", GROUPS_TABLE);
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
    repos.with_method();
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
    // Every direct hit of every repository is in the manifest.
    for (repo, path, slice) in &hits {
        let file = files
            .iter()
            .find(|file| {
                file["repo"] == repo.as_str()
                    && file["path"] == path.as_str()
                    && file["slice"] == slice.as_str()
            })
            .unwrap_or_else(|| panic!("{repo}:{path} [{slice}] was lost to the selection"));
        // What the selector named is its own; every other hit was restored.
        let named = repo == "site" && path == "site/glossary.toml" && slice == "rules";
        assert_eq!(file["restored"], !named, "{repo}:{path} [{slice}]");
    }
}

#[test]
fn the_model_is_read_back() {
    let repos = Repos::new();
    repos.with_method();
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
    repos.restart("claude", GROUPS_TABLE);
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
        repos.restart("claude", GROUPS_TABLE);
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
    repos.with_method();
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
    // `infra` holds a reader too, but out of reach: only the flag says so.
    assert_eq!(manifest["out_of_reach_readers_detected"], true);
    assert_eq!(
        labeled(&output, "boundary:"),
        "out-of-reach incoming readers detected (details withheld)"
    );
    let packet = parts_of(&output).concat();
    assert!(!packet.contains("deploy.nix"));

    // A name nobody reads adds nothing and sets no flag.
    repos.restart("claude", GROUPS_TABLE);
    selection["extra_dep_patterns"] = json!(["a_name_nobody_reads"]);
    repos.claude_prints(&canned(&selection, &["model-mid"]));
    let output = repos.build_selected("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let manifest: Value =
        serde_json::from_slice(&fs::read(labeled(&output, "manifest:")).unwrap()).unwrap();
    assert_eq!(manifest["out_of_reach_readers_detected"], false);
    assert!(manifest["repos"].get("pkgs").is_none());
    assert_eq!(labeled(&output, "boundary:"), "none");
}

impl Repos {
    /// `miss add` against `packet`, a recall miss on `site/glossary.toml` from
    /// the designer's `[unverified]` line, with `extra` arguments after the
    /// ones every miss takes (its causes, its kind and its source).
    fn miss_add(&self, packet: &str, extra: &[&str]) -> Output {
        self.miss_add_item(packet, "site:site/glossary.toml", extra)
    }

    /// `miss_add`, for a miss on `item` of `rules`.
    fn miss_add_item(&self, packet: &str, item: &str, extra: &[&str]) -> Output {
        self.command()
            .env("WEFORGE_NOW", CUT_AT)
            .args(["miss", "add", packet])
            .args(["--material", "rules", "--item", item])
            .args(extra)
            .output()
            .unwrap()
    }

    /// The events `misses.jsonl` holds, in order, or none when it is absent.
    fn miss_events(&self) -> Vec<Value> {
        fs::read_to_string(self.ledger().join("misses.jsonl"))
            .map(|text| {
                text.lines()
                    .map(|line| serde_json::from_str(line).unwrap())
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[test]
fn misses_record_every_cause() {
    let repos = Repos::new();
    repos.with_method();
    let cut = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(cut.status.code(), Some(0), "{}", stderr(&cut));
    let packet = labeled(&cut, "packet:");

    // A miss with two causes keeps both, and prints its id.
    let output = repos.miss_add(
        &packet,
        &[
            "--kind",
            "recall",
            "--source",
            "designer-unverified",
            "--cause",
            "scan:deps",
            "--cause",
            "config:packets",
            "--note",
            "the designer had to ask",
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(labeled(&output, "miss:"), "miss-20261218-001");
    let events = repos.miss_events();
    assert_eq!(events.len(), 1, "{events:?}");
    let event = &events[0];
    assert_eq!(event["event"], "add");
    assert_eq!(event["miss"], "miss-20261218-001");
    assert_eq!(event["packet"], packet.as_str());
    assert_eq!(event["kind"], "recall");
    assert_eq!(event["source"], "designer-unverified");
    assert_eq!(event["material"], "rules");
    assert_eq!(event["item"], "site:site/glossary.toml");
    assert_eq!(event["causes"], json!(["scan:deps", "config:packets"]));
    assert_eq!(event["note"], "the designer had to ask");

    // Each of these is a usage error and appends nothing.
    let refused: [(&str, &str, Vec<&str>); 5] = [
        (
            "an unknown cause",
            &packet,
            vec![
                "--kind",
                "recall",
                "--source",
                "review-missing",
                "--cause",
                "scan:nothing",
            ],
        ),
        (
            "a precision source on a recall miss",
            &packet,
            vec![
                "--kind",
                "recall",
                "--source",
                "unused",
                "--cause",
                "scan:deps",
            ],
        ),
        (
            "a recall source on a precision miss",
            &packet,
            vec![
                "--kind",
                "precision",
                "--source",
                "review-missing",
                "--cause",
                "scan:deps",
            ],
        ),
        (
            "an unknown packet",
            "pkt-20261218-nothing-01",
            vec![
                "--kind",
                "recall",
                "--source",
                "review-missing",
                "--cause",
                "scan:deps",
            ],
        ),
        (
            "a cause among good ones",
            &packet,
            vec![
                "--kind",
                "recall",
                "--source",
                "recipe-diff",
                "--cause",
                "scan:deps",
                "--cause",
                "select:nothing",
            ],
        ),
    ];
    for (label, id, args) in refused {
        let output = repos.miss_add(id, &args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{label}: {}",
            stderr(&output)
        );
        assert_eq!(repos.miss_events().len(), 1, "{label} appended an event");
    }
}

/// A repository standing for the pack, with the fix history the closure tests
/// check against: `root`, a documentation fix, a program fix under `src/`,
/// a later change, and a merge whose merged branch touched `src/`.
struct Pack {
    dir: PathBuf,
    root: String,
    docs: String,
    program: String,
    later: String,
    merge: String,
    side: String,
}

impl Repos {
    /// Make the repository `pack` and name it in `packets.toml`.
    fn with_pack(&self) -> Pack {
        let base = self.harness.root.path();
        let dir = base.join("pack");
        fs::create_dir(&dir).unwrap();
        git(&dir, &["init", "-q"]);
        let head = |dir: &Path| git(dir, &["rev-parse", "HEAD"]);
        put(&dir, "README.md", "the pack\n");
        commit_all(&dir, "root");
        let root = head(&dir);
        put(&dir, "docs/note.md", "a note\n");
        commit_all(&dir, "docs fix");
        let docs = head(&dir);
        put(&dir, "src/main.rs", "fn main() {}\n");
        commit_all(&dir, "program fix");
        let program = head(&dir);
        put(&dir, "README.md", "the pack, later\n");
        commit_all(&dir, "later");
        let later = head(&dir);
        git(&dir, &["checkout", "-q", "-b", "side", &root]);
        put(&dir, "src/side.rs", "pub fn side() {}\n");
        commit_all(&dir, "side program change");
        let side = head(&dir);
        git(&dir, &["checkout", "-q", "main"]);
        git(
            &dir,
            &["merge", "-q", "--no-ff", "side", "-m", "merge side"],
        );
        let merge = head(&dir);

        let config = self.city.join("packets.toml");
        let mut text = fs::read_to_string(&config).unwrap();
        text.push_str(&format!(
            "\n[repos.pack]\npath = \"{}\"\npublic = true\n",
            dir.display()
        ));
        fs::write(config, text).unwrap();
        Pack {
            dir,
            root,
            docs,
            program,
            later,
            merge,
            side,
        }
    }

    /// Write the manifest of packet `id`, as a cut would have.
    fn manifest(&self, id: &str, manifest: &Value) {
        let dir = self.ledger().join("manifests");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(format!("{id}.json")), manifest.to_string()).unwrap();
    }

    /// Record a miss of `kind` with `source` (a recall miss of `rules`, put
    /// down to `scan:deps`) on `item` of the packet `packet`, and return its id.
    fn add_miss(&self, packet: &str, kind: &str, source: &str, item: &str) -> String {
        let output = self.miss_add_item(
            packet,
            item,
            &["--kind", kind, "--source", source, "--cause", "scan:deps"],
        );
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        labeled(&output, "miss:")
    }

    /// `miss close` of `miss` with `args`, with `pack` as the pack.
    fn miss_close(&self, pack: &Pack, miss: &str, args: &[&str]) -> Output {
        self.command()
            .env("WEFORGE_NOW", CUT_AT)
            .env("WEFORGE_PACK_DIR", &pack.dir)
            .args(["miss", "close", miss])
            .args(args)
            .output()
            .unwrap()
    }

    /// The disposition `miss` was closed with in the ledger, if it was.
    fn closed_as(&self, miss: &str) -> Option<String> {
        self.miss_events()
            .iter()
            .find(|event| event["event"] == "close" && event["miss"] == miss)
            .map(|event| event["disposition"].as_str().unwrap().to_string())
    }
}

/// The manifest of a rerun that cut `pack_commit` of the pack and held `files`.
fn rerun(pack_commit: &str, binary_commit: &str, files: &[(&str, &str)]) -> Value {
    json!({
        "schema": 1, "packet": "rerun", "kind": "schema-and-rules",
        "pack_commit": pack_commit, "binary_commit": binary_commit,
        "city_commit": "none", "packets_toml_clean": true,
        "out_of_reach_readers_detected": false, "repos": {},
        "files": files.iter().map(|(repo, path)| json!({
            "repo": repo, "path": path, "slice": "rules",
        })).collect::<Vec<_>>(),
    })
}

const FIRST: &str = "pkt-20261218-first-01";
const RERUN: &str = "pkt-20261218-rerun-01";

/// A closing of `miss` as fixed at `fix` by the rerun `RERUN`.
fn fixed_by_rerun(fix: &str) -> [&str; 6] {
    [
        "--disposition",
        "fixed",
        "--fix-commit",
        fix,
        "--verified-rerun",
        RERUN,
    ]
}

#[test]
fn audit_lists_candidates_without_writing() {
    let repos = Repos::new();
    repos.with_method();
    let cut = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(cut.status.code(), Some(0), "{}", stderr(&cut));
    let packet = labeled(&cut, "packet:");
    let manifest = manifest_of(&cut);
    let files: Vec<(String, String)> = manifest["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|file| {
            (
                file["repo"].as_str().unwrap().to_string(),
                file["path"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(files.len() >= 2, "{files:?}");
    let (cited_repo, cited_path) = &files[0];

    let spec = repos.harness.root.path().join("spec.md");
    fs::write(
        &spec,
        format!(
            "# The design\n\nThe rule lives in `{cited_path}`.\n\
             The voice is plain [unverified].\n\
             The glossary has eight fields [unverified] and no more.\n\n\
             ## Mid-session asks\n\n- the voice passages\n- the old plan\n\n## Next\n\n- not an ask\n"
        ),
    )
    .unwrap();
    let before = snapshot(&repos.ledger());

    let output = repos
        .command()
        .args(["audit", &packet, "--spec"])
        .arg(&spec)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let found = lines(&output);
    assert!(
        found.contains("unverified: The voice is plain [unverified]."),
        "{found:?}"
    );
    assert!(
        found.contains("unverified: The glossary has eight fields [unverified] and no more."),
        "{found:?}"
    );
    assert!(found.contains("ask: the voice passages"), "{found:?}");
    assert!(found.contains("ask: the old plan"), "{found:?}");
    assert!(!found.contains("ask: not an ask"));
    assert!(
        found.contains(&format!("cited: {cited_repo}:{cited_path}")),
        "{found:?}"
    );
    for (repo, path) in files.iter().filter(|(_, path)| !spec_names(&spec, path)) {
        assert!(
            found.contains(&format!("uncited: {repo}:{path}")),
            "{found:?}"
        );
    }
    assert_eq!(
        found
            .iter()
            .filter(|line| line.starts_with("unverified:"))
            .count(),
        2
    );
    assert_eq!(
        found.iter().filter(|line| line.starts_with("ask:")).count(),
        2
    );
    // It writes nothing: no file under the ledger directory changed.
    assert_eq!(snapshot(&repos.ledger()), before);
    // A packet with no manifest, and a spec that is not there, are usage errors.
    let missing = repos
        .command()
        .args(["audit", "pkt-20261218-nothing-01", "--spec"])
        .arg(&spec)
        .output()
        .unwrap();
    assert_eq!(missing.status.code(), Some(2), "{}", stderr(&missing));
    let unread = repos
        .command()
        .args(["audit", &packet, "--spec", "/no/such/spec.md"])
        .output()
        .unwrap();
    assert_eq!(unread.status.code(), Some(2), "{}", stderr(&unread));
}

/// Whether the spec's text names `path`.
fn spec_names(spec: &Path, path: &str) -> bool {
    fs::read_to_string(spec).unwrap().contains(path)
}

/// Every file under `dir` with its bytes, to tell whether anything changed.
fn snapshot(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    fn walk(dir: &Path, found: &mut Vec<(PathBuf, Vec<u8>)>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    let mut found = Vec::new();
    walk(dir, &mut found);
    found.sort();
    found
}

#[test]
fn a_rerun_cut_before_the_fix_cannot_close() {
    let repos = Repos::new();
    let pack = repos.with_pack();
    repos.manifest(FIRST, &rerun(&pack.root, "unknown", &[]));
    let item = "site:site/glossary.toml";
    let miss = repos.add_miss(FIRST, "recall", "review-missing", item);
    let events = repos.miss_events().len();

    // Cut before the fix (the documentation fix follows the root): refused.
    repos.manifest(
        RERUN,
        &rerun(&pack.root, "unknown", &[("site", "site/glossary.toml")]),
    );
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(repos.miss_events().len(), events);

    // Cut after the fix, but without the item: refused.
    repos.manifest(
        RERUN,
        &rerun(&pack.later, "unknown", &[("site", "site/other.toml")]),
    );
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(repos.miss_events().len(), events);

    // Cut at the fix and holding the item: closes. A fix outside `src/` asks
    // nothing of the installed build, whatever it records.
    repos.manifest(
        RERUN,
        &rerun(&pack.docs, "unknown", &[("site", "site/glossary.toml")]),
    );
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(labeled(&output, "closed:"), format!("{miss} fixed"));
    assert_eq!(repos.closed_as(&miss).as_deref(), Some("fixed"));
    let event = repos.miss_events().pop().unwrap();
    assert_eq!(event["fix_commit"], pack.docs.as_str());
    assert_eq!(event["fix_repo"], "pack");
    assert_eq!(event["verified_rerun"], RERUN);

    // A rerun at a later commit that holds the item closes another miss.
    let other = repos.add_miss(FIRST, "recall", "recipe-diff", item);
    repos.manifest(
        RERUN,
        &rerun(&pack.later, "unknown", &[("site", "site/glossary.toml")]),
    );
    let output = repos.miss_close(&pack, &other, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    // `fixed` needs a fix commit and exactly one verification.
    let third = repos.add_miss(FIRST, "recall", "recipe-diff", item);
    for args in [
        vec!["--disposition", "fixed", "--verified-rerun", RERUN],
        vec!["--disposition", "fixed", "--fix-commit", pack.docs.as_str()],
        vec![
            "--disposition",
            "fixed",
            "--fix-commit",
            pack.docs.as_str(),
            "--verified-rerun",
            RERUN,
            "--verified-test",
            "a_test",
        ],
        vec![
            "--disposition",
            "fixed",
            "--fix-commit",
            "--oops",
            "--verified-rerun",
            RERUN,
        ],
    ] {
        let output = repos.miss_close(&pack, &third, &args);
        assert_eq!(
            output.status.code(),
            Some(2),
            "{args:?}: {}",
            stderr(&output)
        );
    }
}

#[test]
fn a_program_fix_needs_the_installed_build() {
    let repos = Repos::new();
    let pack = repos.with_pack();
    repos.manifest(FIRST, &rerun(&pack.root, "unknown", &[]));
    let held = [("site", "site/glossary.toml")];
    let item = "site:site/glossary.toml";

    // The program fix touches `src/`: the build must be at it or after it.
    let miss = repos.add_miss(FIRST, "recall", "review-missing", item);
    for (label, binary) in [
        ("an installed build before the fix", pack.docs.as_str()),
        ("an installed build that is unknown", "unknown"),
        ("an installed build that is none", "none"),
    ] {
        repos.manifest(RERUN, &rerun(&pack.later, binary, &held));
        let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.program));
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
    }
    repos.manifest(RERUN, &rerun(&pack.later, &pack.program, &held));
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.program));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));

    // A merge commit has no changed paths of its own: the merged branch's
    // `src/` change counts.
    let merged = repos.add_miss(FIRST, "recall", "review-missing", item);
    repos.manifest(RERUN, &rerun(&pack.merge, &pack.later, &held));
    let output = repos.miss_close(&pack, &merged, &fixed_by_rerun(&pack.merge));
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    repos.manifest(RERUN, &rerun(&pack.merge, &pack.merge, &held));
    let output = repos.miss_close(&pack, &merged, &fixed_by_rerun(&pack.merge));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(!pack.side.is_empty());
}

#[test]
fn a_precision_miss_closes_when_the_item_is_gone() {
    let repos = Repos::new();
    let pack = repos.with_pack();
    repos.manifest(FIRST, &rerun(&pack.root, "unknown", &[]));
    let miss = repos.add_miss(FIRST, "precision", "unused", "site:docs/site.md");

    repos.manifest(
        RERUN,
        &rerun(&pack.later, "unknown", &[("site", "docs/site.md")]),
    );
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(repos.closed_as(&miss), None);

    repos.manifest(
        RERUN,
        &rerun(&pack.later, "unknown", &[("site", "site/other.toml")]),
    );
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(repos.closed_as(&miss).as_deref(), Some("fixed"));
}

#[test]
fn a_closed_or_neutral_miss_does_not_close_by_rerun() {
    let repos = Repos::new();
    let pack = repos.with_pack();
    repos.manifest(FIRST, &rerun(&pack.root, "unknown", &[]));
    repos.manifest(
        RERUN,
        &rerun(&pack.later, "unknown", &[("site", "site/glossary.toml")]),
    );

    // A closed miss closes no more, by any disposition.
    let miss = repos.add_miss(FIRST, "recall", "review-missing", "site:site/glossary.toml");
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    let output = repos.miss_close(
        &pack,
        &miss,
        &["--disposition", "wontfix", "--reason", "late"],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(
        repos
            .miss_events()
            .iter()
            .filter(|event| event["event"] == "close")
            .count(),
        1
    );

    // A miss under a neutral description closes by a test or as `wontfix`.
    let neutral = repos.add_miss(
        FIRST,
        "recall",
        "designer-unverified",
        "the glossary's rule",
    );
    let output = repos.miss_close(&pack, &neutral, &fixed_by_rerun(&pack.docs));
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(repos.closed_as(&neutral), None);
    let output = repos.miss_close(&pack, &neutral, &["--disposition", "wontfix"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    let output = repos.miss_close(
        &pack,
        &neutral,
        &[
            "--disposition",
            "wontfix",
            "--reason",
            "the designer had it already",
        ],
    );
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(labeled(&output, "closed:"), format!("{neutral} wontfix"));
    let event = repos.miss_events().pop().unwrap();
    assert_eq!(event["reason"], "the designer had it already");
    assert!(event.get("verified_rerun").is_none());

    // The ledger lists them as closed, and an unknown miss is a usage error.
    let listed = repos.command().args(["miss", "list"]).output().unwrap();
    assert_eq!(listed.status.code(), Some(0), "{}", stderr(&listed));
    let found = lines(&listed);
    assert!(
        found.contains(&format!(
            "{miss} closed {FIRST} recall rules site:site/glossary.toml"
        )),
        "{found:?}"
    );
    let open = repos
        .command()
        .args(["miss", "list", "--open"])
        .output()
        .unwrap();
    assert!(lines(&open).is_empty());
    let unknown = repos.miss_close(
        &pack,
        "miss-20261218-999",
        &["--disposition", "wontfix", "--reason", "x"],
    );
    assert_eq!(unknown.status.code(), Some(2), "{}", stderr(&unknown));
}

#[test]
fn a_city_fix_needs_a_clean_packets_toml() {
    let repos = Repos::new();
    let pack = repos.with_pack();
    // The city is a repository of its own, with the fix in its history.
    git(&repos.city, &["init", "-q"]);
    commit_all(&repos.city, "the city");
    put(&repos.city, "orders/a.toml", "a = 1\n");
    commit_all(&repos.city, "an order, the fix");
    let fix = git(&repos.city, &["rev-parse", "HEAD"]);
    put(&repos.city, "orders/b.toml", "b = 1\n");
    commit_all(&repos.city, "a later order");
    let later = git(&repos.city, &["rev-parse", "HEAD"]);
    let before = git(&repos.city, &["rev-parse", "HEAD~2"]);

    repos.manifest(FIRST, &rerun(&pack.root, "unknown", &[]));
    let miss = repos.add_miss(FIRST, "recall", "review-missing", "site:site/glossary.toml");
    let city_rerun = |city_commit: &str, clean: bool| {
        let mut manifest = rerun(&pack.root, "unknown", &[("site", "site/glossary.toml")]);
        manifest["city_commit"] = json!(city_commit);
        manifest["packets_toml_clean"] = json!(clean);
        manifest
    };

    // A dirty `packets.toml` makes the recorded commit mean nothing.
    repos.manifest(RERUN, &city_rerun(&later, false));
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&fix));
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    // A clean one cut before the fix, or with no commit, does not either.
    for commit in [before.as_str(), "none"] {
        repos.manifest(RERUN, &city_rerun(commit, true));
        let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&fix));
        assert_eq!(
            output.status.code(),
            Some(3),
            "{commit}: {}",
            stderr(&output)
        );
    }
    assert_eq!(repos.closed_as(&miss), None);
    // Clean, and at or after the fix: closes.
    repos.manifest(RERUN, &city_rerun(&later, true));
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&fix));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(repos.miss_events().pop().unwrap()["fix_repo"], "city");
    // Named, the city is the same.
    let named = repos.add_miss(FIRST, "recall", "recipe-diff", "site:site/glossary.toml");
    repos.manifest(RERUN, &city_rerun(&fix, true));
    let mut args = fixed_by_rerun(&fix).to_vec();
    args.extend(["--fix-repo", "city"]);
    let output = repos.miss_close(&pack, &named, &args);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
}

#[test]
fn a_target_fix_checks_that_repository() {
    let repos = Repos::new();
    let pack = repos.with_pack();
    let site = repos.site.clone();
    let before = git(&site, &["rev-parse", "HEAD"]);
    put(&site, "site/fixed.toml", "[fixed]\n");
    commit_all(&site, "the fix");
    let fix = git(&site, &["rev-parse", "HEAD"]);

    repos.manifest(FIRST, &rerun(&pack.root, "unknown", &[]));
    let miss = repos.add_miss(FIRST, "recall", "review-missing", "site:site/glossary.toml");
    let site_rerun = |commit: Option<&str>| {
        let mut manifest = rerun(&pack.root, "unknown", &[("site", "site/glossary.toml")]);
        if let Some(commit) = commit {
            manifest["repos"] = json!({"site": {"commit": commit, "public": true}});
        }
        manifest
    };
    // The cut read `site` before the fix, or did not read it at all: refused.
    for commit in [Some(before.as_str()), None] {
        repos.manifest(RERUN, &site_rerun(commit));
        let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&fix));
        assert_eq!(
            output.status.code(),
            Some(3),
            "{commit:?}: {}",
            stderr(&output)
        );
    }
    // Named as another repository, `site` does not hold the fix's commit.
    repos.manifest(RERUN, &site_rerun(Some(&fix)));
    let mut args = fixed_by_rerun(&fix).to_vec();
    args.extend(["--fix-repo", "commons"]);
    let output = repos.miss_close(&pack, &miss, &args);
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    assert_eq!(repos.closed_as(&miss), None);
    // The cut read `site` at the fix: closes, and records the repository.
    let output = repos.miss_close(&pack, &miss, &fixed_by_rerun(&fix));
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(repos.miss_events().pop().unwrap()["fix_repo"], "site");
}

#[test]
fn a_test_closes_only_on_a_clean_checkout_with_the_fix() {
    let repos = Repos::new();
    let pack = repos.with_pack();
    repos.manifest(FIRST, &rerun(&pack.root, "unknown", &[]));
    let item = "site:site/glossary.toml";
    let cargo_log = repos.harness.root.path().join("cargo");
    let cargo = |result: &str| {
        stand_in(
            &repos.harness.bin.join("cargo"),
            &format!(
                "printf '%s\\n' \"$@\" > '{log}.args'\npwd > '{log}.cwd'\necho '{result}'\n",
                log = cargo_log.display()
            ),
        );
    };
    let passes = "test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 90 filtered out";
    let by_test = |fix: &str| {
        [
            "--disposition",
            "fixed",
            "--fix-commit",
            fix,
            "--verified-test",
            "a_fixed_behavior",
        ]
        .map(str::to_string)
    };
    let close = |miss: &str, fix: &str, more: &[&str]| {
        let mut args = by_test(fix).to_vec();
        args.extend(more.iter().map(|arg| arg.to_string()));
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        repos.miss_close(&pack, miss, &args)
    };
    let miss = repos.add_miss(FIRST, "recall", "review-missing", item);

    // Each of these refuses, and the test does not run where it says so.
    cargo(passes);
    fs::write(pack.dir.join("untracked.txt"), "x\n").unwrap();
    let output = close(&miss, &pack.docs, &[]);
    assert_eq!(
        output.status.code(),
        Some(3),
        "a dirty checkout: {}",
        stderr(&output)
    );
    assert!(!repos.harness.root.path().join("cargo.args").exists());
    fs::remove_file(pack.dir.join("untracked.txt")).unwrap();

    git(&pack.dir, &["checkout", "-q", "--detach", &pack.root]);
    let output = close(&miss, &pack.docs, &[]);
    assert_eq!(
        output.status.code(),
        Some(3),
        "a HEAD before the fix: {}",
        stderr(&output)
    );
    git(&pack.dir, &["checkout", "-q", "main"]);

    // A real fix, in a repository that is not the pack's: refused because the
    // test closes the pack's own fixes only, not because the commit is missing.
    put(&repos.site, "site/fixed.toml", "[fixed]\n");
    commit_all(&repos.site, "the fix");
    let site_fix = git(&repos.site, &["rev-parse", "HEAD"]);
    let output = close(&miss, &site_fix, &["--fix-repo", "site"]);
    assert_eq!(
        output.status.code(),
        Some(3),
        "a fix in another repository: {}",
        stderr(&output)
    );
    assert!(
        stderr(&output).contains("pack's repository"),
        "a fix in another repository: {}",
        stderr(&output)
    );
    assert!(!repos.harness.root.path().join("cargo.args").exists());

    for (label, result) in [
        (
            "no test ran",
            "test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 91 filtered out",
        ),
        (
            "a test failed",
            "test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 90 filtered out",
        ),
    ] {
        cargo(result);
        let output = close(&miss, &pack.docs, &[]);
        assert_eq!(
            output.status.code(),
            Some(3),
            "{label}: {}",
            stderr(&output)
        );
    }
    assert_eq!(repos.closed_as(&miss), None);

    // A clean checkout holding the fix, and one passing test: closes.
    cargo(passes);
    let output = close(&miss, &pack.docs, &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(repos.closed_as(&miss).as_deref(), Some("fixed"));
    let event = repos.miss_events().pop().unwrap();
    assert_eq!(event["verified_test"], "a_fixed_behavior");
    assert_eq!(event["fix_repo"], "pack");
    let args = fs::read_to_string(repos.harness.root.path().join("cargo.args")).unwrap();
    assert_eq!(
        args.lines().collect::<Vec<_>>(),
        [
            "test",
            "--test",
            "packet",
            "--",
            "--exact",
            "a_fixed_behavior"
        ]
    );
    let cwd = fs::read_to_string(repos.harness.root.path().join("cargo.cwd")).unwrap();
    assert_eq!(
        fs::canonicalize(cwd.trim()).unwrap(),
        fs::canonicalize(&pack.dir).unwrap()
    );
    assert!(!pack.later.is_empty());
}

#[test]
fn stats_keep_recall_and_precision_apart() {
    let repos = Repos::new();
    let line = |id: &str, kind: &str, files: u64, cut_at: &str| json!({"packet": id, "kind": kind, "files_count": files, "cut_at": cut_at});
    let packets = [
        line(
            "pkt-20261201-a-01",
            "schema-and-rules",
            4,
            "2026-12-01T10:00:00Z",
        ),
        line(
            "pkt-20261217-b-01",
            "formulation",
            10,
            "2026-12-17T10:00:00Z",
        ),
        line(
            "pkt-20261218-c-01",
            "schema-and-rules",
            5,
            "2026-12-18T10:00:00Z",
        ),
    ];
    fs::create_dir_all(repos.ledger()).unwrap();
    fs::write(
        repos.ledger().join("packets.jsonl"),
        packets
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>(),
    )
    .unwrap();
    for packet in &packets {
        repos.manifest(
            packet["packet"].as_str().unwrap(),
            &rerun("none", "none", &[]),
        );
    }
    let add = |packet: &str, kind: &str, source: &str, material: &str, causes: &[&str]| {
        let mut args = vec!["--kind", kind, "--source", source, "--item", "site:x.toml"];
        for cause in causes {
            args.extend(["--cause", cause]);
        }
        let output = repos
            .command()
            .env("WEFORGE_NOW", CUT_AT)
            .args(["miss", "add", packet, "--material", material])
            .args(args)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        labeled(&output, "miss:")
    };
    add(
        "pkt-20261201-a-01",
        "recall",
        "review-missing",
        "rules",
        &["scan:deps", "config:packets"],
    );
    add(
        "pkt-20261217-b-01",
        "recall",
        "recipe-diff",
        "rules",
        &["scan:deps"],
    );
    add(
        "pkt-20261217-b-01",
        "recall",
        "recipe-diff",
        "reading-list",
        &["scan:reading-list"],
    );
    add(
        "pkt-20261217-b-01",
        "precision",
        "unused",
        "enforcing-code",
        &["select:matrix"],
    );
    let fixed = add(
        "pkt-20261218-c-01",
        "precision",
        "unused",
        "rules",
        &["select:matrix", "scan:deps"],
    );
    // Close one, so that it is no longer open.
    let closed = repos
        .command()
        .env("WEFORGE_NOW", CUT_AT)
        .args([
            "miss",
            "close",
            &fixed,
            "--disposition",
            "wontfix",
            "--reason",
            "kept on purpose",
        ])
        .output()
        .unwrap();
    assert_eq!(closed.status.code(), Some(0), "{}", stderr(&closed));

    let stats = |args: &[&str]| {
        repos
            .command()
            .env("WEFORGE_NOW", "2026-12-19T10:00:00Z")
            .arg("stats")
            .args(args)
            .output()
            .unwrap()
    };
    let output = stats(&[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let found = lines(&output);
    for expected in [
        "packet pkt-20261201-a-01 schema-and-rules files=4 recall_misses=1 precision_misses=0 precision_ratio=0.00",
        "packet pkt-20261217-b-01 formulation files=10 recall_misses=2 precision_misses=1 precision_ratio=0.10",
        "packet pkt-20261218-c-01 schema-and-rules files=5 recall_misses=0 precision_misses=1 precision_ratio=0.20",
        "recall rules 2",
        "recall reading-list 1",
        "cause scan:deps packets=3 misses=3",
    ] {
        assert!(found.contains(expected), "{expected}\n{found:?}");
    }
    // Precision's material is not recall's: `enforcing-code` was never lacked.
    assert!(
        !found
            .iter()
            .any(|line| line.starts_with("recall enforcing-code"))
    );
    // Causes come in order of the packets they recur in, then by name.
    let ordered = |output: &Output, prefix: &str| -> Vec<String> {
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| line.starts_with(prefix))
            .map(str::to_string)
            .collect()
    };
    assert_eq!(
        ordered(&output, "cause "),
        [
            "cause scan:deps packets=3 misses=3",
            "cause select:matrix packets=2 misses=2",
            "cause config:packets packets=1 misses=1",
            "cause scan:reading-list packets=1 misses=1",
        ]
    );
    // The open misses are the ones not closed.
    assert_eq!(ordered(&output, "open ").len(), 4);
    assert!(
        !ordered(&output, "open ")
            .iter()
            .any(|line| line.contains(&fixed))
    );
    // Nothing sums the two.
    assert!(!found.iter().any(|line| line.contains("total")));

    // `--json` gives the same as one object.
    let output = stats(&["--json"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let keys: BTreeSet<&str> = report
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        BTreeSet::from(["packets", "recall_by_material", "causes", "open_misses"])
    );
    let second = &report["packets"][1];
    assert_eq!(second["packet"], "pkt-20261217-b-01");
    assert_eq!(second["recall_misses"], 2);
    assert_eq!(second["precision_misses"], 1);
    assert_eq!(second["precision_ratio"], 0.1);
    let packet_keys: BTreeSet<&str> = second
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        packet_keys,
        BTreeSet::from([
            "packet",
            "kind",
            "files",
            "recall_misses",
            "precision_misses",
            "precision_ratio"
        ])
    );
    assert_eq!(
        report["recall_by_material"],
        json!({"rules": 2, "reading-list": 1})
    );
    assert_eq!(
        report["causes"][0],
        json!({"cause": "scan:deps", "packets": 3, "misses": 3})
    );
    assert_eq!(report["open_misses"].as_array().unwrap().len(), 4);

    // `--kind` keeps one kind's packets and their misses; `--since` the recent.
    let output = stats(&["--kind", "formulation"]);
    let only = lines(&output);
    assert!(
        only.iter()
            .any(|line| line.starts_with("packet pkt-20261217-b-01 "))
    );
    assert!(
        !only
            .iter()
            .any(|line| line.contains("pkt-20261201-a-01") || line.contains("pkt-20261218-c-01"))
    );
    assert!(only.contains("cause scan:deps packets=1 misses=1"));
    let output = stats(&["--since", "3d"]);
    let recent = lines(&output);
    assert!(!recent.iter().any(|line| line.contains("pkt-20261201-a-01")));
    assert!(
        recent
            .iter()
            .any(|line| line.starts_with("packet pkt-20261218-c-01 "))
    );
    assert!(recent.contains("cause scan:deps packets=2 misses=2"));
    let output = stats(&["--since", "30"]);
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    // A window too long to hold in seconds reaches back past every cut.
    let output = stats(&["--since", "999999999999999999d"]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert!(
        lines(&output)
            .iter()
            .any(|line| line.starts_with("packet pkt-20261201-a-01 "))
    );
}

#[test]
fn the_pack_commit_is_the_factory_s_in_a_city_with_the_link() {
    let repos = Repos::new();
    repos.with_method();
    let factory = repos.harness.root.path().join("factory");
    let revision = "f".repeat(40);
    put(
        &factory,
        "share/weforge-factory/release.toml",
        &format!("revision = \"{revision}\"\n"),
    );
    std::os::unix::fs::symlink(&factory, repos.city.join("factory")).unwrap();

    let output = repos.build("schema-and-rules", "site", &["site"], &["--slug", "demo"]);

    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    assert_eq!(manifest_of(&output)["pack_commit"], revision.as_str());
}

/// The estimate the program holds a packet to: a token for every four bytes of
/// ASCII and one for every other character.
fn estimated(parts: &[String]) -> u64 {
    parts
        .iter()
        .map(|part| {
            let ascii = part.bytes().filter(u8::is_ascii).count() as u64;
            ascii.div_ceil(4) + part.chars().filter(|c| !c.is_ascii()).count() as u64
        })
        .sum()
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
    repos.with_method();
    put(&repos.site, "site/big.md", &"word ".repeat(180_000));
    commit_all(&repos.site, "Add a large file");
    repos.question("What does `site/big.md` decide?\n");

    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let parts = parts_of(&output);
    assert!(estimated(&parts) <= 200_000, "{}", estimated(&parts));

    let manifest = manifest_of(&output);
    let big = site_file("site/big.md");
    assert!(!named_under(&manifest, "files").contains(&big));
    let left = manifest["left_out"].as_array().unwrap();
    assert_eq!(named_under(&manifest, "left_out"), [big]);
    assert_eq!(left[0]["est_tokens"], 225_000);
    assert_eq!(left[0]["slice"], "changed-target");
    assert_eq!(left[0]["reason"], "over the packet's size");

    // The designer is told, and the summary names the largest sources.
    let text = parts.concat();
    assert!(text.contains("### Left out"), "{text}");
    assert!(
        text.contains("- site:site/big.md [changed-target]"),
        "{text}"
    );
    assert!(!text.contains("=== FILE: site:site/big.md"));
    // What did fit is carried: the small files after the large one too.
    assert!(named_under(&manifest, "files").contains(&site_file("AGENTS.md")));
    let warnings = labeled(&output, "warnings:");
    for words in [
        "200000 tokens",
        "1 file(s)",
        "site:site/big.md (est. 225000)",
    ] {
        assert!(warnings.contains(words), "{words}: {warnings}");
    }
}

#[test]
fn the_size_takes_the_direct_hits_first_and_then_the_plans_order() {
    let repos = Repos::new();
    repos.with_method();
    // About 10,000 tokens each.
    for name in ["a", "b", "c"] {
        put(
            &repos.site,
            &format!("big/{name}.md"),
            &"word ".repeat(8_000),
        );
    }
    commit_all(&repos.site, "Add three files");
    repos.scanned("schema-and-rules", "site", &["site"], &[]);
    repos.write_stores();
    let plan = ranked(&[("big/c.md", 3), ("big/a.md", 2), ("big/b.md", 3)]);

    let whole = repos.assemble(&repos.out(), &plan, "site", &[]);
    assert_eq!(whole.status.code(), Some(0), "{}", stderr(&whole));
    let manifest = manifest_of(&whole);
    assert!(named_under(&manifest, "left_out").is_empty());
    assert!(!parts_of(&whole).concat().contains("### Left out"));
    let hits: Vec<_> = named_under(&manifest, "files")
        .into_iter()
        .filter(|(_, path)| !path.starts_with("big/"))
        .collect();
    assert!(!hits.is_empty());

    // Room for two of the three: rank 2 first, then the plan's first at rank 3.
    let limit = estimated(&parts_of(&whole)) - 6_000;
    let cut = repos.assemble(
        &repos.out(),
        &plan,
        "site",
        &["--max-tokens", &limit.to_string()],
    );
    assert_eq!(cut.status.code(), Some(0), "{}", stderr(&cut));
    let manifest = manifest_of(&cut);
    assert_eq!(named_under(&manifest, "left_out"), [site_file("big/b.md")]);
    let files = named_under(&manifest, "files");
    for hit in &hits {
        assert!(files.contains(hit), "{hit:?}");
    }
    assert!(estimated(&parts_of(&cut)) <= limit);
}

#[test]
fn a_file_two_slices_name_is_carried_once_and_never_also_left_out() {
    let repos = Repos::new();
    repos.with_method();
    // About 10,000 tokens.
    put(&repos.site, "big/a.md", &"word ".repeat(8_000));
    commit_all(&repos.site, "Add a file");
    repos.question("What does `big/a.md` decide?\n");
    repos.scanned("schema-and-rules", "site", &["site"], &[]);
    repos.write_stores();
    // The scan holds the file as a direct hit under another slice.
    let plan = ranked(&[("big/a.md", 1)]);
    let big = site_file("big/a.md");

    let whole = repos.assemble(&repos.out(), &plan, "site", &[]);
    assert_eq!(whole.status.code(), Some(0), "{}", stderr(&whole));
    let carried = |manifest: &Value, key: &str| {
        named_under(manifest, key)
            .into_iter()
            .filter(|file| *file == big)
            .count()
    };
    // A cut that fits holds it under both.
    assert_eq!(carried(&manifest_of(&whole), "files"), 2);

    // Room for the file once, and not twice.
    let limit = estimated(&parts_of(&whole)) - 5_000;
    let cut = repos.assemble(
        &repos.out(),
        &plan,
        "site",
        &["--max-tokens", &limit.to_string()],
    );
    assert_eq!(cut.status.code(), Some(0), "{}", stderr(&cut));
    let manifest = manifest_of(&cut);
    assert_eq!(carried(&manifest, "files"), 1);
    assert_eq!(carried(&manifest, "left_out"), 0);
    let text = parts_of(&cut).concat();
    assert_eq!(text.matches("=== FILE: site:big/a.md").count(), 1);
    assert!(!text.contains("### Left out"));
    // The copy kept is the one the taking order reaches first: the plan's.
    let slice = |manifest: &Value| {
        manifest["files"]
            .as_array()
            .unwrap()
            .iter()
            .find(|file| file["path"] == "big/a.md")
            .unwrap()["slice"]
            .clone()
    };
    assert_eq!(slice(&manifest), "domain-concept");

    let held_to = |plan: &Value, limit: u64| {
        let limit = limit.to_string();
        let output = repos.assemble(&repos.out(), plan, "site", &["--max-tokens", &limit]);
        assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
        let manifest = manifest_of(&output);
        assert_eq!(carried(&manifest, "files"), 1, "{manifest}");
        assert_eq!(named_under(&manifest, "left_out"), [], "{manifest}");
        let text = parts_of(&output).concat();
        assert_eq!(text.matches("=== FILE: site:big/a.md").count(), 1);
        assert!(!text.contains("### Left out"));
    };
    // The smallest limit at which the file under one slice alone is carried
    // with everything else.
    let mut solo = plan.clone();
    solo["items"][0]["slice"] = "changed-target".into();
    let fits = |limit: u64| {
        let limit = limit.to_string();
        let output = repos.assemble(&repos.out(), &solo, "site", &["--max-tokens", &limit]);
        output.status.success() && named_under(&manifest_of(&output), "left_out").is_empty()
    };
    let once = estimated(&parts_of(&cut));
    let (mut short, mut enough) = (once - 5_000, once + 5_000);
    while enough - short > 1 {
        let middle = short.midpoint(enough);
        if fits(middle) {
            enough = middle;
        } else {
            short = middle;
        }
    }
    // What fits once every file is taken once is carried: no room is kept for
    // a list of files left out.
    held_to(&plan, enough);
    // A range that is the whole file is the same lines.
    let mut ranged = plan.clone();
    ranged["items"].as_array_mut().unwrap().push(json!(
        {"repo": "site", "path": "big/a.md", "slice": "reading-list", "rank": 1,
         "reason": "Named.", "lines": "1-1"}
    ));
    held_to(&ranged, enough + 5_000);
}

#[test]
fn the_size_counts_a_character_that_is_not_ascii_as_a_token() {
    let repos = Repos::new();
    repos.with_method();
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
fn a_size_that_cannot_be_kept_is_refused_and_the_limit_only_lowers() {
    let repos = Repos::new();
    repos.with_method();
    let output = repos.build(
        "schema-and-rules",
        "site",
        &["site"],
        &["--max-tokens", "50"],
    );
    assert_eq!(output.status.code(), Some(3), "{}", stderr(&output));
    for words in ["50", "standing decisions", "method"] {
        assert!(
            stderr(&output).contains(words),
            "{words}: {}",
            stderr(&output)
        );
    }
    repos.assert_nothing_written("a size under the front matter");

    repos.write_stores();
    let output = repos.build(
        "schema-and-rules",
        "site",
        &["site"],
        &["--max-tokens", "200001"],
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("200000"), "{}", stderr(&output));
    repos.assert_nothing_written("a size over the limit");
}

#[test]
fn a_packet_is_at_most_ten_files() {
    let repos = Repos::new();
    repos.with_method();
    for number in 0..12 {
        put(&repos.site, &format!("many/{number:02}.md"), "One.\n");
    }
    commit_all(&repos.site, "Add twelve files");
    repos.question("Read `many/*.md`.\n");
    let output = repos.build(
        "schema-and-rules",
        "site",
        &["site"],
        &["--max-file-bytes", "1"],
    );
    assert_eq!(output.status.code(), Some(2), "{}", stderr(&output));
    assert!(stderr(&output).contains("10"), "{}", stderr(&output));
    repos.assert_nothing_written("more than ten parts");
}

#[test]
fn a_pattern_the_matcher_cannot_read_is_named_and_the_rest_of_the_reply_is_used() {
    let repos = Repos::new();
    repos.with_method();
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
    // The ledger's line counts them and, as with the files, lists none.
    let line: Value = serde_json::from_str(
        fs::read_to_string(repos.ledger().join("packets.jsonl"))
            .unwrap()
            .trim(),
    )
    .unwrap();
    assert_eq!(line["unreadable_count"], 2);
    assert!(line.get("unreadable").is_none());
    let warnings = labeled(&output, "warnings:");
    for pattern in ["site:site/wheel/[1-4]-*.toml", "site:site/{unclosed"] {
        assert!(warnings.contains(pattern), "{pattern}: {warnings}");
    }
    assert_eq!(
        manifest["unreadable"],
        json!([
            {"repo": "site", "pattern": "site/wheel/[1-4]-*.toml"},
            {"repo": "site", "pattern": "site/{unclosed"},
        ])
    );
}

#[test]
fn a_reply_the_cut_refuses_is_kept_beside_the_ledger() {
    let repos = Repos::new();
    repos.with_method();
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
    repos.with_method();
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
        outside_the_files(&parts_of(&output).concat()),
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
    assert!(parts_of(&output).concat().contains("the infrastructure?"));
}

#[test]
fn a_private_name_in_the_slug_is_refused_and_a_private_cut_keeps_names() {
    let repos = Repos::new();
    repos.with_method();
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
    assert!(parts_of(&output).concat().contains("reach infra?"));
}

#[test]
fn a_scan_and_its_standing_decisions_name_no_private_repository_on_a_public_cut() {
    let repos = Repos::new();
    repos.with_method();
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
    let packet = parts_of(&output).concat();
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
    repos.with_method();
    let base = repos.harness.root.path().display().to_string();
    reconfigure(
        &repos,
        &format!("derivation_method_file = \"{base}/pkgs/method/derivation.md\""),
        &format!(
            "[repos.secret-ops]\npath = \"{base}/secret-ops\"\npublic = false\n\
             [repos.infra-config]\npath = \"{base}/infra-config\"\npublic = false\n"
        ),
    );
    // `infra-config` does not end at a word here, `infra` does.
    repos.question("What of infra-configs?\n");
    let output = repos.build("schema-and-rules", "site", &["site"], &[]);
    assert_eq!(output.status.code(), Some(0), "{}", stderr(&output));
    let packet = parts_of(&output).concat();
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
    repos.with_method();
    let mut scan = repos.scanned("schema-and-rules", "site", &["site"], &[]);
    scan["history"] = json!([{"repo": "infra", "lines": ["abc1234 Fix the layout"]}]);
    fs::write(repos.out(), scan.to_string()).unwrap();
    repos.write_stores();
    let output = repos.assemble(&repos.out(), &ranked(&[("docs/site.md", 1)]), "site", &[]);
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(!repos.ledger().exists());
}
