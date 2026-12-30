//! The Superpowers integration is a Gas City pack beside the WeForge pack: the
//! formulas that continue a Mayor's convoy, and the copied prompts' commands.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const CHECKS: &str = "../assets/scripts/checks/";

fn pack_dir() -> PathBuf {
    Path::new(ROOT).join("methodologies/superpowers")
}

fn read_toml(path: &Path) -> Table {
    fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("{} is missing", path.display()))
        .parse()
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The check path of every `[[steps]]` and `[[template]]` entry that has one,
/// with the entry's id. The formula is read as TOML, so a copy's header
/// comments do not count.
fn check_paths(formula: &Table) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for kind in ["steps", "template"] {
        let Some(entries) = formula.get(kind).and_then(|e| e.as_array()) else {
            continue;
        };
        for entry in entries {
            let entry = entry.as_table().unwrap();
            let path = entry
                .get("check")
                .and_then(|c| c.get("check"))
                .and_then(|c| c.get("path"))
                .and_then(|p| p.as_str());
            if let Some(path) = path {
                found.push((entry["id"].as_str().unwrap().to_string(), path.to_string()));
            }
        }
    }
    found
}

fn formula(name: &str) -> Table {
    read_toml(&pack_dir().join(format!("formulas/{name}.formula.toml")))
}

#[test]
fn each_copy_checks_through_the_gascity_packs_scripts() {
    let build = format!("{CHECKS}build-artifact-valid.sh");
    let approved = format!("{CHECKS}implementation-review-approved.sh");
    let expected: [(&str, Vec<(&str, &str)>); 4] = [
        (
            "superpowers-development",
            vec![("implement", build.as_str())],
        ),
        (
            "superpowers-development-item",
            vec![("implement-item", build.as_str())],
        ),
        (
            "superpowers-code-review",
            vec![
                ("{target}.superpowers-code-review-loop", approved.as_str()),
                ("{target}", build.as_str()),
            ],
        ),
        (
            "superpowers-task-review",
            vec![("{target}.superpowers-task-review-loop", approved.as_str())],
        ),
    ];
    for (name, want) in expected {
        let mut got = check_paths(&formula(name));
        got.sort();
        let mut want: Vec<(String, String)> = want
            .into_iter()
            .map(|(id, path)| (id.to_string(), path.to_string()))
            .collect();
        want.sort();
        assert_eq!(got, want, "{name}");
    }
}

const CONTINUATION: &str = "superpowers-build-from-convoy";

#[test]
fn the_continuation_is_a_cataloged_formula_over_the_convoy_base() {
    let formula = formula(CONTINUATION);
    assert_eq!(formula["formula"].as_str(), Some(CONTINUATION));
    assert_eq!(formula["contract"].as_str(), Some("graph.v2"));
    assert_eq!(
        formula["extends"].as_array().unwrap(),
        &[toml::Value::from("build-from-convoy-base")]
    );
    assert_eq!(formula["catalog"]["name"].as_str(), Some(CONTINUATION));
    // The selectors are the Superpowers pack's own.
    let selectors: Vec<(&str, &str)> = formula["vars"]
        .as_table()
        .unwrap()
        .iter()
        .map(|(name, var)| (name.as_str(), var["default"].as_str().unwrap()))
        .collect();
    assert_eq!(
        selectors,
        [
            ("code_review_formula", "superpowers-review"),
            ("implementation_formula", "superpowers-implementation"),
            (
                "implementation_item_formula",
                "superpowers-development-item"
            ),
            ("implementation_target", "superpowers.implementer"),
            ("review_fix_formula", "superpowers-fix-loop"),
        ]
    );
}

