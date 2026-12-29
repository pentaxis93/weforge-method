//! The Superpowers integration is a Gas City pack beside the WeForge pack. It
//! carries the shadow of the Superpowers formulas' check paths, of the task
//! review's context path, of the records three steps must make on the
//! workflow root and of Gas City's worker role, and none of the unloaded
//! material it replaced.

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
fn the_pack_is_named_and_imports_nothing() {
    let pack = read_toml(&pack_dir().join("pack.toml"));
    assert_eq!(pack.keys().collect::<Vec<_>>(), ["pack"]);
    let table = pack["pack"].as_table().unwrap();
    assert_eq!(table.len(), 2);
    assert_eq!(table["name"].as_str(), Some("weforge-superpowers"));
    assert_eq!(table["schema"].as_integer(), Some(2));
}

#[test]
fn the_pack_holds_only_what_a_pack_of_this_kind_needs() {
    let allowed = [
        "pack.toml",
        "upstream.toml",
        "README.md",
        "formulas",
        "assets",
        "template-fragments",
        "doctor",
    ];
    for entry in fs::read_dir(pack_dir()).unwrap() {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        assert!(allowed.contains(&name.as_str()), "{name} is not the pack's");
    }
}

#[test]
fn the_material_is_gone() {
    for retired in [
        "contract.toml",
        "agent-types.toml",
        "routes.toml",
        "brainstorming.md",
        "planning.md",
        "executing.md",
        "working.md",
        "finishing.md",
        "ship.md",
    ] {
        assert!(!pack_dir().join(retired).exists(), "{retired} remains");
    }
    let readme = fs::read_to_string(pack_dir().join("README.md")).unwrap();
    for line in readme.lines().filter(|line| line.starts_with('#')) {
        let heading = line.trim_start_matches('#').trim();
        for retired in ["Qualification scenarios", "Delegation", "Contract"] {
            assert_ne!(heading, retired, "the README keeps the material's heading");
        }
    }
}

