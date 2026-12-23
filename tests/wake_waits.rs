//! The patrol: each verdict of a waiting proposal, and what it mails and writes.

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde_json::{Value, json};
use support::{Harness, Supervisor, stand_in};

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
  *" update wm-part "*)
    [ -f '{dir}/drop' ] && exit 0
    [ -f '{dir}/refuse' ] && exit 1
    for arg; do case "$arg" in weforge.wait.read=*) printf '%s' "${{arg#*=}}" >'{dir}/read' ;; esac; done ;;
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
  comments) [ -f '{dir}/comments' ] || exit 1; cat '{dir}/comments' ;;
  comment) echo '{{"id":"c-9"}}' ;;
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
        // Nothing answers at the supervisor's address, so no run asks the one of
        // the machine it runs on.
        Supervisor::new(&d).gone();
        let patrol = Self { h, city, d };
        patrol.owner("ok");
        patrol.written(&[]);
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
        self.file(
            "owner",
            json!({"owner": {"merge": merge, "word": "ok"}}).to_string(),
        );
    }

    fn word(&self, word: &str) {
        self.file(
            "owner",
            json!({"owner": {"merge": "ok", "word": word}}).to_string(),
        );
    }

    /// What the forge gives of the proposal's comments and reviews.
    fn written(&self, entries: &[Value]) {
        self.file("comments", json!({"entries": entries}).to_string());
    }

    /// The entries the last write that reached the store recorded.
    fn recorded(&self) -> String {
        fs::read_to_string(self.d.join("read")).unwrap_or_default()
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
        env.insert(
            "GC_HOME".into(),
            self.d.join("gc-home").display().to_string(),
        );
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
fn a_failed_close_is_mailed_once_and_retried() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    p.close(
        "open",
        "recorded: part wm-part weforge.close.merged_commit\n",
        1,
    );
    let calls = p.run(0);
    mailed(&calls, "Close failed at an owner's merge");
    at(&calls, "--set-metadata weforge.wait.reported=close-failed@");
    assert!(
        !calls
            .iter()
            .any(|call| call.contains("weforge.wait.merged"))
    );
    // The record holds the case: the close runs again, and no one is told.
    let held = reported("close-failed");
    p.built(&[("weforge.wait.reported", &held)]);
    p.close("open", "", 1);
    p.file("after", fs::read_to_string(p.d.join("part")).unwrap());
    let calls = p.run(0);
    assert!(calls.iter().any(|call| call.starts_with("close ")));
    assert!(
        mails(&calls).is_empty() && writes(&calls).is_empty(),
        "{calls:?}"
    );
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
        kept.as_object().unwrap().keys().cloned().collect()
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
        let calls = p.run(0);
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

/// One entry as `comments` gives it, its text a mark that no mail may carry.
fn entry(id: &str, factory: bool, counts: bool, owner: bool) -> Value {
    json!({
        "kind": "comment", "id": id, "author": "did:key:z6Mk", "at": AT, "version": AT,
        "text": TEXT, "verdict": null, "path": null, "line": null,
        "factory": factory, "counts": counts, "owner": owner,
    })
}

fn owners(id: &str) -> Value {
    entry(id, false, true, true)
}

const AT: &str = "2026-12-01T10:00:00.000Z";
const TEXT: &str = "please-rename-the-flag";

fn key(id: &str) -> String {
    format!("comment:{id}@{AT}")
}

/// The keys the one `written` mail of a run names.
fn written(calls: &[String]) -> String {
    let mail = mailed(calls, "Written on a proposal");
    assert!(!mail.contains(TEXT), "{mail}");
    let (_, rest) = mail
        .split_once("New: ")
        .expect("the mail names its entries");
    let (keys, _) = rest.split_once(" Read gc ").expect("how to read the line");
    keys.to_string()
}

/// The dedup key of a mail.
fn dedup(mail: &str) -> &str {
    let (_, rest) = mail.split_once("--dedup ").expect("a dedup key");
    rest.split_whitespace().next().unwrap()
}

/// A proposal open with `entries` written there, on a build's wait.
fn open_with(entries: &[Value]) -> Patrol {
    let p = Patrol::new();
    p.built(&[]);
    p.state("open");
    p.written(entries);
    p
}

#[test]
fn an_owner_s_entry_mails_then_is_recorded() {
    let p = open_with(&[owners("a")]);
    let calls = p.run(0);
    assert_eq!(written(&calls), key("a"));
    assert!(mails(&calls)[0].contains("Its owner wrote there."));
    let recorded = at(&calls, "--set-metadata weforge.wait.read=");
    assert!(at(&calls, "mail send") < recorded, "{calls:?}");
    assert_eq!(p.recorded(), key("a"));
}

#[test]
fn a_delegate_s_entry_is_mailed() {
    let p = open_with(&[entry("a", false, true, false)]);
    let calls = p.run(0);
    assert_eq!(written(&calls), key("a"));
    assert!(mails(&calls)[0].contains("start no round at it"));
}

#[test]
fn a_second_owner_device_not_a_delegate_is_mailed() {
    let p = open_with(&[entry("a", false, false, true)]);
    assert_eq!(written(&p.run(0)), key("a"));
}

#[test]
fn a_stranger_s_entry_mails_no_one() {
    let p = open_with(&[entry("a", false, false, false)]);
    let calls = p.run(0);
    assert!(
        mails(&calls).is_empty() && writes(&calls).is_empty(),
        "{calls:?}"
    );
}

#[test]
fn a_proposal_with_only_publish_s_review_wakes_no_one() {
    let mut review = entry("r", true, true, false);
    review["kind"] = json!("review");
    review["verdict"] = json!("accept");
    let p = open_with(&[review]);
    let calls = p.run(0);
    assert!(
        mails(&calls).is_empty() && writes(&calls).is_empty(),
        "{calls:?}"
    );
}

#[test]
fn a_reply_quoting_a_review_record_is_mailed() {
    // Its author is not the factory's, whatever its text says.
    let mut reply = owners("b");
    reply["text"] = json!(format!(
        "Review: accept, at {MERGE}, fingerprint sha256:{}.",
        "0".repeat(64)
    ));
    let p = open_with(&[entry("a", true, true, false), reply]);
    assert_eq!(written(&p.run(0)), key("b"));
}

#[test]
fn an_entry_written_during_a_round_is_mailed_though_the_round_s_review_came_after() {
    let mut review = entry("r", true, true, false);
    review["kind"] = json!("review");
    review["at"] = json!("2026-12-02T10:00:00.000Z");
    review["version"] = review["at"].clone();
    let p = Patrol::new();
    p.built(&[("weforge.wait.read", &key("a"))]);
    p.state("open");
    p.written(&[owners("a"), owners("during"), review]);
    assert_eq!(written(&p.run(0)), key("during"));
}

#[test]
fn an_entry_the_mayor_answered_is_not_mailed() {
    let p = Patrol::new();
    p.built(&[("weforge.wait.read", &key("a"))]);
    p.state("open");
    p.written(&[owners("a")]);
    let calls = p.run(0);
    assert!(
        mails(&calls).is_empty() && writes(&calls).is_empty(),
        "{calls:?}"
    );
    // One answered between the listing and the read is left too.
    p.built(&[]);
    p.file(
        "part",
        json!([part("wm-part", "open", &[("weforge.wait.read", &key("a"))])]).to_string(),
    );
    assert!(mails(&p.run(0)).is_empty());
}

#[test]
fn an_edited_entry_is_mailed_again() {
    let edited = "2026-12-01T11:00:00.000Z";
    for kind in ["comment", "review"] {
        let mut entry = owners("a");
        entry["kind"] = json!(kind);
        entry["version"] = json!(edited);
        let p = Patrol::new();
        p.built(&[("weforge.wait.read", &format!("{kind}:a@{AT}"))]);
        p.state("open");
        p.written(&[entry]);
        assert_eq!(written(&p.run(0)), format!("{kind}:a@{edited}"));
        assert_eq!(p.recorded(), format!("{kind}:a@{AT} {kind}:a@{edited}"));
    }
}

#[test]
fn two_entries_in_one_second_are_both_mailed() {
    let p = open_with(&[owners("a"), owners("b")]);
    let both = format!("{} {}", key("a"), key("b"));
    assert_eq!(written(&p.run(0)), both);
    assert_eq!(p.recorded(), both);
}

#[test]
fn a_burst_between_two_runs_mails_once() {
    let p = open_with(&[owners("a")]);
    p.run(0);
    p.built(&[("weforge.wait.read", &p.recorded())]);
    p.written(&[owners("a"), owners("b"), owners("c"), owners("d")]);
    let calls = p.run(0);
    assert_eq!(
        written(&calls),
        format!("{} {} {}", key("b"), key("c"), key("d"))
    );
    p.built(&[("weforge.wait.read", &p.recorded())]);
    assert!(mails(&p.run(0)).is_empty());
}

#[test]
fn a_run_cut_short_between_the_mail_and_the_record_mails_once_while_the_first_is_open() {
    let p = open_with(&[owners("a")]);
    // The write fails, as where the run ends before it is made.
    p.file("refuse", "");
    let first = p.run(1);
    assert_eq!(p.recorded(), "");
    let second = p.run(1);
    // The same key, which the open mail folds.
    assert_eq!(dedup(mails(&first)[0]), dedup(mails(&second)[0]));
}

#[test]
fn a_lost_write_costs_no_entry() {
    // The patrol's write after its mail is lost: the entry is mailed again,
    // and with it what was written meanwhile.
    let p = open_with(&[owners("a")]);
    p.file("drop", "");
    assert_eq!(written(&p.run(0)), key("a"));
    assert_eq!(written(&p.run(0)), key("a"));
    fs::remove_file(p.d.join("drop")).unwrap();
    p.written(&[owners("a"), owners("b")]);
    assert_eq!(written(&p.run(0)), format!("{} {}", key("a"), key("b")));
    // The Mayor's write for `b` is lost, leaving the record as the patrol
    // had it before: `b` is mailed again, and nothing goes unmailed.
    p.built(&[("weforge.wait.read", &key("a"))]);
    assert_eq!(written(&p.run(0)), key("b"));
}

#[test]
fn an_owner_unnamed_reads_and_mails_and_says_so_once() {
    let p = open_with(&[entry("a", false, true, false)]);
    p.word("owner-unnamed");
    let calls = p.run(0);
    let sent = mails(&calls);
    assert_eq!(sent.len(), 2, "{calls:?}");
    assert!(sent[0].contains("-s Its owner's word is not read: a-feature"));
    assert!(sent[1].contains("-s Written on a proposal: a-feature"));
    at(
        &calls,
        "--set-metadata weforge.wait.reported=owner-unnamed@",
    );
    let held = reported("owner-unnamed");
    p.built(&[
        ("weforge.wait.reported", &held),
        ("weforge.wait.read", &key("a")),
    ]);
    assert!(mails(&p.run(0)).is_empty());
    p.word("ok");
    at(&p.run(0), "--unset-metadata weforge.wait.reported");
}

#[test]
fn a_list_with_the_factory_reads_no_comments_and_says_so_once() {
    let p = open_with(&[owners("a")]);
    p.word("owner-is-factory");
    let calls = p.run(0);
    mailed(&calls, "Its owner's word is not read");
    assert!(!calls.iter().any(|call| call.contains(" comments ")));
    let held = reported("owner-is-factory");
    p.built(&[("weforge.wait.reported", &held)]);
    for word in ["owner-is-factory", "unread"] {
        p.word(word);
        let calls = p.run(0);
        assert!(mails(&calls).is_empty(), "{calls:?}");
        assert!(!calls.iter().any(|call| call.contains(" comments ")));
    }
}

#[test]
fn a_merge_is_mailed_though_the_comments_cannot_be_read_and_ends_no_record() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    p.close("closed", "closed: part wm-part\n", 0);
    fs::remove_file(p.d.join("comments")).unwrap();
    let calls = p.run(1);
    let sent = mails(&calls);
    assert_eq!(sent.len(), 2, "{calls:?}");
    assert!(sent[0].contains("-s Merged by its owner"), "{}", sent[0]);
    assert!(
        sent[1].contains("-s Proposal cannot be read"),
        "{}",
        sent[1]
    );
    assert!(!calls.iter().any(|call| call.contains("--unset-metadata")));
    // Neither is said again, and once the entries are read the record ends
    // with no second merge mail.
    let held = format!("{} {}", reported("merged"), reported("unreadable"));
    p.built(&[("weforge.wait.reported", &held)]);
    p.close("closed", "gone: part wm-part\n", 0);
    assert!(mails(&p.run(1)).is_empty());
    p.written(&[]);
    let calls = p.run(0);
    assert!(mails(&calls).is_empty(), "{calls:?}");
    at(&calls, "--unset-metadata weforge.wait.proposal");
}