#[test]
fn the_continuation_overrides_four_steps_in_order() {
    let expected: Table = r#"
[[steps]]
id = "implement"
needs = ["prepare-convoy"]
condition = "{{drain_policy}} == separate"
metadata = { "gc.run_target" = "{{implementation_target}}" }
description_file = "../assets/workflows/superpowers-build/implement.md"

[steps.drain]
context = "separate"
formula = "superpowers-development"
member_access = "exclusive"

[[steps]]
id = "implement-same-session"
needs = ["prepare-convoy"]
condition = "{{drain_policy}} == same-session"
metadata = { "gc.run_target" = "{{implementation_target}}" }
description_file = "../assets/workflows/superpowers-build/implement-same-session.md"

[steps.drain]
context = "shared"
formula = "superpowers-development-item"
on_item_failure = "skip_remaining"
member_access = "exclusive"

[steps.drain.item]
single_lane = true

[[steps]]
id = "review"
needs = ["prepare-review"]
metadata = { "gc.run_target" = "superpowers.code-reviewer", "gc.build.artifact_schema" = "gc.build.review.v1", "gc.build.artifact_path_keys" = "gc.build.review_report_path" }
expand = "superpowers-code-review"
expand_vars = { implementation_target = "{{implementation_target}}", review_mode = "{{review_mode}}", artifact_path_keys = "gc.build.review_report_path" }
description_file = "../assets/workflows/superpowers-build/review.md"

[[steps]]
id = "finalize"
needs = ["repair-review"]
metadata = { "gc.run_target" = "superpowers.finisher", "gc.build.artifact_schema" = "gc.build.final-report.v1", "gc.build.artifact_path_keys" = "gc.build.final_report_path" }
description_file = "../assets/workflows/build-from-review-base/finalize.md"

[steps.check]
max_attempts = 3

[steps.check.check]
mode = "exec"
path = "../assets/scripts/checks/build-artifact-valid.sh"
timeout = "5m"
"#
    .parse()
    .unwrap();
    let mut steps = formula(CONTINUATION)["steps"].clone();
    for step in steps.as_array_mut().unwrap() {
        step.as_table_mut().unwrap().remove("title");
    }
    assert_eq!(steps, expected["steps"]);
}

/// Every file under `dir`, relative to the pack.
fn files_under(dir: &Path, found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files_under(&path, found);
        } else {
            let relative = path.strip_prefix(pack_dir()).unwrap();
            found.push(relative.to_string_lossy().into_owned());
        }
    }
}

#[test]
fn the_two_packs_ship_no_common_asset_path() {
    let mut ours = Vec::new();
    files_under(&pack_dir().join("assets"), &mut ours);
    for path in ours {
        assert!(
            !Path::new(ROOT).join(&path).exists(),
            "the WeForge pack also ships {path}"
        );
    }
}

