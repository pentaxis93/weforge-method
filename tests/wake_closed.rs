//! The reader of builds that ended: it starts at the event head, and tells the
//! Mayor once of each merge and failure.

#[path = "support/wake.rs"]
mod city;
mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use city::*;
use serde_json::{Value, json};
use support::Supervisor;

fn head(t: &mut WakeTest, seq: u64) {
    t.answer(&["events", "--seq"], json!({"stdout": format!("{seq}\n")}));
}

#[test]
fn a_first_run_over_old_failures_mails_nothing() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "250\n"}));
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "seeded: bead.closed at 250\n"
    );
    let recorded: Value =
        serde_json::from_slice(&fs::read(t.state.join("wake-closed.json")).unwrap()).unwrap();
    assert_eq!(recorded["last_seq"], 250);
    assert_eq!(t.calls(), vec![vec!["events", "--seq"]]);
}

const NUDGE: [&str; 4] = ["session", "nudge", "mayor", "You have mail from controller"];

#[test]
fn a_relative_explicit_city_resolves_from_the_callers_directory() {
    let t = waiting();
    let output = t
        .command()
        .current_dir(t.h.root.path())
        .env("GC_CITY", "missing-city")
        .args(["closed", "--city", "./city"])
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_relative_gc_city_resolves_from_the_callers_directory() {
    let t = waiting();
    let output = t
        .command()
        .current_dir(t.h.root.path())
        .env("GC_CITY", "./city")
        .arg("closed")
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_run_given_no_state_dir_keeps_its_state_in_the_pack_s_own() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "250\n"}));
    let output = t
        .command()
        .env_remove("GC_PACK_STATE_DIR")
        .arg("closed")
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 250);
}

#[test]
fn a_pin_move_leaves_the_wake_its_cursor() {
    // Each order of a pinned pack is given a directory named by the cache's
    // hash; the cursor lives where no move of the pin reaches.
    let mut t = waiting();
    success(&run_closed(&t));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert!(
        !Path::new(&pinned_dir(&t.city))
            .join("wake-closed.json")
            .exists()
    );
    closed_watch(&mut t, 10, &[]);
    let output = run_closed(&t);
    success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "quiet: nothing stopped\n"
    );
}

#[test]
fn the_first_run_in_the_pack_s_own_directory_takes_the_newest_earlier_state() {
    // State left under the directories earlier pins gave the pack is taken
    // up once, from the newest, so the move to the pack's own loses nothing.
    let mut t = WakeTest::new();
    let packs = t.city.join(".gc/runtime/packs");
    let older = packs.join("a".repeat(64));
    let newer = packs.join("b".repeat(64));
    for (dir, seq) in [(&newer, 10), (&older, 3)] {
        fs::create_dir_all(dir).unwrap();
        fs::write(
            dir.join("wake-closed.json"),
            json!({"last_seq": seq}).to_string(),
        )
        .unwrap();
    }
    let past = std::time::SystemTime::now() - Duration::from_secs(3600);
    fs::File::options()
        .write(true)
        .open(older.join("wake-closed.json"))
        .unwrap()
        .set_modified(past - Duration::from_secs(3600))
        .unwrap();
    fs::File::options()
        .write(true)
        .open(newer.join("wake-closed.json"))
        .unwrap()
        .set_modified(past)
        .unwrap();
    // The older copy's cursor, 3, would ask the double for a watch it does not
    // answer.
    closed_watch(&mut t, 10, &[]);
    success(&run_closed(&t));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    // A second run reads the pack's own, not an earlier copy.
    fs::remove_file(newer.join("wake-closed.json")).unwrap();
    closed_watch(&mut t, 10, &[]);
    success(&run_closed(&t));
}

#[test]
fn no_city_is_refused_with_2() {
    let t = WakeTest::new();
    let output = t
        .command()
        .env_remove("GC_CITY")
        .arg("closed")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("GC_CITY"));
    assert!(t.calls().is_empty());
}

#[test]
fn unreadable_or_invalid_state_seeds_again() {
    for unreadable in [true, false] {
        let mut t = WakeTest::new();
        let path = t.state.join("wake-closed.json");
        if unreadable {
            std::os::unix::fs::symlink(t.state.join("missing"), &path).unwrap();
        } else {
            fs::write(&path, "invalid JSON").unwrap();
        }
        t.answer(&["events", "--seq"], json!({"stdout": "42\n"}));
        success(&run_closed(&t));
        assert_eq!(closed_state(&t)["last_seq"], 42);
        assert_eq!(t.calls().len(), 1);
    }
}

#[test]
fn a_failed_head_query_creates_no_cursor() {
    let mut t = WakeTest::new();
    t.answer(
        &["events", "--seq"],
        json!({"code": 3, "stderr": "events unavailable\n"}),
    );
    let output = run_closed(&t);
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("events unavailable"));
    assert!(!t.state.join("wake-closed.json").exists());
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn a_failed_read_keeps_the_cursor_and_says_gc_s_reason_first() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    // gc's configuration warnings come before its error, and a journal that
    // keeps a line's start keeps only them.
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"code": 1, "stderr": "named_session \"mayor\": a warning\ngc events: stream unavailable\n"}),
    );
    let output = run_closed(&t);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "wake: cannot read the events after 10: gc exited 1: gc events: stream unavailable\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(t.calls().len(), 2);
}

#[test]
fn a_read_that_gets_nothing_in_its_bound_fails_with_gc_s_reason() {
    // gc's stream retries a connection it cannot make, without end.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"stderr": "gc events: connect failed, retrying: refused\n", "sleep_after_secs": 60}),
    );
    let started = Instant::now();
    let output = run_closed(&t);
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        "wake: cannot read the events after 10: no event arrived within 20s: gc events: connect failed, retrying: refused\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 10);
}

#[test]
fn a_stalled_command_is_bounded_and_creates_no_cursor() {
    let mut t = WakeTest::new();
    t.answer(
        &["events", "--seq"],
        json!({"stdout": "42\n", "sleep_after_secs": 35}),
    );
    let started = Instant::now();
    let output = run_closed(&t);
    assert_eq!(output.status.code(), Some(1));
    assert!(started.elapsed() < Duration::from_secs(35));
    assert!(String::from_utf8_lossy(&output.stderr).contains("timed out after 30s"));
    assert!(!t.state.join("wake-closed.json").exists());
}

