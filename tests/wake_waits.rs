//! The patrol: each verdict of a waiting proposal, and what it mails and writes.

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};
use support::{Harness, stand_in};

const PROPOSAL: &str = "33dc1b7f45f58baa0f809156acb2c6cf745c73d0";
const MERGE: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SINCE: &str = "2026-12-01T00:00:00Z";

/// A city of one rig, `wm`, whose stores, forge and close are files that the
/// stand-ins read; every call is a line of `calls`.
struct Patrol {
    h: Harness,
    city: PathBuf,
    d: PathBuf,
}

impl Patrol {
    fn new() -> Self {
        let h = Harness::new();
        let city = h.root.path().join("city");
        let d = h.root.path().join("fake");
        fs::create_dir(&city).unwrap();
        fs::create_dir(&d).unwrap();
        let log = d.join("calls");
        let dir = d.display().to_string();
        let log = log.display().to_string();
        // The words of a call, without `--city <path>`, a line each.
        let gc = format!(
            r#"shift 2
printf 'gc %s\n' "$(printf '%s ' "$@" | tr '\n' ' ')" >>'{log}'
case "$*" in
  "rig list --json") echo '{{"rigs":[{{"name":"weforge-method","prefix":"wm","hq":false}}]}}' ;;
  *" list --all --has-metadata-key "*) cat '{dir}/list' ;;
  *" show wm-part --json") cat '{dir}/part' ;;
  *" show wm-second --json") cat '{dir}/part' ;;
  *" show wm-root --json") echo '[{{"id":"wm-root","metadata":{{"weforge.publish.slug":"a-feature"}}}}]' ;;
  "mail send "*) echo '{{"id":"notice","notified":true}}' ;;
  *) : ;;
esac
"#
        );
        let forge = format!(
            r#"printf 'forge %s\n' "$*" >>'{log}'
case "$3" in
  state) [ -f '{dir}/state' ] || exit 1; cat '{dir}/state' ;;
  default-branch) cat '{dir}/owner' ;;
