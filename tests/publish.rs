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

fn squash(path: &Path) -> String {
    fs::read_to_string(path)
        .unwrap_or_else(|_| panic!("{} is missing", path.display()))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn prompt(relative: &str) -> String {
    squash(&root().join("assets/workflows").join(relative))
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
    let report = vars["final_report"].as_table().unwrap();
    assert_eq!(report.len(), 2);
    assert_eq!(
        report["description"].as_str(),
        Some("Final report path to publish from.")
    );
    assert_eq!(report["required"].as_bool(), Some(true));
    let push = vars["push"].as_table().unwrap();
    assert_eq!(push.len(), 2);
    assert_eq!(
        push["description"].as_str(),
        Some("Positive authorization to push.")
    );
    assert_eq!(push["default"].as_str(), Some("false"));
    let open_pr = vars["open_pr"].as_table().unwrap();
    assert_eq!(open_pr.len(), 2);
    assert_eq!(
        open_pr["description"].as_str(),
        Some("Positive authorization to open a PR.")
    );
    assert_eq!(open_pr["default"].as_str(), Some("false"));

    let steps = data["steps"].as_array().unwrap();
    let ids: Vec<&str> = steps.iter().map(|s| s["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["preflight", "write-evidence", "push", "open-pr"]);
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
    assert_eq!(
        needs,
        [
            vec![],
            vec!["preflight"],
            vec!["write-evidence"],
            vec!["push"]
        ]
    );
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
            "../assets/workflows/publish/write-evidence.md",
            "../assets/workflows/publish/propose.md",
            "../assets/workflows/publish/merge.md",
        ]
    );
    for file in files {
        assert!(path.parent().unwrap().join(file).is_file(), "{file}");
    }
    let check = steps[3]["check"].as_table().unwrap();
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
fn the_publish_formula_keeps_its_steps_and_checks() {
    let data: Table = fs::read_to_string(root().join("formulas/publish.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let steps = data["steps"].as_array().unwrap();
    let [push, open] = [&steps[2], &steps[3]];
    assert_eq!(push["id"].as_str(), Some("push"));
    assert!(push.get("check").is_none());
    assert_eq!(open["id"].as_str(), Some("open-pr"));
    assert_eq!(open["check"]["max_attempts"].as_integer(), Some(1));
    assert_eq!(
        open["check"]["check"]["path"].as_str(),
        Some("../assets/scripts/checks/merged.sh")
    );
    // A prompt past Gas City's inline limit is read from its file, so that a
    // step already slung reads the pack's text as it stands.
    for step in steps {
        assert!(step.get("description").is_none(), "{step}");
        assert!(step.get("description_file").is_some(), "{step}");
    }
}

#[test]
fn the_pointer_prompts_are_the_pack_s() {
    // Asset layering: the pack's file at upstream's path is the one read.
    for base in ["build-base", "build-from-review-base"] {
        let path = root()
            .join("assets/workflows")
            .join(base)
            .join("publish.md");
        assert!(path.is_file(), "{}", path.display());
        assert!(
            prompt(&format!("{base}/publish.md")).contains("gc weforge-method close build"),
            "{base}"
        );
    }
    assert!(root().join("commands/close/run.sh").is_file());
}

#[test]
fn the_evidence_step_sits_between_preflight_and_push_behind_its_check() {
    let data: Table = fs::read_to_string(root().join("formulas/publish.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let steps = data["steps"].as_array().unwrap();
    let ids: Vec<_> = steps
        .iter()
        .map(|step| step["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, ["preflight", "write-evidence", "push", "open-pr"]);
    let evidence = &steps[1];
    assert_eq!(
        evidence["needs"].as_array().unwrap(),
        &[toml::Value::from("preflight")]
    );
    assert_eq!(
        evidence["metadata"]["gc.run_target"].as_str(),
        Some("gc.publisher")
    );
    assert_eq!(
        evidence["description_file"].as_str(),
        Some("../assets/workflows/publish/write-evidence.md")
    );
    assert_eq!(
        steps[2]["needs"].as_array().unwrap(),
        &[toml::Value::from("write-evidence")]
    );
    let check = &evidence["check"];
    assert_eq!(check["max_attempts"].as_integer(), Some(3));
    assert_eq!(check["check"]["mode"].as_str(), Some("exec"));
    assert_eq!(
        check["check"]["path"].as_str(),
        Some("../assets/scripts/checks/evidence.sh")
    );
    assert_eq!(check["check"]["timeout"].as_str(), Some("2m"));
}

#[test]
fn the_evidence_prompt_names_its_record_and_repair() {
    let text = prompt("publish/write-evidence.md");
    for rule in [
        "weforge.publish.evidence_path",
        "weforge.publish.artifact_root",
        "weforge.publish.slug",
        "gc.attempt_log",
        "gc.attempt",
        "slug",
        "store ID",
        "front matter",
        "trace",
        "in place",
        "delivery worktree",
        "checkout",
        "evidence/<slug>/publish-<helper root id>/evidence.md",
        "gc weforge-method derive",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
}

#[test]
fn write_evidence_names_the_pack_s_state_directory_and_no_machine_s_path() {
    let text = prompt("publish/write-evidence.md");
    for rule in [
        "`<city>/.gc/runtime/packs/weforge-method/evidence/<slug>/publish-<helper root id>/evidence.md`",
        "`$GC_CITY`",
        "making the directory when it is absent",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    for machine in ["/var/", "/mnt/", "/home/", "/tmp/", "scratch"] {
        assert!(!text.contains(machine), "{machine}");
    }
}

#[test]
fn the_steps_that_run_the_checks_keep_the_turn_while_they_run() {
    // A publisher that waits for its checks at the prompt is drained and its
    // checks end with it, so each step that runs them says how to wait.
    for step in ["publish/propose.md", "publish/merge.md"] {
        let text = prompt(step);
        for rule in [
            "Run each in the foreground and keep your turn until it ends",
            "in bounded foreground calls, never at your prompt",
            "detached from the first, not after a timeout",
        ] {
            assert!(text.contains(rule), "{step} lacks {rule}");
        }
    }
}

#[test]
fn the_steps_that_wait_for_the_publish_helper_wait_in_the_foreground() {
    // The build's publish step holds its claim until the helper root closes,
    // through any park, which may take hours.
    for step in ["build-base/publish.md", "build-from-review-base/publish.md"] {
        let text = prompt(step);
        for rule in [
            "Wait for the helper root's close in the foreground",
            "`timeout 540 bash -c 'set -o pipefail; while s=$(timeout 60 gc bd show \"$0\" --json \
             | jq -er \".[0].status\"); do test \"$s\" = closed && exit 0; sleep 30; done; exit 2' <helper root>`",
            "Exit 124, the call's timeout, means the root is still open: call it again, through \
             any park",
            "Exit 2 means the root could not be read, which is no outcome of the helper",
        ] {
            assert!(text.contains(rule), "{step} lacks {rule}");
        }
    }
}

#[test]
fn a_derive_made_parts_evidence_never_goes_under_its_artifact_root() {
    // A part made by derive may carry an artifact root in the rig's checkout,
    // where no evidence may be written, so the destination never derives from it.
    let text = prompt("publish/write-evidence.md");
    assert!(!text.contains("<artifact_root>/evidence.md"));
    assert!(!text.contains("under the recorded artifact root"));
    let propose = prompt("publish/propose.md");
    assert!(propose.contains("the pack's evidence directory"));
    assert!(!propose.contains("scratch"));
    assert!(propose.contains("outside the checkout and delivery worktree"));
}

#[test]
fn push_commits_the_evidence_last_by_slug() {
    let text = prompt("publish/propose.md");
    for rule in [
        "weforge.publish.evidence_path",
        "docs/evidence/<YYYY-MM>-<slug>.md",
        "Record <slug>'s evidence",
        "last commit",
        "UTC",
        "build's sling",
        "delivery base",
        "least",
        "k ≥ 2",
        "moved target",
        "evidence_missing",
        "evidence hash",
        "weforge.publish.evidence_hash",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    assert!(
        text.find("detached at the last item's head").unwrap()
            < text.find("Record <slug>'s evidence").unwrap()
    );
    assert!(
        text.find("Record <slug>'s evidence").unwrap()
            < text.find("Check that finalization and review").unwrap()
    );
}

#[test]
fn push_writes_the_proposals_title_and_body_in_ascii() {
    let text = prompt("publish/propose.md");
    assert!(text.contains("Write both in ASCII"), "{text}");
    assert!(text.contains("with no double quote or backslash"), "{text}");
}

#[test]
fn push_proposes_the_last_item_s_head_detached() {
    // A part's tasks form one chain, so the last item's head holds every commit.
    let text = prompt("publish/propose.md");
    for rule in [
        "each later item's `weforge.worktree.base` is the head of the item before it",
        "first item's `stacked_on` is empty",
        "names that previous item's source anchor",
        "an empty `stacked_on` on a later item",
        "descends from the first item's base",
        "at least one commit for each item",
        "detached at the last item's head",
        "with no branch",
        "<rig>/worktrees/publish-<helper root id>",
        "record it as `weforge.publish.worktree`",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    // The chain is checked before the delivery worktree is made.
    assert!(
        text.find("is the head of the item before it").unwrap()
            < text.find("detached at the last item's head").unwrap()
    );
}

#[test]
fn push_rebases_only_in_the_delivery_worktree_when_the_target_moved() {
    let text = prompt("publish/propose.md");
    for rule in [
        "no longer the first item's base",
        "git rebase --onto <new head> <first base>",
        "inside the delivery worktree",
        "conflict parks with its reason",
        "No item's worktree is rewritten",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    // A rebuilt delivery replaces the old worktree; nothing is renamed or kept.
    for rule in ["git worktree remove --force", "never renamed or kept"] {
        assert!(text.contains(rule), "{rule}");
    }
}

#[test]
fn push_keeps_no_copy_and_no_branch() {
    let text = prompt("publish/propose.md");
    for gone in [
        "cherry-pick",
        "Cherry-pick",
        "item_commits",
        "item-commit",
        "publish.branch",
        "timestamp-suffixed",
        "same-session",
    ] {
        assert!(!text.contains(gone), "{gone}");
    }
}

#[test]
fn push_keeps_its_parks_evidence_and_recovery() {
    let text = prompt("publish/propose.md");
    for rule in [
        // the evidence, its check, its hash and its place as the last commit
        "weforge-evidence-check <evidence_path> --city <city> --tree <delivery worktree>",
        "weforge.publish.evidence_hash",
        "docs/evidence/<YYYY-MM>-<slug>.md",
        "Record <slug>'s evidence",
        // the records of the tested commit, base and worktree, and the checks
        "weforge.publish.tested_commit",
        "weforge.publish.base",
        "`Checks:` commands",
        // the recovery of a recorded proposal
        "weforge-forge state <id>",
        "`state.head` equals the saved `weforge.forge.propose.revision`",
        "propose --id <id>",
        // the parks and their classes
        "worktree_record_missing",
        "worktree_missing",
        "base_not_ancestor",
        "empty_range",
        "stack_mismatch",
        "trace_disagrees",
        "evidence_link_missing",
        "## Every refusal or error parks this step",
        "weforge.park.count",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
}

#[test]
fn push_checks_each_items_range_from_its_worktree_record() {
    // Each item's range is read from its worktree record to check the chain.
    let text = prompt("publish/propose.md");
    for rule in [
        "`work_dir`",
        "`weforge.worktree.base`",
        "`weforge.worktree.stacked_on`",
        "git -C <work_dir> rev-list --reverse <base>..HEAD",
        "git rev-parse --path-format=absolute --git-common-dir",
        "worktree_record_missing",
        "worktree_missing",
        "base_not_ancestor",
        "empty_range",
        "stack_mismatch",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    assert!(!text.contains("traced commits alone"));
    assert!(!text.contains("do not inherit blocker commits"));
}

#[test]
fn a_git_trace_is_checked_not_read() {
    let text = prompt("publish/propose.md");
    for rule in ["git:<sha>", "trace_disagrees", "among the commits found"] {
        assert!(text.contains(rule), "{rule}");
    }
    assert!(!text.contains("Identify each item's own commits from that trace"));
}

#[test]
fn the_helper_parks_and_never_closes_a_failed_iteration() {
    for relative in ["publish/propose.md", "publish/merge.md"] {
        let text = prompt(relative);
        for rule in [
            "--status blocked",
            "gc.work_outcome=blocked",
            "--assignee \"\"",
            "gc.failure_reason=",
            "weforge.park.count=",
            "gc.build.publish_status=parked",
            "gc.build.publish_action=failed",
            "gc.build.publish_reason=<reason>",
            "weforge.publish.parked:<helper root id>:<resumed_at, or none>",
            "never close",
            "never write `gc.outcome=fail`",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
    }
    let merge = prompt("publish/merge.md");
    assert!(!merge.contains("Close the iteration failed"));
    assert!(!merge.contains("gc.build.publish_status=failed"));
}

#[test]
fn a_resume_merges_once_more() {
    let propose = prompt("publish/propose.md");
    let merge = prompt("publish/merge.md");
    for rule in [
        "weforge.publish.resumed_at",
        "weforge.forge.merge.attempted_at",
        "never cleared",
        "newer than",
        "one attempt per resume",
    ] {
        assert!(merge.contains(rule), "{rule}");
    }
    for rule in ["propose --id <id>", "moved target", "changed tree"] {
        assert!(propose.contains(rule), "{rule}");
    }
    let reconciliation = propose.split("2. For each convoy item").next().unwrap();
    for rule in [
        "`state.head` equals the saved `weforge.forge.propose.revision`",
        "`state.head` equals the saved `weforge.publish.tested_commit`",
        "worktree is clean and its HEAD is that tested commit",
        "saved base is an ancestor of that commit",
        "check and review evidence names that base and tested commit",
        "record `state.head` as `weforge.forge.propose.revision`",
        "without another propose call",
        "compare the saved `weforge.publish.base` with the default-branch `head`",
        "Any other head is a park",
    ] {
        assert!(reconciliation.contains(rule), "{rule}");
    }
    for obsolete in ["require its revision to equal", "head and base to match"] {
        assert!(!reconciliation.contains(obsolete), "{obsolete}");
    }
    assert!(!merge.contains("must never run `weforge-forge merge` again"));
}

#[test]
fn no_prompt_names_a_forge_command() {
    let prompts = files_under(&root().join("assets/workflows"));
    assert!(!prompts.is_empty(), "publish prompts are missing");
    let forbidden = Regex::new(r"\b(?:rad|gh)\s|refs/|git push").unwrap();
    // The one exemption: the stacked retry's parked refs, in that prompt alone.
    let exempt = root().join("assets/workflows/do-work/prepare-stacked-worktree.md");
    assert!(prompts.contains(&exempt), "the exempt prompt is missing");
    for path in prompts {
        let mut text = fs::read_to_string(&path).unwrap();
        if path == exempt {
            assert!(text.contains("refs/weforge/parked/"), "{}", path.display());
            text = text.replace("refs/weforge/parked/", "");
        }
        assert!(!forbidden.is_match(&text), "{}", path.display());
    }
}

#[test]
fn no_prompt_names_the_retired_forge_script() {
    for path in files_under(&root().join("assets/workflows")) {
        let text = fs::read_to_string(&path).unwrap();
        assert!(!text.contains("assets/scripts/forge"), "{}", path.display());
    }
}

#[test]
fn slug_is_derived_from_the_part_and_city_epic_is_optional() {
    for relative in [
        "publish/preflight.md",
        "build-base/publish.md",
        "build-from-review-base/publish.md",
    ] {
        let text = prompt(relative);
        for rule in [
            "part's own labels",
            "one label other than `member:*`",
            "none or several",
            "city epic only when one exists",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
    }
}

#[test]
fn preflight_verifies_a_cited_hash_against_the_reviews_attempt_copies() {
    let text = prompt("publish/preflight.md");
    for rule in [
        "each hash the trail cites matches bytes preflight reads",
        "the file at the cited path",
        "`<name>.attempt-<attempt>.md` in the same directory as a cited `<name>.md`",
        "A cited hash that matches neither is `trace_evidence_missing` and fails preflight",
    ] {
        assert!(text.contains(rule), "preflight must say: {rule}");
    }
}

#[test]
fn preflight_describes_the_delivery_worktree_not_an_assembly() {
    let text = prompt("publish/preflight.md");
    for rule in [
        "after `push` builds the delivery worktree",
        "an unresolved rebase",
    ] {
        assert!(text.contains(rule), "preflight must say: {rule}");
    }
    assert!(
        !text.contains("assembl"),
        "preflight still speaks of assembly"
    );
}

#[test]
fn a_failed_or_unmerged_publish_closes_the_pointers_step_failed() {
    // gc's finalizer takes the workflow's outcome from the publish step's own close.
    for relative in ["build-base/publish.md", "build-from-review-base/publish.md"] {
        let text = prompt(relative);
        for rule in [
            "## Every failure closes this step failed",
            "taken from this step's own close",
            "with publication enabled or not",
            "passed over a failed drain",
            "an exec gate that failed after the merge prompt completed",
            "Close this step with `gc.outcome=fail`",
            "use the handler below without launching the helper",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
    }
}

#[test]
fn a_parked_helper_is_no_outcome_to_the_pointer() {
    // A park records publish_action=failed on the helper's open root; only the
    // root's close ends the pointer's wait.
    for relative in ["build-base/publish.md", "build-from-review-base/publish.md"] {
        let text = prompt(relative);
        for rule in [
            "The helper's terminal outcome is its root's close",
            "closed with `gc.outcome=pass` is success, and closed any other way is failure",
            "An open helper root has no outcome, whatever it records",
            "`gc.build.publish_status=parked` and `gc.build.publish_action=failed`",
            "a park is neither success nor failure here",
            "Keep this step open while the helper root is open, through any park",
            "a helper whose root closed failed",
            "A parked helper, its root open, has no outcome yet and never takes this handler",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
        assert!(
            !text.contains("a helper that failed or was refused"),
            "{relative}"
        );
    }
}

#[test]
fn a_failed_publish_mails_the_mayor_once_with_the_slug() {
    for relative in ["build-base/publish.md", "build-from-review-base/publish.md"] {
        let text = prompt(relative);
        for rule in [
            "`weforge.forge.merge.refusal_mail_sent`",
            "`weforge.publish.failure_mail_sent`",
            "`gc mail send mayor --notify --dedup weforge.publish.failed:<build root id>`",
            "slug in the subject",
            "send no second mail",
            "keep bead IDs out of the mail",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
    }
}

#[test]
fn a_refused_merge_mails_the_mayor_once() {
    let merge = prompt("publish/merge.md");
    for rule in [
        "gc mail send mayor --notify --dedup weforge.publish.parked:<helper root id>:<resumed_at, or none>",
        "slug in the subject",
        "proposal",
        "reason",
        "`open-pr` alone",
        "`push` then `open-pr`",
    ] {
        assert!(merge.contains(rule), "{rule}");
    }
}

#[test]
fn no_prompt_mails_human() {
    let prompts = files_under(&root().join("assets/workflows"));
    assert!(!prompts.is_empty());
    for path in prompts {
        let text = squash(&path);
        assert!(!text.contains("mail send human"), "{}", path.display());
    }
}

#[test]
fn a_disabled_publication_over_a_passing_build_closes_passing() {
    // The handler takes only a required or attempted publication; a clean no-op passes.
    for relative in ["build-base/publish.md", "build-from-review-base/publish.md"] {
        let text = prompt(relative);
        for rule in [
            "a slug or handoff that cannot be established",
            "or both actions were disabled and finalize recorded a passing build",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
    }
}

#[test]
fn pointer_slings_name_the_city() {
    let sling = Regex::new(r#"gc --city "\$GC_CITY" sling "#).unwrap();
    for base in ["build-base", "build-from-review-base"] {
        let text = fs::read_to_string(
            root()
                .join("assets/workflows")
                .join(base)
                .join("publish.md"),
        )
        .unwrap();
        assert!(sling.is_match(&text), "{base}");
    }
}

#[test]
fn delivery_worktree_uses_the_canonical_head_and_is_cleaned_after_merge() {
    let propose = prompt("publish/propose.md");
    let merge = prompt("publish/merge.md");
    for rule in [
        "`branch` and `head`",
        "<rig>/worktrees/publish-<helper root id>",
        "onto the returned `head`",
        "--base <base-head>",
    ] {
        assert!(propose.contains(rule), "{rule}");
    }
    // The step that confirms the merge removes nothing: the pointer's close
    // removes the delivery worktree, and no delivery branch exists.
    assert!(merge.contains("the build pointer's `close build` removes it"));
    assert!(!merge.contains("git worktree remove"));
    assert!(!merge.contains("git branch -D"));
}

#[test]
fn open_pr_closes_no_part_and_removes_no_worktree() {
    let merge = prompt("publish/merge.md");
    for gone in [
        "weforge.publish.branch",
        "Merged as",
        "git branch -D",
        "git worktree remove",
        "remove it and its delivery branch",
        "Check the repository part's descendants",
        "this step removes it",
        "leave the delivery worktree",
    ] {
        assert!(!merge.contains(gone), "{gone}");
    }
    // What stays: it still reads the worktree's record to run the checks
    // there, confirms the merge and records it, and reads the forge from the
    // rig's repository.
    for kept in [
        "`weforge.publish.worktree`",
        "Run the project's checks in the delivery worktree",
        "## Record confirmed success",
        "record `weforge.forge.merge.merged_commit=<commit>`",
        "Do not close the feature epic or input convoy here",
        "set `--repo` to the rig's repository, `weforge.publish.repository`",
    ] {
        assert!(merge.contains(kept), "{kept}");
    }
}

#[test]
fn each_pointer_closes_its_build_last_and_records_the_output() {
    for relative in ["build-base/publish.md", "build-from-review-base/publish.md"] {
        let text = prompt(relative);
        for rule in [
            "run `gc weforge-method close build <build root>`",
            "as the last act of the success path",
            "record its standard output on the build root as `weforge.close.output`",
            "its exit status as `weforge.close.status`",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
        let at = |needle: &str| {
            text.find(needle)
                .unwrap_or_else(|| panic!("{relative}: {needle}"))
        };
        let close = at("run `gc weforge-method close build <build root>`");
        // After the helper's records are copied and before the step closes.
        assert!(at("copy `weforge.forge.propose.id`") < close, "{relative}");
        assert!(
            at("`gc.build.publish_artifact_path=<publish result artifact path>` in both places")
                < close,
            "{relative}"
        );
        assert!(close < at("On helper failure"), "{relative}");
        assert!(
            close < at("## Every failure closes this step failed"),
            "{relative}"
        );
        // The failure and no-op paths merged nothing, so they close nothing.
        let handler = &text[at("## Every failure closes this step failed")..];
        assert!(!handler.contains("close build"), "{relative}");
        let noop = &text[..at("For enabled publication")];
        assert!(!noop.contains("close build"), "{relative}");
        // The wait on the helper stays.
        assert!(text.contains("Keep this step open"), "{relative}");
    }
}

#[test]
fn a_failed_close_does_not_fail_the_pointer() {
    for relative in ["build-base/publish.md", "build-from-review-base/publish.md"] {
        let text = prompt(relative);
        for rule in [
            "A close that fails or exits nonzero is recorded the same way",
            "never changes this step's passing close",
            "Run the close once: a recorded `weforge.close.status` means it ran",
            "never runs the close again",
        ] {
            assert!(text.contains(rule), "{relative}: {rule}");
        }
    }
}

#[test]
fn merge_reads_the_forge_from_the_rig_repository_that_outlives_cleanup() {
    // Cleanup removes the delivery worktree before the iteration closes, so
    // a recovered session's forge state must not depend on it.
    let propose = prompt("publish/propose.md");
    let merge = prompt("publish/merge.md");
    assert!(propose.contains("Record the rig's repository as `weforge.publish.repository`"));
    assert!(
        propose
            .contains("`weforge-forge default-branch` runs with the rig's repository as `--repo`")
    );
    assert!(merge.contains("set `--repo` to the rig's repository, `weforge.publish.repository`"));
    let worktree = Regex::new(r"--repo` (?:to|set to) the delivery worktree").unwrap();
    assert!(!worktree.is_match(&merge));
    assert!(merge.contains("A missing `weforge.publish.repository` is missing evidence"));
    assert!(merge.contains("or absent because the merge was found during recovery"));
    assert!(
        merge.find("set `--repo` to the rig's repository").unwrap()
            < merge.find("## Recover before considering a merge").unwrap()
    );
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

#[test]
fn the_evidence_links_only_what_the_proposal_commits() {
    // A build's report links its own files, which publish never commits.
    let text = prompt("publish/write-evidence.md");
    for rule in [
        "relative link",
        "docs/evidence/",
        "code span",
        "requirements.md",
        "tasks.md",
    ] {
        assert!(text.contains(rule), "{rule}");
    }
    let propose = prompt("publish/propose.md");
    let check = "weforge-evidence-check <evidence_path> --city <city> --tree <delivery worktree>";
    assert!(propose.contains(check), "{propose}");
    assert!(
        propose.contains("set `gc.failure_class` to `evidence_link_missing`"),
        "{propose}"
    );
    assert!(
        propose.find("detached at the last item's head").unwrap() < propose.find(check).unwrap()
    );
    assert!(propose.find(check).unwrap() < propose.find("stage only this").unwrap());
}

#[test]
fn no_step_says_delivery_runs_without_the_operator() {
    for step in [
        "publish/preflight.md",
        "publish/propose.md",
        "publish/merge.md",
    ] {
        let text = prompt(step)
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        for retired in [
            "without waiting for the operator",
            "does not wait for the operator",
            "autonomously",
            "Delivery is autonomous",
        ] {
            assert!(!text.contains(retired), "{step}: {retired}");
        }
        assert!(text.contains("`merge = \"factory\"`"), "{step}");
    }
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

#[test]
fn the_final_tree_is_scanned_for_secrets_before_it_merges() {
    for relative in [
        "assets/workflows/publish/propose.md",
        "skills/ship/SKILL.md",
    ] {
        let text = squash(&root().join(relative));
        for rule in ["github-mirrors scan --worktree", "Exit 10"] {
            assert!(text.contains(rule), "{relative} lacks {rule}");
        }
    }
}