#[test]
fn an_explicit_city_overrides_the_environment() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "1\n"}));
    let output = t
        .command()
        .env("GC_CITY", "/wrong-city")
        .args(["closed", "--city", t.city.to_str().unwrap()])
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_seq"], 1);
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn an_event_the_stream_leaves_out_is_passed() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let pass = |seq| closed_event(seq, bead("wm-a", json!({"gc.outcome":"pass"})), true);
    closed_watch(&mut t, 10, &[pass(11), pass(14)]);
    let output = run_closed(&t);
    success(&output);
    assert_eq!(stdout(&output), "quiet: nothing stopped\n");
    assert_eq!(closed_state(&t)["last_seq"], 14);
}

#[test]
fn a_stream_that_breaks_after_some_events_keeps_them_and_says_why() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    let pass = closed_event(11, bead("wm-a", json!({"gc.outcome":"pass"})), true);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({
            "stdout": format!("{pass}\n"),
            "stderr": "named_session \"mayor\": a warning\ngc events: connect failed, retrying: refused\n",
            "sleep_after_secs": 60,
        }),
    );
    let output = run_closed(&t);
    success(&output);
    assert_eq!(
        stdout(&output),
        "cut short: gc events: connect failed, retrying: refused\nbehind: read through 11, the head is 15\nquiet: nothing stopped\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 11);
}

#[test]
fn a_held_lock_makes_a_second_run_busy() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let failed = closed_event(
        11,
        bead(
            "wm-t2",
            json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
        ),
        true,
    );
    // Each call stays within its bound, while together they hold the lock
    // for longer than the second run's 30-second wait.
    head(&mut t, 11);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"stdout": format!("{failed}\n"), "sleep_secs": 17}),
    );
    t.answer(
        &["rig", "list", "--json"],
        json!({"stdout": "{}", "sleep_secs": 17}),
    );
    let mut first = t
        .command()
        .arg("closed")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while t.h.calls().is_empty() {
        assert!(
            first.try_wait().unwrap().is_none(),
            "first run exited before its read"
        );
        assert!(
            Instant::now() < deadline,
            "first run did not reach its read"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    let started = Instant::now();
    let second = run_closed(&t);
    success(&second);
    assert!(started.elapsed() >= Duration::from_secs(30));
    assert!(String::from_utf8_lossy(&second.stdout).starts_with("busy:"));
    assert_eq!(
        closed_state(&t)["last_seq"],
        10,
        "busy run writes no cursor"
    );
    // The double logs a call before it sleeps, so the holder's head, read and
    // rig list are the three calls; a busy run that called anything would make four.
    assert_eq!(
        t.calls().len(),
        3,
        "busy run calls no command: {:?}",
        t.calls()
    );
    // The holder's rig list answers `{}`, so its own run ends in an error; its
    // outcome is not what this test reads, only that it held the lock.
    first.wait_with_output().unwrap();
}

// Closed-event tests use the same strict double; all store answers name a rig.
fn closed_cursor(t: &WakeTest, seq: u64) {
    fs::write(
        t.state.join("wake-closed.json"),
        json!({"last_seq":seq}).to_string(),
    )
    .unwrap();
}

fn run_closed(t: &WakeTest) -> Output {
    t.command().arg("closed").output().unwrap()
}

/// A city whose cursor is at 10 and in which nothing has closed since.
fn waiting() -> WakeTest {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    closed_watch(&mut t, 10, &[]);
    t
}

fn closed_state(t: &WakeTest) -> Value {
    serde_json::from_slice(&fs::read(t.state.join("wake-closed.json")).unwrap()).unwrap()
}

/// A run's read: the head, the last of `events` or the cursor itself, and
/// the events after the cursor, which the read takes when the head is past it.
fn closed_watch(t: &mut WakeTest, after: u64, events: &[Value]) {
    let last = events
        .iter()
        .filter_map(|event| event["seq"].as_u64())
        .max();
    let seq = last.unwrap_or(after).max(after);
    head(t, seq);
    if seq > after {
        stream(t, after, events);
    }
}

/// The stream of the events after `after`, which ends after the last.
fn stream(t: &mut WakeTest, after: u64, events: &[Value]) {
    t.answer(
        &["events", "--follow", "--after", &after.to_string()],
        json!({"stdout": events.iter().map(|event| format!("{event}\n")).collect::<String>()}),
    );
}

fn bead(id: &str, metadata: Value) -> Value {
    json!({"id": id, "status": "closed", "metadata": metadata})
}

fn closed_event(seq: u64, bead: Value, nested: bool) -> Value {
    json!({"seq":seq, "type":"bead.closed", "payload": if nested {json!({"bead":bead})} else {bead}})
}

/// `gc bd show` answered for `id`, from the city's store, which gc reaches
/// with no selector, or the rig's.
fn show(t: &mut WakeTest, id: &str, value: Value) {
    let mut args = vec!["bd"];
    if !id.starts_with("wf-") {
        args.extend(["--rig", "weforge-method"]);
    }
    args.extend(["show", id, "--json"]);
    answer_json(t, &args, json!([value]));
}

fn closed_mail_args(
    t: &WakeTest,
    root: &str,
    case: &str,
    seq: u64,
    slug: Option<&str>,
) -> Vec<String> {
    use std::io::Write;
    let mut hash = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    write!(hash.stdin.take().unwrap(), "{root}:{case}:{seq}").unwrap();
    let hash = hash.wait_with_output().unwrap();
    assert!(hash.status.success());
    let hash = String::from_utf8(hash.stdout).unwrap();
    let rig = if root.starts_with("wf-") {
        "the city"
    } else {
        "weforge-method"
    };
    let lookup = if root.starts_with("wf-") {
        "bd".to_owned()
    } else {
        format!("bd --rig {rig}")
    };
    let mut body = format!(
        "A build {case} in {rig}.\nRead gc --city {} {lookup} list",
        t.city.display()
    );
    if let Some(slug) = slug {
        body.push_str(&format!(" --label {slug}"));
    }
    body.push('.');
    vec![
        "mail".into(),
        "send".into(),
        "mayor".into(),
        "--notify".into(),
        "--from".into(),
        "controller".into(),
        "--dedup".into(),
        format!("weforge.wake.closed.{}", &hash[..12]),
        "-s".into(),
        format!("{}: a build {case} in {rig}", slug.unwrap_or("wake")),
        "-m".into(),
        body,
        "--json".into(),
    ]
}

fn closed_mail(
    t: &mut WakeTest,
    root: &str,
    case: &str,
    seq: u64,
    slug: Option<&str>,
    answer: Value,
) {
    let args = closed_mail_args(t, root, case, seq, slug);
    t.answer(&args.iter().map(String::as_str).collect::<Vec<_>>(), answer);
}

fn mail_ok() -> Value {
    json!({"id":"notice-one"})
}

fn inbox(t: &mut WakeTest, unread: bool) {
    answer_json(
        t,
        &["mail", "inbox", "mayor", "--json"],
        json!({"schema_version":"1","recipient":"mayor","messages":if unread {json!([{"id":"notice-one","read":false}])} else {json!([])}}),
    );
}

fn sent(t: &WakeTest) -> Vec<Vec<String>> {
    t.calls()
        .into_iter()
        .filter(|a| a.starts_with(&["mail".into(), "send".into()]))
        .collect()
}

#[test]
fn a_skipped_or_canceled_build_root_mails_closed_once() {
    // A late claim closes the build's root and every remaining step skipped:
    // the condition check is due and the run mails once, for the root alone.
    for outcome in ["skipped", "canceled"] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        let events = vec![
            closed_event(
                11,
                bead(
                    "wm-t2",
                    json!({"gc.root_bead_id": "wm-t1", "gc.outcome": outcome}),
                ),
                true,
            ),
            closed_event(
                12,
                bead(
                    "wm-t3",
                    json!({
                        "gc.kind": "workflow",
                        "gc.drain_control_id": "wm-t4",
                        "gc.outcome": outcome,
                    }),
                ),
                true,
            ),
            closed_event(
                13,
                bead(
                    "wm-t1",
                    json!({
                        "gc.kind": "workflow",
                        "gc.outcome": outcome,
                        "weforge.publish.slug": "owner-merge",
                    }),
                ),
                true,
            ),
            closed_event(
                14,
                bead(
                    "wm-t5",
                    json!({"gc.root_bead_id": "wm-t1", "gc.outcome": outcome}),
                ),
                true,
            ),
        ];
        head(&mut t, 14);
        due_watch(&mut t, 10, &events);
        let check = due(&t, "closed");
        assert_eq!(check.status.code(), Some(0), "{outcome}: {check:?}");
        assert_eq!(closed_state(&t)["last_seq"], 12);

        t.answers.clear();
        closed_watch(&mut t, 12, &events[2..]);
        rigs(&mut t);
        closed_mail(
            &mut t,
            "wm-t1",
            "closed",
            13,
            Some("owner-merge"),
            mail_ok(),
        );
        let output = run_closed(&t);
        success(&output);
        assert_eq!(stdout(&output), "mailed: build-closed weforge-method\n");
        assert_eq!(sent(&t).len(), 1);
        assert_eq!(closed_state(&t)["last_seq"], 14);
    }

    // A skipped root after an unread step failure folds into that failure mail.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    failure_under(&mut t, 10, 11, root_at("open", None));
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&run_closed(&t));

    t.answers.clear();
    let mut skipped_root = root_at("closed", Some("2026-11-12T19:42:43Z"));
    skipped_root["metadata"]["gc.outcome"] = json!("skipped");
    closed_watch(&mut t, 11, &[closed_event(12, skipped_root, true)]);
    rigs(&mut t);
    inbox(&mut t, true);
    let output = run_closed(&t);
    success(&output);
    assert_eq!(stdout(&output), "folded: build-closed weforge-method\n");
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_seq"], 12);
}