esac
"#
        );
        let close = format!(
            r#"printf 'close %s\n' "$*" >>'{log}'
[ -f '{dir}/after' ] && cp '{dir}/after' '{dir}/part'
cat '{dir}/said' 2>/dev/null
exit "$(cat '{dir}/status' 2>/dev/null || echo 0)"
"#
        );
        stand_in(&h.bin.join("gc"), &gc);
        stand_in(&h.bin.join("weforge-forge"), &forge);
        stand_in(&h.bin.join("weforge-close"), &close);
        let patrol = Self { h, city, d };
        patrol.owner("ok");
        patrol
    }

    fn file(&self, name: &str, text: impl AsRef<str>) {
        fs::write(self.d.join(name), text.as_ref()).unwrap();
    }

    /// The one wait, on `wm-part`, with `more` among its record's keys.
    fn waits(&self, more: &[(&str, &str)]) {
        let part = part("wm-part", "open", more);
        self.file("list", json!([part]).to_string());
        self.file("part", json!([part]).to_string());
    }

    fn built(&self, more: &[(&str, &str)]) {
        let mut keys = vec![("weforge.wait.build", "wm-root")];
        keys.extend_from_slice(more);
        self.waits(&keys);
    }

    fn state(&self, status: &str) {
        let commit = (status == "merged").then_some(MERGE);
        self.file(
            "state",
            json!({"status": status, "head": MERGE, "merged_commit": commit}).to_string(),
        );
    }

    fn owner(&self, merge: &str) {
        self.file("owner", json!({"owner": {"merge": merge}}).to_string());
    }

    /// What the close leaves of the part, says and exits with.
    fn close(&self, status: &str, said: &str, exit: i32) {
        self.file(
            "after",
            json!([part(
                "wm-part",
                status,
                &[("weforge.wait.build", "wm-root")]
            )])
            .to_string(),
        );
        self.file("said", said);
        self.file("status", exit.to_string());
    }

    fn command(&self) -> Command {
        let mut command = Command::new(
            PathBuf::from(env!("CARGO_BIN_EXE_weforge-test-double")).with_file_name("weforge-wake"),
        );
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("GC_HOME".into(), self.d.display().to_string());
        command.arg("waits").env_clear().envs(env);
        command
    }

    /// Run the patrol, and give the calls of this run.
    fn run(&self, exit: i32) -> Vec<String> {
        let _ = fs::remove_file(self.d.join("calls"));
        let output = self.command().output().unwrap();
        assert_eq!(output.status.code(), Some(exit), "{output:?}");
        fs::read_to_string(self.d.join("calls"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

fn part(id: &str, status: &str, more: &[(&str, &str)]) -> Value {
    let mut metadata = json!({
        "weforge.wait.proposal": PROPOSAL,
        "weforge.wait.repository": "/repo",
        "weforge.wait.since": SINCE,
    });
    for (key, value) in more {
        metadata[*key] = json!(value);
    }
    json!({"id": id, "status": status, "labels": ["a-feature"], "metadata": metadata})
}

fn mails(calls: &[String]) -> Vec<&String> {
    calls
        .iter()
        .filter(|call| call.starts_with("gc mail send "))
        .collect()
}

fn writes(calls: &[String]) -> Vec<&String> {
    calls
        .iter()
        .filter(|call| call.contains(" update "))
        .collect()
}

/// The one mail of a run, which has `headline` in its subject.
fn mailed(calls: &[String], headline: &str) -> String {
    let mails = mails(calls);
    assert_eq!(mails.len(), 1, "{calls:?}");
    assert!(
        mails[0].contains(&format!("-s {headline}: a-feature in weforge-method")),
        "{}",
        mails[0]
    );
    mails[0].clone()
}

fn at(calls: &[String], words: &str) -> usize {
    calls
        .iter()
        .position(|call| call.contains(words))
        .unwrap_or_else(|| panic!("no {words:?} in {calls:?}"))
}

fn reported(case: &str) -> String {
    format!("{case}@{SINCE}")
}

#[test]
fn an_open_quiet_proposal_mails_no_one() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("open");
    let calls = p.run(0);
    assert!(
        mails(&calls).is_empty() && writes(&calls).is_empty(),
        "{calls:?}"
    );
}

#[test]
fn a_merge_runs_the_close_then_mails_then_removes_the_record() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    p.close("closed", "closed: part wm-part\n", 0);
    let calls = p.run(0);
    mailed(&calls, "Merged by its owner");
    let close = at(&calls, "build wm-root");
    let mail = at(&calls, "mail send");
    let removed = at(&calls, "--unset-metadata weforge.wait.proposal");
    assert!(close < mail && mail < removed, "{calls:?}");
}

#[test]
fn a_merge_that_leaves_the_part_open_mails_unsettled_and_marks_merged() {
    for said in [
        "recorded: part wm-part weforge.close.merged_commit\n",
        // A run over a part an earlier close left open.
        "gone: part wm-part weforge.close.merged_commit\n",
    ] {
        let p = Patrol::new();
        p.built(&[]);
        p.state("merged");
        p.close("open", said, 0);
        let calls = p.run(0);
        mailed(&calls, "Merged with work left out");
        let marked = at(
            &calls,
            &format!("--set-metadata weforge.wait.merged={MERGE}"),
        );
        assert!(at(&calls, "mail send") < marked, "{calls:?}");
    }
}

#[test]
fn a_failed_close_is_retried_and_not_mailed_unsettled() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    p.close(
        "open",
        "recorded: part wm-part weforge.close.merged_commit\n",
        1,
    );
    // Twice it is retried with nothing said; the third failure is mailed.
    for _ in 0..2 {
        let calls = p.run(0);
        assert!(calls.iter().any(|call| call.starts_with("close ")));
        assert!(
            mails(&calls).is_empty() && writes(&calls).is_empty(),
            "{calls:?}"
        );
    }
    let calls = p.run(0);
    mailed(&calls, "Close failed at an owner's merge");
    at(&calls, "--set-metadata weforge.wait.reported=close-failed@");
    assert!(
        !calls
            .iter()
            .any(|call| call.contains("weforge.wait.merged"))
    );
}

#[test]
fn a_close_that_succeeds_starts_the_count_again() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    p.close("open", "", 1);
    p.run(0);
    p.run(0);
    p.close("open", "", 0);
    p.run(0);
    p.close("open", "", 1);
    assert!(mails(&p.run(0)).is_empty());
}

