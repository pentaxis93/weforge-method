//! The hand is the pack's session for a person: interactive, claims nothing,
//! never drains.

use std::fs;
use std::path::Path;

use regex::Regex;

fn read(relative: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative);
    assert!(path.is_file(), "{relative} is missing");
    fs::read_to_string(path).unwrap()
}

fn squash(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_manifest_has_exactly_three_keys() {
    let table: toml::Table = read("agents/hand/agent.toml").parse().unwrap();
    let mut keys: Vec<&str> = table.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["description", "prompt_mode", "work_dir"]);
    assert_eq!(
        table["description"].as_str().unwrap(),
        "A session for a person, or for a part no rig can take: interactive, claims nothing, never drains"
    );
    assert_eq!(table["prompt_mode"].as_str().unwrap(), "arg");
    assert_eq!(
        table["work_dir"].as_str().unwrap(),
        "{{ if .RigRoot }}{{.RigRoot}}/worktrees{{ else }}{{.CityRoot}}/.gc/worktrees{{ end }}/{{.AgentBase}}"
    );
}

#[test]
fn the_prompt_names_the_hands_duties() {
    let text = squash(&read("agents/hand/prompt.template.md"));
    assert!(text.contains("# Hand"));
    for duty in [
        "claims nothing",
        "never drains",
        "runs no formula",
        "seeks no work",
        "first message",
        "before asking anything",
        "starts from nothing else",
        "does nothing",
        "loads no skill",
        "answers in one line",
        "gc bd --city {{ .CityRoot }}",
        "CONTRIBUTING.md",
        "$GC_ALIAS",
        "where it would become text",
        "by its slug",
    ] {
        assert!(text.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_prompt_keeps_to_what_a_hand_may_do() {
    let text = read("agents/hand/prompt.template.md");
    for forbidden in [
        "gc hook --claim",
        "drain-ack",
        "request-restart",
        "gc mail send human",
    ] {
        assert!(!text.contains(forbidden), "contains {forbidden:?}");
    }
    let ids = Regex::new(r"\b(?:wf|wc|wm|wi)-[a-z0-9]+\b").unwrap();
    assert!(!ids.is_match(&text));
    assert!(text.lines().count() < 60, "the prompt is over sixty lines");
    assert_eq!(
        text.matches("Mayor").count(),
        1,
        "Mayor belongs in the mail sentence only"
    );
}

#[test]
fn the_prompt_notes_the_work_on_the_bead_its_charge_names() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("## ").next().unwrap());
    for duty in [
        "the bead its charge names",
        "where the work stands",
        "as a note",
        "at each step it finishes",
        "begins from those notes",
    ] {
        assert!(charge.contains(duty), "missing {duty:?}");
    }
}

#[test]
fn the_hand_sets_its_phase_bead_in_progress() {
    let text = read("agents/hand/prompt.template.md");
    let charge = text.split_once("## Your charge").unwrap().1;
    let charge = squash(charge.split("## ").next().unwrap());
    for duty in [
        "When the charge names a phase bead",
        "phase:<name>",
        "sets it in progress as it starts",
        "gc bd --city {{ .CityRoot }} update <bead> --status in_progress",
        "leaves its close to whoever the loop names",
    ] {
        assert!(charge.contains(duty), "missing {duty:?}");
    }
}