#[test]
fn non_root_closes_and_attempts_are_not_incidents() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let events = vec![
        closed_event(
            11,
            bead(
                "wm-t1",
                json!({"gc.root_bead_id":"wm-t0","gc.outcome":"skipped"}),
            ),
            true,
        ),
        closed_event(
            12,
            bead(
                "wm-t2",
                json!({"gc.kind":"workflow","gc.outcome":"canceled","weforge.publish.caller_root":"wm-t0"}),
            ),
            false,
        ),
        closed_event(
            13,
            bead(
                "wm-t3",
                json!({"gc.kind":"workflow","gc.outcome":"fail","gc.attempt":"1"}),
            ),
            true,
        ),
        closed_event(
            14,
            bead(
                "wm-t4",
                json!({"gc.kind":"workflow","gc.outcome":"pass","gc.drain_control_id":"wm-t5"}),
            ),
            true,
        ),
        closed_event(
            15,
            bead(
                "wm-t6",
                json!({"gc.kind":"workflow","gc.outcome":"skipped","weforge.publish.caller_root":"wm-t0"}),
            ),
            true,
        ),
        closed_event(16, bead("wm-t8", json!({"gc.outcome":"fail"})), true),
    ];
    closed_watch(&mut t, 10, &events);
    success(&t.command().arg("closed").output().unwrap());
    assert!(sent(&t).is_empty());
    assert_eq!(closed_state(&t)["last_seq"], 16);
    // The head and the read: no event led to a store read.
    assert_eq!(t.calls().len(), 2);
}

fn helper_merge(t: &mut WakeTest, after: u64, seq: u64, build: Value) {
    let commit = "a".repeat(40);
    closed_watch(
        t,
        after,
        &[closed_event(
            seq,
            bead(
                "wm-t6",
                json!({"gc.kind":"workflow","gc.outcome":"pass",
                    "weforge.publish.caller_root":"wm-t1",
                    "weforge.publish.resumed_at":"2026-11-14T03:16:00Z",
                    "weforge.forge.merge.merged_commit": commit}),
            ),
            true,
        )],
    );
    rigs(t);
    show(t, "wm-t1", build);
}

#[test]
fn a_resumed_publish_that_merges_after_its_build_failed_mails_the_merge() {
    // The publish parked, which closed the build's root failed; the Mayor
    // resumed it, and the helper's root closed in success with the merge.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let mut build = root_at("closed", Some("2026-11-14T03:15:36Z"));
    build["metadata"]["gc.outcome"] = json!("fail");
    helper_merge(&mut t, 10, 11, build);
    closed_mail(
        &mut t,
        "wm-t1",
        "merged",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "mailed: build-merged weforge-method\n"
    );
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_seq"], 11);
}

#[test]
fn a_helper_s_merge_under_a_build_still_open_or_merged_is_left_to_the_build() {
    // The build's root reports its own end when it closes.
    for build in [root_at("open", None), {
        let mut merged = root_at("closed", Some("2026-11-14T03:30:00Z"));
        merged["metadata"]["gc.outcome"] = json!("pass");
        merged
    }] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        helper_merge(&mut t, 10, 11, build);
        let output = t.command().arg("closed").output().unwrap();
        success(&output);
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "quiet: nothing stopped\n"
        );
        assert!(sent(&t).is_empty());
        assert_eq!(closed_state(&t)["last_seq"], 11);
    }
}

fn failed_build() -> WakeTest {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let root = bead(
        "wm-t1",
        json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
    );
    let events = vec![11, 12]
        .into_iter()
        .map(|seq| {
            closed_event(
                seq,
                bead(
                    "wm-t2",
                    json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
                ),
                seq == 11,
            )
        })
        .collect::<Vec<_>>();
    closed_watch(&mut t, 10, &events);
    // Rig listing may be cached for the run or read again at each hop.
    for _ in 0..8 {
        rigs(&mut t);
    }
    show(&mut t, "wm-t1", root.clone());
    show(&mut t, "wm-t1", root);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    t
}

