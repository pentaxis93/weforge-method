//! The escalation bead's store access, and the bounded way the channel runs
//! its children. The scenarios that need a store run against a real embedded
//! bd store; the others run against nothing or a stub `bd`.

mod support;

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use support::RealCity;
use weforge_method::channel::carrier::{Carrier, CarrierError};
use weforge_method::channel::message::{Alert, Proposal};
use weforge_method::channel::store::{Bead, Comment, Store, StoreError};
use weforge_method::channel::{AlertOutcome, Context, alert_with, send_with};
use weforge_method::clock::Utc;
use weforge_method::process::run_bounded;

const NEEDS_BD: &str = "needs bd 1.3.2 and dolt 2.6.2 on PATH";

fn os(text: &str) -> OsString {
    OsString::from(text)
}

fn args(parts: &[&str]) -> Vec<OsString> {
    parts.iter().map(|part| os(part)).collect()
}

fn path_env() -> HashMap<OsString, OsString> {
    HashMap::from([(os("PATH"), std::env::var_os("PATH").unwrap_or_default())])
}

fn run(
    program: &str,
    parts: &[&str],
    env: &HashMap<OsString, OsString>,
    allowed: &[i32],
    stdin: Option<&[u8]>,
    timeout: Duration,
) -> Result<weforge_method::process::Output, weforge_method::process::CommandError> {
    run_bounded(
        OsStr::new(program),
        &args(parts),
        Path::new("/"),
        env,
        allowed,
        stdin,
        timeout,
    )
}

// run_bounded: no store needed.