/// The city's Superpowers build checks its documents with upstream's artifact
/// gate. The programs check sets `GASCITY_PACKS_SRC`; elsewhere nothing runs.
#[test]
fn upstreams_artifact_gate_accepts_a_sound_document() {
    let Some(packs) = std::env::var_os("GASCITY_PACKS_SRC") else {
        eprintln!("GASCITY_PACKS_SRC is unset; skipping the artifact gate");
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let step = serde_json::json!({"metadata": {
        "gc.build.artifact_schema": "gc.build.requirements.v1",
        "gc.build.artifact_path_keys": "gc.implementation.summary_path",
        "gc.implementation.summary_path": format!("{ROOT}/tests/fixtures/build-requirements.md"),
    }});
    fs::write(dir.path().join("step.json"), step.to_string()).unwrap();
    let gc = dir.path().join("gc");
    fs::write(&gc, "#!/bin/sh\ncat \"$(dirname \"$0\")/step.json\"\n").unwrap();
    fs::set_permissions(&gc, fs::Permissions::from_mode(0o755)).unwrap();
    // Gas City executes the script itself. The check's sandbox has no
    // `/usr/bin/env` for its first line, so bash runs it here.
    let script = Path::new(&packs).join("gascity/assets/scripts/checks/build-artifact-valid.sh");
    assert!(
        fs::metadata(&script).unwrap().permissions().mode() & 0o111 != 0,
        "{} is not executable",
        script.display()
    );
    let output = Command::new("bash")
        .arg(&script)
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env("GC_BEAD_ID", "step")
        .env_remove("GC_WORK_DIR")
        .output()
        .unwrap();
    assert!(
        output.status.success()
            && String::from_utf8_lossy(&output.stdout).contains("build artifact valid"),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// The beads of two tasks of one build, each reviewed in two rounds, as Gas
/// City records them: the steps of both tasks, and of both rounds, go by the
/// same names. Each recorded path ends in its bead's task and round.
fn two_tasks_of_two_rounds() -> Vec<serde_json::Value> {
    let lanes = [
        ("spec-compliance-review", "code_review.spec_report_path"),
        (
            "apply-spec-compliance-findings",
            "code_review.spec_apply_path",
        ),
        ("code-quality-review", "code_review.quality_report_path"),
        ("apply-code-quality-findings", "code_review.report_path"),
    ];
    let loop_step = "task-review.superpowers-task-review-loop";
    let bead = |id: String, root: &str, step: &str, kind: &str, scope: &str, path: (&str, &str)| {
        let mut metadata = serde_json::json!({
            "gc.root_bead_id": root, "gc.step_id": step, "gc.kind": kind,
        });
        if !scope.is_empty() {
            metadata["gc.scope_ref"] = scope.into();
        }
        metadata[path.0] = path.1.into();
        serde_json::json!({"id": id, "metadata": metadata})
    };
    let mut beads = Vec::new();
    for root in ["task1", "task2"] {
        for round in ["1", "2"] {
            let scope = format!("{loop_step}.iteration.{round}");
            let at = format!("{root}.{round}");
            for (lane, key) in lanes {
                let step = format!("task-review.{lane}");
                let id = format!("{at}.{lane}");
                beads.push(bead(id, root, &step, "task", &scope, (key, &at)));
                let id = format!("{at}.{lane}.check");
                beads.push(bead(id, root, &step, "scope-check", &scope, (key, "no")));
            }
            // The round's own bead repeats its lanes' keys.
            let id = format!("{at}.iteration");
            let path = ("code_review.report_path", at.as_str());
            beads.push(bead(id, root, loop_step, "scope", "", path));
        }
        for (step, path) in [(loop_step, format!("{root}.2")), ("implement", "no".into())] {
            let id = format!("{root}.{step}");
            let path = ("code_review.report_path", path.as_str());
            beads.push(bead(id, root, step, "ralph", "", path));
        }
    }
    beads
}

/// Runs the one command block of a task-review prompt that lists beads, as the
/// prompt gives it, for a claim of `id` under `root`, over those beads. The
/// stand-in `gc` narrows them by each `--metadata-field`, as `bd list` does.
fn looks_up(prompt: &str, root: &str, id: &str) -> Vec<serde_json::Value> {
    let path = format!("assets/workflows/superpowers-task-review/{prompt}.md");
    let text = fs::read_to_string(pack_dir().join(&path)).unwrap();
    let blocks: Vec<&str> = text
        .split("```bash\n")
        .skip(1)
        .map(|rest| rest.split("```").next().unwrap())
        .filter(|block| block.starts_with("gc bd list --all --limit 0 "))
        .collect();
    assert_eq!(blocks.len(), 1, "{path}");
    let dir = tempfile::tempdir().unwrap();
    let store = serde_json::Value::from(two_tasks_of_two_rounds());
    fs::write(dir.path().join("beads.json"), store.to_string()).unwrap();
    let gc = dir.path().join("gc");
    fs::write(
        &gc,
        "#!/bin/sh\n\
         beads=$(cat \"$(dirname \"$0\")/beads.json\")\n\
         while [ $# -gt 0 ]; do\n\
         if [ \"$1\" = --metadata-field ]; then\n\
         beads=$(printf %s \"$beads\" | jq --arg k \"${2%%=*}\" --arg v \"${2#*=}\" \
         '[.[] | select(.metadata[$k] == $v)]')\n\
         fi\n\
         shift\n\
         done\n\
         printf %s \"$beads\"\n",
    )
    .unwrap();
    fs::set_permissions(&gc, fs::Permissions::from_mode(0o755)).unwrap();
    let output = Command::new("bash")
        .args(["-c", blocks[0]])
        .env(
            "PATH",
            format!(
                "{}:{}",
                dir.path().display(),
                std::env::var("PATH").unwrap()
            ),
        )
        .env("CLAIMED_ROOT_BEAD_ID", root)
        .env("CLAIMED_BEAD_ID", id)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{path}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::Deserializer::from_slice(&output.stdout)
        .into_iter()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn the_task_reviews_lanes_find_their_own_tasks_round() {
    for prompt in [
        "{target}.apply-spec-compliance-findings",
        "{target}.code-quality-review",
        "{target}.apply-code-quality-findings",
    ] {
        for (root, round) in [("task1", "1"), ("task2", "1"), ("task2", "2")] {
            let at = format!("{root}.{round}");
            let found = looks_up(prompt, root, &format!("{at}.code-quality-review"));
            let mut steps: Vec<&str> = Vec::new();
            for bead in &found {
                for (key, value) in bead.as_object().unwrap() {
                    if key == "gc.step_id" {
                        steps.push(value.as_str().unwrap());
                    } else {
                        assert_eq!(value.as_str(), Some(at.as_str()), "{prompt}: {key}");
                    }
                }
            }
            steps.sort();
            assert_eq!(
                steps,
                [
                    "task-review.apply-code-quality-findings",
                    "task-review.apply-spec-compliance-findings",
                    "task-review.code-quality-review",
                    "task-review.spec-compliance-review",
                ],
                "{prompt} at {at}"
            );
        }
    }
}

#[test]
fn the_task_reviews_final_step_finds_its_own_tasks_loop() {
    for root in ["task1", "task2"] {
        let found = looks_up("{target}", root, "the-expansion-target");
        let latest = format!("{root}.2");
        assert_eq!(
            found,
            [serde_json::json!({"code_review.report_path": latest})]
        );
    }
}