/// A backlog of events after seq 10, of many kinds, longer than one of gc's
/// pages of five hundred, ending in a failed build's close at 1210.
fn backlog() -> Vec<Value> {
    let mut events = (11..1210)
        .map(|seq| match seq % 7 {
            0 => closed_event(
                seq,
                bead(&format!("wm-q{seq}"), json!({"gc.outcome":"pass"})),
                true,
            ),
            _ => json!({"seq": seq, "type": "order.completed", "payload": {}}),
        })
        .collect::<Vec<_>>();
    events.push(closed_event(
        1210,
        bead(
            "wm-t2",
            json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
        ),
        true,
    ));
    events
}

/// A stream that gives the backlog after any cursor at forty events a second,
/// so that the whole of it takes thirty seconds, longer than one read may.
fn slow_stream(t: &mut WakeTest) {
    t.answer(
        &["events", "--follow", "--after", "*"],
        json!({"events": backlog(), "line_ms": 25, "sleep_after_secs": 60}),
    );
}

/// The cursor a read cut short by its bound left, after more than a page and
/// short of the head.
fn cut_short(t: &WakeTest) -> u64 {
    let through = closed_state(t)["last_seq"].as_u64().unwrap();
    assert!((510..1210).contains(&through), "read through {through}");
    through
}

#[test]
fn a_run_far_behind_the_head_catches_up_over_its_runs() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    for _ in 0..2 {
        head(&mut t, 1210);
        slow_stream(&mut t);
    }
    for _ in 0..8 {
        rigs(&mut t);
    }
    let root = bead(
        "wm-t1",
        json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
    );
    show(&mut t, "wm-t1", root.clone());
    show(&mut t, "wm-t1", root);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        1210,
        Some("loop-in-city"),
        mail_ok(),
    );
    // The first run reads what its bound allows, moves its cursor over it,
    // and says how far behind it is.
    let output = run_closed(&t);
    success(&output);
    let through = cut_short(&t);
    assert_eq!(
        stdout(&output),
        format!("behind: read through {through}, the head is 1210\nquiet: nothing stopped\n")
    );
    assert!(sent(&t).is_empty());
    // The next goes on from there, reaches the head and mails the failure.
    let output = run_closed(&t);
    success(&output);
    assert!(
        t.calls().contains(
            &["events", "--follow", "--after", &through.to_string()]
                .map(String::from)
                .to_vec()
        ),
        "{:?}",
        t.calls()
    );
    assert!(
        stdout(&output).contains("mailed: build-failed weforge-method"),
        "{}",
        stdout(&output)
    );
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["last_seq"], 1210);
}

#[test]
fn a_check_far_behind_the_head_catches_up_over_its_checks() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    for _ in 0..2 {
        head(&mut t, 1210);
        slow_stream(&mut t);
    }
    // The first check is not due: it read only closes that end no build.
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let through = cut_short(&t);
    // The second reads on to the failure and is due, its cursor before it.
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert!(
        t.calls().contains(
            &["events", "--follow", "--after", &through.to_string()]
                .map(String::from)
                .to_vec()
        )
    );
    assert_eq!(closed_state(&t)["last_seq"], 1209);
}

/// A pin move keeps the cursor and what was told: a state the watch before this
/// one wrote is read, so that no build that ended meanwhile is passed over, and
/// a mail it sent and never nudged is nudged.
#[test]
fn a_state_the_earlier_watch_wrote_is_read() {
    let closed = "2026-09-05T11:59:00Z";
    for nudged in [true, false] {
        let mut t = WakeTest::new();
        let mut state = json!({"last_seq": 10, "last_at": "2026-09-05T12:00:00Z",
            "last_mail": {"wm-t1": "notice-one"}, "failed": {"wm-t1": closed}, "known": {}});
        if nudged {
            state["nudged_mail"] = json!({"wm-t1": "notice-one"});
        }
        fs::write(t.state.join("wake-closed.json"), state.to_string()).unwrap();
        // The order's check reads and saves the state before the run does.
        for _ in 0..2 {
            failure_under(&mut t, 10, 11, root_at("closed", Some(closed)));
        }
        closed_mail(
            &mut t,
            "wm-t1",
            "failed",
            11,
            Some("loop-in-city"),
            json!({"already_done": true, "id": "notice-one"}),
        );
        inbox(&mut t, true);
        t.answer(&NUDGE, json!({}));
        due(&t, "closed");
        success(&run_closed(&t));
        // Sent again under the same key, which makes no second mail, and nudged,
        // where no nudge followed it.
        assert_eq!(sent(&t).len(), usize::from(!nudged));
        assert_eq!(t.nudges().len(), usize::from(!nudged));
        let state = closed_state(&t);
        assert_eq!(state["last_seq"], 11);
        assert_eq!(state["failed"]["wm-t1"], closed);
        assert_eq!(state["mail"]["wm-t1"], "notice-one");
    }
}

fn failure_under(t: &mut WakeTest, after: u64, seq: u64, root: Value) {
    closed_watch(
        t,
        after,
        &[closed_event(
            seq,
            bead(
                "wm-t2",
                json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
            ),
            true,
        )],
    );
    rigs(t);
    show(t, "wm-t1", root);
}

fn root_at(status: &str, closed_at: Option<&str>) -> Value {
    let mut root = json!({"id":"wm-t1", "status":status,
        "metadata":{"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}});
    if let Some(at) = closed_at {
        root["closed_at"] = json!(at);
    }
    root
}

#[test]
fn a_build_mails_once_per_close_of_its_root() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    // A step fails while its root is still open: the build's failure is mailed.
    failure_under(&mut t, 10, 11, root_at("open", None));
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    // The root's own failed close follows while that mail is unread: it folds.
    t.answers.clear();
    failure_under(
        &mut t,
        11,
        12,
        root_at("closed", Some("2026-11-12T19:42:43Z")),
    );
    inbox(&mut t, true);
    success(&t.command().arg("closed").output().unwrap());
    // The Mayor reads it; every later close beneath that closed root is the
    // same failure.
    t.answers.clear();
    failure_under(
        &mut t,
        12,
        13,
        root_at("closed", Some("2026-11-12T19:42:43Z")),
    );
    inbox(&mut t, false);
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 1);
    // A root closed again, after a resume, is a new failure.
    t.answers.clear();
    failure_under(
        &mut t,
        13,
        14,
        root_at("closed", Some("2026-11-12T20:30:00Z")),
    );
    inbox(&mut t, false);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        14,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 2);
    assert_eq!(closed_state(&t)["failed"]["wm-t1"], "2026-11-12T20:30:00Z");
}