#[test]
fn a_close_that_keeps_failing_is_mailed_once() {
    let p = Patrol::new();
    let held = reported("close-failed");
    p.built(&[("weforge.wait.reported", &held)]);
    p.state("merged");
    p.close("open", "", 1);
    p.file("after", fs::read_to_string(p.d.join("part")).unwrap());
    for _ in 0..3 {
        let calls = p.run(0);
        assert!(calls.iter().any(|call| call.starts_with("close ")));
        assert!(
            mails(&calls).is_empty() && writes(&calls).is_empty(),
            "{calls:?}"
        );
    }
}

#[test]
fn a_part_closed_by_a_close_that_failed_later_is_mailed_merged() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    p.close("closed", "closed: part wm-part\n", 1);
    mailed(&p.run(0), "Merged by its owner");
}

#[test]
fn a_run_cut_short_after_the_close_still_mails() {
    let p = Patrol::new();
    let closed = part("wm-part", "closed", &[("weforge.wait.build", "wm-root")]);
    p.file("list", json!([closed]).to_string());
    p.file("part", json!([closed]).to_string());
    p.state("merged");
    p.file("said", "gone: part wm-part\n");
    let calls = p.run(0);
    mailed(&calls, "Merged by its owner");
    at(&calls, "--unset-metadata weforge.wait.build");
}

#[test]
fn a_merged_record_gets_no_second_merge_mail() {
    let p = Patrol::new();
    p.built(&[("weforge.wait.merged", MERGE)]);
    p.state("merged");
    let calls = p.run(0);
    assert!(
        mails(&calls).is_empty() && writes(&calls).is_empty(),
        "{calls:?}"
    );
    assert!(!calls.iter().any(|call| call.starts_with("close ")));
}

#[test]
fn a_hand_s_merge_mails_and_runs_no_close() {
    let p = Patrol::new();
    p.waits(&[]);
    p.state("merged");
    let calls = p.run(0);
    mailed(&calls, "Merged by its owner");
    assert!(!calls.iter().any(|call| call.starts_with("close ")));
    let marked = at(&calls, "--set-metadata weforge.wait.reported=merged@");
    assert!(at(&calls, "mail send") < marked, "{calls:?}");
    assert!(!calls.iter().any(|call| call.contains("--unset-metadata")));
}

#[test]
fn a_hand_s_merge_is_mailed_once() {
    let p = Patrol::new();
    let held = reported("merged");
    p.waits(&[("weforge.wait.reported", &held)]);
    p.state("merged");
    assert!(mails(&p.run(0)).is_empty());
}

#[test]
fn a_decline_mails_once_and_removes_nothing() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("archived");
    let calls = p.run(0);
    mailed(&calls, "Proposal declined");
    let marked = at(&calls, "--set-metadata weforge.wait.declined=");
    assert!(at(&calls, "mail send") < marked, "{calls:?}");
    assert!(!calls.iter().any(|call| call.contains("--unset-metadata")));
    p.built(&[("weforge.wait.declined", SINCE)]);
    let calls = p.run(0);
    assert!(
        mails(&calls).is_empty() && writes(&calls).is_empty(),
        "{calls:?}"
    );
}

#[test]
fn a_reopened_proposal_waits_again() {
    let p = Patrol::new();
    p.built(&[("weforge.wait.declined", SINCE)]);
    p.state("open");
    let calls = p.run(0);
    assert!(mails(&calls).is_empty(), "{calls:?}");
    at(&calls, "--unset-metadata weforge.wait.declined");
}

#[test]
fn an_unreadable_proposal_mails_once_however_often_the_mail_is_closed() {
    let p = Patrol::new();
    p.built(&[]);
    let calls = p.run(0);
    mailed(&calls, "Proposal cannot be read");
    at(&calls, "--set-metadata weforge.wait.reported=unreadable@");
    // The record holds the case, whatever became of the mail.
    let held = reported("unreadable");
    p.built(&[("weforge.wait.reported", &held)]);
    assert!(mails(&p.run(0)).is_empty());
}

#[test]
fn a_case_mails_again_when_it_returns() {
    let p = Patrol::new();
    let held = reported("unreadable");
    p.built(&[("weforge.wait.reported", &held)]);
    p.state("open");
    at(&p.run(0), "--unset-metadata weforge.wait.reported");
    p.built(&[]);
    fs::remove_file(p.d.join("state")).unwrap();
    mailed(&p.run(0), "Proposal cannot be read");
}