#[test]
fn a_part_closed_by_hand_is_not_taken_for_the_close_s_verdict() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    // The part reads closed, and the close fails before it says so.
    p.close("closed", "", 1);
    let calls = p.run(0);
    mailed(&calls, "Close failed at an owner's merge");
    assert!(!calls.iter().any(|call| call.contains("--unset-metadata")));
}

#[test]
fn what_was_written_before_a_merge_is_mailed_before_the_record_ends() {
    let p = Patrol::new();
    p.built(&[]);
    p.state("merged");
    p.close("closed", "closed: part wm-part\n", 0);
    p.written(&[owners("a")]);
    let calls = p.run(0);
    let sent = mails(&calls);
    assert_eq!(sent.len(), 2, "{calls:?}");
    assert!(sent[0].contains(&key("a")));
    assert!(sent[1].contains("-s Merged by its owner"));
    assert!(at(&calls, "build wm-root") < at(&calls, " comments "));
    assert!(at(&calls, "weforge.wait.read=") < at(&calls, "--unset-metadata"));
    // The entries this run recorded go with the record.
    at(&calls, "--unset-metadata weforge.wait.read");
}

#[test]
fn the_owner_s_answer_on_a_merged_proposal_is_mailed() {
    let p = Patrol::new();
    p.built(&[("weforge.wait.merged", MERGE)]);
    p.state("merged");
    p.written(&[owners("a")]);
    let calls = p.run(0);
    assert_eq!(written(&calls), key("a"));
    assert!(!calls.iter().any(|call| call.starts_with("close ")));
}