#[test]
fn a_failure_mailed_while_its_root_was_open_and_read_does_not_hide_the_root_s_close() {
    // The Mayor read the mail and resumed the build; when the root later
    // closes failed, the build has ended, and that is mailed.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    failure_under(&mut t, 10, 11, root_at("open", None));
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    t.answers.clear();
    failure_under(
        &mut t,
        11,
        12,
        root_at("closed", Some("2026-11-12T21:00:00Z")),
    );
    inbox(&mut t, false);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        12,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 2);
}

#[test]
fn unread_failure_is_folded_and_the_closed_mail_carries_no_id() {
    let mut t = failed_build();
    inbox(&mut t, true);
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("folded: build-failed weforge-method")
    );
    let mails = sent(&t);
    assert_eq!(mails.len(), 1);
    for arg in &mails[0] {
        for id in ["wm-t1", "wm-t2"] {
            assert!(!arg.contains(id), "{arg}");
        }
    }
    assert_eq!(closed_state(&t)["last_seq"], 12);
    assert_eq!(t.nudges().len(), 1, "a nudged mail folds in silence");
}

fn one_failure(t: &mut WakeTest, after: u64, seq: u64) {
    closed_watch(
        t,
        after,
        &[closed_event(
            seq,
            bead(
                "wm-t2",
                json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
            ),
            true,
        )],
    );
    rigs(t);
    show(
        t,
        "wm-t1",
        bead(
            "wm-t1",
            json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
        ),
    );
}

#[test]
fn an_unread_mail_never_nudged_is_nudged_before_it_folds() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    one_failure(&mut t, 10, 11);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        json!({"notified": false}),
    );
    t.answer(&NUDGE, json!({"code": 1, "stderr": "store unavailable\n"}));
    assert_eq!(
        t.command().arg("closed").output().unwrap().status.code(),
        Some(1)
    );
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(closed_state(&t)["failed"], json!({}));
    assert!(t.nudges().is_empty());
    // The retry sends under the same key, which gc suppresses, and nudges the
    // mail it finds unread.
    t.answers.clear();
    one_failure(&mut t, 10, 11);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        json!({"already_done": true}),
    );
    inbox(&mut t, true);
    t.answer(&NUDGE, json!({}));
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(
        output.stdout,
        b"mailed: build-failed weforge-method\nnudged: build-failed weforge-method\n"
    );
    assert_eq!(closed_state(&t)["last_seq"], 11);
    assert_eq!(t.nudges(), vec![json!({"to":"mayor","by":"session"})]);
    // A later failure while it stays unread folds in silence.
    t.answers.clear();
    one_failure(&mut t, 11, 12);
    inbox(&mut t, true);
    let output = t.command().arg("closed").output().unwrap();
    success(&output);
    assert_eq!(output.stdout, b"folded: build-failed weforge-method\n");
    assert_eq!(closed_state(&t)["last_seq"], 12);
    assert_eq!(t.nudges().len(), 1);
    // The one mail, and its repeat that gc suppressed.
    assert_eq!(sent(&t).len(), 2);
}

fn replay(name: &str) -> (WakeTest, Output) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/wake")
        .join(name);
    let events = fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    let mut t = WakeTest::new();
    let after = events[0]["seq"].as_u64().unwrap() - 1;
    closed_cursor(&t, after);
    let closed = events
        .iter()
        .filter(|e| e["type"] == "bead.closed")
        .map(|e| closed_event(e["seq"].as_u64().unwrap(), e["payload"].clone(), true))
        .collect::<Vec<_>>();
    closed_watch(&mut t, after, &closed);
    let mut states = std::collections::HashMap::<String, Value>::new();
    for event in &events {
        let b = &event["payload"];
        states.insert(b["id"].as_str().unwrap().into(), b.clone());
        if event["type"] != "bead.closed" {
            continue;
        }
        let m = &b["metadata"];
        let merge = m["gc.outcome"] == "pass"
            && m["gc.kind"] == "workflow"
            && [
                "gc.root_bead_id",
                "gc.drain_control_id",
                "weforge.publish.caller_root",
            ]
            .iter()
            .all(|k| m.get(k).is_none());
        let failure = m["gc.outcome"] == "fail"
            && m.get("gc.attempt").is_none()
            && (m["gc.kind"] == "workflow" || m.get("gc.root_bead_id").is_some());
        // A publish helper's merge is its build's when the build failed first.
        let helper = m["gc.outcome"] == "pass"
            && m["gc.kind"] == "workflow"
            && ["gc.root_bead_id", "gc.drain_control_id"]
                .iter()
                .all(|k| m.get(k).is_none())
            && m.get("weforge.publish.caller_root").is_some();
        if !merge && !failure && !helper {
            continue;
        }
        rigs(&mut t);
        let mut root = b.clone();
        if helper {
            let caller = m["weforge.publish.caller_root"].as_str().unwrap();
            root = states
                .get(caller)
                .expect("replay build is known at the helper's close")
                .clone();
            show(&mut t, caller, root.clone());
            if root["status"] != "closed" || root["metadata"]["gc.outcome"] != "fail" {
                continue;
            }
        }
        let merge = merge || helper;
        if failure {
            let mut id = m["gc.root_bead_id"]
                .as_str()
                .unwrap_or(b["id"].as_str().unwrap())
                .to_string();
            loop {
                root = states
                    .get(&id)
                    .expect("replay root is known at the event")
                    .clone();
                show(&mut t, &id, root.clone());
                if let Some(drain) = root["metadata"]["gc.drain_control_id"].as_str() {
                    let control = states
                        .get(drain)
                        .expect("replay drain is known at the event");
                    show(&mut t, drain, control.clone());
                    id = control["metadata"]["gc.root_bead_id"]
                        .as_str()
                        .unwrap()
                        .into();
                } else if let Some(caller) =
                    root["metadata"]["weforge.publish.caller_root"].as_str()
                {
                    id = caller.into();
                } else {
                    break;
                }
            }
        }
        let slug = root["metadata"]["weforge.publish.slug"].as_str();
        if slug.is_none()
            && let Some(convoy) = root["metadata"]["gc.input_convoy_id"].as_str()
        {
            answer_json(
                &mut t,
                &[
                    "bd",
                    "--rig",
                    "weforge-method",
                    "dep",
                    "list",
                    convoy,
                    "--type",
                    "tracks",
                    "--json",
                ],
                json!([]),
            );
        }
        inbox(&mut t, true);
        closed_mail(
            &mut t,
            root["id"].as_str().unwrap(),
            if merge { "merged" } else { "failed" },
            event["seq"].as_u64().unwrap(),
            slug,
            mail_ok(),
        );
    }
    let output = t.command().arg("closed").output().unwrap();
    (t, output)
}

