//! The publish formula and its prompts, and the shim that runs the merged gate.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use regex::Regex;
use serde_json::json;
use support::Harness;
use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PROPOSAL: &str = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
const COMMIT: &str = "a4c3816ef06bb1aa03250bb7a97b8634a417b2de";

fn root() -> PathBuf {
    PathBuf::from(ROOT)
}

/// A publish prompt on one line, so a phrase is found across its wraps.
fn prompt(relative: &str) -> String {
    let path = root().join("assets/workflows").join(relative);
    fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("{} is missing", path.display()))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn files_under(dir: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files_under(&path));
        } else {
            found.push(path);
        }
    }
    found
}

#[test]
fn the_formula_keeps_upstreams_step_ids_and_vars() {
    let path = root().join("formulas/publish.toml");
    assert!(path.is_file(), "publish override is missing");
    let data: Table = fs::read_to_string(&path).unwrap().parse().unwrap();
    assert_eq!(data["formula"].as_str(), Some("publish"));
    assert_eq!(data["version"].as_integer(), Some(1));
    assert_eq!(data["contract"].as_str(), Some("graph.v2"));
    assert_eq!(data["internal"].as_bool(), Some(true));
    assert_eq!(data["target_required"].as_bool(), Some(false));

    let vars = data["vars"].as_table().unwrap();
    assert_eq!(
        vars.keys().collect::<Vec<_>>(),
        ["final_report", "open_pr", "push"]
    );
    assert_eq!(vars["final_report"]["required"].as_bool(), Some(true));
    assert_eq!(vars["push"]["default"].as_str(), Some("false"));
    assert_eq!(vars["open_pr"]["default"].as_str(), Some("false"));

    let steps = data["steps"].as_array().unwrap();
    let ids: Vec<&str> = steps.iter().map(|s| s["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["preflight", "push", "open-pr"]);
    let needs: Vec<Vec<&str>> = steps
        .iter()
        .map(|s| {
            s.get("needs")
                .map(|n| {
                    n.as_array()
                        .unwrap()
                        .iter()
                        .map(|v| v.as_str().unwrap())
                        .collect()
                })
                .unwrap_or_default()
        })
        .collect();
    assert_eq!(needs, [vec![], vec!["preflight"], vec!["push"]]);
    let targets: Vec<(usize, &str)> = steps
        .iter()
        .map(|s| {
            let metadata = s["metadata"].as_table().unwrap();
            (metadata.len(), metadata["gc.run_target"].as_str().unwrap())
        })
        .collect();
    assert_eq!(
        targets,
        [
            (1, "gc.run-operator"),
            (1, "gc.publisher"),
            (1, "gc.publisher")
        ]
    );
    let files: Vec<&str> = steps
        .iter()
        .map(|s| s["description_file"].as_str().unwrap())
        .collect();
    assert_eq!(
        files,
        [
            "../assets/workflows/publish/preflight.md",
            "../assets/workflows/publish/propose.md",
            "../assets/workflows/publish/merge.md",
        ]
    );
    for file in files {
        assert!(path.parent().unwrap().join(file).is_file(), "{file}");
    }
    let check = steps[2]["check"].as_table().unwrap();
    assert_eq!(check["max_attempts"].as_integer(), Some(1));
    let inner = check["check"].as_table().unwrap();
    assert_eq!(inner["mode"].as_str(), Some("exec"));
    assert_eq!(
        path.parent()
            .unwrap()
            .join(inner["path"].as_str().unwrap())
            .canonicalize()
            .unwrap(),
        root().join("assets/scripts/checks/merged.sh")
    );
    assert_eq!(inner["timeout"].as_str(), Some("2m"));
}

#[test]
fn the_proposals_body_is_the_deliverys_report() {
    // Nothing else is written: the proposal holds the report, and a refused
    // store ID is named anew rather than parked.
    let text = prompt("publish/propose.md");
    for rule in [
        "The body is the delivery's report",
        "say the result, how it was checked and by whom, who reviewed the build and with what result, what may still go wrong and how to go back",
        "Name no store ID",
        "`{\"refused\": \"store-id\"}`, from `propose` or `review`, is no park",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
}

#[test]
fn no_prompt_names_a_forge_command() {
    let prompts = files_under(&root().join("assets/workflows"));
    assert!(!prompts.is_empty(), "publish prompts are missing");
    let forbidden = Regex::new(r"\b(?:rad|gh)\s|git push").unwrap();
    for path in prompts {
        let text = fs::read_to_string(&path).unwrap();
        assert!(!forbidden.is_match(&text), "{}", path.display());
    }
}

#[test]
fn the_shim_runs_the_merged_check_by_name() {
    let shim = root().join("assets/scripts/checks/merged.sh");
    let text = fs::read_to_string(&shim).unwrap();
    assert!(text.starts_with("#!/bin/sh\n"), "{text}");
    assert!(text.contains("exec weforge-merged-check \"$@\""), "{text}");

    let harness = Harness::new();
    harness.link("gc");
    harness.link("forge stub");
    let dir = root_of_binary();
    let base = harness.root.path();
    fs::write(
        base.join("fixture.json"),
        json!({
            "iteration": [{"id": "iteration", "metadata": {"gc.root_bead_id": "workflow"}}],
            "root": [{"id": "workflow", "metadata": {
                "weforge.forge.propose.id": PROPOSAL,
                "weforge.publish.tested_commit": COMMIT}}],
            "state": {"status": "merged", "head": COMMIT,
                      "merged_commit": COMMIT, "ci": "none"},
        })
        .to_string(),
    )
    .unwrap();
    let output = Command::new(&shim)
        .current_dir(base)
        .env_clear()
        .env(
            "PATH",
            format!("{}:{}:/usr/bin:/bin", harness.bin.display(), dir.display()),
        )
        .env("HOME", base)
        .env("GC_BEAD_ID", "iteration")
        .env("WEFORGE_FORGE_CMD", harness.bin.join("forge stub"))
        .env("CALLS", &harness.log)
        .env("FIXTURE", base.join("fixture.json"))
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("publish gate passed"));
    assert_eq!(harness.calls().len(), 3);
}

/// The directory holding the built programs.
fn root_of_binary() -> PathBuf {
    Path::new(env!("CARGO_BIN_EXE_weforge-merged-check"))
        .parent()
        .unwrap()
        .to_path_buf()
}

/// Each `weforge-forge <verb>` command with arguments that the step's code
/// spans and blocks give.
fn forge_commands(text: &str, verb: &str) -> Vec<String> {
    let pattern = Regex::new(&format!(
        r"`(weforge-forge(?:\s+--repo\s+\S+)?\s+{verb}\s+(?:<|--)[^`]*)`"
    ))
    .unwrap();
    pattern
        .captures_iter(text)
        .map(|found| found[1].to_string())
        .collect()
}

#[test]
fn every_propose_names_the_branch_and_every_merge_the_tested_head() {
    let propose = prompt("publish/propose.md");
    let proposed = forge_commands(&propose, "propose");
    assert!(proposed.len() >= 2, "a new proposal and an update");
    for command in proposed {
        assert!(command.contains("--branch"), "{command}");
    }
    let merge = prompt("publish/merge.md");
    let merged = forge_commands(&merge, "merge");
    assert!(!merged.is_empty());
    for command in merged {
        assert!(command.contains("--head"), "{command}");
    }
}
