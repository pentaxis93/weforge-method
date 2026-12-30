//! The pack's copy of the gascity pack's `do-work`, whose `prepare-worktree`
//! starts a blocked task's worktree from its blocker's commit.

use std::fs;
use std::path::PathBuf;

use toml::Table;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PROMPT: &str = "assets/workflows/do-work/prepare-stacked-worktree.md";

fn root() -> PathBuf {
    PathBuf::from(ROOT)
}

/// `tests/upstream.rs` undoes the recorded change and meets upstream's digest,
/// so the record names all that differs.
#[test]
fn the_override_is_upstreams_do_work_but_for_prepare_worktrees_prompt() {
    let record: Table = fs::read_to_string(root().join("upstream.toml"))
        .unwrap()
        .parse()
        .unwrap();
    let copy = record["copies"]
        .as_array()
        .unwrap()
        .iter()
        .find(|copy| copy["path"].as_str() == Some("formulas/do-work.toml"))
        .expect("the do-work override is not recorded");
    for (key, prompt) in [
        (
            "upstream_text",
            "../assets/workflows/do-work/prepare-worktree.md",
        ),
        (
            "copy_text",
            "../assets/workflows/do-work/prepare-stacked-worktree.md",
        ),
    ] {
        assert_eq!(copy[key].as_str(), Some(prompt));
    }
    assert!(copy.get("appended_text").is_none() && copy.get("prepended_text").is_none());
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
