//! The pack's skills. Carried from `weforge/checks/check.py`.

use std::fs;
use std::path::Path;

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

#[test]
fn reshape_keeps_a_methodologys_committed_artifacts() {
    let text = squashed(&skill("reshape"));
    let required = "A methodology's committed artifacts, such as Superpowers' specs and plans, are \
                    part of the selected work and stay where the methodology puts them.";
    assert!(text.contains(required), "reshape must say: {required}");
}

#[test]
fn radicles_merge_comment_names_the_slug() {
    let text = squashed(&skill("radicle"));
    let required = "rad issue comment \"$ISSUE\" -m \"Resolved as \\`$SLUG\\` by patch $PATCH, \
                    merged as $HEAD.\"";
    assert!(text.contains(required), "radicle must say: {required}");
}

#[test]
fn radicle_syncs_after_a_merge_pushed_without_sync() {
    let text = squashed(&skill("radicle"));
    assert!(
        text.contains("After a merge pushed with `-o no-sync`, run `rad sync`."),
        "radicle must replicate a merge pushed without sync"
    );
}

#[test]
fn radicle_pushes_a_branch_by_its_full_refspec() {
    let text = squashed(&skill("radicle"));
    assert!(
        text.contains(
            "Push a branch by its full refspec, never a branch that tracks the default branch."
        ),
        "radicle must prevent a branch's tracking configuration from selecting the push target"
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

#[test]
fn no_skill_names_the_plugin() {
    let mut files = Vec::new();
    markdown_files(&Path::new(ROOT).join("skills"), &mut files);
    assert!(!files.is_empty());
    for path in files {
        let text = fs::read_to_string(&path).unwrap();
        for form in ["weforge:", "weforge-method:"] {
            assert!(
                !text.contains(form),
                "{} names a skill as {form}",
                path.display()
            );
        }
    }
}
