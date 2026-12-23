//! The publish formula's merged gate runs against strict local gc/forge doubles.

mod support;

use std::collections::HashMap;
use std::fs;
use std::process::{Command, Output};

use serde_json::{Value, json};
use support::Harness;

const PROPOSAL: &str = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
const COMMIT: &str = "a4c3816ef06bb1aa03250bb7a97b8634a417b2de";

struct Case {
    harness: Harness,
    env: HashMap<String, String>,
    data: Value,
}

impl Case {
    fn new() -> Case {
        let harness = Harness::new();
        harness.link("gc");
        harness.link("forge stub");
        let root = harness.root.path();
        let bin = harness.bin.display();
        // Whitelisted check environment: no inherited planning-store connection.
        let env = HashMap::from([
            (
                "PATH".to_string(),
                format!("{bin}:/usr/bin:/usr/local/bin:/bin"),
            ),
            ("HOME".into(), root.display().to_string()),
            (
                "BEADS_DIR".into(),
                root.join(".beads").display().to_string(),
            ),
            ("GC_STORE_PATH".into(), root.display().to_string()),
            ("GC_BEAD_ID".into(), "iteration".into()),
            (
                "WEFORGE_FORGE_CMD".into(),
                harness.bin.join("forge stub").display().to_string(),
            ),
            ("CALLS".into(), harness.log.display().to_string()),
            (
                "FIXTURE".into(),
                root.join("fixture.json").display().to_string(),
            ),
        ]);
        let data = json!({
            "iteration": [{"id": "iteration", "metadata": {"gc.root_bead_id": "workflow"}}],
            "root": [{"id": "workflow", "metadata": {
                "weforge.forge.propose.id": PROPOSAL,
                "weforge.publish.tested_commit": COMMIT}}],
            "state": {"status": "merged", "head": COMMIT,
                      "merged_commit": COMMIT, "ci": "none"},
        });
        Case { harness, env, data }
    }

    fn root_metadata(&mut self) -> &mut Value {
        &mut self.data["root"][0]["metadata"]
    }

    fn run_check(&self) -> Output {
        fs::write(
            self.harness.root.path().join("fixture.json"),
            self.data.to_string(),
        )
        .expect("fixture");
        Command::new(env!("CARGO_BIN_EXE_weforge-merged-check"))
            .current_dir(self.harness.root.path())
            .env_clear()
            .envs(&self.env)
            .output()
            .expect("run the check")
    }

    fn passes(&self) {
        let result = self.run_check();
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }

