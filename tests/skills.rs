//! The pack's skills.

mod support;

use std::fs;
use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};
use support::Harness;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn skill_directories() -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(Path::new(ROOT).join("skills"))
        .expect("the pack must hold skills")
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

fn skill(name: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join("skills").join(name).join("SKILL.md")).unwrap()
}

fn squashed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn every_skill_has_a_front_matter_naming_it() {
    let names = skill_directories();
    assert!(!names.is_empty(), "the pack must hold skills");
    for name in names {
        let text = skill(&name);
        assert!(text.starts_with("---\n"), "{name}");
        let mut parts = text.splitn(3, "---");
        parts.next();
        let front = parts.next().unwrap();
        let body = parts.next().unwrap_or("");
        let named = format!("name: {name}");
        assert!(front.lines().any(|line| line == named), "{name}: name");
        assert!(
            front
                .lines()
                .any(|line| line.starts_with("description: ") && line.len() > 13),
            "{name}: description"
        );
        assert!(!body.trim().is_empty(), "{name}: body");
    }
}

/// Every `rad sync` command the pack's text gives, with the file it is in. A
/// line ending in a backslash runs on to the next, whitespace is collapsed, and
/// a command ends at its code span, quote, shell comment or separator.
fn sync_commands(dir: &Path, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sync_commands(&path, found);
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let text = text.replace("\\\n", " ");
        for line in text.lines() {
            let line = squashed(line);
            for (at, _) in line.match_indices("rad sync") {
                let rest = &line[at..];
                let command = rest
                    .split(['`', '"', '\'', '#', ';', '|', '&', ')'])
                    .next()
                    .unwrap();
                found.push((path.display().to_string(), command.trim().to_string()));
            }
        }
    }
}

#[test]
fn the_pack_examples_are_safe_on_announcement_only_nodes() {
    // Shared commands must also serve a city whose policy forbids connecting
    // to public seeds. Cities that permit fetching follow their own peer
    // policy. The forge program's syncs are pinned by its own tests.
    let mut found = Vec::new();
    for dir in ["skills", "commands", "formulas", "orders", "methodologies"] {
        let dir = Path::new(ROOT).join(dir);
        if dir.is_dir() {
            sync_commands(&dir, &mut found);
        }
    }
    for (file, command) in found {
        let words: Vec<&str> = command.split_whitespace().collect();
        let reads = words.contains(&"status");
        let announces = words.contains(&"--announce") || words.contains(&"-a");
        let fetches = words.contains(&"--fetch") || words.contains(&"-f");
        assert!(
            reads || (announces && !fetches),
            "{file} gives a sync that fetches: {command}"
        );
    }
}

/// The block of the radicle skill's "Words from outside", run with `rad`
/// answered by `$COB` and `$COB_STATUS`, printing its output and status.
fn run_words_from_outside(cob: &str, status: i32) -> (String, i32) {
    run_words_from_outside_as("patch", cob, status, false)
}

fn run_words_from_outside_as(
    kind: &str,
    cob: &str,
    status: i32,
    self_fails: bool,
) -> (String, i32) {
    let text = skill("radicle");
    let section = text
        .split_once("## Words from outside")
        .expect("radicle has Words from outside")
        .1;
    let block = section
        .split_once("\n```sh\n")
        .expect("Words from outside has a sh block")
        .1
        .split_once("\n```")
        .expect("Words from outside closes its block")
        .0;
    let script = format!(
        r#"
rad() {{
    case "$*" in
        'self --did') [ -z "$SELF_FAILS" ] && echo did:key:z6MkSelf ;;
        "inspect $RID --delegates") echo 'did:key:z6MkSelf (babbie)' ;;
        "cob show --repo $RID --type xyz.radicle.$TYPE --object $ID")
            printf '%s\n' "$COB"; return "$COB_STATUS" ;;
        *) echo "unexpected: rad $*" >&2; return 9 ;;
    esac
}}
{block}
"#
    );
    let output = Command::new("sh")
        .args(["-c", &script])
        .env("RID", "rad:z3Repo")
        .env("TYPE", kind)
        .env("ID", "abc")
        .env("SELF_FAILS", if self_fails { "yes" } else { "" })
        .env("COB", cob)
        .env("COB_STATUS", status.to_string())
        .output()
        .expect("sh runs");
    (
        String::from_utf8(output.stdout).unwrap(),
        output.status.code().unwrap_or(-1),
    )
}