#[test]
fn no_check_path_names_a_directory_nothing_creates() {
    for entry in fs::read_dir(pack_dir().join("formulas")).unwrap() {
        let path = entry.unwrap().path();
        let paths = check_paths(&read_toml(&path));
        for (id, check) in paths {
            assert!(
                !check.starts_with(".gc/scripts/checks/"),
                "{}: {id} checks {check}",
                path.display()
            );
        }
    }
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

/// The formula without its description and steps, which are checked apart.
fn continuation_head() -> Table {
    let mut formula = formula(CONTINUATION);
    formula.remove("description");
    formula.remove("steps");
    formula
}

#[test]
fn the_continuation_is_a_cataloged_formula_over_the_convoy_base() {
    let expected: Table = r#"
formula = "superpowers-build-from-convoy"
version = 1
contract = "graph.v2"
extends = ["build-from-convoy-base"]
target_required = false

[catalog]
name = "superpowers-build-from-convoy"
description = "Continue a Superpowers build from an implementation convoy through TDD implementation, code review, finalization, and optional publish."

[metadata.gc.methodology]
allowed_drain_policies = ["separate", "same-session"]
implementation_strategy = "drain"
interaction_modes = ["interactive", "autonomous", "headless"]
review_modes = ["report", "agent", "interactive"]
"#
    .parse()
    .unwrap();
    let mut head = continuation_head();
    let vars = head.remove("vars").expect("the formula declares vars");
    assert_eq!(head, expected);
    // The selectors are the Superpowers pack's own, and nothing else.
    let expected_vars: Table = r#"
[implementation_target]
description = "Superpowers task implementation role."
default = "superpowers.implementer"

[implementation_formula]
description = "Superpowers implementation entry formula."
default = "superpowers-implementation"

[implementation_item_formula]
description = "Superpowers single-item implementation formula."
default = "superpowers-development-item"

[code_review_formula]
description = "Superpowers code-review methodology formula."
default = "superpowers-review"

[review_fix_formula]
description = "Superpowers review-fix methodology formula."
default = "superpowers-fix-loop"
"#
    .parse()
    .unwrap();
    assert_eq!(vars.as_table().unwrap(), &expected_vars);
}

#[test]
fn the_continuation_describes_itself_in_two_paragraphs() {
    let formula = formula(CONTINUATION);
    let description = formula["description"].as_str().unwrap().trim();
    assert_eq!(description.split("\n\n").count(), 2, "{description}");
    for word in ["build-from-convoy-base", "code-review", "finisher"] {
        assert!(description.contains(word), "the description lacks {word}");
    }
}

#[test]
fn the_continuation_overrides_four_steps_in_order() {
    let expected: Table = r#"
[[steps]]
id = "implement"
title = "Drain Superpowers development"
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
title = "Drain Superpowers development in one shared session"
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
title = "Superpowers request code review"
needs = ["prepare-review"]
metadata = { "gc.run_target" = "superpowers.code-reviewer", "gc.build.artifact_schema" = "gc.build.review.v1", "gc.build.artifact_path_keys" = "gc.build.review_report_path" }
expand = "superpowers-code-review"
expand_vars = { implementation_target = "{{implementation_target}}", review_mode = "{{review_mode}}", artifact_path_keys = "gc.build.review_report_path" }
description_file = "../assets/workflows/superpowers-build/review.md"

[[steps]]
id = "finalize"
title = "Finalize continuation result"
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
    let formula = formula(CONTINUATION);
    assert_eq!(formula["steps"], expected["steps"]);
}

#[test]
fn the_continuation_inherits_the_steps_the_pack_does_not_change() {
    let formula = formula(CONTINUATION);
    for step in formula["steps"].as_array().unwrap() {
        let id = step["id"].as_str().unwrap();
        assert!(
            ![
                "prepare-convoy",
                "prepare-review",
                "repair-review",
                "publish"
            ]
            .contains(&id),
            "{id} is overridden"
        );
    }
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

fn recorded_paths() -> Vec<String> {
    read_toml(&pack_dir().join("upstream.toml"))["copies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["path"].as_str().unwrap().to_string())
        .collect()
}

#[test]
fn the_packs_prompts_are_recorded_copies() {
    let mut prompts = Vec::new();
    files_under(&pack_dir().join("assets"), &mut prompts);
    assert!(!prompts.is_empty());
    let recorded = recorded_paths();
    for prompt in prompts {
        assert!(
            recorded.contains(&prompt),
            "{prompt} is not a recorded copy"
        );
        // The convoy review's prepare-review is the WeForge pack's shadow.
        assert!(
            !prompt.starts_with("assets/workflows/build-from-convoy-base/"),
            "{prompt} is the WeForge pack's path"
        );
    }
}

#[test]
fn the_task_reviews_lanes_park() {
    let record = read_toml(&pack_dir().join("upstream.toml"));
    let copies = record["copies"].as_array().unwrap();
    let paragraph = copies
        .iter()
        .find_map(|copy| copy.get("appended_text").and_then(|text| text.as_str()))
        .expect("the record contains the parking paragraph");
    for lane in [
        "spec-compliance-review",
        "apply-spec-compliance-findings",
        "code-quality-review",
        "apply-code-quality-findings",
    ] {
        let path = format!("assets/workflows/superpowers-task-review/{{target}}.{lane}.md");
        assert!(
            copies
                .iter()
                .any(|copy| copy["path"].as_str() == Some(path.as_str())),
            "{path} is not recorded"
        );
        let text = fs::read_to_string(pack_dir().join(&path)).unwrap();
        assert!(
            text.ends_with(paragraph),
            "{path} does not append the parking paragraph"
        );
    }
}

#[test]
fn the_convoy_reviews_lanes_park() {
    let record = read_toml(&pack_dir().join("upstream.toml"));
    let copies = record["copies"].as_array().unwrap();
    let paragraph = copies
        .iter()
        .find_map(|copy| copy.get("appended_text").and_then(|text| text.as_str()))
        .expect("the record contains the parking paragraph");
    for lane in [
        "request-code-review",
        "gap-analysis-review",
        "process-code-review",
    ] {
        let path = format!("assets/workflows/superpowers-code-review/{{target}}.{lane}.md");
        assert!(
            copies
                .iter()
                .any(|copy| copy["path"].as_str() == Some(path.as_str())),
            "{path} is not recorded"
        );
        let text = fs::read_to_string(pack_dir().join(&path)).unwrap();
        assert!(
            text.ends_with(paragraph),
            "{path} does not append the parking paragraph"
        );
    }
}

#[test]
fn the_ten_command_running_prompts_are_copied() {
    let mut expected = [
        "assets/workflows/superpowers-development/verify-test-fails.md",
        "assets/workflows/superpowers-development/verify-test-passes.md",
        "assets/workflows/superpowers-development/implement-change.md",
        "assets/workflows/superpowers-task-review/{target}.spec-compliance-review.md",
        "assets/workflows/superpowers-task-review/{target}.apply-spec-compliance-findings.md",
        "assets/workflows/superpowers-task-review/{target}.code-quality-review.md",
        "assets/workflows/superpowers-task-review/{target}.apply-code-quality-findings.md",
        "assets/workflows/superpowers-code-review/{target}.request-code-review.md",
        "assets/workflows/superpowers-code-review/{target}.gap-analysis-review.md",
        "assets/workflows/superpowers-code-review/{target}.process-code-review.md",
    ];
    let record = read_toml(&pack_dir().join("upstream.toml"));
    let mut appended: Vec<&str> = record["copies"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|copy| copy.get("appended_text").is_some())
        .map(|copy| copy["path"].as_str().unwrap())
        .collect();
    appended.sort();
    expected.sort();
    assert_eq!(
        appended, expected,
        "the ten command-running prompts are recorded"
    );
    for path in expected {
        assert!(pack_dir().join(path).is_file(), "{path} is not copied");
    }
}

#[test]
fn the_task_reviews_lanes_read_the_context_path_from_the_workflow_root() {
    let recorded = recorded_paths();
    for lane in ["spec-compliance-review", "code-quality-review"] {
        let path = format!("assets/workflows/superpowers-task-review/{{target}}.{lane}.md");
        assert!(recorded.contains(&path), "{path} is not recorded");
        let text = fs::read_to_string(pack_dir().join(&path)).unwrap();
        assert!(
            text.contains("`gc.superpowers.task_review_context_path` from workflow root metadata"),
            "{path} does not say where the context path is"
        );
    }
}

#[test]
fn the_steps_that_must_write_the_workflow_root_say_so() {
    let recorded = recorded_paths();
    for (path, words) in [
        (
            "assets/workflows/superpowers-development/implement.md",
            "the summary you record on the workflow root at `gc.implementation.summary_path`",
        ),
        (
            "assets/workflows/build-from-review-base/repair-review.md",
            "`gc.build.repair_status=not_needed` on the workflow root",
        ),
        (
            "assets/workflows/build-from-review-base/finalize.md",
            "the artifact you record on the workflow root at `gc.build.final_report_path`",
        ),
    ] {
        assert!(
            recorded.contains(&path.to_string()),
            "{path} is not recorded"
        );
        let text = fs::read_to_string(pack_dir().join(path)).unwrap();
        assert!(
            text.contains(words),
            "{path} does not name the workflow root"
        );
    }
}

fn squashed(path: &str) -> String {
    let text = fs::read_to_string(pack_dir().join(path)).unwrap();
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn the_convoy_reviews_artifact_root_may_be_absolute() {
    // A derived build's artifact root is an absolute path outside the
    // checkout; upstream calls every artifact root rig-relative.
    let path = "assets/workflows/superpowers-code-review/{target}.setup-superpowers-code-review.md";
    assert!(
        recorded_paths().contains(&path.to_string()),
        "{path} is not recorded"
    );
    let text = squashed(path);
    assert!(
        text.contains("An absolute path stands as given, inside the rig repository or outside it"),
        "{path} does not take an absolute artifact root"
    );
    assert!(
        !text.contains("rig-relative"),
        "{path} still says rig-relative"
    );
}

#[test]
fn the_convoy_reviews_validator_is_the_gates_script() {
    // A rig made after Gas City stopped installing .gc/scripts holds no copy.
    let path = "assets/workflows/superpowers-code-review/{target}.md";
    assert!(
        recorded_paths().contains(&path.to_string()),
        "{path} is not recorded"
    );
    let text = squashed(path);
    assert!(
        text.contains("where `<check path>` is the `gc.check_path` recorded on the validation loop control bead"),
        "{path} does not name the gate's script"
    );
    assert!(
        !text.contains("<claimed-step-id> .gc/scripts/checks/"),
        "{path} still runs the rig's own copy"
    );
}

#[test]
fn the_implement_steps_validator_is_the_gates_script() {
    // weforge-commons and weforge-explorer hold no .gc/scripts/checks.
    let path = "assets/workflows/superpowers-development/implement.md";
    assert!(
        recorded_paths().contains(&path.to_string()),
        "{path} is not recorded"
    );
    let text = squashed(path);
    assert!(
        text.contains(
            "this step is gated by the script its gate runs, the `gc.check_path` recorded on \
             the validation loop control bead (the dependent of this step bead)"
        ),
        "{path} does not name the gate's script"
    );
    assert!(
        !text.contains("gated by `.gc/scripts/checks/"),
        "{path} still names the rig's own copy"
    );
}

#[test]
fn the_task_reviews_lanes_name_the_reviewer_prompt_where_the_rig_has_it() {
    // Claude workers searched the whole filesystem for "the installed" file.
    // The skills are in the rig's root; Gas City main starts a worker in the
    // task's worktree, where `$GC_DIR` finds nothing.
    for (lane, file) in [
        ("spec-compliance-review", "spec-reviewer-prompt.md"),
        ("code-quality-review", "code-quality-reviewer-prompt.md"),
    ] {
        let path = format!("assets/workflows/superpowers-task-review/{{target}}.{lane}.md");
        let text = squashed(&path);
        for words in [
            format!(
                "`${{GC_RIG_ROOT:-$GC_DIR}}/.claude/skills/superpowers.subagent-driven-development/{file}`"
            ),
            format!(
                "`${{GC_RIG_ROOT:-$GC_DIR}}/.agents/skills/superpowers.subagent-driven-development/{file}`"
            ),
            "`$GC_RIG_ROOT` being the root of the session's rig, even when the session starts \
             in a task's worktree"
                .to_string(),
            "and search for it nowhere else".to_string(),
        ] {
            assert!(text.contains(&words), "{path} lacks {words}");
        }
        assert!(
            !text.contains("`$GC_DIR/."),
            "{path} still reads the guidance from the session's start directory"
        );
        assert!(
            !text.contains("installed `subagent-driven-development/"),
            "{path} still names the file without a path"
        );
    }
}

#[test]
fn the_convoy_reviews_fix_lane_commits_its_repairs() {
    // Publish proposes the last item's head alone; an uncommitted repair is
    // lost and finalize fails the build over it.
    let path = "assets/workflows/superpowers-code-review/{target}.process-code-review.md";
    let text = squashed(path);
    for words in [
        "Commit the repairs before closing",
        "in a convoy whose items stack, the last item",
        "no store ID",
        "name the commit in the review-fix summary",
    ] {
        assert!(text.contains(words), "{path} lacks {words}");
    }
    assert!(
        !text.contains("each item's own commits"),
        "{path} still says publish takes each item's own commits"
    );
}

#[test]
fn the_convoy_reviews_lanes_find_their_own_loops_fix_lane() {
    // In the convoy's build the process lane's step id is
    // review.process-code-review; upstream names write-report's.
    for lane in ["request-code-review", "gap-analysis-review"] {
        let path = format!("assets/workflows/superpowers-code-review/{{target}}.{lane}.md");
        let text = squashed(&path);
        assert!(
            text.contains("this loop's own process lane")
                && text.contains("`review.process-code-review` in the convoy's build"),
            "{path} does not find its own loop's process lane"
        );
        assert!(
            !text.contains("gc.step_id=write-report.process-code-review"),
            "{path} still names write-report's lane"
        );
    }
}

#[test]
fn the_convoy_reviews_lanes_keep_each_attempts_report() {
    // A later attempt rewrites each report's path while the trail still cites
    // the earlier attempt's hash; publish's preflight needs those bytes.
    for (lane, report) in [
        ("request-code-review", "implementation-review-report"),
        ("gap-analysis-review", "gap-analysis-report"),
        ("process-code-review", "review-fix-summary"),
    ] {
        let path = format!("assets/workflows/superpowers-code-review/{{target}}.{lane}.md");
        let text = squashed(&path);
        for words in [
            "Keep each attempt's".to_string(),
            format!("write the same bytes also to `<artifact_root>/{report}.attempt-<attempt>.md`"),
            "where `<attempt>` is this lane's `gc.attempt`, 1 where it has none".to_string(),
            "Never change or remove another attempt's copy".to_string(),
            "never the copy's".to_string(),
        ] {
            assert!(text.contains(&words), "{path} lacks {words}");
        }
        // The copy is kept before the park, which ends the prompt.
        assert!(
            text.find("Keep each attempt's").unwrap() < text.find("When a command fails").unwrap(),
            "{path}"
        );
    }
}

const ROLE: &str = "template-fragments/gc-role-worker.template.md";
const METHODOLOGY: &str = "template-fragments/weforge-methodology.template.md";

#[test]
fn the_packs_fragments_are_recorded_copies() {
    let mut fragments = Vec::new();
    files_under(&pack_dir().join("template-fragments"), &mut fragments);
    fragments.sort();
    // The integration's own fragment copies nothing: it says which formula
    // the methodology continues with.
    assert_eq!(fragments, [ROLE, METHODOLOGY]);
    assert!(
        recorded_paths().contains(&ROLE.to_string()),
        "{ROLE} is not recorded"
    );
}

#[test]
fn the_worker_role_lets_a_step_write_the_beads_its_contract_names() {
    let text = fs::read_to_string(pack_dir().join(ROLE)).unwrap();
    // The fragment keeps upstream's name, so that it replaces upstream's.
    assert!(
        text.starts_with("{{ define \"gc-role-worker\" -}}\n"),
        "{text}"
    );
    // The two rules stand, and one exception answers both.
    for rule in [
        "Use no bead id except one from immediately preceding claim.",
        "Update or close exactly one explicit claimed bead id.",
    ] {
        assert!(text.contains(rule), "{ROLE} lacks upstream's rule {rule}");
    }
    assert!(
        text.contains(
            "One exception, to this and to using no bead id but the claim's: where the claimed \
             bead's description or result contract tells you to read, update or close another bead, \
             such as the workflow root or the source anchor, read, update or close that bead by the id \
             the contract gives or tells you how to find, and close no bead but the claimed one \
             and those the contract tells you to close."
        ),
        "{ROLE} does not admit the beads a step's contract names"
    );
    // close-source-anchor closes the source anchor, so the role forbids no
    // close a contract asks for.
    assert!(
        !text.contains("never close it"),
        "{ROLE} forbids the anchor's close"
    );
}

#[test]
fn the_worker_role_lets_a_step_park() {
    // The parking paragraph and prepare-review's hold close nothing; a Codex
    // model refuses a step whose prompt and role disagree.
    let text = fs::read_to_string(pack_dir().join(ROLE))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    assert!(
        text.contains(
            "One case closes nothing: where the claimed bead's description tells you to park \
             or hold it, make the update and send the mail it gives, then close no bead, write \
             no `gc.outcome`, claim nothing more, and run `gc runtime drain-ack` and exit. That \
             park or hold stands in place of \
             this section's close and of Continue below."
        ),
        "{ROLE} does not admit a step's park"
    );
    // Nor does its claim close a step whose prompt parks a missing input.
    assert!(
        text.contains(
            "If required task input is missing, do not idle: do what the claimed bead's \
             description says for a missing input, such as to park, and only where it says \
             nothing of one, record the bead's failure contract and close it."
        ),
        "{ROLE} closes a step its prompt parks"
    );
}

#[test]
fn only_an_explicit_scratch_only_task_gets_a_marker_after_verification() {
    let path = "assets/workflows/superpowers-development/verify-test-passes.md";
    let text = fs::read_to_string(pack_dir().join(path))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for rule in [
        "only after verification passes",
        "explicitly requires no repository changes",
        "weforge.worktree.base",
        "git status --porcelain --untracked-files=all",
        "git commit --allow-empty",
        "no store ID in the subject",
        "a missing or deferred change",
    ] {
        assert!(text.contains(rule), "{path} lacks {rule}");
    }
}

#[test]
fn hands_and_workers_run_heavy_checks_under_the_host_s_lock() {
    for path in [
        pack_dir().join(ROLE),
        Path::new(ROOT).join("agents/hand/prompt.template.md"),
    ] {
        let text = fs::read_to_string(&path)
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for rule in ["flock", "nix build", "nix flake check", "VM tests"] {
            assert!(text.contains(rule), "{} lacks {rule}", path.display());
        }
    }
}

#[test]
fn the_worker_role_keeps_its_turn_while_a_command_runs() {
    // Gas City drains a claimed pool worker whose terminal is quiet for 90 s,
    // and a worker that ends its turn to wait on a background command or a
    // lock's queue is that quiet; the drain ends the command it waited on.
    let text = fs::read_to_string(pack_dir().join(ROLE))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    for rule in [
        "Keep your turn while a command runs.",
        "Never end your turn while a command your step needs is running.",
        "never use your command tool's own background option or a monitor for such a command",
        "the notice comes only after your turn has ended",
        "A command that waits its turn, at a lock or a queue on the host, is running and has \
         not failed",
        "give it no timeout of its own",
        "never park because what it waits on is busy",
        // The procedure itself: in a session of its own with a status file,
        // then bounded foreground waits for it.
        "setsid -f bash -c 'bash <script> > <log file> 2>&1; echo $? > <status file>.part; mv \
         <status file>.part <status file>' </dev/null >/dev/null 2>&1",
        "A call that ends at its timeout means the command is still running",
        "`pgrep -f '^bash <script>'` finds no process",
        "never start it a second time",
        "`timeout 540 bash -c 'until test -e <status file>; do sleep 10; done'`",
        "In Codex, a command still running when its call returns is polled in the same turn",
    ] {
        assert!(text.contains(rule), "{ROLE} lacks {rule}");
    }
}

#[test]
fn the_ten_command_running_prompts_say_how_to_wait() {
    let record = read_toml(&pack_dir().join("upstream.toml"));
    for copy in record["copies"].as_array().unwrap() {
        let Some(appended) = copy.get("appended_text") else {
            continue;
        };
        let path = copy["path"].as_str().unwrap();
        let text = appended.as_str().unwrap();
        assert!(
            text.starts_with(
                "\nRun each command in the foreground and keep your turn until it ends, as \
                 your role's rule on waiting says"
            ),
            "{path} does not say how to wait"
        );
        assert!(
            text.find("never at your prompt").unwrap() < text.find("When a command fails").unwrap(),
            "{path}"
        );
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
