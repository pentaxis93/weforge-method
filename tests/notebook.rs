//! The liaison's notebook skill, read and run as written: its declarations, the
//! notebook's place, a start's reading, the making and the forgetting. The
//! skill's shell blocks are extracted from `skills/notebook/SKILL.md` and run
//! under `sh` in a cleared environment, on scratch repositories whose notes are
//! invented for these tests.

mod support;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// A phrase with an apostrophe, and one with regular-expression characters.
const APOSTROPHE: &str = "marigold's quiet hour";
const PATTERN: &str = "a.b*c[d]+(e)?|f";
const LATER: &str = "the blue notebook";

fn skill() -> String {
    fs::read_to_string(Path::new(ROOT).join("skills/notebook/SKILL.md"))
        .expect("the pack must hold skills/notebook/SKILL.md")
}

fn squashed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The lines from the `## <heading>` line to the next `## ` line.
fn section(text: &str, heading: &str) -> String {
    let marker = format!("## {heading}");
    let mut found = false;
    let mut lines = Vec::new();
    for line in text.lines() {
        if found {
            if line.starts_with("## ") {
                break;
            }
            lines.push(line);
        } else if line == marker {
            found = true;
        }
    }
    assert!(found, "the skill must hold a section `{marker}`");
    lines.join("\n")
}

/// The bodies of the fenced blocks opened by a line ```` ```sh ````.
fn sh_blocks(text: &str) -> Vec<String> {
    let mut blocks = Vec::new();
    let mut open = false;
    let mut lines: Vec<&str> = Vec::new();
    for line in text.lines() {
        if open {
            if line.trim_end() == "```" {
                blocks.push(lines.join("\n"));
                lines.clear();
                open = false;
            } else {
                lines.push(line);
            }
        } else if line == "```sh" {
            open = true;
        }
    }
    blocks
}

fn first_block(heading: &str) -> String {
    sh_blocks(&section(&skill(), heading))
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("the section `{heading}` must hold a shell block"))
}

/// The forgetting's body: the lines between the line ending `<<'FORGET'` and the
/// line `FORGET`.
fn forget_body() -> String {
    let text = section(&skill(), "Forgetting");
    let mut lines = text.lines();
    lines
        .by_ref()
        .find(|line| line.ends_with("<<'FORGET'"))
        .expect("the forgetting must hold a block that ends its first line with <<'FORGET'");
    let body: Vec<&str> = lines.take_while(|line| *line != "FORGET").collect();
    body.join("\n")
}

fn quoted(phrase: &str) -> String {
    format!("'{}'", phrase.replace('\'', "'\\''"))
}

/// The bytes with every run of white space squashed to one space, as the
/// forgetting compares a phrase.
fn squash_bytes(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    for byte in bytes {
        if byte.is_ascii_whitespace() {
            if out.last() != Some(&b' ') {
                out.push(b' ');
            }
        } else {
            out.push(*byte);
        }
    }
    out
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    let (haystack, needle) = (squash_bytes(haystack), squash_bytes(needle));
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle.as_slice())
}

fn files_outside_git(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.file_name().unwrap() == ".git" {
            continue;
        }
        if path.is_dir() {
            files_outside_git(&path, out);
        } else {
            out.push(path);
        }
    }
}