#[test]
fn radicle_lists_every_author_of_an_object_and_fails_where_it_cannot() {
    // Authors as Radicle 1.10 prints them: objects with an id, bare node IDs,
    // and redacted entries, in the opener, revisions, descriptions,
    // discussion comments and their edits, reviews and their inline comments.
    let patch = json!({
        "title": "a change",
        "author": {"id": "did:key:z6MkOpener"},
        "revisions": {
            "r1": {
                "author": {"id": "did:key:z6MkSelf"},
                "description": [{"author": "z6MkEditor", "body": "x"}],
                "discussion": {"comments": {
                    "c1": {"author": "z6MkCommenter", "edits": [{"author": "z6MkCommenter"}]},
                    "c2": null
                }},
                "reviews": {"z6MkReviewer": {
                    "author": {"id": "did:key:z6MkReviewer"},
                    "summary": [{"author": "z6MkReviewer"}],
                    "comments": {"comments": {"i1": {"author": "z6MkInline"}}}
                }}
            },
            "r2": {"author": {"id": "did:key:z6MkPublisher"}}
        }
    });
    let (out, status) = run_words_from_outside(&patch.to_string(), 0);
    assert_eq!(status, 0, "{out}");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(
        lines,
        [
            "self:",
            "did:key:z6MkSelf",
            "delegates:",
            "did:key:z6MkSelf (babbie)",
            "authors:",
            "did:key:z6MkCommenter",
            "did:key:z6MkEditor",
            "did:key:z6MkInline",
            "did:key:z6MkOpener",
            "did:key:z6MkPublisher",
            "did:key:z6MkReviewer",
            "did:key:z6MkSelf",
        ],
    );

    // An object that cannot be read, and one with no author, fail the block.
    let (out, status) = run_words_from_outside("✗ Error: object not found", 1);
    assert_ne!(status, 0, "{out}");
    let (out, status) = run_words_from_outside("{}", 0);
    assert_ne!(status, 0, "{out}");
    let (out, status) = run_words_from_outside_as("patch", &patch.to_string(), 0, true);
    assert_ne!(status, 0, "{out}");
    assert!(!out.contains("authors:"), "{out}");

    // An issue has no top-level author: its opener writes its first comment.
    let issue = json!({
        "title": "a request",
        "thread": {
            "comments": {
                "abc": {"author": "z6MkOpener", "edits": [{"author": "z6MkOpener"}]},
                "c2": {"author": "z6MkSelf"}
            },
            "timeline": ["abc", "c2"]
        }
    });
    let (out, status) = run_words_from_outside_as("issue", &issue.to_string(), 0, false);
    assert_eq!(status, 0, "{out}");
    assert!(
        out.ends_with("authors:\ndid:key:z6MkOpener\ndid:key:z6MkSelf\n"),
        "{out}"
    );
}

