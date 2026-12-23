//! The example of a person's own pack, `assets/own-pack/`: what a stranger
//! copies, and the fixture of `checks.x86_64-linux.own-pack`. Its words are its
//! own, so nothing here asserts them: the tests read the names it shares with
//! the factory and what it must never hold.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const EXAMPLE: &str = "assets/own-pack";

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// Every file of the example, as its path under the repository.
fn example_files() -> Vec<String> {
    fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    walk(&Path::new(ROOT).join(EXAMPLE), &mut found);
    let mut names: Vec<String> = found
        .iter()
        .map(|path| path.strip_prefix(ROOT).unwrap().display().to_string())
        .collect();
    names.sort();
    names
}

/// The templates the example defines, each with its body.
fn definitions() -> BTreeMap<String, String> {
    let define = Regex::new(
        r#"(?s)\{\{-?\s*(?:define|block)\s+"([^"]+)"[^}]*?-?\}\}(.*?)\{\{-?\s*end\s*-?\}\}"#,
    )
    .unwrap();
    let mut found = BTreeMap::new();
    for file in example_files() {
        if !file.ends_with(".template.md") {
            continue;
        }
        for captured in define.captures_iter(&read(&file)) {
            let previous = found.insert(captured[1].to_owned(), captured[2].trim().to_owned());
            assert!(previous.is_none(), "{} is defined twice", &captured[1]);
        }
    }
    found
}

/// The strategy hooks, as the Mayor's fragment holds their table.
fn hooks() -> Vec<String> {
    let fragment = read("template-fragments/weforge-method-mayor.template.md");
    let (_, section) = fragment
        .split_once("### The operator's strategy tool")
        .expect("the fragment's section");
    let section = section.split("\n### ").next().unwrap();
    let row = Regex::new(r"(?m)^\| `([a-z-]+)` \|").unwrap();
    let hooks: Vec<String> = row
        .captures_iter(section)
        .map(|captured| captured[1].to_owned())
        .collect();
    assert!(!hooks.is_empty(), "the fragment's table names no hook");
    hooks
}

#[test]
fn the_example_is_a_pack_that_defines_exactly_the_two_names() {
    let pack: toml::Table = read("assets/own-pack/pack.toml").parse().unwrap();
    assert_eq!(pack.keys().collect::<Vec<_>>(), ["pack"]);
    assert_eq!(pack["pack"]["name"].as_str(), Some("own-pack"));
    assert_eq!(pack["pack"]["schema"].as_integer(), Some(2));
    assert_eq!(
        definitions().keys().collect::<Vec<_>>(),
        ["mayor-charter", "strategy-tool"]
    );
}

#[test]
fn the_example_s_charter_is_one_line() {
    let charter = &definitions()["mayor-charter"];
    assert!(!charter.is_empty());
    assert_eq!(charter.lines().count(), 1, "{charter}");
}

#[test]
fn the_example_s_tool_says_how_it_is_kept_for_every_hook() {
    // The entry names a file of the pack and the heading of its first section.
    let entry = &definitions()["strategy-tool"];
    let file = "strategy.md";
    assert!(entry.contains(file), "{entry}");
    let tool = read(&format!("{EXAMPLE}/{file}"));
    let first = tool.split("\n## ").nth(1).expect("the file has a section");
    let (heading, body) = first.split_once('\n').unwrap();
    assert!(entry.contains(heading), "the entry names {heading:?}");

    // Each rule is a list item that opens with the hook's name.
    let rule = Regex::new(r"(?m)^- `([a-z-]+)`:").unwrap();
    let ruled: Vec<&str> = rule
        .captures_iter(body)
        .map(|captured| captured.get(1).unwrap().as_str())
        .collect();
    assert_eq!(ruled, hooks());
}

#[test]
fn the_example_names_no_tool_host_or_person() {
    for file in example_files() {
        assert_names_nothing_of_one_installation(&file, &read(&file));
    }
}

/// The shapes by which text would name one installation: a path of a machine, a
/// host, a provider or model, a repository or a person's address.
fn assert_names_nothing_of_one_installation(name: &str, text: &str) {
    for pattern in [
        r"/(?:var/)?home/|/Users/|/root/|/run/secrets|/var/mnt/",
        r"(?i)\b(?:babbie|metal-1|compute-1|oreb|mani)\b|\.ts\.net\b",
        r"(?i)\b(?:claude|codex|opus|sonnet|haiku|fable|sol)\b|\bgpt-",
        r"rad:z[1-9A-HJ-NP-Za-km-z]{8,}",
        r"\bweforge-(?:commons|infra|internal|explorer|docket)\b|\bpentaxis93\b|\bgazette-works\b",
        r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
    ] {
        let pattern = Regex::new(pattern).unwrap();
        for (number, line) in text.lines().enumerate() {
            assert!(
                !pattern.is_match(line),
                "{name}:{}: {pattern} matches {line}",
                number + 1
            );
        }
    }
}

#[test]
fn the_example_lies_where_the_installed_factory_copies_it() {
    assert!(Path::new(ROOT).join(EXAMPLE).join("pack.toml").is_file());
    let copied = read("nix/packs.nix")
        .lines()
        .find_map(|line| {
            line.trim()
                .strip_prefix("for entry in ")?
                .strip_suffix("; do")
                .map(str::to_owned)
        })
        .expect("the list of a pack's directories that are installed");
    let top = EXAMPLE.split('/').next().unwrap();
    assert!(
        copied.split_whitespace().any(|entry| entry == top),
        "{copied}"
    );
}
