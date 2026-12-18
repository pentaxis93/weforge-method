//! `weforge-packet`'s frame: the command line, its `packets.toml` reader and the
//! launcher `commands/packet/run.sh`. Every scenario runs the built program or
//! the launcher over a city of its own in a temporary directory; none reads the
//! operator's home or runs a model. The repositories' names are invented.

mod support;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use support::{Harness, stand_in};
use weforge_method::packet::Env;
use weforge_method::packet::config::{Config, sha256_hex};
use weforge_method::packet::inventory::{Pinned, Reach};
use weforge_method::packet::matrix::{Deps, Kind, Matrix, Method, ReadingLists, Rules};
use weforge_method::packet::redact::Redactor;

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
fn a_subcommand_not_built_yet_says_so_and_exits_1() {
    let cut = Cut::new(SITE);
    let output = cut
        .command()
        .arg("--city")
        .arg(&cut.city)
        .arg("stats")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    assert!(stderr(&output).contains("stats is not built yet"));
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
        let [site, commons, infra, workings] =
            ["site", "commons", "infra", "workings"].map(|name| {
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
        commit_all(&infra, "Start infra");

        put(&workings, "AGENTS.md", "Rules of the workings.\n");
        put(&workings, "research/r.md", "Research.\n");
        for (name, stage) in [("published-one", "published"), ("draft-one", "built")] {
            put(
                &workings,
                &format!("workings/{name}/working.toml"),
                &format!("stage = \"{stage}\"\n"),
            );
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
        fs::write(
            repos.city.join("capacity.toml"),
            "[groups.middleweight]\nmodels = [\"model-mid\"]\n",
        )
        .unwrap();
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
            "[[rigs]]\nname = \"site\"\nprefix = \"ab\"\n",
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
        assert_eq!(repo["branch"], "main", "{name}");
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
    assert_eq!(pinned.branch, "main");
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

#[test]
fn the_history_of_the_questions_paths_is_recorded_when_the_row_asks() {
    let repos = Repos::new();
    repos.question("Rename the function in `tools/site/src/other.rs`.\n");
    let scan = repos.scanned("rename-or-cutover", "site", &["site"], &[]);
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