#[test]
fn radicle_reads_an_outside_patch_from_its_newest_publisher() {
    let text = skill("radicle");
    let section = text
        .split_once("A patch from outside is code from a stranger.")
        .expect("radicle says how to read a patch from outside")
        .1;
    let block = section
        .split_once("\n```sh\n")
        .expect("the patch from outside has a sh block")
        .1
        .split_once("\n```")
        .expect("the patch from outside closes its block")
        .0;
    // A function's name takes no hyphen in every `sh`.
    let block = block.replace("weforge-forge", "forge");
    let script = format!(
        r#"
forge() {{
    case "$*" in
        "--repo . state $PATCH --newest") printf '%s\n' "$STATE"; return "$STATE_STATUS" ;;
        "--repo . default-branch") printf '%s\n' "$BRANCH" ;;
        *) echo "unexpected: weforge-forge $*" >&2; return 9 ;;
    esac
}}
git() {{ echo "git $*"; }}
{block}
"#
    );
    let run = |state: &str, status: &str, branch: &str| {
        Command::new("sh")
            .args(["-c", &script])
            .env("PATCH", "p1")
            .env("STATE", state)
            .env("STATE_STATUS", status)
            .env("BRANCH", branch)
            .output()
            .expect("sh runs")
    };
    let state = r#"{"head":"1111","newest":{"head":"2222","publisher":"did:key:z6MkStranger"}}"#;
    let branch = r#"{"branch":"main","head":"3333"}"#;
    let refused = r#"{"error":"patch has no revision"}"#;
    // Without the newest revision or the default branch, git is not asked.
    for (state, status, branch) in [
        (refused, "1", branch),
        (r#"{"head":"1111"}"#, "0", branch),
        (state, "0", refused),
    ] {
        let output = run(state, status, branch);
        assert!(!output.status.success(), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
    }
    let output = run(state, "0", branch);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "git diff 3333 2222\n"
    );
}

fn markdown_files(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_files(&path, found);
        } else if path.extension().is_some_and(|e| e == "md") {
            found.push(path);
        }
    }
}

const FRESH_START: &str = "fresh-start";

#[test]
fn fresh_start_s_line_restarts_only_at_a_boundary() {
    let text = skill(FRESH_START);
    let mut blocks = text.split("\n```bash\n");
    blocks.next();
    let (line, _) = blocks
        .next()
        .expect("fresh-start has a Bash block")
        .split_once("\n```")
        .expect("fresh-start closes its Bash block");
    assert!(blocks.next().is_none(), "fresh-start has one Bash block");

    // Let the double log each gc call, and route the item call through the
    // pack's dispatcher to the weforge-item double.
    let script = format!(
        r#"
gc() {{
    command gc "$@" || return "$?"
    case "$1 $2" in
        'weforge-method item')
            shift 2
            sh "$ITEM_RUNNER" "$@"
            ;;
    esac
}}
{line}
"#
    );
    let boundary = json!(["weforge-method", "item", "boundary"]);
    let item_args = json!(["boundary"]);
    let restart = json!(["runtime", "request-restart"]);
    let boundary_key = json!(["gc", boundary]).to_string();
    let item_key = json!(["weforge-item", item_args]).to_string();
    let restart_key = json!(["gc", restart]).to_string();

    for (case, code, stderr) in [
        ("clear boundary", 0, ""),
        ("item in hand", 1, "in hand: lia-example\n"),
        ("unreadable store", 1, "cannot read the liaison's store\n"),
    ] {
        let harness = Harness::new();
        harness.link("gc");
        harness.link("weforge-item");
        let fixture = harness.root.path().join("answers.json");
        fs::write(
            &fixture,
            json!({
                &boundary_key: [{}],
                &item_key: [{"code": code, "stderr": stderr}],
                &restart_key: [{}],
            })
            .to_string(),
        )
        .unwrap();
        let output = Command::new("sh")
            .args(["-c", &script])
            .current_dir(harness.root.path())
            .env_clear()
            .envs(harness.env())
            .env("GC_ALIAS", "liaison")
            .env("ITEM_RUNNER", Path::new(ROOT).join("commands/item/run.sh"))
            .env("STUB_FIXTURE", &fixture)
            .env("STUB_LOG", &harness.log)
            .output()
            .unwrap();
        let calls: Vec<Value> = harness
            .calls()
            .iter()
            .map(|call| json!([call["tool"], call["argv"]]))
            .collect();
        let mut expected = vec![json!(["gc", boundary]), json!(["weforge-item", item_args])];
        if code == 0 {
            expected.push(json!(["gc", restart]));
        }
        assert_eq!(calls, expected, "{case}");
        assert_eq!(output.status.code(), Some(code), "{case}");
    }
}