#[test]
fn no_mail_carries_an_entry_s_text() {
    let p = Patrol::new();
    for status in ["open", "archived", "merged"] {
        p.built(&[]);
        p.state(status);
        p.close("closed", "closed: part wm-part\n", 0);
        p.written(&[owners("a")]);
        let calls = p.run(0);
        assert!(!mails(&calls).is_empty(), "{calls:?}");
        for mail in mails(&calls) {
            assert!(!mail.contains(TEXT) && !mail.contains("wm-"), "{mail}");
        }
    }
}

#[test]
fn an_answer_written_while_the_patrol_records_is_kept() {
    // The Mayor answers `a` while the patrol mails `b`, or while it writes
    // that `b` is read.
    for stalls_at in ["mail send", " update wm-part "] {
        let p = open_with(&[owners("b")]);
        let dir = p.d.display();
        // The part as its store holds it, with what was last written as read;
        // the first call that matches `stall` takes its time.
        let held = part("wm-part", "open", &[("weforge.wait.read", "READ")]);
        p.file("held", json!([held]).to_string());
        let gc = p.h.bin.join("gc");
        let script = fs::read_to_string(support::stand_in_script(&gc)).unwrap();
        stand_in(
            &gc,
            &format!(
                r#"if [ -f '{dir}/stall' ]; then
  case "$*" in *"$(cat '{dir}/stall')"*) rm '{dir}/stall'; : >'{dir}/stalled'; sleep 3 ;; esac
fi
case "$*" in *" update wm-part "*)
  for arg; do case "$arg" in weforge.wait.read=*) sed "s|READ|${{arg#*=}}|" '{dir}/held' >'{dir}/part' ;; esac; done ;;
esac
{script}"#
            ),
        );
        p.file("stall", stalls_at);
        p.file("body", "Done.\n");
        let mut patrol = p.command().spawn().unwrap();
        while !p.d.join("stalled").exists() {
            assert!(patrol.try_wait().unwrap().is_none(), "{stalls_at}");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let mut answer = Command::new(env!("CARGO_BIN_EXE_weforge-wait"));
        answer
            .args(["answer", "wm-part", "--body-file"])
            .arg(p.d.join("body"))
            .args(["--entries", &key("a")])
            .env_clear()
            .envs(p.h.env())
            .env("GC_CITY", &p.city);
        assert!(answer.status().unwrap().success(), "{stalls_at}");
        assert!(patrol.wait().unwrap().success(), "{stalls_at}");

        let held = fs::read_to_string(p.d.join("part")).unwrap();
        for id in ["a", "b"] {
            assert!(held.contains(&key(id)), "{stalls_at}: {held}");
        }
    }
}