#[test]
fn run_bounded_passes_standard_input_to_the_child() {
    let output = run(
        "cat",
        &[],
        &path_env(),
        &[],
        Some(b"hello\nthrough stdin\n"),
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(output.status, 0);
    assert_eq!(output.stdout, "hello\nthrough stdin\n");
}

#[test]
fn run_bounded_without_input_gives_the_child_a_closed_one() {
    let started = Instant::now();
    let output = run("cat", &[], &path_env(), &[], None, Duration::from_secs(10)).unwrap();
    assert_eq!(output.stdout, "");
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn run_bounded_carries_a_large_input_and_a_large_output() {
    let input = vec![b'x'; 1 << 20];
    let output = run(
        "cat",
        &[],
        &path_env(),
        &[],
        Some(&input),
        Duration::from_secs(20),
    )
    .unwrap();
    assert_eq!(output.stdout.len(), input.len());
}

#[test]
fn run_bounded_kills_a_child_at_its_timeout() {
    let started = Instant::now();
    let error = run(
        "sh",
        &["-c", "sleep 5"],
        &path_env(),
        &[],
        None,
        Duration::from_secs(1),
    )
    .unwrap_err();
    let elapsed = started.elapsed();
    assert_eq!(error.status, -1);
    assert_eq!(error.output, "timed out after 1s");
    assert_eq!(error.program, "sh");
    assert!(elapsed >= Duration::from_secs(1), "{elapsed:?}");
    assert!(elapsed < Duration::from_secs(4), "{elapsed:?}");
}

#[test]
fn run_bounded_kills_the_children_of_the_child_too() {
    // The shell does not exec its last command here, so `sleep` is a child of
    // it that holds the output pipe; the timeout must still come at once.
    let started = Instant::now();
    let error = run(
        "sh",
        &["-c", "sleep 5; echo done"],
        &path_env(),
        &[],
        None,
        Duration::from_secs(1),
    )
    .unwrap_err();
    assert_eq!(error.output, "timed out after 1s");
    assert!(started.elapsed() < Duration::from_secs(4));
}

#[test]
fn run_bounded_applies_the_status_policy_of_run() {
    let env = path_env();
    let allowed = run(
        "sh",
        &["-c", "exit 3"],
        &env,
        &[3],
        None,
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(allowed.status, 3);

    let refused = run(
        "sh",
        &["-c", "echo out; echo err >&2; exit 4"],
        &env,
        &[3],
        None,
        Duration::from_secs(10),
    )
    .unwrap_err();
    assert_eq!(refused.status, 4);
    assert!(refused.output.contains("out") && refused.output.contains("err"));

    let missing = run(
        "no-such-program-here",
        &[],
        &env,
        &[],
        None,
        Duration::from_secs(10),
    )
    .unwrap_err();
    assert_eq!(missing.status, -1);
}

#[test]
fn run_bounded_gives_the_child_exactly_the_environment_it_is_given() {
    let mut env = path_env();
    env.insert(os("CHANNEL_TEST_VALUE"), os("given"));
    let output = run(
        "sh",
        &["-c", "echo \"${CHANNEL_TEST_VALUE}-${HOME:-nohome}\""],
        &env,
        &[],
        None,
        Duration::from_secs(10),
    )
    .unwrap();
    assert_eq!(output.stdout, "given-nohome\n");
}

// The store's reading of bd's rows: no store needed.

#[test]
fn a_bead_is_read_from_a_row_of_bd() {
    let row = json!({
        "id": "wf-abc",
        "title": "Proposal: s: do it",
        "description": "text",
        "status": "closed",
        "priority": 1,
        "labels": ["escalation", "s"],
        "metadata": {
            "weforge.escalation.waits": false,
            "weforge.escalation.sent_at": "2026-11-07T18:00:00Z",
            "weforge.escalation.pinged_at": "2026-11-07T18:00:03.250Z",
            "weforge.escalation.proposal": "{\"slug\":\"s\"}",
            "count": 3,
        },
        "closed_at": "2026-11-07T19:35:54Z",
        "close_reason": "answered +1",
    });
    let bead = Bead::from_json(&row).unwrap();
    assert_eq!(bead.id, "wf-abc");
    assert_eq!(bead.title, "Proposal: s: do it");
    assert_eq!(bead.status, "closed");
    assert_eq!(bead.labels, ["escalation", "s"]);
    assert_eq!(bead.description, "text");
    assert_eq!(bead.close_reason.as_deref(), Some("answered +1"));
    assert_eq!(
        bead.closed_at,
        Some(Utc::parse("2026-11-07T19:35:54Z").unwrap())
    );

    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(false));
    assert_eq!(
        bead.meta_text("weforge.escalation.waits").as_deref(),
        Some("false")
    );
    assert_eq!(
        bead.meta_time("weforge.escalation.sent_at"),
        Some(Utc::parse("2026-11-07T18:00:00Z").unwrap())
    );
    assert_eq!(
        bead.meta_time("weforge.escalation.pinged_at"),
        Some(Utc::parse("2026-11-07T18:00:03Z").unwrap())
    );
    assert_eq!(
        bead.meta_text("weforge.escalation.proposal").as_deref(),
        Some("{\"slug\":\"s\"}")
    );
    assert_eq!(bead.meta_text("count").as_deref(), Some("3"));
    assert_eq!(bead.meta_text("absent"), None);
    assert_eq!(bead.meta_bool("absent"), None);
    assert_eq!(bead.meta_time("weforge.escalation.proposal"), None);
}

#[test]
fn a_boolean_is_read_from_a_string_as_well() {
    let row = json!({
        "id": "wf-1", "title": "t", "status": "open",
        "metadata": {"a": "true", "b": "false", "c": true, "d": "yes"},
    });
    let bead = Bead::from_json(&row).unwrap();
    assert_eq!(bead.meta_bool("a"), Some(true));
    assert_eq!(bead.meta_bool("b"), Some(false));
    assert_eq!(bead.meta_bool("c"), Some(true));
    assert_eq!(bead.meta_bool("d"), None);
}

#[test]
fn a_bead_without_metadata_labels_or_description_is_still_a_bead() {
    let bead = Bead::from_json(&json!({"id": "wf-1", "title": "t", "status": "open"})).unwrap();
    assert!(bead.metadata.is_empty());
    assert!(bead.labels.is_empty());
    assert_eq!(bead.description, "");
    assert_eq!(bead.closed_at, None);
    assert_eq!(bead.close_reason, None);
}

#[test]
fn a_due_date_is_the_lapse_and_one_that_is_not_a_time_is_kept_as_written() {
    let row = |due: Value| {
        let mut row = json!({"id": "wf-1", "title": "t", "status": "open"});
        if !due.is_null() {
            row["due_at"] = due;
        }
        Bead::from_json(&row).unwrap()
    };
    let recorded = Some(Utc::parse("2026-11-20T00:00:00Z").unwrap());
    let moved = Utc::parse("2026-11-22T00:00:00Z").unwrap();

    assert_eq!(row(Value::Null).lapse(recorded), Ok(recorded));
    assert_eq!(row(Value::Null).lapse(None), Ok(None));
    assert_eq!(
        row(json!("2026-11-22T00:00:00Z")).lapse(recorded),
        Ok(Some(moved))
    );
    assert_eq!(row(json!("soon")).lapse(recorded), Err("soon"));
    assert_eq!(row(json!(7)).lapse(recorded), Err("7"));
}

#[test]
fn create_gives_a_due_date_in_the_same_call() {
    let stub = Stub::new(&json!({"id": "wf-9", "title": "t"}));
    let due = Utc::parse("2026-11-20T09:30:00Z").unwrap();
    stub.store()
        .create("t", "mayor-channel", 1, "text", Some(due))
        .unwrap();
    let calls = stub.calls();
    assert_eq!(calls.len(), 1);
    assert!(
        calls[0]
            .windows(2)
            .any(|pair| pair == ["--due", "2026-11-20T09:30:00Z"]),
        "{calls:?}"
    );
}

#[test]
fn a_row_that_is_not_a_bead_is_an_error() {
    for row in [
        json!({"title": "t", "status": "open"}),
        json!({"id": "wf-1", "status": "open"}),
        json!({"id": "wf-1", "title": "t"}),
        json!("wf-1"),
        json!({"id": "wf-1", "title": "t", "status": "closed", "closed_at": "yesterday"}),
    ] {
        assert!(Bead::from_json(&row).is_err(), "{row}");
    }
}

#[test]
fn a_comment_is_read_from_a_row_of_bd() {
    let comment = Comment::from_json(&json!({
        "id": "c1", "issue_id": "wf-1", "author": "mayor",
        "text": "+1", "created_at": "2026-11-07T19:35:43Z",
    }))
    .unwrap();
    assert_eq!(comment.author, "mayor");
    assert_eq!(comment.text, "+1");
    assert_eq!(
        comment.created_at,
        Utc::parse("2026-11-07T19:35:43Z").unwrap()
    );
    assert!(Comment::from_json(&json!({"author": "mayor", "text": "x"})).is_err());
}

// The store's calls, against a stub `bd` that records them.

struct Stub {
    _dir: tempfile::TempDir,
    city: std::path::PathBuf,
    log: std::path::PathBuf,
    env: HashMap<OsString, OsString>,
}

impl Stub {
    /// A `bd` that logs its directory, `BEADS_DIR` and arguments, and answers
    /// `reply` (a JSON document) to every call.
    fn new(reply: &Value) -> Stub {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let city = root.join("city");
        let bin = root.join("bin");
        fs::create_dir_all(&city).unwrap();
        fs::create_dir_all(&bin).unwrap();
        let log = root.join("calls.log");
        let reply_file = root.join("reply.json");
        fs::write(&reply_file, reply.to_string()).unwrap();
        // Link an immutable fixture. Writing an executable here can leave a
        // writable descriptor inherited by another test's concurrently spawned
        // child, making execution intermittently fail with ETXTBSY.
        symlink(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/channel-store-bd.sh"),
            bin.join("bd"),
        )
        .unwrap();
        let env = HashMap::from([
            (
                os("PATH"),
                os(&format!(
                    "{}:{}",
                    bin.display(),
                    std::env::var("PATH").unwrap_or_default()
                )),
            ),
            (os("STUB_LOG"), log.clone().into_os_string()),
            (os("STUB_REPLY"), reply_file.into_os_string()),
            (os("BEADS_ACTOR"), os("mayor")),
            // The caller's own store must not win over the city's.
            (os("BEADS_DIR"), os("/nonexistent/.beads")),
        ]);
        Stub {
            _dir: dir,
            city,
            log,
            env,
        }
    }

    fn store(&self) -> Store {
        Store::new(&self.city, &self.env)
    }

    /// The recorded calls: each is the arguments after the header lines.
    fn calls(&self) -> Vec<Vec<String>> {
        let text = fs::read_to_string(&self.log).unwrap_or_default();
        text.split("--\n")
            .filter(|call| !call.trim().is_empty())
            .map(|call| {
                let lines: Vec<&str> = call.lines().collect();
                assert_eq!(lines[0], self.city.display().to_string(), "run in the city");
                assert_eq!(
                    lines[1],
                    format!("BEADS_DIR={}", self.city.join(".beads").display())
                );
                assert_eq!(lines[2], "ACTOR=mayor", "the caller's own actor");
                lines[3..]
                    .iter()
                    .map(|line| line.strip_prefix("arg:").unwrap().to_string())
                    .collect()
            })
            .collect()
    }
}

fn words(parts: &[&str]) -> Vec<String> {
    parts.iter().map(|part| part.to_string()).collect()
}

#[test]
fn a_store_whose_time_is_spent_runs_no_bd() {
    let stub = Stub::new(&json!([]));
    // Less than the floor is left, or none at all.
    for deadline in [Instant::now(), Instant::now() + Duration::from_secs(2)] {
        let store = stub.store().within(deadline, Duration::from_secs(5));
        assert_eq!(store.open_escalations().unwrap_err(), StoreError::OutOfTime);
        assert_eq!(
            store.comments("wf-1").unwrap_err().to_string(),
            "the run's time ran out"
        );
        assert_eq!(
            store.set_metadata("wf-1", &[("k", "v")]).unwrap_err(),
            StoreError::OutOfTime
        );
        assert_eq!(
            store.closed_escalations_since(Utc(0)).unwrap_err(),
            StoreError::OutOfTime
        );
    }
    assert!(stub.calls().is_empty());
}

#[test]
fn a_store_with_time_left_runs_bd() {
    let stub = Stub::new(&json!([]));
    let store = stub.store().within(
        Instant::now() + Duration::from_secs(60),
        Duration::from_secs(5),
    );
    assert_eq!(store.open_escalations().unwrap(), Vec::<Bead>::new());
    assert_eq!(stub.calls().len(), 1);
}

#[test]
fn find_open_lists_by_label_and_status_and_matches_the_title() {
    let stub = Stub::new(&json!([
        {"id": "wf-1", "title": "Proposal: s: other", "status": "open", "labels": ["escalation", "s"]},
        {"id": "wf-2", "title": "Proposal: s: this", "status": "in_progress", "labels": ["escalation", "s"]},
    ]));
    let found = stub.store().find_open("s", "Proposal: s: this").unwrap();
    assert_eq!(found.unwrap().id, "wf-2");
    assert_eq!(
        stub.calls(),
        [words(&[
            "list",
            "--label",
            "escalation",
            "--label",
            "s",
            "--status",
            "open,in_progress,blocked",
            "-n",
            "0",
            "--json"
        ])]
    );
    assert!(
        stub.store()
            .find_open("s", "Proposal: s: none")
            .unwrap()
            .is_none()
    );
}

#[test]
fn create_makes_a_task_with_the_labels_priority_and_description() {
    let stub = Stub::new(&json!({"id": "wf-9", "title": "t"}));
    let id = stub
        .store()
        .create(
            "-odd title",
            "mayor-channel",
            1,
            "[mayor-channel] text",
            None,
        )
        .unwrap();
    assert_eq!(id, "wf-9");
    assert_eq!(
        stub.calls(),
        [words(&[
            "create",
            "--title",
            "-odd title",
            "--type",
            "task",
            "--labels",
            "escalation",
            "--labels",
            "mayor-channel",
            "--priority",
            "1",
            "--description",
            "[mayor-channel] text",
            "--json"
        ])]
    );
}

#[test]
fn metadata_is_set_and_unset_one_flag_per_key() {
    let stub = Stub::new(&json!([]));
    let store = stub.store();
    store
        .set_metadata("wf-1", &[("a.b", "x y"), ("c", "d=e")])
        .unwrap();
    store.unset_metadata("wf-1", &["a.b", "c"]).unwrap();
    store.set_metadata("wf-1", &[]).unwrap();
    store.unset_metadata("wf-1", &[]).unwrap();
    assert_eq!(
        stub.calls(),
        [
            words(&[
                "update",
                "wf-1",
                "--set-metadata",
                "a.b=x y",
                "--set-metadata",
                "c=d=e",
                "--json"
            ]),
            words(&[
                "update",
                "wf-1",
                "--unset-metadata",
                "a.b",
                "--unset-metadata",
                "c",
                "--json"
            ]),
        ],
        "an empty change makes no call"
    );
    assert!(store.set_metadata("wf-1", &[("a=b", "x")]).is_err());
}

#[test]
fn the_lists_and_comments_are_asked_as_the_brief_says() {
    let stub = Stub::new(&json!([]));
    let store = stub.store();
    store.open_escalations().unwrap();
    store
        .closed_escalations_since(Utc::parse("2026-11-07T18:00:00Z").unwrap())
        .unwrap();
    store.comments("wf-1").unwrap();
    store.epic_priority("mayor-channel").unwrap();
    assert_eq!(
        stub.calls(),
        [
            words(&[
                "list",
                "--label",
                "escalation",
                "--status",
                "open,in_progress,blocked",
                "-n",
                "0",
                "--json"
            ]),
            // bd's --closed-after is exclusive, so one second earlier.
            words(&[
                "list",
                "--label",
                "escalation",
                "--status",
                "closed",
                "--closed-after",
                "2026-11-07T17:59:59Z",
                "-n",
                "0",
                "--json"
            ]),
            words(&["comments", "wf-1", "--json"]),
            words(&[
                "list",
                "--label",
                "mayor-channel",
                "--type",
                "epic",
                "--no-parent",
                "--status",
                "open,in_progress,blocked",
                "-n",
                "0",
                "--json"
            ]),
        ]
    );
}

#[test]
fn a_store_that_cannot_run_bd_is_an_error_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    let env = HashMap::from([(os("PATH"), os(&dir.path().display().to_string()))]);
    let error = Store::new(dir.path(), &env).open_escalations().unwrap_err();
    assert!(matches!(error, StoreError::Bd(_)), "{error:?}");
    assert!(error.to_string().contains("bd"), "{error}");
}

#[test]
fn an_answer_that_is_not_json_is_an_error() {
    let stub = Stub::new(&json!(null));
    fs::write(stub.env[&os("STUB_REPLY")].clone(), "not json at all").unwrap();
    let error = stub.store().open_escalations().unwrap_err();
    assert!(matches!(error, StoreError::Unreadable(_)), "{error:?}");
}

#[test]
fn an_answer_that_is_not_a_list_is_an_error() {
    let stub = Stub::new(&json!({"id": "wf-1"}));
    assert!(stub.store().open_escalations().is_err());
    let stub = Stub::new(&json!([1, 2]));
    assert!(stub.store().open_escalations().is_err());
}

// The store, against a real embedded store.

const TITLE: &str = "Proposal: mayor-channel: Merge part 1a now.";

fn store_of(city: &RealCity) -> Store {
    Store::new(&city.path, &city.env)
}

fn created(store: &Store, title: &str, slug: &str) -> String {
    store.create(title, slug, 1, "the rendering", None).unwrap()
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn create_then_find_open_finds_the_bead_by_title_and_slug_only() {
    let _ = NEEDS_BD;
    let city = RealCity::new();
    let store = store_of(&city);
    let id = created(&store, TITLE, "mayor-channel");

    let found = store.find_open("mayor-channel", TITLE).unwrap().unwrap();
    assert_eq!(found.id, id);
    assert_eq!(found.title, TITLE);
    assert_eq!(found.status, "open");
    assert_eq!(found.description, "the rendering");
    assert!(found.labels.contains(&"escalation".to_string()));
    assert!(found.labels.contains(&"mayor-channel".to_string()));

    assert!(
        store
            .find_open("mayor-channel", "Proposal: mayor-channel: other")
            .unwrap()
            .is_none()
    );
    assert!(store.find_open("other-slug", TITLE).unwrap().is_none());

    // A bead with the title but not the labels is not an escalation.
    city.bd_as(
        "channel-test",
        &[
            "create",
            "--title",
            "Proposal: mayor-channel: plain",
            "--priority",
            "2",
        ],
    );
    assert!(
        store
            .find_open("mayor-channel", "Proposal: mayor-channel: plain")
            .unwrap()
            .is_none()
    );
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn a_closed_bead_is_not_found_and_an_in_progress_one_is() {
    let city = RealCity::new();
    let store = store_of(&city);
    let id = created(&store, TITLE, "mayor-channel");

    city.set_status(&id, "in_progress");
    let found = store.find_open("mayor-channel", TITLE).unwrap().unwrap();
    assert_eq!(found.status, "in_progress");

    city.close(&id, "answered");
    assert!(store.find_open("mayor-channel", TITLE).unwrap().is_none());
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn the_bead_is_created_at_the_given_priority() {
    let city = RealCity::new();
    let store = store_of(&city);
    let id = store
        .create(TITLE, "mayor-channel", 0, "text", None)
        .unwrap();
    let rows = city.bd_as("channel-test", &["show", &id]);
    assert_eq!(rows[0]["priority"], 0);
    assert_eq!(rows[0]["issue_type"], "task");
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn metadata_is_set_and_read_back_and_unset() {
    let city = RealCity::new();
    let store = store_of(&city);
    let id = created(&store, TITLE, "mayor-channel");
    let proposal = "{\"slug\":\"mayor-channel\",\"waits\":false}";
    store
        .set_metadata(
            &id,
            &[
                ("weforge.escalation.waits", "false"),
                ("weforge.escalation.sent_at", "2026-11-07T18:00:00Z"),
                ("weforge.escalation.deadline", "2026-11-10T18:00:00Z"),
                ("weforge.escalation.proposal", proposal),
                ("weforge.escalation.note", "with space"),
            ],
        )
        .unwrap();

    let bead = store.find_open("mayor-channel", TITLE).unwrap().unwrap();
    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(false));
    assert_eq!(
        bead.meta_time("weforge.escalation.sent_at"),
        Some(Utc::parse("2026-11-07T18:00:00Z").unwrap())
    );
    assert_eq!(
        bead.meta_time("weforge.escalation.deadline")
            .unwrap()
            .to_string(),
        "2026-11-10T18:00:00Z"
    );
    assert_eq!(
        bead.meta_text("weforge.escalation.proposal").as_deref(),
        Some(proposal)
    );
    assert_eq!(
        bead.meta_text("weforge.escalation.note").as_deref(),
        Some("with space")
    );

    store
        .set_metadata(&id, &[("weforge.escalation.waits", "true")])
        .unwrap();
    store
        .unset_metadata(
            &id,
            &["weforge.escalation.note", "weforge.escalation.deadline"],
        )
        .unwrap();
    let bead = store.find_open("mayor-channel", TITLE).unwrap().unwrap();
    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(true));
    assert_eq!(bead.meta_text("weforge.escalation.note"), None);
    assert_eq!(bead.meta_time("weforge.escalation.deadline"), None);
    assert!(bead.meta_time("weforge.escalation.sent_at").is_some());
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn open_and_closed_escalations_are_listed_as_they_stand() {
    let city = RealCity::new();
    let store = store_of(&city);
    let first = created(&store, "Proposal: a: one", "a");
    let second = created(&store, "Proposal: b: two", "b");
    let third = created(&store, "Proposal: a: three", "a");
    city.set_status(&second, "in_progress");
    // Not an escalation, open and closed.
    let plain = city.bd_as("channel-test", &["create", "--title", "plain open"])["id"]
        .as_str()
        .unwrap()
        .to_string();
    let plain_closed = city.bd_as("channel-test", &["create", "--title", "plain closed"])["id"]
        .as_str()
        .unwrap()
        .to_string();
    city.close(&plain_closed, "not ours");
    let _ = plain;

    let mut open: Vec<String> = store
        .open_escalations()
        .unwrap()
        .into_iter()
        .map(|bead| bead.id)
        .collect();
    open.sort();
    let mut expected = vec![first.clone(), second.clone(), third.clone()];
    expected.sort();
    assert_eq!(open, expected);

    city.close(&first, "Passed by lazy consensus");
    let remaining: Vec<String> = store
        .open_escalations()
        .unwrap()
        .into_iter()
        .map(|bead| bead.id)
        .collect();
    assert!(!remaining.contains(&first));
    assert_eq!(remaining.len(), 2);

    let closed = store.closed_escalations_since(Utc(0)).unwrap();
    assert_eq!(closed.len(), 1);
    assert_eq!(closed[0].id, first);
    assert_eq!(closed[0].status, "closed");
    assert_eq!(
        closed[0].close_reason.as_deref(),
        Some("Passed by lazy consensus")
    );
    let closed_at = closed[0].closed_at.expect("a close time");

    // Inclusive of the second it was closed in, exclusive after.
    assert_eq!(store.closed_escalations_since(closed_at).unwrap().len(), 1);
    assert!(
        store
            .closed_escalations_since(closed_at.plus(1))
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        store
            .closed_escalations_since(Utc(closed_at.0 - 3600))
            .unwrap()
            .len(),
        1
    );
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn comments_carry_their_author_text_and_time() {
    let city = RealCity::new();
    let store = store_of(&city);
    let id = created(&store, TITLE, "mayor-channel");
    assert!(store.comments(&id).unwrap().is_empty());

    city.comment(&id, "mayor", "acknowledged: +1 from the operator");
    city.comment(&id, "order:watchdog", "reported");
    city.comment(&id, "pentaxis93", "-1, because of the cost");

    let comments = store.comments(&id).unwrap();
    let authors: Vec<&str> = comments.iter().map(|c| c.author.as_str()).collect();
    assert_eq!(authors, ["mayor", "order:watchdog", "pentaxis93"]);
    assert_eq!(comments[0].text, "acknowledged: +1 from the operator");
    assert_eq!(comments[2].text, "-1, because of the cost");
    let now = Utc::now(&HashMap::new()).unwrap();
    for comment in &comments {
        let age = now.since(comment.created_at);
        assert!((-5..300).contains(&age), "{age}s");
    }
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn the_epic_priority_is_that_of_the_one_open_top_level_epic() {
    let city = RealCity::new();
    let store = store_of(&city);
    assert_eq!(store.epic_priority("mayor-channel").unwrap(), None);

    let epic = city.epic("mayor-channel", 0);
    assert_eq!(store.epic_priority("mayor-channel").unwrap(), Some(0));
    assert_eq!(store.epic_priority("another-change").unwrap(), None);

    // A child epic with the label is not top level.
    let part = city.bd_as(
        "channel-test",
        &[
            "create",
            "--title",
            "Part",
            "--type",
            "epic",
            "--labels",
            "mayor-channel",
            "--parent",
            &epic,
            "--priority",
            "3",
        ],
    )["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(store.epic_priority("mayor-channel").unwrap(), Some(0));

    // Two top-level epics make no answer.
    city.epic("mayor-channel", 2);
    assert_eq!(store.epic_priority("mayor-channel").unwrap(), None);

    // A closed epic does not count (its part closes first).
    city.close(&part, "done");
    city.close(&epic, "done");
    assert_eq!(store.epic_priority("mayor-channel").unwrap(), Some(2));
}

#[test]
#[ignore = "needs bd 1.3.2 and dolt 2.6.2 on PATH"]
fn the_store_uses_the_citys_beads_directory_whatever_the_caller_set() {
    let city = RealCity::new();
    let mut env = city.env.clone();
    env.insert(os("BEADS_DIR"), os("/nonexistent/.beads"));
    let store = Store::new(&city.path, &env);
    let id = created(&store, TITLE, "mayor-channel");
    assert!(id.starts_with("wf-"), "{id}");
}

// A due date that is not a time, which only a stub can list.

#[derive(Default)]
struct Recorder(std::sync::Mutex<Vec<String>>);

impl Carrier for Recorder {
    fn send(&self, message: &str) -> Result<(), CarrierError> {
        self.0.lock().unwrap().push(message.to_string());
        Ok(())
    }

    fn clear(&self) -> Result<(), CarrierError> {
        Ok(())
    }
}

#[test]
fn a_due_date_that_is_not_a_time_is_reported_and_delivers_nothing() {
    let ask = Proposal::from_tool(&json!({
        "slug": "s",
        "position": "Built.",
        "proposal": "Sign in at the account's site.",
        "waits": true,
    }))
    .unwrap();
    let stub = Stub::new(&json!([{
        "id": "wf-1",
        "title": ask.title(),
        "status": "open",
        "labels": ["escalation", "s"],
        "due_at": "soon",
        "metadata": {
            "weforge.escalation.proposal": serde_json::to_string(&ask).unwrap(),
        },
    }]));
    let ping_file = stub.city.join("ping");
    fs::write(&ping_file, "http://hc.invalid/ping/abc\n").unwrap();
    let context = Context {
        city: stub.city.clone(),
        ping_file: Some(ping_file),
        env: stub.env.clone(),
        now: Utc::parse("2026-11-07T18:00:00Z").unwrap(),
    };
    let carrier = Recorder::default();

    let error = send_with(&ask, &context, &carrier).unwrap_err();
    let said = error.to_string();
    assert!(said.contains("wf-1") && said.contains("\"soon\""), "{said}");

    let button = Alert {
        line: "This needs you.".into(),
        bead: Some("wf-1".into()),
        in_conversation: false,
    };
    assert_eq!(
        alert_with(&button, &context, &carrier).unwrap(),
        AlertOutcome::LineAlone
    );
    assert_eq!(
        *carrier.0.lock().unwrap(),
        ["From the liaison: This needs you."]
    );
    assert!(
        !stub
            .calls()
            .iter()
            .flatten()
            .any(|argument| argument.contains("pinged_at")),
        "{:?}",
        stub.calls()
    );
}
