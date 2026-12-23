//! The loop's account is a skill of the pack, read by a session of any city.
//! These tests read its names, labels and command forms, and no sentence of it.

use std::fs;
use std::path::Path;

use regex::Regex;

fn skill() -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("skills/loop/SKILL.md")).unwrap()
}

/// The command lines of the skill's fenced blocks.
fn commands(text: &str) -> Vec<String> {
    let mut fenced = false;
    let mut found = Vec::new();
    for line in text.lines() {
        if line.starts_with("```") {
            fenced = !fenced;
        } else if fenced {
            found.push(line.trim().to_owned());
        }
    }
    found
}

#[test]
fn the_skill_is_named_loop() {
    let text = skill();
    let front = text.strip_prefix("---\n").unwrap();
    let front = front.split_once("\n---\n").unwrap().0;
    assert!(front.lines().any(|line| line == "name: loop"));
    assert!(
        front
            .lines()
            .any(|line| line.starts_with("description: Use when "))
    );
}

#[test]
fn the_skill_names_three_phases_and_no_deploy() {
    let text = skill();
    let mut phases: Vec<&str> = Regex::new(r"phase:([a-z]+)")
        .unwrap()
        .captures_iter(&text)
        .map(|found| found.get(1).unwrap().as_str())
        .collect();
    phases.sort_unstable();
    phases.dedup();
    assert_eq!(phases, ["brainstorm", "build", "plan"]);
    assert!(!text.to_lowercase().contains("deploy"));
}

#[test]
fn the_skill_names_no_repository_radicle_id_or_machine() {
    let text = skill();
    let found = Regex::new(
        r"(?i)\b(?:weforge-commons|weforge-infra|weforge-internal|weforge-explorer|weforge-docket|gazette-works|pentaxis93[\w-]*|babbie|oreb|mani|metal-1|compute-1)\b|rad:z[1-9A-HJ-NP-Za-km-z]+|/var/|/home/|/run/|~/",
    )
    .unwrap()
    .find(&text)
    .map(|found| found.as_str().to_owned());
    assert_eq!(found, None);
}

/// A feature's record is an epic. The command forms a session copies make it
/// one, and none of them makes a bead of the store's `feature` type.
#[test]
fn the_skill_s_commands_make_a_feature_s_record_an_epic() {
    let commands = commands(&skill());
    let record: Vec<&String> = commands
        .iter()
        .filter(|line| line.contains(" create ") && line.contains("-d \"<brief>\""))
        .collect();
    assert_eq!(record.len(), 1, "one form makes the feature's record");
    assert!(record[0].contains(" -t epic "), "{}", record[0]);
    let typed = Regex::new(r"(?:-t|--type)[ =]feature\b").unwrap();
    assert!(!commands.iter().any(|line| typed.is_match(line)));
}