#[test]
fn the_night_mails_once_for_each_failure() {
    for name in ["part3-run1.jsonl", "part3-run2.jsonl", "part3-run3.jsonl"] {
        let (t, output) = replay(name);
        success(&output);
        let mails = sent(&t);
        assert_eq!(mails.len(), 1, "{name}");
        assert!(
            mails[0]
                .iter()
                .any(|a| a.contains(": a build failed in weforge-method")),
            "{name}"
        );
        if name == "part3-run1.jsonl" {
            assert!(
                String::from_utf8_lossy(&output.stdout)
                    .contains("folded: build-failed weforge-method")
            );
        }
    }
}

#[test]
fn each_clean_build_mails_once_for_its_merge() {
    for name in ["part3-run4.jsonl", "part4.jsonl", "drill.jsonl"] {
        let (t, output) = replay(name);
        success(&output);
        let mails = sent(&t);
        assert_eq!(mails.len(), 1, "{name}");
        assert!(
            mails[0]
                .iter()
                .any(|a| a == "parking-recovery: a build merged in weforge-method"),
            "{name}"
        );
    }
}

#[test]
fn an_item_root_and_the_helper_fold_into_their_build() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    closed_watch(
        &mut t,
        10,
        &[
            closed_event(
                11,
                bead(
                    "wm-t2",
                    json!({"gc.kind":"workflow","gc.outcome":"fail","gc.drain_control_id":"wf-t3"}),
                ),
                true,
            ),
            closed_event(
                12,
                bead(
                    "wm-t4",
                    json!({"gc.outcome":"fail","gc.root_bead_id":"wf-t5"}),
                ),
                true,
            ),
        ],
    );
    for _ in 0..8 {
        rigs(&mut t);
    }
    show(
        &mut t,
        "wm-t2",
        bead(
            "wm-t2",
            json!({"gc.kind":"workflow","gc.drain_control_id":"wf-t3"}),
        ),
    );
    show(
        &mut t,
        "wf-t3",
        bead("wf-t3", json!({"gc.root_bead_id":"wm-t1"})),
    );
    show(
        &mut t,
        "wf-t5",
        bead(
            "wf-t5",
            json!({"gc.kind":"workflow","weforge.publish.caller_root":"wm-t1"}),
        ),
    );
    for _ in 0..2 {
        show(
            &mut t,
            "wm-t1",
            bead(
                "wm-t1",
                json!({"gc.kind":"workflow","weforge.publish.slug":"loop-in-city"}),
            ),
        );
    }
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    inbox(&mut t, true);
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 1);
    assert_eq!(closed_state(&t)["mail"]["wm-t1"], "notice-one");
}

#[test]
fn the_slug_comes_from_the_root_or_the_convoys_first_task() {
    let commit = "a".repeat(40);
    for root_slug in [true, false] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        rigs(&mut t);
        let metadata = if root_slug {
            json!({"gc.kind":"workflow","gc.outcome":"pass","weforge.publish.slug":"loop-in-city","gc.input_convoy_id":"wf-t2","weforge.forge.merge.merged_commit":commit})
        } else {
            json!({"gc.kind":"workflow","gc.outcome":"pass","gc.input_convoy_id":"wf-t2","weforge.forge.merge.merged_commit":commit})
        };
        closed_watch(
            &mut t,
            10,
            &[closed_event(11, bead("wm-t1", metadata), true)],
        );
        if !root_slug {
            answer_json(
                &mut t,
                &["bd", "dep", "list", "wf-t2", "--type", "tracks", "--json"],
                json!([{"id":"wm-t3","dependency_type":"tracks"},{"id":"wm-t4","dependency_type":"tracks"}]),
            );
            let mut task = bead("wm-t3", json!({}));
            task["labels"] = json!(["member:weforge-method", "loop-in-city"]);
            show(&mut t, "wm-t3", task);
        }
        closed_mail(
            &mut t,
            "wm-t1",
            "merged",
            11,
            Some("loop-in-city"),
            mail_ok(),
        );
        success(&t.command().arg("closed").output().unwrap());
        assert_eq!(sent(&t).len(), 1);
        if root_slug {
            assert!(!t.calls().iter().any(|a| a.iter().any(|v| v == "dep")));
        }
    }
}

#[test]
fn a_merge_always_mails_and_city_scope_has_a_readable_name() {
    let commit = "a".repeat(40);
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    rigs(&mut t);
    closed_watch(
        &mut t,
        10,
        &[closed_event(
            11,
            bead(
                "wf-t1",
                json!({"gc.kind":"workflow","gc.outcome":"pass","weforge.forge.merge.merged_commit":commit}),
            ),
            false,
        )],
    );
    closed_mail(&mut t, "wf-t1", "merged", 11, None, mail_ok());
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(sent(&t).len(), 1);
    assert!(!t.calls().iter().any(|a| a.iter().any(|v| v == "inbox")));
}

#[test]
fn a_passing_workflow_without_merge_evidence_mails_closed_not_merged() {
    for extra in [
        json!({}),
        json!({"weforge.forge.merge.merged_commit": ""}),
        json!({"weforge.forge.merge.merged_commit": "not-a-commit"}),
        json!({"weforge.close.merged_commit": "123456"}),
    ] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        rigs(&mut t);
        let mut metadata = json!({
            "gc.kind": "workflow",
            "gc.outcome": "pass",
            "gc.input_convoy_id": "wf-t2",
        });
        for (key, value) in extra.as_object().unwrap() {
            metadata[key] = value.clone();
        }
        closed_watch(
            &mut t,
            10,
            &[closed_event(11, bead("wm-t1", metadata), true)],
        );
        answer_json(
            &mut t,
            &["bd", "dep", "list", "wf-t2", "--type", "tracks", "--json"],
            json!([{"id": "wm-t3", "dependency_type": "tracks"}]),
        );
        let mut task = bead("wm-t3", json!({}));
        task["labels"] = json!(["member:weforge-method", "smoke-check"]);
        show(&mut t, "wm-t3", task);
        closed_mail(
            &mut t,
            "wm-t1",
            "closed",
            11,
            Some("smoke-check"),
            mail_ok(),
        );
        let output = run_closed(&t);
        success(&output);
        assert_eq!(stdout(&output), "mailed: build-closed weforge-method\n");
        assert_eq!(sent(&t).len(), 1);
    }
}