fn text(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

const BEGUN: &str = "2026-11-01T10:00:00+0000";
const CALLED: &str = "2026-11-02T12:30:00+0000";
const REPAIRED: &str = "2026-11-03T01:30:00+0200";
const DISCLOSED: &str = "2026-11-04T08:00:00+0000";
const FORGOTTEN: &str = "2026-11-05T09:00:00+0000";
const PATTERNED: &str = "2026-11-06T09:00:00+0000";
const FORGOTTEN_AGAIN: &str = "2026-11-07T09:00:00+0000";

/// A scratch host: a home, a city, a directory for the rig and a place for the
/// notebook, with nothing at the place.
struct Case {
    tmp: TempDir,
}

impl Case {
    fn new() -> Case {
        let tmp = tempfile::Builder::new()
            .prefix("weforge-method-notebook-")
            .tempdir()
            .expect("temporary directory");
        for dir in ["home/.config/git", "rig", "cities/weforge"] {
            fs::create_dir_all(tmp.path().join(dir)).unwrap();
        }
        // The host's own global ignore file, as Babbie's holds `*.log`.
        fs::write(tmp.path().join("home/.config/git/ignore"), "*.log\n").unwrap();
        // The forge program the skill's blocks save through.
        fs::create_dir(tmp.path().join("bin")).unwrap();
        symlink(
            env!("CARGO_BIN_EXE_weforge-forge"),
            tmp.path().join("bin/weforge-forge"),
        )
        .unwrap();
        Case { tmp }
    }

    /// The `PATH` of a case: the forge program's build, then the host's.
    fn search_path(&self) -> String {
        format!(
            "{}:{}",
            self.path("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        )
    }

    fn path(&self, relative: &str) -> PathBuf {
        self.tmp.path().join(relative)
    }

    fn city(&self) -> PathBuf {
        self.path("cities/weforge")
    }

    fn gc_dir(&self) -> PathBuf {
        self.path("rig")
    }

    fn place(&self) -> PathBuf {
        self.path("place/liaison-notebook")
    }

    fn line_file(&self) -> PathBuf {
        self.gc_dir().join(".liaison-notebook")
    }

    /// The cleared environment of a case, with the dates of the next commit.
    fn env(&self, date: &str) -> BTreeMap<String, String> {
        let mut env = BTreeMap::new();
        env.insert("PATH".into(), self.search_path());
        env.insert("HOME".into(), self.path("home").display().to_string());
        env.insert("GIT_CONFIG_NOSYSTEM".into(), "1".into());
        env.insert("GC_CITY_PATH".into(), self.city().display().to_string());
        env.insert("GC_DIR".into(), self.gc_dir().display().to_string());
        env.insert(
            "WEFORGE_LIAISON_NOTEBOOK".into(),
            self.place().display().to_string(),
        );
        env.insert("GIT_AUTHOR_DATE".into(), date.into());
        env.insert("GIT_COMMITTER_DATE".into(), date.into());
        env
    }

    /// Run a script under `sh`, with `overrides` set over the case's environment
    /// and a variable named with an empty value removed.
    fn run(&self, script: &str, date: &str, overrides: &[(&str, &str)]) -> Output {
        let mut env = self.env(date);
        for (key, value) in overrides {
            if value.is_empty() {
                env.remove(*key);
            } else {
                env.insert((*key).into(), (*value).into());
            }
        }
        Command::new("sh")
            .arg("-c")
            .arg(script)
            .env_clear()
            .envs(&env)
            .current_dir(self.tmp.path())
            .output()
            .expect("run sh")
    }

    fn make_with(&self, overrides: &[(&str, &str)]) {
        let output = self.run(&first_block("Making the notebook"), BEGUN, overrides);
        assert!(output.status.success(), "the making: {}", text(&output));
    }

    fn make(&self) {
        self.make_with(&[]);
    }

    fn start_with(&self, overrides: &[(&str, &str)]) -> String {
        let output = self.run(&first_block("At a start"), BEGUN, overrides);
        assert!(output.status.success(), "the start: {}", text(&output));
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    fn start(&self) -> String {
        self.start_with(&[])
    }

    fn git_output(&self, args: &[&str], date: &str) -> Output {
        Command::new("git")
            .arg("-C")
            .arg(self.place())
            .args(args)
            .env_clear()
            .envs(self.env(date))
            .output()
            .expect("run git")
    }

    fn git(&self, args: &[&str]) -> String {
        let output = self.git_output(args, BEGUN);
        assert!(output.status.success(), "git {args:?}: {}", text(&output));
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    fn write(&self, relative: &str, body: &str) {
        let path = self.place().join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, body).unwrap();
    }

    fn commit(&self, subject: &str, date: &str) {
        for args in [vec!["add", "-A"], vec!["commit", "-q", "-m", subject]] {
            let output = self.git_output(&args, date);
            assert!(output.status.success(), "git {args:?}: {}", text(&output));
        }
    }

    /// The forgetting's block as the skill gives it, with each phrase quoted.
    fn forget(&self, phrases: &[&str], date: &str) -> Output {
        let arguments: Vec<String> = phrases.iter().map(|phrase| quoted(phrase)).collect();
        let script = format!(
            "sh -s -- {} <<'FORGET'\n{}\nFORGET\n",
            arguments.join(" "),
            forget_body()
        );
        self.run(&script, date, &[])
    }

    /// A notebook made by the making's block, then three commits: `call` writing
    /// a note that holds two phrases, `repair` rewriting it, and `disclosure`
    /// writing another note. The commit of the repair carries a `+0200` offset.
    fn four_commits(&self) {
        self.make();
        self.write(
            "operator/habits.md",
            &format!(
                "---\nkind: operator\n---\n\nThey keep {} free. Their code word is {}.\n",
                "Marigold's Quiet Hour", "A.B*C[D]+(E)?|F"
            ),
        );
        self.commit("call: record a habit", CALLED);
        self.write(
            "operator/habits.md",
            &format!(
                "---\nkind: operator\n---\n\nThey keep {} free, mornings too. Their code word is {}.\n",
                "Marigold's Quiet Hour", "A.B*C[D]+(E)?|F"
            ),
        );
        self.commit("repair: rewrite the habit", REPAIRED);
        self.write(
            "together/agreements.md",
            "---\nkind: together\n---\n\nThey ask for a short answer first.\n",
        );
        self.commit("disclosure: record an agreement", DISCLOSED);
    }

    /// Step 1 of the forgetting, done by the test: the habit's note without the
    /// phrases.
    fn rewrite_the_habit(&self) {
        self.write(
            "operator/habits.md",
            "---\nkind: operator\n---\n\nThey keep mornings free.\n",
        );
    }

    fn beside_the_notebook(&self) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(self.place().parent().unwrap())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }
}

/// The path of a command as `PATH` finds it.
fn find_in_path(name: &str) -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .map(|dir| dir.join(name))
        .find(|path| path.is_file())
        .unwrap_or_else(|| panic!("{name} must be on PATH"))
}

/// A directory holding one command that runs `body`, and the `PATH` that finds
/// it first.
fn shim(case: &Case, name: &str, body: &str) -> String {
    let dir = case.path("shim");
    fs::create_dir_all(&dir).unwrap();
    support::stand_in(&dir.join(name), &format!("#!/bin/sh\n{body}\n"));
    format!("{}:{}", dir.display(), case.search_path())
}

/// A notebook that has been through one forgetting, with a later commit and a
/// later rewrite, so that a second forgetting has an earlier `triggers.log`.
fn after_one_forgetting() -> (Case, String, String) {
    after_one_forgetting_with("They keep a rhythm.")
}

/// The same, with the later note holding `rhythm`.
fn after_one_forgetting_with(rhythm: &str) -> (Case, String, String) {
    let case = Case::new();
    case.four_commits();
    case.rewrite_the_habit();
    let first = case.forget(&[APOSTROPHE, PATTERN], FORGOTTEN);
    assert!(first.status.success(), "the first: {}", text(&first));
    case.write(
        "craft/rhythm.md",
        &format!("---\nkind: craft\n---\n\n{rhythm}\n"),
    );
    case.commit("pattern: record a rhythm", PATTERNED);
    let log = fs::read_to_string(case.place().join("triggers.log")).unwrap();
    let head = case.git(&["rev-parse", "HEAD"]);
    (case, log, head)
}

#[test]
fn the_skill_is_the_liaison_s_alone() {
    let text = skill();
    assert!(text.starts_with("---\n"), "front matter");
    let mut parts = text.splitn(3, "---");
    parts.next();
    let front = parts.next().unwrap();
    assert!(front.lines().any(|line| line == "name: notebook"), "name");
    assert!(
        front
            .lines()
            .any(|line| line.starts_with("description: ") && line.len() > 13),
        "description"
    );
    let alias = text
        .find("GC_ALIAS")
        .expect("the skill must read $GC_ALIAS");
    let first_block = text
        .find("\n```sh")
        .expect("the skill must hold shell blocks");
    assert!(
        alias < first_block,
        "GC_ALIAS must come before the first block"
    );
    assert!(
        text[alias..first_block].contains("liaison"),
        "the guard must name the liaison"
    );
}

#[test]
fn the_skill_holds_its_triggers_rules_marks_and_rungs() {
    let text = squashed(&skill()).to_lowercase();
    let phrases = [
        "`call`",
        "`correction`",
        "`acceptance`",
        "`disclosure`",
        "`pattern`",
        "`craft`",
        "`repair`",
        "`pass`",
        "`consolidation`",
        "`asked`",
        "`forgetting`",
        "context cycle",
        "a handover",
        "no secret or credential",
        "would say to them directly",
        "told",
        "observed",
        "inferred",
        "observation",
        "lesson",
        "practice",
        "instruction",
        "150 lines",
        "fifty notes",
        "never answers a proposal",
        "in the turn",
        "after a compaction",
        "not again for each write",
        "backups",
        "transcript",
    ];
    for phrase in phrases {
        assert!(text.contains(phrase), "the skill must say: {phrase}");
    }
}

#[test]
fn the_place_is_the_setting_or_the_default() {
    let blocks = sh_blocks(&section(&skill(), "Where the notebook is"));
    assert_eq!(blocks.len(), 1, "the place is one block");
    let script = format!("{}\nprintf '%s\\n' \"$notebook\"\n", blocks[0]);
    let case = Case::new();
    let state = case.path("state");
    let state = state.to_str().unwrap();
    let home = case.path("home");
    let home = home.to_str().unwrap();

    let set = case.run(
        &script,
        BEGUN,
        &[("WEFORGE_LIAISON_NOTEBOOK", "/somewhere/else/notebook")],
    );
    assert!(set.status.success(), "{}", text(&set));
    assert_eq!(
        String::from_utf8_lossy(&set.stdout).trim(),
        "/somewhere/else/notebook"
    );

    let xdg = case.run(
        &script,
        BEGUN,
        &[("WEFORGE_LIAISON_NOTEBOOK", ""), ("XDG_STATE_HOME", state)],
    );
    assert!(xdg.status.success(), "{}", text(&xdg));
    assert_eq!(
        String::from_utf8_lossy(&xdg.stdout).trim(),
        format!("{state}/weforge-method/weforge/liaison-notebook")
    );

    let default = case.run(&script, BEGUN, &[("WEFORGE_LIAISON_NOTEBOOK", "")]);
    assert!(default.status.success(), "{}", text(&default));
    assert_eq!(
        String::from_utf8_lossy(&default.stdout).trim(),
        format!("{home}/.local/state/weforge-method/weforge/liaison-notebook")
    );
}

#[test]
fn a_start_finds_one_of_three_things() {
    // Nothing at the place and no line: first.
    let case = Case::new();
    assert_eq!(case.start(), "first");

    // A notebook the making made, and the same through a symbolic link.
    case.make();
    assert_eq!(case.start(), "read");
    let link = case.path("link");
    symlink(case.place(), &link).unwrap();
    assert_eq!(
        case.start_with(&[("WEFORGE_LIAISON_NOTEBOOK", link.to_str().unwrap())]),
        "read"
    );

    // Nothing at the place, with the line: other.
    let case = Case::new();
    fs::write(case.line_file(), format!("{}\n", case.place().display())).unwrap();
    assert_eq!(case.start(), "other", "the line without a notebook");

    // A notebook whose index names another city's path: other.
    let case = Case::new();
    let elsewhere = case.path("cities/elsewhere");
    case.make_with(&[("GC_CITY_PATH", elsewhere.to_str().unwrap())]);
    assert_eq!(case.start(), "other", "another city's notebook");

    // A plain directory: other.
    let case = Case::new();
    fs::create_dir_all(case.place()).unwrap();
    assert_eq!(case.start(), "other", "a plain directory");

    // A directory inside another repository: other.
    let case = Case::new();
    let outer = case.path("outer");
    fs::create_dir_all(&outer).unwrap();
    let init = Command::new("git")
        .args(["init", "-q"])
        .arg(&outer)
        .env_clear()
        .envs(case.env(BEGUN))
        .output()
        .unwrap();
    assert!(init.status.success(), "{}", text(&init));
    let inner = outer.join("inner");
    fs::create_dir_all(&inner).unwrap();
    assert_eq!(
        case.start_with(&[("WEFORGE_LIAISON_NOTEBOOK", inner.to_str().unwrap())]),
        "other",
        "a directory inside another repository"
    );
}

#[test]
fn a_read_start_writes_the_missing_line() {
    let case = Case::new();
    case.make();
    fs::remove_file(case.line_file()).unwrap();
    assert_eq!(case.start(), "read");
    let line = fs::read_to_string(case.line_file()).expect("the start must write the line");
    assert_eq!(line.trim(), case.place().display().to_string());
}

#[test]
fn the_making_leaves_one_commit_an_index_and_the_line() {
    let case = Case::new();
    case.make();
    assert_eq!(case.git(&["rev-list", "--count", "HEAD"]), "1");
    assert!(
        case.git(&["log", "-1", "--format=%s"])
            .starts_with("begin: "),
        "the commit is named begin"
    );
    assert_eq!(case.git(&["symbolic-ref", "--short", "HEAD"]), "main");
    assert_eq!(case.git(&["log", "-1", "--format=%cn"]), "liaison");

    let index = fs::read_to_string(case.place().join("index.md")).expect("index.md");
    assert!(
        index.starts_with("---\n"),
        "the index opens with front matter"
    );
    let front: Vec<&str> = index
        .lines()
        .skip(1)
        .take_while(|line| *line != "---")
        .collect();
    let city = format!("city: {}", case.city().display());
    assert!(front.contains(&city.as_str()), "front matter holds {city}");

    let line = fs::read_to_string(case.line_file()).expect("the line");
    assert_eq!(line.trim(), case.place().display().to_string());
    assert_eq!(case.start(), "read");
}

#[test]
fn forgetting_leaves_one_commit_and_no_trace_of_the_phrases() {
    let case = Case::new();
    case.four_commits();
    case.rewrite_the_habit();

    let output = case.forget(&[APOSTROPHE, PATTERN], FORGOTTEN);
    assert!(output.status.success(), "the forgetting: {}", text(&output));

    assert_eq!(case.git(&["rev-list", "--all", "--count"]), "1");

    let held: BTreeSet<String> = case
        .git(&["cat-file", "--batch-all-objects", "--batch-check"])
        .lines()
        .map(|line| line.split_whitespace().next().unwrap().to_string())
        .collect();
    let reached: BTreeSet<String> = case
        .git(&["rev-list", "--objects", "--all"])
        .lines()
        .map(|line| line.split_whitespace().next().unwrap().to_string())
        .collect();
    assert_eq!(
        held, reached,
        "git holds only the objects the commit reaches"
    );

    let objects = case
        .git_output(&["cat-file", "--batch-all-objects", "--batch"], BEGUN)
        .stdout
        .to_ascii_lowercase();
    let mut files = Vec::new();
    files_outside_git(&case.place(), &mut files);
    for phrase in [APOSTROPHE, PATTERN] {
        assert!(
            !contains(&objects, phrase.as_bytes()),
            "an object holds {phrase}"
        );
        for file in &files {
            let body = fs::read(file).unwrap().to_ascii_lowercase();
            assert!(
                !contains(&body, phrase.as_bytes()),
                "{} holds {phrase}",
                file.display()
            );
        }
    }

    assert_eq!(case.beside_the_notebook(), vec!["liaison-notebook"]);

    let tracked = case.git(&["ls-files"]);
    for name in [
        "index.md",
        "triggers.log",
        "operator/habits.md",
        "together/agreements.md",
    ] {
        assert!(tracked.lines().any(|line| line == name), "{name} is kept");
    }

    let log = fs::read_to_string(case.place().join("triggers.log")).unwrap();
    assert_eq!(
        log,
        "2026-11-01T10:00:00Z begin\n\
         2026-11-02T12:30:00Z call\n\
         2026-11-02T23:30:00Z repair\n\
         2026-11-04T08:00:00Z disclosure\n"
    );

    let body = forget_body();
    for command in [
        "filter-branch",
        "filter-repo",
        "rebase",
        "reflog",
        "git gc",
        "--prune",
    ] {
        assert!(!body.contains(command), "the body names {command}");
    }
}

#[test]
fn a_second_forgetting_keeps_the_first_s_lines() {
    let (case, earlier, _) = after_one_forgetting_with("The Blue Notebook is how they name it.");
    assert_eq!(earlier.lines().count(), 4);
    case.write(
        "craft/rhythm.md",
        "---\nkind: craft\n---\n\nThey keep a rhythm.\n",
    );

    let second = case.forget(&[LATER], FORGOTTEN_AGAIN);
    assert!(second.status.success(), "the second: {}", text(&second));
    assert_eq!(case.git(&["rev-list", "--all", "--count"]), "1");
    let log = fs::read_to_string(case.place().join("triggers.log")).unwrap();
    assert_eq!(
        log,
        format!("{earlier}2026-11-05T09:00:00Z forgetting\n2026-11-06T09:00:00Z pattern\n")
    );
}

#[test]
fn forgetting_fails_while_the_phrases_remain() {
    let case = Case::new();
    case.four_commits();
    assert_eq!(case.git(&["rev-list", "--all", "--count"]), "4");

    let output = case.forget(&[APOSTROPHE, PATTERN], FORGOTTEN);
    assert!(!output.status.success(), "the forgetting must fail");
    assert!(
        text(&output).contains("step 1 is not done") && text(&output).contains("habits.md"),
        "the check that failed is named: {}",
        text(&output)
    );
    assert_eq!(case.git(&["rev-list", "--all", "--count"]), "4");
    assert!(
        !case.place().join("triggers.log").exists(),
        "triggers.log is not written"
    );
    assert_eq!(case.beside_the_notebook(), vec!["liaison-notebook"]);
}

#[test]
fn a_failed_copy_leaves_the_notebook_as_it_was() {
    let (case, log, head) = after_one_forgetting();
    let marker = case.path("cp-was-called");
    let real = find_in_path("cp");
    let path = shim(
        &case,
        "cp",
        &format!(
            "case \"$1\" in */triggers.log) touch '{}'; exit 1;; esac\nexec {} \"$@\"",
            marker.display(),
            real.display()
        ),
    );
    let output = case.run(
        &format!(
            "sh -s -- 'an unrelated phrase' <<'FORGET'\n{}\nFORGET\n",
            forget_body()
        ),
        FORGOTTEN_AGAIN,
        &[("PATH", &path)],
    );
    assert!(!output.status.success(), "the forgetting must fail");
    assert!(
        marker.exists(),
        "the failure is the copy's: {}",
        text(&output)
    );
    assert_eq!(
        fs::read_to_string(case.place().join("triggers.log")).unwrap(),
        log,
        "the earlier triggers.log is back"
    );
    assert_eq!(case.git(&["rev-parse", "HEAD"]), head);
    assert_eq!(case.beside_the_notebook(), vec!["liaison-notebook"]);
}

#[test]
fn a_failed_swap_leaves_the_notebook_as_it_was() {
    let (case, log, head) = after_one_forgetting();
    let real = find_in_path("mv");
    let marker = case.path("swap-was-refused");
    let path = shim(
        &case,
        "mv",
        &format!(
            "case \"$1\" in */new/.git) touch '{}'; exit 1;; esac\nexec {} \"$@\"",
            marker.display(),
            real.display()
        ),
    );
    let output = case.run(
        &format!(
            "sh -s -- 'an unrelated phrase' <<'FORGET'\n{}\nFORGET\n",
            forget_body()
        ),
        FORGOTTEN_AGAIN,
        &[("PATH", &path)],
    );
    assert!(!output.status.success(), "the forgetting must fail");
    assert!(
        marker.exists(),
        "the failure is the swap's: {}",
        text(&output)
    );
    assert_eq!(
        fs::read_to_string(case.place().join("triggers.log")).unwrap(),
        log,
        "the earlier triggers.log is back"
    );
    assert_eq!(
        case.git(&["rev-parse", "HEAD"]),
        head,
        "the repository is back"
    );
    assert_eq!(case.beside_the_notebook(), vec!["liaison-notebook"]);
}

#[test]
fn forgetting_fails_while_a_phrase_is_wrapped_or_named_in_a_file() {
    let case = Case::new();
    case.make();
    case.write(
        "operator/habits.md",
        "---\nkind: operator\n---\n\nThey keep marigold's quiet\nhour free each day.\n",
    );
    case.commit("call: record a habit", CALLED);

    let wrapped = case.forget(&[APOSTROPHE], FORGOTTEN);
    assert!(!wrapped.status.success(), "a wrapped phrase must fail");
    assert!(
        text(&wrapped).contains("step 1 is not done") && text(&wrapped).contains("habits.md"),
        "the check that failed is named: {}",
        text(&wrapped)
    );

    case.write(
        "operator/habits.md",
        "---\nkind: operator\n---\n\nThey keep mornings free.\n",
    );
    case.write(
        "operator/Marigold's quiet hour.md",
        "They keep mornings free.\n",
    );
    let named = case.forget(&[APOSTROPHE], FORGOTTEN);
    assert!(!named.status.success(), "a phrase in a file name must fail");
    assert!(
        text(&named).contains("step 1 is not done") && text(&named).contains("quiet hour.md"),
        "the file is named: {}",
        text(&named)
    );
    assert_eq!(case.git(&["rev-list", "--all", "--count"]), "2");
    assert!(
        !case.place().join("triggers.log").exists(),
        "triggers.log is not written"
    );
    assert_eq!(case.beside_the_notebook(), vec!["liaison-notebook"]);
}

/// The skill's save block, with the name and the line of what the note holds.
fn commit_block(name: &str, holds: &str) -> String {
    let block = first_block("When you write")
        .replace(
            "name='<call, correction, acceptance, disclosure, pattern, craft, repair, pass, consolidation, asked or card>'",
            &format!("name={}", quoted(name)),
        )
        .replace(
            "holds='<one line of what the note now holds>'",
            &format!("holds={}", quoted(holds)),
        );
    assert!(
        block.contains(&format!("name={}", quoted(name))),
        "the name is set"
    );
    block
}

#[test]
fn a_write_is_one_commit_named_for_its_trigger() {
    let case = Case::new();
    case.make();
    case.write(
        "operator/habits.md",
        "---\nkind: operator\n---\n\nThey keep mornings free.\n",
    );
    let output = case.run(
        &commit_block("call", "they keep mornings free"),
        CALLED,
        &[],
    );
    assert!(output.status.success(), "the commit: {}", text(&output));
    assert_eq!(
        case.git(&["log", "-1", "--format=%s"]),
        "call: they keep mornings free"
    );
    assert_eq!(case.git(&["rev-list", "--all", "--count"]), "2");
    assert!(
        case.git(&["ls-files"])
            .lines()
            .any(|line| line == "operator/habits.md")
    );
}

#[test]
fn a_write_is_refused_when_the_index_has_lost_its_city_line() {
    let case = Case::new();
    case.make();
    fs::write(
        case.place().join("index.md"),
        "# An index without front matter\n",
    )
    .unwrap();
    case.write("operator/habits.md", "They keep mornings free.\n");
    let output = case.run(&commit_block("call", "a habit"), CALLED, &[]);
    assert!(!output.status.success(), "the commit must be refused");
    assert!(text(&output).contains("city line"), "{}", text(&output));
    assert_eq!(case.git(&["rev-list", "--all", "--count"]), "1");
}

/// The address the cases give a home: a Radicle address, which the case's
/// stand-in for `git-remote-rad` carries to a bare repository beside the
/// notebook.
const HOME_URL: &str = "rad://z3TestHomeRid";

impl Case {
    /// The bare repository standing in for the home's storage.
    fn storage(&self) -> PathBuf {
        self.path("storage.git")
    }

    /// Put the stand-in for `git-remote-rad` on the shims' `PATH`, carrying a
    /// push to the storage through git's `ext` transport.
    fn carry(&self) {
        shim(
            self,
            "git-remote-rad",
            &format!(
                "exec git -c protocol.ext.allow=always remote-ext \"$1\" 'git-%s {}'",
                self.storage().display()
            ),
        );
    }

    /// Give the notebook a home under a remote named `name`, `main` tracking
    /// it, at `url`, with a stand-in for `git-remote-rad` on the shims' `PATH`
    /// that pushes to the storage through git's `ext` transport. The storage
    /// is made unless `made` is false.
    fn home_at(&self, name: &str, url: &str, made: bool) {
        if made {
            let init = Command::new("git")
                .args(["init", "-q", "--bare", "-b", "main"])
                .arg(self.storage())
                .output()
                .expect("run git");
            assert!(init.status.success(), "{}", text(&init));
        }
        self.carry();
        for args in [
            vec!["remote", "add", name, url],
            vec!["config", "branch.main.remote", name],
            vec!["config", "branch.main.merge", "refs/heads/main"],
        ] {
            self.git(&args);
        }
    }

    /// The commit the storage's `main` names, or `None` where it has none.
    fn stored(&self) -> Option<String> {
        let output = Command::new("git")
            .arg("--git-dir")
            .arg(self.storage())
            .args(["rev-parse", "--verify", "-q", "main"])
            .output()
            .expect("run git");
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
    }

    /// The commits the storage's `main` reaches.
    fn stored_count(&self) -> String {
        let output = Command::new("git")
            .arg("--git-dir")
            .arg(self.storage())
            .args(["rev-list", "--count", "main"])
            .output()
            .expect("run git");
        assert!(output.status.success(), "{}", text(&output));
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }
}

/// A `PATH` whose `rad` reads every repository as `visibility`, and records
/// what it was asked.
fn rad_reads(case: &Case, visibility: &str) -> String {
    let asked = case.path("rad-asked");
    shim(
        case,
        "rad",
        &format!(
            "printf '%s\\n' \"$*\" >> '{}'\necho {visibility}",
            asked.display()
        ),
    )
}

/// The skill's block for step 5 of a forgetting.
fn step_five() -> String {
    let blocks = sh_blocks(&section(&skill(), "Forgetting"));
    blocks
        .into_iter()
        .find(|block| block.contains("push-home --replace"))
        .expect("the forgetting must hold the block of step 5")
}

#[test]
fn a_save_reaches_the_home_whatever_its_name() {
    let case = Case::new();
    case.make();
    case.home_at("keep", HOME_URL, true);
    let path = rad_reads(&case, "private");
    case.write(
        "operator/habits.md",
        "---\nkind: operator\n---\n\nThey keep mornings free.\n",
    );
    let output = case.run(
        &commit_block("call", "they keep mornings free"),
        CALLED,
        &[("PATH", &path)],
    );
    assert!(output.status.success(), "the save: {}", text(&output));
    assert_eq!(case.stored(), Some(case.git(&["rev-parse", "HEAD"])));
    let asked = fs::read_to_string(case.path("rad-asked")).unwrap();
    assert_eq!(
        asked, "inspect --visibility rad:z3TestHomeRid\ninspect --visibility rad:z3TestHomeRid\n",
        "the address and the push address are each checked"
    );
}

#[test]
fn a_card_is_saved_under_its_own_name() {
    let case = Case::new();
    case.make();
    case.home_at("rad", HOME_URL, true);
    let path = rad_reads(&case, "private");
    case.write("STATUS.md", "# Where the work stands\n");
    let output = case.run(
        &commit_block("card", "the morning's card"),
        CALLED,
        &[("PATH", &path)],
    );
    assert!(output.status.success(), "the save: {}", text(&output));
    assert_eq!(
        case.git(&["log", "-1", "--format=%s"]),
        "card: the morning's card"
    );
    assert_eq!(case.stored(), Some(case.git(&["rev-parse", "HEAD"])));
}

#[test]
fn a_save_refuses_a_home_that_is_not_a_private_radicle_repository() {
    for (url, visibility, says) in [
        (HOME_URL, "public", "not private"),
        (HOME_URL, "", "not private"),
        (
            "https://example.invalid/notes.git",
            "private",
            "not a Radicle repository",
        ),
    ] {
        let case = Case::new();
        case.make();
        case.home_at("rad", url, true);
        let path = if visibility.is_empty() {
            shim(&case, "rad", "exit 1")
        } else {
            rad_reads(&case, visibility)
        };
        case.write("operator/habits.md", "They keep mornings free.\n");
        let output = case.run(&commit_block("call", "a habit"), CALLED, &[("PATH", &path)]);
        assert!(
            !output.status.success(),
            "{url} {visibility}: the push must be refused"
        );
        assert!(
            text(&output).contains("saved here only") && text(&output).contains(says),
            "{url} {visibility}: {}",
            text(&output)
        );
        assert_eq!(
            case.git(&["rev-list", "--count", "HEAD"]),
            "2",
            "the note is committed"
        );
        assert_eq!(case.stored(), None, "{url} {visibility}: nothing is pushed");
    }
}

#[test]
fn a_save_says_a_remote_that_main_does_not_track() {
    let case = Case::new();
    case.make();
    case.git(&["remote", "add", "rad", HOME_URL]);
    case.write("operator/habits.md", "They keep mornings free.\n");
    let output = case.run(&commit_block("call", "a habit"), CALLED, &[]);
    assert!(!output.status.success(), "the save must say it");
    assert!(
        text(&output).contains("saved here only") && text(&output).contains("main tracks none"),
        "{}",
        text(&output)
    );
    assert_eq!(case.git(&["rev-list", "--count", "HEAD"]), "2");
}

#[test]
fn a_failed_push_is_said_and_the_next_save_carries_its_commit() {
    let case = Case::new();
    case.make();
    case.home_at("rad", HOME_URL, false);
    // The home cannot be reached: its transport fails at once.
    shim(
        &case,
        "git-remote-rad",
        "echo 'the home cannot be reached' >&2\nexit 1",
    );
    let path = rad_reads(&case, "private");
    case.write("operator/habits.md", "They keep mornings free.\n");
    let first = case.run(&commit_block("call", "a habit"), CALLED, &[("PATH", &path)]);
    assert!(!first.status.success(), "the push must fail");
    assert!(
        text(&first).contains("saved here only")
            && text(&first).contains("push to the home rad failed"),
        "{}",
        text(&first)
    );
    let init = Command::new("git")
        .args(["init", "-q", "--bare", "-b", "main"])
        .arg(case.storage())
        .output()
        .unwrap();
    assert!(init.status.success());
    case.carry();
    case.write("craft/rhythm.md", "A rhythm.\n");
    let second = case.run(
        &commit_block("craft", "a rhythm"),
        PATTERNED,
        &[("PATH", &path)],
    );
    assert!(second.status.success(), "the save: {}", text(&second));
    assert_eq!(case.stored(), Some(case.git(&["rev-parse", "HEAD"])));
    assert_eq!(case.stored_count(), "3", "the home holds both saves");
}

#[test]
fn a_forgetting_keeps_the_home_and_step_five_carries_it_there() {
    let case = Case::new();
    case.four_commits();
    case.home_at("keep", HOME_URL, true);
    let path = rad_reads(&case, "private");
    case.write("craft/rhythm.md", "A rhythm.\n");
    let saved = case.run(
        &commit_block("craft", "a rhythm"),
        PATTERNED,
        &[("PATH", &path)],
    );
    assert!(saved.status.success(), "the save: {}", text(&saved));
    assert_eq!(case.stored_count(), "5");

    case.rewrite_the_habit();
    let forgot = case.forget(&[APOSTROPHE, PATTERN], FORGOTTEN);
    assert!(forgot.status.success(), "the forgetting: {}", text(&forgot));
    assert_eq!(case.git(&["config", "branch.main.remote"]), "keep");
    assert_eq!(case.git(&["config", "user.name"]), "liaison");

    case.write("craft/rhythm.md", "A rhythm, kept.\n");
    let refused = case.run(
        &commit_block("repair", "the rhythm"),
        FORGOTTEN_AGAIN,
        &[("PATH", &path)],
    );
    assert!(
        !refused.status.success() && text(&refused).contains("saved here only"),
        "a save before step 5 does not reach the home: {}",
        text(&refused)
    );

    let carried = case.run(&step_five(), FORGOTTEN_AGAIN, &[("PATH", &path)]);
    assert!(carried.status.success(), "step 5: {}", text(&carried));
    assert!(
        text(&carried).contains("the home keep holds the one commit"),
        "{}",
        text(&carried)
    );
    assert_eq!(case.stored(), Some(case.git(&["rev-parse", "HEAD"])));
    assert_eq!(
        case.stored_count(),
        "2",
        "the forgetting and the repair after it"
    );
}

#[test]
fn step_five_refuses_a_public_home_and_passes_without_one() {
    let case = Case::new();
    case.make();
    let none = case.run(&step_five(), FORGOTTEN, &[]);
    assert!(none.status.success(), "{}", text(&none));
    assert!(text(&none).contains("no home"), "{}", text(&none));

    case.home_at("rad", HOME_URL, true);
    let path = rad_reads(&case, "public");
    let public = case.run(&step_five(), FORGOTTEN, &[("PATH", &path)]);
    assert!(!public.status.success(), "a public home is refused");
    assert!(
        text(&public).contains("forgotten here only"),
        "{}",
        text(&public)
    );
    assert_eq!(case.stored(), None);
}

#[test]
fn the_card_is_no_note_and_its_order_asks_for_it() {
    let card = squashed(&section(&skill(), "The card"));
    for phrase in [
        "`STATUS.md` at the notebook's root",
        "It is not a note",
        "the index gives it no line",
        "`liaison-card` order",
        "your charter's",
        "under the name `card`",
    ] {
        assert!(
            card.contains(phrase),
            "the card's section must say: {phrase}"
        );
    }
    let place = squashed(&section(&skill(), "Where the notebook is"));
    for phrase in [
        "a private Radicle repository received only by the operator's own nodes",
        "Never a public one",
        "you add, change and remove no remote",
        "the remote the notebook's `main` tracks, whatever its name",
    ] {
        assert!(
            place.contains(phrase),
            "the place's section must say: {phrase}"
        );
    }
    let forgetting = squashed(&section(&skill(), "Forgetting"));
    assert!(
        forgetting.contains("until they are purged there"),
        "the forgetting says what it no longer reaches"
    );
}

/// The skill's block that checks the notebook's limits.
fn limits_block() -> String {
    sh_blocks(&section(&skill(), "Consolidation"))
        .into_iter()
        .find(|block| block.contains("within limits"))
        .expect("consolidation must hold the block that checks the limits")
}

#[test]
fn the_limits_check_is_quiet_within_its_limits_and_names_what_passed_them() {
    let case = Case::new();
    case.make();
    let index = fs::read_to_string(case.place().join("index.md")).unwrap();
    fs::write(
        case.place().join("index.md"),
        format!("{index}\n- [Habits](operator/habits.md)\n"),
    )
    .unwrap();
    case.write(
        "operator/habits.md",
        "---\nkind: operator\n---\n\nSee [the rhythm](../craft/rhythm.md#now).\n",
    );
    case.write("craft/rhythm.md", "A rhythm.\n");
    case.write("STATUS.md", "# The card\n\n[A missing note](gone.md)\n");
    case.commit("consolidation: a tidy notebook", PATTERNED);

    let quiet = case.run(&limits_block(), PATTERNED, &[]);
    assert!(quiet.status.success(), "{}", text(&quiet));
    let said = String::from_utf8_lossy(&quiet.stdout);
    assert!(
        said.contains("within limits: ") && said.contains(" 2 notes"),
        "the card is no note and its links are not read: {said}"
    );
    assert!(said.contains("last consolidation: 2026-11-06"), "{said}");
    assert_eq!(
        case.git(&["status", "--porcelain"]),
        "",
        "the check writes nothing"
    );

    let long: String = (0..150).map(|n| format!("line {n}\n")).collect();
    fs::write(
        case.place().join("index.md"),
        format!("{index}{long}- [Habits](operator/habits.md)\n- [Gone](craft/gone.md)\n"),
    )
    .unwrap();
    for n in 0..50 {
        case.write(&format!("craft/note-{n}.md"), "A note.\n");
    }
    let loud = case.run(&limits_block(), PATTERNED, &[]);
    assert!(loud.status.success(), "{}", text(&loud));
    let said = String::from_utf8_lossy(&loud.stdout);
    assert!(said.contains("limit: index.md holds"), "{said}");
    assert!(
        said.contains("limit: the notebook holds 52 notes, over fifty"),
        "{said}"
    );
    assert!(
        said.contains("link: ./index.md links craft/gone.md"),
        "{said}"
    );
    assert!(said.contains("unlinked: ./craft/note-0.md"), "{said}");
    assert!(!said.contains("unlinked: ./craft/rhythm.md"), "{said}");
    assert!(!said.contains("within limits"), "{said}");
}

#[test]
fn a_save_reads_the_push_address_as_git_will_use_it() {
    // A push address that names the node is checked by its repository.
    let case = Case::new();
    case.make();
    case.home_at("rad", HOME_URL, true);
    case.git(&[
        "config",
        "remote.rad.pushurl",
        "rad://z3TestHomeRid/z6MkTestNode",
    ]);
    let path = rad_reads(&case, "private");
    case.write("craft/rhythm.md", "A rhythm.\n");
    let output = case.run(
        &commit_block("craft", "a rhythm"),
        CALLED,
        &[("PATH", &path)],
    );
    assert!(output.status.success(), "the save: {}", text(&output));
    assert_eq!(case.stored(), Some(case.git(&["rev-parse", "HEAD"])));

    assert_eq!(
        fs::read_to_string(case.path("rad-asked")).unwrap(),
        "inspect --visibility rad:z3TestHomeRid\ninspect --visibility rad:z3TestHomeRid\n",
        "the node is cut from the push address before Radicle is asked"
    );

    // A push address elsewhere, set beside a Radicle address or by a rewrite
    // of the Radicle address, is refused before any push.
    for (key, value) in [
        ("remote.rad.pushurl", "https://example.invalid/public.git"),
        (
            "url.https://example.invalid/public.git.pushInsteadOf",
            "rad://z3TestHomeRid",
        ),
        (
            "url.https://example.invalid/public.git.insteadOf",
            "rad://z3TestHomeRid",
        ),
    ] {
        let case = Case::new();
        case.make();
        case.home_at("rad", HOME_URL, true);
        case.git(&["config", key, value]);
        let path = rad_reads(&case, "private");
        case.write("craft/rhythm.md", "A rhythm.\n");
        let output = case.run(
            &commit_block("craft", "a rhythm"),
            CALLED,
            &[("PATH", &path)],
        );
        assert!(!output.status.success(), "{key}: the push must be refused");
        assert!(
            text(&output).contains("not a Radicle repository"),
            "{key}: {}",
            text(&output)
        );
        assert_eq!(case.stored(), None, "{key}: nothing is pushed");
    }
}

#[test]
fn step_five_stops_where_the_notebook_cannot_be_read() {
    let case = Case::new();
    let gone = case.path("nowhere/liaison-notebook");
    let output = case.run(
        &step_five(),
        FORGOTTEN,
        &[("WEFORGE_LIAISON_NOTEBOOK", gone.to_str().unwrap())],
    );
    assert!(
        !output.status.success(),
        "step 5 must fail: {}",
        text(&output)
    );
    assert!(
        text(&output).contains("step 5 stopped"),
        "{}",
        text(&output)
    );

    // A directory inside another repository is not taken for the notebook.
    let outer = case.path("outer");
    fs::create_dir_all(outer.join("inner")).unwrap();
    let init = Command::new("git")
        .args(["init", "-q"])
        .arg(&outer)
        .output()
        .unwrap();
    assert!(init.status.success());
    let inner = outer.join("inner");
    let nested = case.run(
        &step_five(),
        FORGOTTEN,
        &[("WEFORGE_LIAISON_NOTEBOOK", inner.to_str().unwrap())],
    );
    assert!(!nested.status.success(), "{}", text(&nested));
    assert!(
        text(&nested).contains("step 5 stopped"),
        "{}",
        text(&nested)
    );
}

#[test]
fn the_limits_check_reads_links_as_written() {
    let case = Case::new();
    case.make();
    let index = fs::read_to_string(case.place().join("index.md")).unwrap();
    fs::write(
        case.place().join("index.md"),
        format!(
            "{index}\n- [Old](craft/rhythm.md.bak)\n- [All](craft/*.md)\n- [Out](../outside.md)\n"
        ),
    )
    .unwrap();
    case.write("craft/rhythm.md", "A rhythm.\n");
    fs::write(
        case.place().parent().unwrap().join("outside.md"),
        "Outside.\n",
    )
    .unwrap();
    let output = case.run(&limits_block(), PATTERNED, &[]);
    assert!(output.status.success(), "{}", text(&output));
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(
        said.contains("unlinked: ./craft/rhythm.md"),
        "a .md.bak link is no link to the note: {said}"
    );
    assert!(
        said.contains("links craft/*.md, which is not there"),
        "a pattern is not expanded: {said}"
    );
    assert!(
        said.contains("links ../outside.md, which is outside the notebook"),
        "{said}"
    );
    assert!(said.contains("last consolidation: never"), "{said}");
}

#[test]
fn the_limits_check_fails_without_an_index() {
    let case = Case::new();
    case.make();
    fs::remove_file(case.place().join("index.md")).unwrap();
    let output = case.run(&limits_block(), PATTERNED, &[]);
    assert!(!output.status.success(), "{}", text(&output));
    assert!(
        !text(&output).contains("within limits"),
        "{}",
        text(&output)
    );
}
