//! The pack's copy of the gascity pack's `do-work`, whose `prepare-worktree`
//! starts a blocked task's worktree from its blocker's commit.

use std::fs;
use std::path::PathBuf;

use toml::{Table, Value};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PROMPT: &str = "assets/workflows/do-work/prepare-stacked-worktree.md";

fn root() -> PathBuf {
    PathBuf::from(ROOT)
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
    assert_eq!(data["contract"].as_str(), Some("graph.v2"));
    assert_eq!(strings(&data["extends"]), ["implementation-base"]);
    assert_eq!(data["target_required"].as_bool(), Some(true));

    let vars = data["vars"].as_table().unwrap();
    let defaults: Vec<(&str, &str)> = vars
        .iter()
        .map(|(name, var)| (name.as_str(), var["default"].as_str().unwrap()))
        .collect();
    assert_eq!(
        defaults,
        [
            ("context_path", ""),
            ("implementation_target", "gc.implementation-worker"),
            ("summary_path", ""),
        ]
    );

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