#[test]
fn a_passing_workflow_with_merge_evidence_mails_merged() {
    let commit = "a".repeat(40);
    // Evidence on the root itself, under either recorded merge key.
    for key in [
        "weforge.forge.merge.merged_commit",
        "weforge.close.merged_commit",
    ] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        rigs(&mut t);
        closed_watch(
            &mut t,
            10,
            &[closed_event(
                11,
                bead(
                    "wm-t1",
                    json!({
                        "gc.kind": "workflow",
                        "gc.outcome": "pass",
                        "weforge.publish.slug": "loop-in-city",
                        key: commit,
                    }),
                ),
                true,
            )],
        );
        closed_mail(
            &mut t,
            "wm-t1",
            "merged",
            11,
            Some("loop-in-city"),
            mail_ok(),
        );
        let output = run_closed(&t);
        success(&output);
        assert_eq!(stdout(&output), "mailed: build-merged weforge-method\n");
        assert_eq!(sent(&t).len(), 1);
    }

    // Evidence recorded on the publish helper named by the build root.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    rigs(&mut t);
    closed_watch(
        &mut t,
        10,
        &[closed_event(
            11,
            bead(
                "wm-t1",
                json!({
                    "gc.kind": "workflow",
                    "gc.outcome": "pass",
                    "weforge.publish.slug": "loop-in-city",
                    "weforge.publish.helper_root": "wm-t6",
                }),
            ),
            true,
        )],
    );
    show(
        &mut t,
        "wm-t6",
        bead(
            "wm-t6",
            json!({
                "gc.kind": "workflow",
                "gc.outcome": "pass",
                "weforge.forge.merge.merged_commit": commit,
            }),
        ),
    );
    closed_mail(
        &mut t,
        "wm-t1",
        "merged",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    let output = run_closed(&t);
    success(&output);
    assert_eq!(stdout(&output), "mailed: build-merged weforge-method\n");
    assert_eq!(sent(&t).len(), 1);

    // A resumed publish helper that closes passing without merge evidence is
    // reported closed, never merged.
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let mut build = root_at("closed", Some("2026-11-14T03:15:36Z"));
    build["metadata"]["gc.outcome"] = json!("fail");
    closed_watch(
        &mut t,
        10,
        &[closed_event(
            11,
            bead(
                "wm-t6",
                json!({
                    "gc.kind": "workflow",
                    "gc.outcome": "pass",
                    "weforge.publish.caller_root": "wm-t1",
                }),
            ),
            true,
        )],
    );
    rigs(&mut t);
    show(&mut t, "wm-t1", build);
    closed_mail(
        &mut t,
        "wm-t1",
        "closed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    let output = run_closed(&t);
    success(&output);
    assert_eq!(stdout(&output), "mailed: build-closed weforge-method\n");
    assert_eq!(sent(&t).len(), 1);
}

#[test]
fn the_closed_mail_carries_no_id() {
    for name in [
        "part3-run1.jsonl",
        "part3-run2.jsonl",
        "part3-run3.jsonl",
        "part3-run4.jsonl",
        "part4.jsonl",
        "drill.jsonl",
    ] {
        let (t, output) = replay(name);
        success(&output);
        let text = fs::read_to_string(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("tests/fixtures/wake")
                .join(name),
        )
        .unwrap();
        let events = text
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .collect::<Vec<_>>();
        let mut ids = std::collections::HashSet::new();
        for e in &events {
            ids.insert(e["payload"]["id"].as_str().unwrap());
            for key in [
                "gc.root_bead_id",
                "gc.drain_control_id",
                "gc.input_convoy_id",
                "weforge.publish.caller_root",
            ] {
                if let Some(id) = e["payload"]["metadata"][key]
                    .as_str()
                    .filter(|s| !s.is_empty())
                {
                    ids.insert(id);
                }
            }
        }
        for args in sent(&t) {
            for arg in args {
                for id in &ids {
                    assert!(!arg.contains(id), "{name}: mail contains {id}");
                }
            }
        }
    }
}

#[test]
fn a_send_cut_off_before_its_nudge_is_nudged_when_retried() {
    for read in [false, true] {
        let mut t = WakeTest::new();
        closed_cursor(&t, 10);
        one_failure(&mut t, 10, 11);
        // gc writes the mail, then the call ends before its nudge.
        closed_mail(
            &mut t,
            "wm-t1",
            "failed",
            11,
            Some("loop-in-city"),
            json!({"code": 1, "stderr": "timed out\n"}),
        );
        assert_eq!(
            t.command().arg("closed").output().unwrap().status.code(),
            Some(1)
        );
        assert!(t.nudges().is_empty());
        assert_eq!(closed_state(&t)["last_seq"], 10);
        t.answers.clear();
        one_failure(&mut t, 10, 11);
        // The retry is the same mail: gc suppresses it and nudges nothing.
        closed_mail(
            &mut t,
            "wm-t1",
            "failed",
            11,
            Some("loop-in-city"),
            json!({"already_done": true, "id": "notice-one"}),
        );
        inbox(&mut t, !read);
        t.answer(&NUDGE, json!({}));
        let output = t.command().arg("closed").output().unwrap();
        success(&output);
        assert_eq!(closed_state(&t)["last_seq"], 11);
        if read {
            assert!(t.nudges().is_empty(), "a read mail needs no turn");
        } else {
            assert_eq!(t.nudges(), vec![json!({"to":"mayor","by":"session"})]);
            assert_eq!(
                output.stdout,
                b"mailed: build-failed weforge-method\nnudged: build-failed weforge-method\n"
            );
        }
    }
}

#[test]
fn a_failed_closed_send_keeps_progress_and_retries_the_same_incident() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    one_failure(&mut t, 10, 11);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        json!({"code":1,"stderr":"mail service unavailable"}),
    );
    let output = t.command().arg("closed").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert_eq!(closed_state(&t)["failed"], json!({}));
    t.answers.clear();
    one_failure(&mut t, 10, 11);
    closed_mail(
        &mut t,
        "wm-t1",
        "failed",
        11,
        Some("loop-in-city"),
        mail_ok(),
    );
    success(&t.command().arg("closed").output().unwrap());
    assert_eq!(closed_state(&t)["last_seq"], 11);
    let mails = sent(&t);
    assert_eq!(mails.len(), 2);
    assert_eq!(mails[0], mails[1], "retry uses the same dedup key");
}

#[test]
fn a_failed_ancestry_lookup_keeps_the_closed_event_for_retry() {
    let mut t = failed_build();
    let key = json!([
        "gc",
        [
            "--city",
            t.city.to_str().unwrap(),
            "bd",
            "--rig",
            "weforge-method",
            "show",
            "wm-t1",
            "--json"
        ]
    ])
    .to_string();
    t.answers
        .insert(key, json!([{"code":1,"stderr":"store unavailable"}]));
    let output = t.command().arg("closed").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 10);
    assert!(sent(&t).is_empty());
}