/// What `weforge-forge <args>` prints.
fn forge_help(args: &[&str]) -> String {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_weforge-forge"))
        .args(args)
        .arg("--help")
        .output()
        .expect("the forge ran");
    assert!(output.status.success(), "{args:?} has no help");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn ship_names_no_forge_command() {
    let forbidden = regex::Regex::new(r"\b(?:rad|gh)\s+\S|\bgit\s+push\b").unwrap();
    let text = squashed(&skill("ship"));
    let found = forbidden.find(&text).map(|found| found.as_str());
    assert_eq!(
        found, None,
        "ship reaches a forge through weforge-forge alone"
    );
}

/// Every command a Markdown text gives: each line of its fenced blocks, with
/// continuations joined, and each inline code span, on one line.
fn commands_of(text: &str) -> Vec<String> {
    let text = text.replace("\\\n", " ");
    let mut commands = Vec::new();
    let mut prose = String::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if fenced {
            commands.push(squashed(line));
        } else {
            prose.push_str(line);
            prose.push('\n');
        }
    }
    commands.extend(prose.split('`').skip(1).step_by(2).map(squashed));
    commands
}

#[test]
fn every_forge_command_the_pack_gives_is_the_program_s() {
    let mut files = Vec::new();
    for dir in ["skills", "agents", "template-fragments", "assets/workflows"] {
        markdown_files(&Path::new(ROOT).join(dir), &mut files);
    }
    let command =
        regex::Regex::new(r"weforge-forge(?: --(?:repo|forge) \S+)* ([a-z][a-z-]*)(.*)$").unwrap();
    let flag = regex::Regex::new(r"(?:^|\s|\[)(--[a-z][a-z-]*)").unwrap();
    let mut found = 0;
    for path in files {
        for given in commands_of(&fs::read_to_string(&path).unwrap()) {
            // A command after this one is another program's.
            for part in given.split([';', '|', '&']) {
                let Some(taken) = command.captures(part) else {
                    continue;
                };
                found += 1;
                let help = forge_help(&[&taken[1]]);
                for name in flag.captures_iter(&taken[2]) {
                    assert!(
                        help.contains(&name[1]) || ["--repo", "--forge"].contains(&&name[1]),
                        "{}: {} has no {}: {given}",
                        path.display(),
                        &taken[1],
                        &name[1]
                    );
                }
            }
        }
    }
    assert!(found > 10, "the pack gives the forge program's commands");
}

#[test]
fn every_merge_a_skill_gives_names_the_head_it_tested() {
    for name in ["forge", "ship"] {
        let mut merges = 0;
        for command in commands_of(&skill(name)) {
            let words: Vec<&str> = command.split_whitespace().collect();
            let given = words.first() == Some(&"weforge-forge") && words.contains(&"merge");
            if given {
                merges += 1;
                assert!(words.contains(&"--head"), "{name}: {command}");
            }
        }
        assert!(merges > 0, "{name} merges through the forge program");
    }
}

/// The design hand finds the liaison's reply by the comment's first line, so
/// the two texts that write and read it must give the same ones.
#[test]
fn a_design_hand_looks_for_the_replies_the_liaison_writes() {
    let text = |path: &str| squashed(&fs::read_to_string(Path::new(ROOT).join(path)).unwrap());
    let liaison = text("agents/liaison/prompt.template.md");
    let desk = text("skills/design-desk/SKILL.md");
    for line in [
        "`spec approved: <slug> <approved-sha>`",
        "`spec revision needed: <slug>`",
        "`design answer: <slug>`",
    ] {
        assert!(
            liaison.contains(&format!("a comment opening {line}")),
            "the liaison must write {line}"
        );
        assert!(desk.contains(line), "the desk must look for {line}");
    }
}
