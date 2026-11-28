//! The pack's copy of the gascity pack's `do-work`, whose `prepare-worktree`
//! starts a blocked task's worktree from its blocker's commit.

use std::fs;
use std::path::{Path, PathBuf};

use toml::{Table, Value};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PROMPT: &str = "assets/workflows/do-work/prepare-stacked-worktree.md";

fn root() -> PathBuf {
    PathBuf::from(ROOT)
}

fn squash(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("{} is missing", path.display()))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn strings(value: &Value) -> Vec<&str> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect()
}

fn table(pairs: &[(&str, &str)]) -> Table {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), Value::String(v.to_string())))
        .collect()
}

#[test]
fn the_override_is_upstreams_do_work_but_for_prepare_worktrees_prompt() {
    let path = root().join("formulas/do-work.toml");
    let data: Table = fs::read_to_string(&path)
        .expect("the do-work override is missing")
        .parse()
        .unwrap();
    assert_eq!(data["formula"].as_str(), Some("do-work"));
    assert_eq!(data["version"].as_integer(), Some(1));
    assert_eq!(data["contract"].as_str(), Some("graph.v2"));
    assert_eq!(strings(&data["extends"]), ["implementation-base"]);
    assert_eq!(data["target_required"].as_bool(), Some(true));

    let vars = data["vars"].as_table().unwrap();
    let expected = [
        ("context_path", "Optional context bundle path.", ""),
        (
            "implementation_target",
            "Role target for implementation work.",
            "gc.implementation-worker",
        ),
        ("summary_path", "Optional per-item summary path.", ""),
    ];
    assert_eq!(
        vars.keys().map(String::as_str).collect::<Vec<_>>(),
        expected.map(|(name, _, _)| name)
    );
    for (name, description, default) in expected {
        assert_eq!(
            vars[name].as_table().unwrap(),
            &table(&[("description", description), ("default", default)]),
            "{name}"
        );
    }

    let steps = data["steps"].as_array().unwrap();
    let field = |key: &str| -> Vec<&str> {
        steps
            .iter()
            .map(|s| s[key].as_str().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(
        field("id"),
        ["prepare-worktree", "implement", "close-source-anchor"]
    );
    assert_eq!(
        field("title"),
        [
            "Prepare item worktree",
            "Implement owned work",
            "Close owned source anchor"
        ]
    );
    let needs: Vec<Vec<&str>> = steps
        .iter()
        .map(|s| s.get("needs").map(strings).unwrap_or_default())
        .collect();
    assert_eq!(needs, [vec![], vec!["prepare-worktree"], vec!["implement"]]);
    let operator = table(&[("gc.run_target", "gc.run-operator")]);
    assert_eq!(steps[0]["metadata"].as_table().unwrap(), &operator);
    assert_eq!(
        steps[1]["metadata"].as_table().unwrap(),
        &table(&[
            ("gc.run_target", "{{implementation_target}}"),
            (
                "gc.build.artifact_schema",
                "gc.build.implementation-summary.v1"
            ),
            (
                "gc.build.artifact_path_keys",
                "gc.implementation.summary_path,gc.build.implementation_summary_path,gc.var.summary_path"
            ),
        ])
    );
    assert_eq!(steps[2]["metadata"].as_table().unwrap(), &operator);

    let check = steps[1]["check"].as_table().unwrap();
    assert_eq!(check["max_attempts"].as_integer(), Some(3));
    assert_eq!(
        check["check"].as_table().unwrap(),
        &table(&[
            ("mode", "exec"),
            ("path", "../assets/scripts/checks/build-artifact-valid.sh"),
            ("timeout", "5m"),
        ])
    );
    assert!(steps[0].get("check").is_none() && steps[2].get("check").is_none());
    assert_eq!(
        field("description_file"),
        [
            "../assets/workflows/do-work/prepare-stacked-worktree.md",
            "../assets/workflows/do-work/implement.md",
            "../assets/workflows/do-work/close-source-anchor.md",
        ]
    );
}

#[test]
fn upstreams_prompts_and_check_resolve_from_the_gascity_pack() {
    // A copy of any of these would shadow upstream's and go stale at the next pin.
    assert!(root().join(PROMPT).is_file(), "{PROMPT} is missing");
    for upstream in [
        "assets/workflows/do-work/prepare-worktree.md",
        "assets/workflows/do-work/implement.md",
        "assets/workflows/do-work/close-source-anchor.md",
        "assets/scripts/checks/build-artifact-valid.sh",
    ] {
        assert!(
            !root().join(upstream).exists(),
            "{upstream} shadows upstream"
        );
    }
}

#[test]
fn the_prompt_keeps_upstreams_step_and_bases_a_blocked_task_on_its_blocker() {
    let text = squash(&root().join(PROMPT));
    for rule in [
        "{{convoy_id}}",
        "{{context_path}}",
        "`gc.root_bead_id`",
        "`gc.input_convoy_id`",
        "`gc.drain_member_id`",
        "`gc.source_anchor_id`",
        "`work_dir`",
        "`gc.parent_convoy_id`",
        "`blocks`",
        "`gc.outcome=pass`",
        "merge-base --is-ancestor",
        "weforge-forge --repo",
        "default-branch",
        "--detach",
        "`weforge.worktree.base`",
        "`weforge.worktree.stacked_on`",
        "never the launcher's local",
        "never fall back to the default branch",
        "`status` `closed`",
        "make no worktree",
        "A drain-unit input convoy must carry `gc.parent_convoy_id`",
        "If any read or check in this step fails",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
}

#[test]
fn a_retry_keeps_a_parked_tasks_work_at_a_ref_and_starts_from_the_base() {
    let text = squash(&root().join(PROMPT));
    for rule in [
        "One whose HEAD is the base and whose tree is clean (no change, no untracked file)",
        "First test descent",
        "whatever its tree holds",
        "committing nothing and writing no ref",
        "the base itself included",
        "refs/weforge/parked/<source anchor id>/",
        "YYYYMMDDTHHMMSSZ",
        "git update-ref",
        "weforge.worktree.parked_ref",
        "weforge.worktree.parked_head",
        "untracked files included",
        "never a store ID",
        "git reset --hard <base>",
        "git clean -fd",
        "does not descend from the base",
        "never read from the worktree",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    assert!(
        !text.contains("otherwise fail closed."),
        "a retry no longer fails closed on a worktree that is ahead of the base"
    );
    // The descent test precedes the case that commits and resets, so a dirty
    // worktree that does not descend from the base is never parked or reset.
    let descent = text.find("First test descent").unwrap();
    let parking = text.find("keeps what it holds at a parked ref").unwrap();
    assert!(
        descent < parking,
        "descent is tested before any worktree change"
    );
}

#[test]
fn the_worktree_is_made_under_the_rigs_root_wherever_the_session_starts() {
    // Gas City main starts a retry in the worktree an earlier attempt recorded
    // as `work_dir`, where `$(pwd)/worktrees` would nest a second worktree.
    let text = squash(&root().join(PROMPT));
    for rule in [
        "`WORKTREE=${GC_RIG_ROOT:-$(pwd)}/worktrees/<source-anchor-id>`",
        "written out in each command that needs it",
        "`weforge-forge --repo \"${GC_RIG_ROOT:-$(pwd)}\" default-branch`",
        "`git -C \"${GC_RIG_ROOT:-$(pwd)}\" rev-parse --path-format=absolute --git-common-dir`",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    // A variable set in one shell call is gone in the next, so the root is
    // never carried in one.
    assert!(
        !text.contains("`WORKTREE=$(pwd)/")
            && !text.contains("--repo \"$(pwd)\"")
            && !text.contains("$ROOT"),
        "the prompt still resolves the rig's checkout from the start directory"
    );
}

#[test]
fn the_copy_names_the_commit_its_record_pins() {
    // A pin update that leaves the copy's header naming the old commit fails here.
    let record: Table = fs::read_to_string(root().join("upstream.toml"))
        .expect("upstream.toml is missing")
        .parse()
        .unwrap();
    let commit = record["upstream"]["commit"].as_str().unwrap();
    assert_eq!(commit.len(), 40);
    let header = fs::read_to_string(root().join("formulas/do-work.toml"))
        .unwrap()
        .lines()
        .take_while(|line| line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        header.contains(commit),
        "the header names another commit: {header}"
    );
}

#[test]
fn the_step_runs_no_ignore_check_through_a_linked_worktrees_root() {
    // A rig's worktrees root may be a symbolic link (weforge-method's is), and
    // git refuses any pathspec through it with exit 128. The using-git-worktrees
    // skill's ignore check, run on the target path, failed the step on Sol.
    let text = squash(&root().join(PROMPT));
    for rule in [
        "`using-git-worktrees`",
        "run no `git check-ignore`",
        "symbolic link",
        "never as a pathspec",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    // It is read before the worktree's path is chosen, where the skill would check.
    let guidance = text.find("run no `git check-ignore`").unwrap();
    let path = text.find("`WORKTREE=").unwrap();
    assert!(guidance < path, "the guidance follows the worktree's path");
}