#[test]
fn the_closed_state_survives_a_bad_later_event_and_ignores_old_sequences() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 12);
    stream(
        &mut t,
        10,
        &[
            closed_event(
                10,
                bead("wm-t1", json!({"gc.kind":"workflow","gc.outcome":"pass"})),
                true,
            ),
            closed_event(11, bead("wm-t2", json!({"gc.outcome":"skipped"})), true),
            json!({"payload":{"bead":{"private":"not a valid event"}}}),
        ],
    );
    let output = t.command().arg("closed").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 11);
    assert!(sent(&t).is_empty());
    assert!(!String::from_utf8_lossy(&output.stderr).contains("private"));
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

// The orders' condition checks: whether a run has an event to report.
/// A check's read of the events after `after`, once it has read the head.
fn due_watch(t: &mut WakeTest, after: u64, events: &[Value]) {
    stream(t, after, events);
}

fn due(t: &WakeTest, case: &str) -> Output {
    t.command().args([case, "--due"]).output().unwrap()
}

#[test]
fn a_city_not_yet_ready_ends_skipped() {
    for case in ["closed", "sweep", "doctor"] {
        let t = WakeTest::new();
        t.supervisor.starting();
        let outcome = t.h.root.path().join("outcome.json");
        let output = t
            .command()
            .arg(case)
            .env("GC_ORDER_OUTCOME_FILE", &outcome)
            .output()
            .unwrap();
        success(&output);
        let declared: Value = serde_json::from_slice(&fs::read(&outcome).unwrap()).unwrap();
        assert_eq!(declared["outcome"], "skipped", "{case}: {declared}");
        assert!(
            declared["reason"]
                .as_str()
                .is_some_and(|why| !why.is_empty())
        );
        assert_eq!(declared["scopes"], json!([]));
        // Only the readiness question was asked: no gc call, no state.
        assert!(t.calls().is_empty(), "{case}");
        assert_eq!(t.supervisor.asked(), vec![Supervisor::health("city")]);
        assert!(!t.state.join(format!("wake-{case}.json")).exists());
    }
}

#[test]
fn the_check_is_not_due_while_the_city_starts() {
    let t = WakeTest::new();
    closed_cursor(&t, 10);
    t.supervisor.starting();
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(t.calls().is_empty());
    assert_eq!(closed_state(&t), json!({"last_seq": 10}));
}

#[test]
fn the_check_is_due_on_a_failed_read_once_the_city_answers() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    t.answer(
        &["events", "--seq"],
        json!({"code": 1, "stderr": "the city is not answering"}),
    );
    t.supervisor.starting();
    assert_eq!(due(&t, "closed").status.code(), Some(1));
    assert!(t.calls().is_empty());
    // The same read, failing once the city answers, is due, as it always was.
    t.supervisor.endpoint.answer_always(200);
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert_eq!(t.calls().len(), 1);
}

#[test]
fn no_answer_is_not_a_city_starting() {
    let mut t = WakeTest::new();
    t.supervisor.gone();
    // The check has no cursor, so it is due, as it is with the city ready.
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    // The run goes on: it seeds its cursor from the head.
    head(&mut t, 7);
    let outcome = t.h.root.path().join("outcome.json");
    let output = t
        .command()
        .arg("closed")
        .env("GC_ORDER_OUTCOME_FILE", &outcome)
        .output()
        .unwrap();
    success(&output);
    assert!(!outcome.exists());
    assert_eq!(closed_state(&t)["last_seq"], 7);
}

#[test]
fn a_check_with_no_cursor_is_due_so_that_the_run_seeds_it() {
    let t = WakeTest::new();
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert!(t.calls().is_empty());
}

#[test]
fn the_closed_check_moves_past_closes_that_end_no_build_and_stops_at_one_that_may() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    let quiet = [
        closed_event(11, bead("wm-a", json!({"gc.outcome":"pass"})), true),
        closed_event(
            12,
            bead(
                "wm-b",
                json!({"gc.root_bead_id":"wm-t0","gc.outcome":"skipped"}),
            ),
            false,
        ),
    ];
    head(&mut t, 12);
    due_watch(&mut t, 10, &quiet);
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(closed_state(&t)["last_seq"], 12);
    // The next check reads from there, and a failure is due; the cursor stays
    // before it, for the run to report.
    let failure = closed_event(
        14,
        bead(
            "wm-t2",
            json!({"gc.outcome":"fail","gc.root_bead_id":"wm-t1"}),
        ),
        true,
    );
    t.answers.clear();
    head(&mut t, 14);
    due_watch(
        &mut t,
        12,
        &[
            closed_event(13, bead("wm-c", json!({"gc.outcome":"pass"})), true),
            failure,
        ],
    );
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert_eq!(closed_state(&t)["last_seq"], 13);
    // A publish helper's merge may end a build too.
    t.answers.clear();
    closed_cursor(&t, 20);
    head(&mut t, 21);
    due_watch(
        &mut t,
        20,
        &[closed_event(
            21,
            bead(
                "wm-t6",
                json!({"gc.kind":"workflow","gc.outcome":"pass",
                    "weforge.publish.caller_root":"wm-t1"}),
            ),
            true,
        )],
    );
    assert_eq!(due(&t, "closed").status.code(), Some(0));
    assert!(sent(&t).is_empty());
}

#[test]
fn a_check_that_fails_is_due_so_that_the_run_shows_the_failure() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 10);
    head(&mut t, 15);
    t.answer(
        &["events", "--follow", "--after", "10"],
        json!({"code": 1, "stderr": "gc events: api unavailable\n"}),
    );
    let output = due(&t, "closed");
    assert_eq!(output.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&output.stderr).contains("wake:"));
    assert_eq!(closed_state(&t)["last_seq"], 10);
}

// Gas City's own rotation keeps sequence numbers, so a head below the cursor is
// a log replaced by hand.
#[test]
fn a_check_that_finds_the_head_below_its_cursor_goes_on_from_the_head() {
    let mut t = WakeTest::new();
    closed_cursor(&t, 365000);
    head(&mut t, 40);
    assert_eq!(due(&t, "closed").status.code(), Some(1));
    assert_eq!(closed_state(&t)["last_seq"], 40);
}

#[test]
fn a_seeded_cursor_records_its_time() {
    let mut t = WakeTest::new();
    t.answer(&["events", "--seq"], json!({"stdout": "250\n"}));
    let output = t
        .command()
        .env("WEFORGE_NOW", "2026-11-16T22:00:00Z")
        .arg("closed")
        .output()
        .unwrap();
    success(&output);
    assert_eq!(closed_state(&t)["last_at"], "2026-11-16T22:00:00Z");
}