/// The forge's reading of an owner who cannot merge, whatever its reason.
fn cannot_merge(why: &str) {
    let p = Patrol::new();
    p.built(&[]);
    p.state("open");
    p.owner(why);
    let calls = p.run(0);
    mailed(&calls, "Its owner cannot merge");
    at(&calls, "--set-metadata weforge.wait.reported=cannot-merge@");
    let held = reported("cannot-merge");
    p.built(&[("weforge.wait.reported", &held)]);
    assert!(mails(&p.run(0)).is_empty());
}

#[test]
fn a_repository_whose_owner_cannot_merge_mails_once() {
    cannot_merge("owner-not-delegate");
}

#[test]
fn a_diverged_copy_mails_cannot_merge() {
    cannot_merge("diverged");
}

#[test]
fn the_least_recently_read_goes_first_and_the_limit_stops_the_run() {
    let p = Patrol::new();
    let waits = [part("wm-part", "open", &[]), part("wm-second", "open", &[])];
    p.file("list", json!(waits).to_string());
    p.state("open");
    // One read takes longer than the limit leaves for a second.
    let forge = p.h.bin.join("weforge-forge");
    let script = fs::read_to_string(support::stand_in_script(&forge)).unwrap();
    stand_in(&forge, &format!("[ \"$3\" = state ] && sleep 2\n{script}"));
    let state = p
        .city
        .join(".gc/runtime/packs/weforge-method/wake-waits.json");
    let read = || -> Vec<String> {
        let _ = fs::remove_file(p.d.join("calls"));
        let output = p
            .command()
            .env("WEFORGE_WAKE_WAITS_SECONDS", "3")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let kept: Value = serde_json::from_slice(&fs::read(&state).unwrap()).unwrap();
        kept["read"].as_object().unwrap().keys().cloned().collect()
    };
    assert_eq!(read(), ["wm-part"]);
    assert_eq!(read(), ["wm-part", "wm-second"]);
}

#[test]
fn a_lost_state_file_loses_only_the_order() {
    let p = Patrol::new();
    let held = reported("cannot-merge");
    p.built(&[("weforge.wait.reported", &held)]);
    p.state("open");
    p.owner("threshold");
    p.run(0);
    fs::remove_dir_all(p.city.join(".gc")).unwrap();
    assert!(mails(&p.run(0)).is_empty());
}

#[test]
fn no_mail_carries_a_store_id() {
    let p = Patrol::new();
    for (status, merge) in [("open", "diverged"), ("archived", "ok"), ("merged", "ok")] {
        p.built(&[]);
        p.state(status);
        p.owner(merge);
        p.close("open", "", 1);
        // A failed close is mailed at its third run.
        let calls: Vec<String> = (0..3).flat_map(|_| p.run(0)).collect();
        let mail = mails(&calls)[0];
        assert!(!mail.contains("wm-"), "{mail}");
        assert!(
            mail.contains(" bd --rig weforge-method list --all --label a-feature."),
            "{mail}"
        );
    }
}

#[test]
fn a_merge_before_the_build_s_close_is_mailed() {
    // The record as `close build` writes it on a proposal that already reads
    // merged: the first run that sees it finds the merge.
    let p = Patrol::new();
    p.built(&[("weforge.wait.heads", MERGE)]);
    p.state("merged");
    p.close("closed", "gone: part wm-part\n", 0);
    mailed(&p.run(0), "Merged by its owner");
}

#[test]
fn with_the_line_set_while_a_proposal_waits_nothing_is_merged_and_the_part_closes_at_its_merge() {
    let p = Patrol::new();
    fs::write(p.city.join("weforge.toml"), "[autonomy]\nmerge = true\n").unwrap();
    p.built(&[]);
    p.state("open");
    let waiting = p.run(0);
    p.state("merged");
    p.close("closed", "closed: part wm-part\n", 0);
    let merged = p.run(0);
    assert!(merged.iter().any(|call| call.starts_with("close ")));
    for call in waiting.iter().chain(&merged) {
        assert!(!call.starts_with("forge --repo /repo merge"), "{call}");
    }
}