    fn fails(&self, label: &str) {
        let result = self.run_check();
        assert_eq!(result.status.code(), Some(1), "{label}");
        assert!(
            String::from_utf8_lossy(&result.stderr).starts_with("merged-check: "),
            "{label}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(result.stdout.is_empty(), "{label}");
    }

    fn forge_calls(&self) -> usize {
        self.harness
            .calls()
            .iter()
            .filter(|call| call[0] == "forge stub")
            .count()
    }
}

#[test]
fn merged_passes_when_the_proposal_is_merged_on_the_base() {
    let mut case = Case::new();
    for ci in ["none", "pass"] {
        case.data["state"]["ci"] = json!(ci);
        let result = case.run_check();
        assert!(result.status.success(), "{ci}");
        assert_eq!(
            String::from_utf8_lossy(&result.stdout),
            "proposal merged; publish gate passed\n"
        );
    }
    let root = fs::canonicalize(case.harness.root.path()).expect("root");
    let root = root.display().to_string();
    assert_eq!(
        case.harness.calls()[..3],
        [
            json!(["gc", ["bd", "show", "iteration", "--json"], root]),
            json!(["gc", ["bd", "show", "workflow", "--json"], root]),
            json!(["forge stub", ["--repo", ".", "state", PROPOSAL], root]),
        ]
    );
}

#[test]
fn merged_reads_the_forge_from_the_recorded_rig_repository() {
    // The merge step records the rig's repository; both readers use it.
    let mut case = Case::new();
    case.root_metadata()["weforge.publish.repository"] = json!("/rig");
    case.passes();
    let calls = case.harness.calls();
    let last = calls.last().expect("calls");
    assert_eq!(
        json!([last[0], last[1]]),
        json!(["forge stub", ["--repo", "/rig", "state", PROPOSAL]])
    );
    for repository in [json!(""), json!(" "), json!(123), Value::Null] {
        case.root_metadata()["weforge.publish.repository"] = repository.clone();
        case.fails(&repository.to_string());
    }
}

#[test]
fn an_open_or_archived_proposal_fails() {
    let mut case = Case::new();
    case.data["state"]["status"] = json!("open");
    case.data["state"]["merged_commit"] = Value::Null;
    case.fails("open");
    case.data["state"] = json!({"status": "archived", "head": COMMIT,
                                "merged_commit": COMMIT, "ci": "none"});
    case.fails("archived");
}

#[test]
fn a_proposal_merged_at_another_head_passes() {
    // The forge decides a merge: an owner may merge a head the factory did not
    // test, and the check passes on `merged` alone.
    let mut case = Case::new();
    case.data["state"]["head"] = json!("b".repeat(40));
    case.passes();
}

#[test]
fn merged_fails_without_a_tested_commit() {
    let mut case = Case::new();
    for tested in [Value::Null, json!(""), json!(" "), json!(123), json!([])] {
        case.root_metadata()["weforge.publish.tested_commit"] = tested.clone();
        case.fails(&tested.to_string());
    }
}

#[test]
fn merged_allows_a_merge_commit_distinct_from_the_tested_head() {
    let mut case = Case::new();
    case.data["state"]["merged_commit"] = json!("b".repeat(40));
    case.passes();
}

#[test]
fn a_proposal_merged_with_failing_checks_passes() {
    let mut case = Case::new();
    for ci in [
        json!("fail"),
        json!("pending"),
        json!("unknown"),
        Value::Null,
        json!(""),
    ] {
        case.data["state"]["ci"] = ci.clone();
        let result = case.run_check();
        assert!(
            result.status.success(),
            "{ci}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn merged_fails_without_a_recorded_proposal() {
    let mut case = Case::new();
    for proposal in [Value::Null, json!(""), json!(123), json!([])] {
        *case.root_metadata() = json!({"weforge.forge.propose.id": proposal});
        case.fails(&proposal.to_string());
    }
    assert_eq!(case.forge_calls(), 0);
}

#[test]
fn a_merged_answer_without_a_merged_commit_fails() {
    let mut case = Case::new();
    let states = [
        json!({"status": "merged", "ci": "none"}),
        json!({"status": "merged", "merged_commit": "", "ci": "pass"}),
        json!({"status": "merged", "merged_commit": 123, "ci": "pass"}),
        json!({"status": "merged", "merged_commit": "abc123", "ci": "pass"}),
    ];
    for state in states {
        let mut full = json!({"head": COMMIT});
        full.as_object_mut()
            .expect("object")
            .extend(state.as_object().expect("object").clone());
        case.data["state"] = full;
        case.fails(&state.to_string());
    }
}

#[test]
fn merged_fails_on_forge_errors_or_malformed_state() {
    let mut case = Case::new();
    let updates = [
        json!({"forge_code": 1}),
        json!({"forge_code": 3}),
        json!({"raw_state": "not json"}),
        json!({"raw_state": "[]"}),
        json!({"raw_state": "null"}),
    ];
    for update in updates {
        let data = case.data.as_object_mut().expect("object");
        data.insert("forge_code".into(), json!(0));
        data.remove("raw_state");
        data.extend(update.as_object().expect("object").clone());
        case.fails(&update.to_string());
    }
}

#[test]
fn merged_fails_on_store_errors_or_missing_bead() {
    let mut case = Case::new();
    case.data["gc_code"] = json!(1);
    case.fails("gc exits 1");
    case.env.remove("GC_BEAD_ID");
    case.fails("no GC_BEAD_ID");
    assert_eq!(case.forge_calls(), 0);
}

#[test]
fn merged_accepts_an_object_root_and_the_root_itself() {
    let mut case = Case::new();
    let mut root = case.data["root"][0].clone();
    root["metadata"]["gc.root_bead_id"] = json!("iteration");
    case.data["iteration"] = root;
    case.passes();
    assert_eq!(case.harness.calls().len(), 2);
}

#[test]
fn merged_defaults_to_weforge_forge_on_path() {
    let mut case = Case::new();
    case.harness.link("weforge-forge");
    case.env.remove("WEFORGE_FORGE_CMD");
    case.passes();
    let calls = case.harness.calls();
    let last = calls.last().expect("calls");
    assert_eq!(
        json!([last[0], last[1]]),
        json!(["weforge-forge", ["--repo", ".", "state", PROPOSAL]])
    );
}

#[test]
fn runs_from_a_whitelist_path_holding_only_the_programs() {
    // The exec check gets PATH = <bin>:/usr/bin:/usr/local/bin:/bin, HOME the
    // city, no RAD_HOME and no inherited store connection.
    let mut case = Case::new();
    case.harness.link("weforge-forge");
    case.env.remove("WEFORGE_FORGE_CMD");
    case.env.remove("BEADS_DIR");
    case.env.remove("GC_STORE_PATH");
    case.env.remove("RAD_HOME");
    assert_eq!(
        case.env["PATH"],
        format!(
            "{}:/usr/bin:/usr/local/bin:/bin",
            case.harness.bin.display()
        )
    );
    case.passes();
    let forge: Vec<_> = case
        .harness
        .calls()
        .into_iter()
        .filter(|call| call[0] == "weforge-forge")
        .collect();
    assert_eq!(forge.len(), 1);
}

impl Case {
    /// A build that ended at its proposal, in a city with no settings file:
    /// the proposal open at the tested commit, with an accepting review of it
    /// that counts.
    fn proposed() -> Case {
        let mut case = Case::new();
        let city = case.harness.root.path().display().to_string();
        case.env.insert("GC_CITY".into(), city);
        case.root_metadata()["gc.build.publish_reason"] = json!("proposed");
        case.data["state"] = json!({"status": "open", "head": COMMIT,
                                    "merged_commit": null, "ci": "none"});
        case.data["reviews"] = json!({"reviews": [review("accept", COMMIT, true)]});
        case
    }

    fn settings(&self, text: &str) {
        fs::write(self.harness.root.path().join("weforge.toml"), text).expect("settings");
    }
}

fn review(verdict: &str, head: &str, counts: bool) -> Value {
    json!({"verdict": verdict, "head": head, "fingerprint": null,
           "author": "did:key:zFactory", "counts": counts})
}

#[test]
fn a_proposed_build_passes_in_a_city_without_the_line() {
    let mut case = Case::proposed();
    for ci in ["none", "pass"] {
        case.data["state"]["ci"] = json!(ci);
        let result = case.run_check();
        assert!(
            result.status.success(),
            "{ci}: {}",
            String::from_utf8_lossy(&result.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&result.stdout),
            "proposal waits for its owner; publish gate passed\n"
        );
    }
    // A file that sets other things leaves the merge to the owner.
    case.settings("[wake]\nquiet = \"15m\"\n");
    case.passes();
}

#[test]
fn a_proposed_build_fails_in_a_city_with_the_line() {
    let mut case = Case::proposed();
    case.settings("[autonomy]\nmerge = \"factory\"\n");
    case.fails("the factory merges here");
    // No city, no line to read: nothing says the merge is the owner's.
    case.settings("");
    case.passes();
    case.env.remove("GC_CITY");
    case.fails("no city");
}

#[test]
fn a_proposed_build_fails_with_no_review_that_counts() {
    let mut case = Case::proposed();
    for reviews in [
        json!([]),
        json!([review("accept", COMMIT, false)]),
        json!([review("reject", COMMIT, true)]),
        json!([review("accept", &"b".repeat(40), true)]),
    ] {
        case.data["reviews"] = json!({ "reviews": reviews });
        case.fails(&reviews.to_string());
    }
    for answer in [json!({}), json!({"reviews": "none"}), Value::Null] {
        case.data["reviews"] = answer.clone();
        case.fails(&answer.to_string());
    }
    case.data["reviews"] = json!({"reviews": [review("accept", COMMIT, true)]});
    case.data["reviews_code"] = json!(1);
    case.fails("reviews exits 1");
}

#[test]
fn a_proposed_build_fails_at_another_head_or_failing_checks() {
    let mut case = Case::proposed();
    case.data["state"]["head"] = json!("b".repeat(40));
    case.fails("another head");
    case.data["state"]["head"] = json!(COMMIT);
    for ci in [json!("fail"), json!("pending"), json!(""), Value::Null] {
        case.data["state"]["ci"] = ci.clone();
        case.fails(&ci.to_string());
    }
    case.data["state"]["ci"] = json!("none");
    case.data["state"]["status"] = json!("archived");
    case.fails("archived");
    // The case is the record's: an open proposal no root calls proposed fails.
    case.data["state"]["status"] = json!("open");
    case.passes();
    case.root_metadata()["gc.build.publish_reason"] = json!("merged");
    case.fails("not proposed");
}

#[test]
fn an_invalid_settings_file_fails_the_proposed_case() {
    let case = Case::proposed();
    for text in [
        "[autonomy]\nmerge = \"always\"\n",
        "[autonomy]\nmerg = \"factory\"\n",
        "not toml",
    ] {
        case.settings(text);
        case.fails(text);
    }
}
