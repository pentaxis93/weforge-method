//! There is one path to a project's forge: no skill, prompt, command, formula,
//! order, fragment or check of the pack gives a session or a script a command
//! that reaches a forge, save through `weforge-forge`. The radicle skill alone
//! may inspect a repository beneath it.

use std::fs;
use std::path::Path;

use regex::Regex;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PACKS: [&str; 2] = ["", "methodologies/superpowers/"];
const DIRECTORIES: [&str; 8] = [
    "skills",
    "agents",
    "commands",
    "formulas",
    "orders",
    "template-fragments",
    "assets",
    "doctor",
];
const RADICLE: &str = "skills/radicle/SKILL.md";

/// Whether the words after `rad` are one of its inspection commands, options
/// set aside.
fn inspects(words: &str) -> bool {
    let mut words = words
        .split_whitespace()
        .map(|word| word.trim_end_matches(|end: char| !end.is_ascii_alphanumeric()));
    loop {
        match words.next() {
            Some("--version" | "self" | "inspect") => return true,
            Some("--repo") => {
                words.next();
            }
            Some(option) if option.starts_with('-') => {}
            Some("patch") => {
                return matches!(words.next(), Some("list" | "show" | "diff" | "cache"));
            }
            Some("cob") => return words.next() == Some("show"),
            _ => return false,
        }
    }
}

/// The lines of the pack's file at `path` that reach a forge. A line that ends
/// in a backslash is read with the next, and quotes are taken away.
fn second_paths(path: &str, text: &str) -> Vec<String> {
    let forge = Regex::new(r"\b(?:rad|gh)\s+\S").unwrap();
    let git = Regex::new(concat!(
        r"\bgit\b(?:\s+(?:-[cC]\s+\S+|--?[\w-]+(?:=\S+)?))*\s+",
        r"(?:push|fetch|pull|clone|ls-remote|remote\s+(?:add|set-url))\b",
    ))
    .unwrap();
    let mut found = Vec::new();
    let mut lines = text.lines().enumerate();
    while let Some((index, first)) = lines.next() {
        let mut line = first.to_string();
        while line.ends_with('\\') {
            line.pop();
            let Some((_, next)) = lines.next() else { break };
            line.push_str(next);
        }
        let bare = line.replace(['"', '\''], "");
        let reaches = git.is_match(&bare)
            || forge.find_iter(&bare).any(|command| {
                let command = &bare[command.start()..];
                let allowed = path == RADICLE && command.strip_prefix("rad").is_some_and(inspects);
                !allowed
            });
        if reaches {
            found.push(format!("{path}:{}: {}", index + 1, line.trim()));
        }
    }
    found
}

/// Every file under `directory`, by its path from the root, with its text.
fn read(directory: &str, files: &mut Vec<(String, String)>) {
    let Ok(entries) = fs::read_dir(Path::new(ROOT).join(directory)) else {
        return;
    };
    for entry in entries {
        let entry = entry.unwrap();
        let path = format!("{directory}/{}", entry.file_name().to_string_lossy());
        if entry.path().is_dir() {
            read(&path, files);
        } else {
            let bytes = fs::read(entry.path()).unwrap();
            files.push((path, String::from_utf8_lossy(&bytes).into_owned()));
        }
    }
}

fn scanned() -> Vec<(String, String)> {
    let mut files = Vec::new();
    for pack in PACKS {
        for directory in DIRECTORIES {
            read(&format!("{pack}{directory}"), &mut files);
        }
    }
    files.sort();
    files
}

#[test]
fn no_prompt_skill_or_fragment_reaches_a_forge_but_through_weforge_forge() {
    let found: Vec<String> = scanned()
        .iter()
        .flat_map(|(path, text)| second_paths(path, text))
        .collect();
    assert!(
        found.is_empty(),
        "a second path to a forge:\n{}",
        found.join("\n")
    );
}

#[test]
fn the_allowed_commands_are_the_radicle_skill_s_alone() {
    for command in [
        "rad --version",
        "rad self --did",
        r#"rad inspect "$RID" --delegates"#,
        "rad patch list --all",
        "`rad patch show <patch-id> -v`",
        r#"rad patch diff "$PATCH""#,
        "`rad patch cache`",
        r#"rad cob show --repo "$RID""#,
        r#"rad --repo "$RID" patch show "$PATCH""#,
    ] {
        assert_eq!(second_paths(RADICLE, command), [""; 0], "{command}");
        for other in [
            "skills/ship/SKILL.md",
            "methodologies/superpowers/skills/radicle/SKILL.md",
        ] {
            assert_eq!(second_paths(other, command).len(), 1, "{other}: {command}");
        }
    }
}

#[test]
fn the_scan_fails_a_command_however_it_is_written() {
    for command in [
        r#"rad --repo "$RID" patch merge"#,
        "rad issue list",
        "rad self && rad patch delete abc",
        r#"echo "$(rad path)""#,
        "gh pr list",
        r#"git -C "$DIR" push"#,
        "git --git-dir=x fetch",
        "git -C \"$DIR\" \\\n  push",
        "git pull",
        "git clone url",
        "git ls-remote origin",
        "git remote add origin url",
        "git remote set-url origin url",
    ] {
        for path in [RADICLE, "skills/ship/SKILL.md"] {
            assert_eq!(second_paths(path, command).len(), 1, "{path}: {command}");
        }
    }
    for command in [
        "git rebase main",
        "git merge-base main HEAD",
        "git rev-parse HEAD",
        "git remote -v",
        "weforge-forge push-ref refs/heads/slug",
    ] {
        assert_eq!(second_paths(RADICLE, command), [""; 0], "{command}");
    }
}

#[test]
fn the_scan_reads_every_directory_that_exists() {
    let files = scanned();
    for pack in PACKS {
        for directory in DIRECTORIES {
            let directory = format!("{pack}{directory}");
            if Path::new(ROOT).join(&directory).is_dir() {
                assert!(
                    files
                        .iter()
                        .any(|(path, _)| path.starts_with(&format!("{directory}/"))),
                    "no file read under {directory}"
                );
            }
        }
    }
}
