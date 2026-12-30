//! The carrier and the three steps of a send: the bead, the ping and the
//! record. The carrier runs against a stub `curl` that records how it is
//! called, and against a stub Healthchecks endpoint with the real `curl`; the
//! send runs against a real embedded store.

mod support;

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::json;
use support::{RealCity, StubEndpoint};
use tempfile::TempDir;
use weforge_method::channel::carrier::{
    Carrier, CarrierError, Healthchecks, Ping, PingFileError, read_ping_file,
};
use weforge_method::channel::message::{
    Alert, Choice, CommandArgs, Proposal, Rendering, Window, render,
};
use weforge_method::channel::store::Store;
use weforge_method::channel::{
    AlertOutcome, Context, Delivery, Receipt, SendError, alert_with, send, send_with,
};
use weforge_method::clock::Utc;

const SECRET: &str = "s3cr3t-ping-key";

fn os(text: &str) -> OsString {
    OsString::from(text)
}

fn now() -> Utc {
    Utc::parse("2026-11-07T18:00:00Z").unwrap()
}

fn proposal() -> Proposal {
    Proposal::from_tool(&json!({
        "slug": "mayor-channel",
        "position": "Part 1a is built; Part 1b waits on its merge.",
        "proposal": "Merge part 1a now.\nIt changes no public contract.",
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks 1b."},
            {"label": "Wait a day", "tradeoff": "Costs a day."},
        ],
        "reason": "The review found nothing open.",
    }))
    .unwrap()
}

fn waiting() -> Proposal {
    Proposal::from_tool(&json!({
        "slug": "mayor-channel",
        "position": "The deploy waits.",
        "proposal": "Restart the host after the deploy.",
        "waits": true,
    }))
    .unwrap()
}

fn sixty_minutes() -> Proposal {
    Proposal::from_command(&CommandArgs {
        slug: "mayor-channel".into(),
        position: "The drill.".into(),
        proposal: "Run the drill.".into(),
        options: vec![
            Choice {
                label: "Run".into(),
                tradeoff: "Proves the carrier.".into(),
            },
            Choice {
                label: "Skip".into(),
                tradeoff: "Proves nothing.".into(),
            },
        ],
        reason: Some("The drill is the proof.".into()),
        deadline_hours: None,
        deadline_minutes: Some(60),
        deadline_reason: Some("the drill".into()),
        waits: false,
        needs: None,
        takes_minutes: None,
        cause: None,
        lapses_at: None,
        send_back: None,
    })
    .unwrap()
}

fn write(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
}

// The ping file.

fn ping_file_error(path: &Path) -> PingFileError {
    read_ping_file(path).unwrap_err()
}

#[test]
fn the_ping_file_gives_its_url_trimmed() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("ping");
    write(&file, "  http://hc.example/ping/abc \n\n");
    assert_eq!(read_ping_file(&file).unwrap(), "http://hc.example/ping/abc");
}

#[test]
fn a_missing_ping_file_is_an_error_naming_the_path() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("absent");
    let error = ping_file_error(&file);
    assert!(error.to_string().contains(&file.display().to_string()));
    assert!(error.to_string().contains("missing"), "{error}");
}

#[test]
fn an_empty_ping_file_is_an_error_naming_the_path() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("ping");
    for contents in ["", "\n", "  \t\n "] {
        write(&file, contents);
        let error = ping_file_error(&file);
        assert!(error.to_string().contains(&file.display().to_string()));
        assert!(error.to_string().contains("empty"), "{error}");
    }
}

#[test]
fn an_unreadable_ping_file_is_an_error_naming_the_path() {
    let dir = TempDir::new().unwrap();
    // A directory cannot be read as a file.
    let error = ping_file_error(dir.path());
    assert!(
        error
            .to_string()
            .contains(&dir.path().display().to_string())
    );
}

#[test]
fn a_ping_file_error_never_shows_what_the_file_holds() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("ping");
    for contents in [
        format!("http://hc.example/ping/{SECRET}\nsecond line"),
        format!("http://hc.example/ping/{SECRET} trailing words"),
        format!("http://hc.example/ping/{SECRET}\u{0}"),
    ] {
        write(&file, &contents);
        let error = ping_file_error(&file);
        assert!(!error.to_string().contains(SECRET), "{error}");
        assert!(!format!("{error:?}").contains(SECRET), "{error:?}");
    }
    fs::write(&file, [0xff, 0xfe, 0x41]).unwrap();
    assert!(read_ping_file(&file).is_err());
}

// The carrier against a stub `curl`: how it is called.

struct FakeCurl {
    dir: TempDir,
    log: PathBuf,
    scratch: PathBuf,
    ping_file: PathBuf,
}

impl FakeCurl {
    fn new() -> FakeCurl {
        let dir = TempDir::new().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let bin = root.join("bin");
        let scratch = root.join("tmp");
        fs::create_dir_all(&bin).unwrap();
        fs::create_dir_all(&scratch).unwrap();
        let script = bin.join("curl");
        // Link an immutable fixture. Writing an executable here can leave a
        // writable descriptor inherited by another test's concurrently spawned
        // child, making execution intermittently fail with ETXTBSY.
        symlink(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/channel-send-curl.sh"),
            &script,
        )
        .unwrap();
        let ping_file = root.join("ping");
        write(&ping_file, &format!("http://hc.invalid/ping/{SECRET}\n"));
        FakeCurl {
            log: root.join("calls.log"),
            scratch,
            ping_file,
            dir,
        }
    }

    fn carrier(&self, exit: i32) -> Healthchecks {
        let path = format!(
            "{}:{}",
            self.dir.path().join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        Healthchecks {
            ping_file: self.ping_file.clone(),
            env: HashMap::from([
                (os("PATH"), os(&path)),
                (os("TMPDIR"), self.scratch.clone().into_os_string()),
                (os("STUB_LOG"), self.log.clone().into_os_string()),
                (os("STUB_CURL_EXIT"), os(&exit.to_string())),
                (
                    os("STUB_SECRET_URL"),
                    os(&format!("http://hc.invalid/ping/{SECRET}")),
                ),
            ]),
            pause: Duration::from_millis(1),
            deadline: None,
        }
    }

    /// The recorded calls, each a list of `key:value` lines.
    fn calls(&self) -> Vec<Vec<String>> {
        fs::read_to_string(&self.log)
            .unwrap_or_default()
            .split("--\n")
            .filter(|call| !call.trim().is_empty())
            .map(|call| call.lines().map(str::to_string).collect())
            .collect()
    }

    fn leftovers(&self) -> Vec<String> {
        fs::read_dir(&self.scratch)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect()
    }
}

fn args_of(call: &[String]) -> Vec<&str> {
    call.iter()
        .filter_map(|line| line.strip_prefix("arg:"))
        .collect()
}

fn field<'a>(call: &'a [String], key: &str) -> &'a str {
    let prefix = format!("{key}:");
    call.iter()
        .find_map(|line| line.strip_prefix(&prefix))
        .unwrap_or_else(|| panic!("no {key} in {call:?}"))
}

#[test]
fn a_ping_runs_curl_with_the_url_on_standard_input_and_the_body_in_a_private_file() {
    let curl = FakeCurl::new();
    let carrier = curl.carrier(0);
    carrier.send("line one\nline two").unwrap();

    let calls = curl.calls();
    assert_eq!(calls.len(), 2, "success, then fail");
    for (call, url, body) in [
        (&calls[0], format!("http://hc.invalid/ping/{SECRET}"), ""),
        (
            &calls[1],
            format!("http://hc.invalid/ping/{SECRET}/fail"),
            "line one|line two",
        ),
    ] {
        let args = args_of(call);
        let file = args.iter().find(|arg| arg.starts_with('@')).unwrap();
        assert_eq!(
            args,
            [
                "--config",
                "-",
                "--fail",
                "--silent",
                "--show-error",
                "--max-time",
                "30",
                "--retry",
                "2",
                "--request",
                "POST",
                "--data-binary",
                file,
                "--output",
                "/dev/null",
            ]
        );
        assert!(
            file.starts_with(&format!("@{}/weforge-channel-", curl.scratch.display())),
            "{file}"
        );
        assert_eq!(field(call, "stdin"), format!("url = \"{url}\""));
        assert_eq!(field(call, "body"), body);
        assert_eq!(field(call, "filemode"), "600");
        assert_eq!(field(call, "dirmode"), "700");
        // The URL is a secret: never an argument.
        for arg in &args {
            assert!(
                !arg.contains(SECRET) && !arg.contains("hc.invalid"),
                "{arg}"
            );
        }
    }
    assert_eq!(
        curl.leftovers(),
        Vec::<String>::new(),
        "the body is removed"
    );
}

#[test]
fn clear_pings_success_alone_and_up_and_down_ping_one_each() {
    let curl = FakeCurl::new();
    let carrier = curl.carrier(0);

    carrier.clear().unwrap();
    carrier.up().unwrap();
    carrier.down("watchdog says\nno").unwrap();

    let calls = curl.calls();
    assert_eq!(calls.len(), 3);
    assert_eq!(
        field(&calls[0], "stdin"),
        format!("url = \"http://hc.invalid/ping/{SECRET}\"")
    );
    assert_eq!(field(&calls[0], "body"), "");
    assert_eq!(field(&calls[1], "stdin"), field(&calls[0], "stdin"));
    assert_eq!(
        field(&calls[2], "stdin"),
        format!("url = \"http://hc.invalid/ping/{SECRET}/fail\"")
    );
    assert_eq!(field(&calls[2], "body"), "watchdog says|no");
    assert_eq!(curl.leftovers(), Vec::<String>::new());
}

#[test]
fn a_url_with_a_trailing_slash_gets_one_fail_segment() {
    let curl = FakeCurl::new();
    write(
        &curl.ping_file,
        &format!("http://hc.invalid/ping/{SECRET}/\n"),
    );
    curl.carrier(0).down("x").unwrap();
    assert_eq!(
        field(&curl.calls()[0], "stdin"),
        format!("url = \"http://hc.invalid/ping/{SECRET}/fail\"")
    );
}

#[test]
fn a_failed_ping_says_which_ping_and_curls_status_and_nothing_of_the_url() {
    let curl = FakeCurl::new();
    let carrier = curl.carrier(22);

    let error = carrier.send("message").unwrap_err();
    assert_eq!(error.ping, Ping::Success);
    assert_eq!(error.status, 22);
    let text = error.to_string();
    assert!(text.contains("success") && text.contains("22"), "{text}");
    assert!(
        !text.contains(SECRET) && !text.contains("hc.invalid"),
        "{text}"
    );
    assert!(!format!("{error:?}").contains(SECRET), "{error:?}");
    assert_eq!(
        curl.calls().len(),
        1,
        "no /fail ping after a failed success ping"
    );
    assert_eq!(curl.leftovers(), Vec::<String>::new());

    let error = carrier.down("x").unwrap_err();
    assert_eq!(error.ping, Ping::Fail);
    assert!(error.to_string().contains("fail"), "{error}");
}

#[test]
fn a_carrier_whose_time_is_spent_runs_no_curl() {
    let curl = FakeCurl::new();
    let mut carrier = curl.carrier(0);
    carrier.deadline = Some((Instant::now(), Duration::from_secs(5)));
    for error in [
        carrier.send("a proposal").unwrap_err(),
        carrier.clear().unwrap_err(),
        carrier.down("x").unwrap_err(),
    ] {
        assert_eq!(error.status, -1);
        assert!(
            error.to_string().contains("the run's time ran out"),
            "{error}"
        );
    }
    assert!(curl.calls().is_empty());
}

#[test]
fn a_send_without_room_for_both_pings_sends_neither() {
    let curl = FakeCurl::new();
    let mut carrier = curl.carrier(0);
    // Room for one ping of five seconds, not for two.
    carrier.deadline = Some((
        Instant::now() + Duration::from_secs(8),
        Duration::from_secs(5),
    ));
    let error = carrier.send("a proposal").unwrap_err();
    assert!(
        error.to_string().contains("the run's time ran out"),
        "{error}"
    );
    assert!(curl.calls().is_empty());
    // A single ping still has its room.
    carrier.clear().unwrap();
    assert_eq!(curl.calls().len(), 1);
}

#[test]
fn a_ping_file_that_goes_missing_fails_the_ping_naming_the_path() {
    let curl = FakeCurl::new();
    let carrier = curl.carrier(0);
    fs::remove_file(&curl.ping_file).unwrap();
    let error: CarrierError = carrier.clear().unwrap_err();
    assert!(
        error
            .to_string()
            .contains(&curl.ping_file.display().to_string())
    );
    assert!(curl.calls().is_empty());
}

#[test]
fn a_curl_that_cannot_run_is_an_error_without_the_url() {
    let curl = FakeCurl::new();
    let mut carrier = curl.carrier(0);
    carrier
        .env
        .insert(os("PATH"), os(&curl.scratch.display().to_string()));
    let error = carrier.clear().unwrap_err();
    assert_eq!(error.status, -1);
    assert!(!error.to_string().contains(SECRET), "{error}");
}

#[test]
fn a_curl_killed_by_a_signal_is_an_error_without_its_words() {
    let curl = FakeCurl::new();
    let mut carrier = curl.carrier(0);
    carrier.env.insert(os("STUB_CURL_KILL"), os("1"));
    let error = carrier.clear().unwrap_err();
    assert_eq!(error.status, -1);
    let text = error.to_string();
    assert!(text.contains("killed by a signal"), "{text}");
    assert!(
        !text.contains(SECRET) && !text.contains("hc.invalid"),
        "{text}"
    );
}

// The carrier against a stub endpoint, with the real `curl`.

fn real_carrier(stub: &StubEndpoint, dir: &Path, pause: Duration) -> Healthchecks {
    let mut env = HashMap::from([(os("PATH"), std::env::var_os("PATH").unwrap_or_default())]);
    if let Some(tmpdir) = std::env::var_os("TMPDIR") {
        env.insert(os("TMPDIR"), tmpdir);
    }
    Healthchecks {
        ping_file: stub.ping_file(dir, SECRET),
        env,
        pause,
        deadline: None,
    }
}

#[test]
#[ignore = "needs curl on PATH"]
fn send_pings_success_then_fail_with_the_message_as_the_body() {
    let dir = TempDir::new().unwrap();
    let stub = StubEndpoint::new();
    let carrier = real_carrier(&stub, dir.path(), Duration::from_millis(300));
    let message = format!("[mayor-channel] héllo\n{}\nend", "x".repeat(5000));

    carrier.send(&message).unwrap();

    let requests = stub.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(
        (requests[0].method.as_str(), requests[0].path.as_str()),
        ("POST", format!("/ping/{SECRET}").as_str())
    );
    assert_eq!(requests[0].body, "");
    assert_eq!(requests[1].path, format!("/ping/{SECRET}/fail"));
    assert_eq!(requests[1].body, message);
    assert!(requests[1].at.duration_since(requests[0].at) >= Duration::from_millis(300));
}

#[test]
#[ignore = "needs curl on PATH"]
fn clear_up_and_down_ping_once_each() {
    let dir = TempDir::new().unwrap();
    let stub = StubEndpoint::new();
    let carrier = real_carrier(&stub, dir.path(), Duration::from_millis(1));

    carrier.clear().unwrap();
    assert_eq!(stub.requests().len(), 1);
    assert_eq!(stub.requests()[0].path, format!("/ping/{SECRET}"));

    carrier.down("the body").unwrap();
    carrier.up().unwrap();
    let requests = stub.requests();
    assert_eq!(requests.len(), 3);
    assert_eq!(requests[1].path, format!("/ping/{SECRET}/fail"));
    assert_eq!(requests[1].body, "the body");
    assert_eq!(requests[2].path, format!("/ping/{SECRET}"));
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_unsuccessful_answer_is_a_failed_ping_without_the_secret() {
    let dir = TempDir::new().unwrap();
    let stub = StubEndpoint::new();
    stub.answer_always(404);
    let carrier = real_carrier(&stub, dir.path(), Duration::from_millis(1));
    let error = carrier.clear().unwrap_err();
    assert_eq!(error.status, 22, "curl --fail on an HTTP error");
    assert!(!error.to_string().contains(SECRET), "{error}");
    assert!(!format!("{error:?}").contains(SECRET));
}

#[test]
#[ignore = "needs curl on PATH"]
fn an_unreachable_endpoint_is_a_failed_ping_without_the_secret() {
    let dir = TempDir::new().unwrap();
    let stub = StubEndpoint::new();
    let carrier = real_carrier(&stub, dir.path(), Duration::from_millis(1));
    drop(stub); // nothing listens on its port now
    let error = carrier.clear().unwrap_err();
    assert_eq!(error.status, 7, "connection refused");
    assert!(!error.to_string().contains(SECRET), "{error}");
    assert!(!error.to_string().contains("127.0.0.1"), "{error}");
}

// A send that stops at the ping file or the store: no bd needed.

struct Silent;

impl Carrier for Silent {
    fn send(&self, _message: &str) -> Result<(), CarrierError> {
        panic!("a send that fails early pings nothing");
    }
    fn clear(&self) -> Result<(), CarrierError> {
        panic!("a send that fails early pings nothing");
    }
}

fn context(city: &Path, ping_file: &Path) -> Context {
    Context {
        city: city.to_path_buf(),
        ping_file: Some(ping_file.to_path_buf()),
        env: HashMap::from([(os("PATH"), std::env::var_os("PATH").unwrap_or_default())]),
        now: now(),
    }
}

#[test]
fn a_missing_or_empty_ping_file_fails_the_send_before_the_store_is_touched() {
    let dir = TempDir::new().unwrap();
    // The city does not exist: any store call would fail as a store error.
    let city = dir.path().join("no-such-city");
    let file = dir.path().join("ping");

    let error = send_with(&proposal(), &context(&city, &file), &Silent).unwrap_err();
    assert!(matches!(error, SendError::PingFile(_)), "{error:?}");
    assert!(error.to_string().contains(&file.display().to_string()));

    write(&file, "\n");
    let error = send_with(&proposal(), &context(&city, &file), &Silent).unwrap_err();
    assert!(matches!(error, SendError::PingFile(_)), "{error:?}");
    assert!(error.to_string().contains(&file.display().to_string()));
}

#[test]
fn a_store_that_cannot_be_reached_is_a_send_error() {
    let dir = TempDir::new().unwrap();
    let city = dir.path().join("no-such-city");
    let file = dir.path().join("ping");
    write(&file, &format!("http://hc.invalid/ping/{SECRET}\n"));
    let error = send_with(&proposal(), &context(&city, &file), &Silent).unwrap_err();
    assert!(matches!(error, SendError::Store(_)), "{error:?}");
    assert!(!error.to_string().contains(SECRET), "{error}");
}

#[test]
fn a_delivery_reads_as_a_word() {
    assert_eq!(Delivery::Delivered.to_string(), "delivered");
    assert_eq!(Delivery::Queued.to_string(), "queued");
    assert_eq!(Delivery::Liaison.to_string(), "liaison");
    assert_eq!(Delivery::Recorded.to_string(), "recorded");
}

// The send, against a real store and a stub endpoint.

struct Fixture {
    city: RealCity,
    stub: StubEndpoint,
    _dir: TempDir,
    ping_file: PathBuf,
}

impl Fixture {
    fn new() -> Fixture {
        let dir = TempDir::new().unwrap();
        let stub = StubEndpoint::new();
        let ping_file = stub.ping_file(dir.path(), SECRET);
        let city = RealCity::new();
        deadline_line(&city.path, "72h");
        Fixture {
            city,
            stub,
            _dir: dir,
            ping_file,
        }
    }

    fn ctx(&self) -> Context {
        Context {
            city: self.city.path.clone(),
            ping_file: Some(self.ping_file.clone()),
            env: self.city.env.clone(),
            now: now(),
        }
    }

    fn store(&self) -> Store {
        Store::new(&self.city.path, &self.city.env)
    }

    fn carrier(&self) -> Healthchecks {
        Healthchecks {
            ping_file: self.ping_file.clone(),
            env: self.city.env.clone(),
            pause: Duration::from_millis(50),
            deadline: None,
        }
    }

    /// A send with a short pause between the two pings.
    fn send(&self, proposal: &Proposal) -> Result<Receipt, SendError> {
        send_with(proposal, &self.ctx(), &self.carrier())
    }
}

const NEEDS_ALL: &str = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH";

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_send_creates_the_bead_pings_twice_and_records_it() {
    let _ = NEEDS_ALL;
    let fixture = Fixture::new();
    fixture.city.epic("mayor-channel", 2);
    let proposal = proposal();

    // The real send, with the production pause of a second.
    let receipt = send(&proposal, &fixture.ctx()).unwrap();

    let deadline = now().plus(72 * 3600);
    assert_eq!(receipt.delivery, Delivery::Delivered);
    assert_eq!(receipt.deadline, Some(deadline));

    let store = fixture.store();
    let beads = store.open_escalations().unwrap();
    assert_eq!(beads.len(), 1);
    let bead = &beads[0];
    assert_eq!(receipt.bead, bead.id);
    assert_eq!(bead.title, "Proposal: mayor-channel: Merge part 1a now.");
    assert!(bead.labels.contains(&"escalation".to_string()));
    assert!(bead.labels.contains(&"mayor-channel".to_string()));
    let shown = fixture.city.bd_as("channel-test", &["show", &bead.id]);
    assert_eq!(shown[0]["priority"], 2, "the epic's priority");
    assert_eq!(shown[0]["issue_type"], "task");

    let rendering = render(
        &proposal,
        &Rendering {
            deadline: Some(deadline),
            open: 1,
            due: None,
            liaison: false,
        },
    );
    assert_eq!(bead.description, rendering);

    assert_eq!(
        bead.meta_text("weforge.escalation.proposal").unwrap(),
        serde_json::to_string(&proposal).unwrap()
    );
    assert_eq!(bead.meta_time("weforge.escalation.sent_at"), Some(now()));
    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(false));
    assert_eq!(
        bead.meta_time("weforge.escalation.deadline"),
        Some(deadline)
    );
    assert_eq!(
        bead.meta_time("weforge.escalation.remind_at"),
        Some(now().plus(48 * 3600))
    );
    assert_eq!(bead.meta_time("weforge.escalation.pinged_at"), Some(now()));

    let requests = fixture.stub.requests();
    assert_eq!(requests.len(), 2);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].path, format!("/ping/{SECRET}"));
    assert_eq!(requests[0].body, "");
    assert_eq!(requests[1].path, format!("/ping/{SECRET}/fail"));
    assert_eq!(requests[1].body, rendering);
    assert!(
        requests[1].at.duration_since(requests[0].at) >= Duration::from_secs(1),
        "a second apart"
    );
    assert!(!format!("{receipt:?}").contains(SECRET));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_same_proposal_again_reuses_the_bead_and_pings_nothing() {
    let fixture = Fixture::new();
    let first = fixture.send(&proposal()).unwrap();
    assert_eq!(fixture.stub.requests().len(), 2);

    let again = fixture.send(&proposal()).unwrap();
    assert_eq!(again.bead, first.bead);
    assert_eq!(again.delivery, Delivery::Delivered);
    assert_eq!(again.deadline, first.deadline);
    assert_eq!(fixture.stub.requests().len(), 2, "nothing is pinged again");
    assert_eq!(fixture.store().open_escalations().unwrap().len(), 1);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_same_first_line_with_another_body_is_another_proposal() {
    let fixture = Fixture::new();
    let first = fixture.send(&proposal()).unwrap();

    let other = Proposal::from_tool(&json!({
        "slug": "mayor-channel",
        "position": "A different position.",
        "proposal": "Merge part 1a now.\nBut this one differs.",
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks 1b."},
            {"label": "Wait a day", "tradeoff": "Costs a day."},
        ],
        "reason": "Another reason.",
    }))
    .unwrap();
    assert_eq!(other.title(), proposal().title());
    let second = fixture.send(&other).unwrap();

    assert_ne!(second.bead, first.bead);
    assert_eq!(fixture.stub.requests().len(), 4);
    let beads = fixture.store().open_escalations().unwrap();
    assert_eq!(beads.len(), 2);
    let second_bead = beads.iter().find(|bead| bead.id == second.bead).unwrap();
    assert!(
        second_bead
            .description
            .lines()
            .next()
            .unwrap()
            .ends_with("| 2 open)"),
        "the count includes this one: {}",
        second_bead.description
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn without_an_epic_the_priority_is_one() {
    let fixture = Fixture::new();
    let receipt = fixture.send(&proposal()).unwrap();
    let shown = fixture.city.bd_as("channel-test", &["show", &receipt.bead]);
    assert_eq!(shown[0]["priority"], 1);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_sixty_minute_window_reminds_forty_minutes_on() {
    let fixture = Fixture::new();
    let receipt = fixture.send(&sixty_minutes()).unwrap();
    assert_eq!(receipt.deadline, Some(now().plus(3600)));
    let bead = &fixture.store().open_escalations().unwrap()[0];
    assert_eq!(
        bead.meta_time("weforge.escalation.deadline"),
        Some(now().plus(3600))
    );
    assert_eq!(
        bead.meta_time("weforge.escalation.remind_at"),
        Some(now().plus(40 * 60))
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_that_waits_has_no_deadline_and_no_reminder() {
    let fixture = Fixture::new();
    let receipt = fixture.send(&waiting()).unwrap();
    assert_eq!(receipt.deadline, None);
    assert_eq!(receipt.delivery, Delivery::Delivered);

    let bead = &fixture.store().open_escalations().unwrap()[0];
    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(true));
    assert!(!bead.metadata.contains_key("weforge.escalation.deadline"));
    assert!(!bead.metadata.contains_key("weforge.escalation.remind_at"));
    assert!(bead.meta_time("weforge.escalation.pinged_at").is_some());
    let fail = &fixture.stub.requests()[1];
    assert!(
        fail.body.contains("never passes by silence"),
        "{}",
        fail.body
    );
    assert!(
        fail.body
            .lines()
            .next()
            .unwrap()
            .contains("waits on your hand"),
        "{}",
        fail.body
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_ping_that_fails_after_the_bead_exists_is_queued_and_retried_by_the_next_send() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);

    let queued = fixture.send(&proposal()).unwrap();
    assert_eq!(queued.delivery, Delivery::Queued);
    assert!(!format!("{queued:?}").contains(SECRET));
    let bead = &fixture.store().open_escalations().unwrap()[0];
    assert_eq!(bead.id, queued.bead, "the bead is kept");
    assert!(
        !bead.metadata.contains_key("weforge.escalation.pinged_at"),
        "and not marked pinged"
    );
    assert!(bead.meta_text("weforge.escalation.proposal").is_some());
    assert!(bead.meta_time("weforge.escalation.sent_at").is_some());

    fixture.stub.answer_always(200);
    let before = fixture.stub.requests().len();
    let delivered = fixture.send(&proposal()).unwrap();
    assert_eq!(delivered.delivery, Delivery::Delivered);
    assert_eq!(delivered.bead, queued.bead, "the same bead");
    let requests = fixture.stub.requests();
    assert_eq!(requests.len() - before, 2);
    assert_eq!(requests[before].path, format!("/ping/{SECRET}"));
    assert_eq!(requests[before + 1].path, format!("/ping/{SECRET}/fail"));
    let bead = &fixture.store().open_escalations().unwrap()[0];
    assert!(bead.meta_time("weforge.escalation.pinged_at").is_some());
    assert_eq!(fixture.store().open_escalations().unwrap().len(), 1);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_failed_success_ping_sends_no_fail_ping() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(404);
    let receipt = fixture.send(&proposal()).unwrap();
    assert_eq!(receipt.delivery, Delivery::Queued);
    let paths: Vec<String> = fixture
        .stub
        .requests()
        .into_iter()
        .map(|r| r.path)
        .collect();
    assert_eq!(paths, [format!("/ping/{SECRET}")]);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_missing_or_empty_ping_file_fails_the_send_and_creates_no_bead() {
    let fixture = Fixture::new();
    let dir = TempDir::new().unwrap();
    let absent = dir.path().join("absent");

    let mut context = fixture.ctx();
    context.ping_file = Some(absent.clone());
    let error = send_with(&proposal(), &context, &fixture.carrier()).unwrap_err();
    assert!(matches!(error, SendError::PingFile(_)), "{error:?}");
    assert!(error.to_string().contains(&absent.display().to_string()));
    assert!(fixture.store().open_escalations().unwrap().is_empty());

    let empty = dir.path().join("empty");
    write(&empty, "");
    context.ping_file = Some(empty.clone());
    let error = send_with(&proposal(), &context, &fixture.carrier()).unwrap_err();
    assert!(error.to_string().contains(&empty.display().to_string()));
    assert!(fixture.store().open_escalations().unwrap().is_empty());
    assert!(fixture.stub.requests().is_empty());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_bead_left_without_its_metadata_is_completed_not_duplicated() {
    let fixture = Fixture::new();
    let store = fixture.store();
    // As if the process died between the bead's creation and its metadata.
    let id = store
        .create(&proposal().title(), "mayor-channel", 1, "partial", None)
        .unwrap();

    let receipt = fixture.send(&proposal()).unwrap();
    assert_eq!(receipt.bead, id);
    let beads = store.open_escalations().unwrap();
    assert_eq!(beads.len(), 1);
    assert!(beads[0].meta_text("weforge.escalation.proposal").is_some());
    assert!(beads[0].meta_time("weforge.escalation.pinged_at").is_some());
    assert_eq!(receipt.delivery, Delivery::Delivered);
    assert!(
        fixture.stub.requests()[1]
            .body
            .contains("Merge part 1a now."),
        "the ping carries the message, not the partial description"
    );
}

// First refusal: a running liaison is mailed the proposal and the carrier
// waits. `gc` is a script that logs each call and answers `session list` and
// `mail send` from files beside it; `bd` and `curl` are the real ones.

const GC_STUB: &str = r#"#!/bin/sh
here="${0%/*}"
{ for arg in "$@"; do printf '%s\0' "$arg"; done; printf '\001END\0'; } >> "$here/calls"
case " $* " in
  *" session list "*)
    if [ -f "$here/sessions" ]; then cat "$here/sessions"; else echo "gc: no supervisor" >&2; exit 1; fi ;;
  *" mail send "*)
    cat "$here/mail-says" 2>/dev/null >&2
    if [ -f "$here/mail-hook" ]; then . "$here/mail-hook"; fi
    if [ -f "$here/mail-fails" ]; then exit 1; fi ;;
  *) echo "unexpected gc call: $*" >&2; exit 99 ;;
esac
"#;

const LIAISON_RUNNING: &str = r#"{"sessions":[{"alias":"liaison","template":"weforge-method.liaison","state":"active","closed":false}]}"#;
const NO_SESSIONS: &str = r#"{"sessions":[]}"#;

const LIAISON_ASLEEP: &str = r#"{"sessions":[{"alias":"liaison","template":"weforge-method.liaison","state":"asleep","closed":false}]}"#;

struct StubGc {
    dir: TempDir,
}

impl StubGc {
    fn new() -> StubGc {
        let dir = TempDir::new().unwrap();
        support::stand_in(&dir.path().join("gc"), GC_STUB);
        StubGc { dir }
    }

    /// `gc session list --json` answers `text`; before this it fails.
    fn sessions(&self, text: &str) {
        write(&self.dir.path().join("sessions"), text);
    }

    /// `gc mail send` exits 1 and says `echo` on standard error.
    fn mail_fails_saying(&self, echo: &str) {
        write(&self.dir.path().join("mail-fails"), "");
        write(&self.dir.path().join("mail-says"), echo);
    }

    /// Before `gc mail send` exits, another deliverer gets to the open
    /// escalation first: it records `pinged_at` on the bead, as the watchdog
    /// does. The mail then fails.
    fn mail_loses_the_race_to_another_deliverer(&self, city: &Path) {
        write(
            &self.dir.path().join("mail-hook"),
            &format!(
                "cd '{}'\nid=$(bd list --label escalation --status open --json \\\n  | grep -o '\"id\": *\"[^\"]*\"' | head -1 | sed 's/.*: *\"\\(.*\\)\"/\\1/')\nbd update \"$id\" --set-metadata 'weforge.escalation.pinged_at=2026-11-15T00:00:00Z' --set-metadata 'weforge.escalation.delivered_by=watchdog' --json >/dev/null\n",
                city.display()
            ),
        );
        write(&self.dir.path().join("mail-fails"), "");
    }

    /// The liaison is gone by the time `gc mail send` fails.
    fn liaison_leaves_as_the_mail_fails(&self) {
        write(
            &self.dir.path().join("mail-hook"),
            &format!("printf '%s' '{NO_SESSIONS}' > \"$here/sessions\"\n"),
        );
        write(&self.dir.path().join("mail-fails"), "");
    }

    /// The open escalation is closed while `gc mail send` runs, which fails.
    fn proposal_is_closed_as_the_mail_fails(&self, city: &Path) {
        write(
            &self.dir.path().join("mail-hook"),
            &format!(
                "cd '{}'\nid=$(bd list --label escalation --status open --json \\\n  | grep -o '\"id\": *\"[^\"]*\"' | head -1 | sed 's/.*: *\"\\(.*\\)\"/\\1/')\nbd close \"$id\" --reason 'answered' --json >/dev/null\n",
                city.display()
            ),
        );
        write(&self.dir.path().join("mail-fails"), "");
    }

    /// `context`, whose children find this `gc` first on `PATH`.
    fn first_on_path(&self, mut context: Context) -> Context {
        let path = std::env::join_paths(
            std::iter::once(self.dir.path().to_path_buf())
                .chain(std::env::split_paths(&context.env[&os("PATH")])),
        )
        .unwrap();
        context.env.insert(os("PATH"), path);
        context
    }

    /// The calls made, each as its arguments.
    fn calls(&self) -> Vec<Vec<String>> {
        let Ok(log) = fs::read(self.dir.path().join("calls")) else {
            return Vec::new();
        };
        let mut calls = vec![Vec::new()];
        for arg in log.split(|byte| *byte == 0).filter(|arg| !arg.is_empty()) {
            let arg = String::from_utf8_lossy(arg).into_owned();
            if arg == "\u{1}END" {
                calls.push(Vec::new());
            } else {
                calls.last_mut().unwrap().push(arg);
            }
        }
        calls.pop();
        calls
    }

    fn mails(&self) -> Vec<Vec<String>> {
        self.calls()
            .into_iter()
            .filter(|call| call.windows(2).any(|pair| pair == ["mail", "send"]))
            .collect()
    }
}

impl Fixture {
    /// A send whose children find `gc` first on `PATH`.
    fn send_with_gc(&self, gc: &StubGc, proposal: &Proposal) -> Result<Receipt, SendError> {
        send_with(proposal, &gc.first_on_path(self.ctx()), &self.carrier())
    }

    fn only_bead(&self) -> weforge_method::channel::store::Bead {
        let mut beads = self.store().open_escalations().unwrap();
        assert_eq!(beads.len(), 1);
        beads.remove(0)
    }
}

fn after<'a>(call: &'a [String], flag: &str) -> &'a str {
    let at = call.iter().position(|arg| arg == flag).expect(flag);
    &call[at + 1]
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_a_liaison_running_the_proposal_is_mailed_to_it_and_not_delivered() {
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);

    let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();

    assert_eq!(receipt.delivery.to_string(), "liaison");
    assert!(fixture.stub.requests().is_empty(), "the carrier is not run");
    assert_eq!(gc.mails().len(), 1, "{:?}", gc.calls());
    let bead = fixture.only_bead();
    assert_eq!(bead.id, receipt.bead);
    assert!(
        bead.meta_time("weforge.escalation.liaison_mailed_at")
            .is_some()
    );
    assert!(
        !bead.metadata.contains_key("weforge.escalation.pinged_at"),
        "a mail to the liaison is not a delivery"
    );
    assert!(
        !bead
            .metadata
            .contains_key("weforge.escalation.delivered_by")
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_no_liaison_the_proposal_is_delivered_at_once() {
    for sessions in [NO_SESSIONS, LIAISON_ASLEEP] {
        let fixture = Fixture::new();
        let gc = StubGc::new();
        gc.sessions(sessions);

        let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();

        assert_eq!(receipt.delivery, Delivery::Delivered, "{sessions}");
        assert_eq!(fixture.stub.requests().len(), 2, "{sessions}");
        assert!(gc.mails().is_empty(), "nothing is mailed to {sessions}");
        let bead = fixture.only_bead();
        assert!(bead.meta_time("weforge.escalation.pinged_at").is_some());
        assert!(
            !bead
                .metadata
                .contains_key("weforge.escalation.liaison_mailed_at")
        );
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_unreadable_session_list_is_no_liaison() {
    // No answer at all (gc fails), and answers that are not the sessions of a
    // `gc session list --json`: text, a bare list, another key, no list.
    let rows = r#"{"alias":"liaison","state":"active","closed":false}"#;
    let bare = format!("[{rows}]");
    let wrong = format!(r#"{{"rows":[{rows}]}}"#);
    for sessions in [
        None,
        Some(""),
        Some("not json"),
        Some(bare.as_str()),
        Some(wrong.as_str()),
        Some(r#"{"sessions":null}"#),
    ] {
        let fixture = Fixture::new();
        let gc = StubGc::new();
        if let Some(text) = sessions {
            gc.sessions(text);
        }

        let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();

        assert_eq!(receipt.delivery, Delivery::Delivered, "{sessions:?}");
        assert_eq!(fixture.stub.requests().len(), 2, "{sessions:?}");
        assert!(gc.mails().is_empty(), "{sessions:?}");
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_failed_mail_to_the_liaison_delivers_at_once() {
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);
    gc.mail_fails_saying("gc: the mail store is down");

    let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();

    assert_eq!(receipt.delivery, Delivery::Delivered);
    assert_eq!(gc.mails().len(), 1, "the mail was tried");
    assert_eq!(fixture.stub.requests().len(), 2);
    let bead = fixture.only_bead();
    assert!(bead.meta_time("weforge.escalation.pinged_at").is_some());
    assert!(
        !bead
            .metadata
            .contains_key("weforge.escalation.liaison_mailed_at"),
        "a mail that failed is not recorded"
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_delivered_while_the_mail_ran_is_not_delivered_again() {
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);
    gc.mail_loses_the_race_to_another_deliverer(&fixture.city.path);

    let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();

    assert_eq!(gc.mails().len(), 1, "the mail was tried");
    assert_eq!(receipt.delivery, Delivery::Delivered);
    assert!(
        fixture.stub.requests().is_empty(),
        "the carrier is not run for a proposal already delivered"
    );
    let bead = fixture.only_bead();
    assert_eq!(
        bead.meta_text("weforge.escalation.delivered_by").as_deref(),
        Some("watchdog"),
        "the first deliverer's record stands"
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_resend_does_not_mail_the_liaison_twice() {
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);

    let first = fixture.send_with_gc(&gc, &proposal()).unwrap();
    let again = fixture.send_with_gc(&gc, &proposal()).unwrap();

    assert_eq!(first.delivery.to_string(), "liaison");
    assert_eq!(again.delivery.to_string(), "liaison");
    assert_eq!(again.bead, first.bead, "the same bead");
    assert_eq!(gc.mails().len(), 1, "{:?}", gc.calls());
    assert!(fixture.stub.requests().is_empty());

    // Once the liaison is gone the resend does not mail it either; the
    // proposal it was left is the watchdog's to deliver at the bound.
    let gone = StubGc::new();
    gone.sessions(NO_SESSIONS);
    let third = fixture.send_with_gc(&gone, &proposal()).unwrap();
    assert_eq!(third.delivery.to_string(), "liaison");
    assert!(gone.mails().is_empty());
    assert!(fixture.stub.requests().is_empty());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_delivery_records_who_delivered() {
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(NO_SESSIONS);
    fixture.stub.answer_always(500);

    let queued = fixture.send_with_gc(&gc, &proposal()).unwrap();
    assert_eq!(queued.delivery, Delivery::Queued);
    let bead = fixture.only_bead();
    assert!(!bead.metadata.contains_key("weforge.escalation.pinged_at"));
    assert!(
        !bead
            .metadata
            .contains_key("weforge.escalation.delivered_by"),
        "a ping that failed delivered nothing"
    );

    fixture.stub.answer_always(200);
    let delivered = fixture.send_with_gc(&gc, &proposal()).unwrap();
    assert_eq!(delivered.delivery, Delivery::Delivered);
    let bead = fixture.only_bead();
    assert!(bead.meta_time("weforge.escalation.pinged_at").is_some());
    assert_eq!(
        bead.meta_text("weforge.escalation.delivered_by").as_deref(),
        Some("escalate")
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_mail_names_the_change_by_slug_and_carries_no_bead_id() {
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);

    let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();

    let mails = gc.mails();
    assert_eq!(mails.len(), 1, "{:?}", gc.calls());
    let mail = &mails[0];
    let city = fixture.city.path.display().to_string();
    assert_eq!(mail[..2], ["--city".to_string(), city.clone()]);
    assert_eq!(mail[2..5], ["mail", "send", "liaison"]);
    assert!(mail.contains(&"--notify".to_string()), "{mail:?}");

    let subject = after(mail, "-s");
    assert_eq!(subject, "Proposal: mayor-channel: Merge part 1a now.");
    let body = after(mail, "-m");
    assert!(body.contains("Merge part 1a now."), "{body}");
    assert!(
        body.contains("Part 1a is built"),
        "the whole proposal: {body}"
    );
    assert!(
        body.ends_with(&format!(
            "To find it: gc bd --city {city} list --label escalation --label mayor-channel"
        )),
        "{body}"
    );
    assert_eq!(
        after(mail, "--dedup"),
        format!("weforge-channel:mayor-channel:{}:liaison", now())
    );

    for arg in mail {
        assert!(!arg.contains(&receipt.bead), "the bead ID is in {arg}");
        assert!(!arg.contains(SECRET), "the ping URL is in {arg}");
    }
}

/// The city's settings file sets `proposal_deadline`.
fn deadline_line(city: &Path, deadline: &str) {
    write(
        &city.join("weforge.toml"),
        &format!("[autonomy]\nproposal_deadline = \"{deadline}\"\n"),
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn without_the_line_every_proposal_waits_and_says_so() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
    let asked = Proposal::from_tool(&serde_json::json!({
        "slug": "mayor-channel",
        "position": "Part 1b is built.",
        "proposal": "Merge it.",
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks."},
            {"label": "Wait", "tradeoff": "Costs a day."},
        ],
        "reason": "The review found nothing open.",
        "deadline_hours": 24,
        "deadline_reason": "The next part waits on it.",
    }))
    .unwrap();
    let receipt = fixture.send(&asked).unwrap();
    assert_eq!(receipt.deadline, None);
    assert!(receipt.no_line);
    assert!(
        receipt.deadline_text().contains("no proposal_deadline"),
        "{}",
        receipt.deadline_text()
    );
    let bead = &fixture.store().open_escalations().unwrap()[0];
    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(true));
    assert!(!bead.metadata.contains_key("weforge.escalation.deadline"));
    assert!(!bead.metadata.contains_key("weforge.escalation.remind_at"));
    assert!(
        !bead.description.contains("consent"),
        "{}",
        bead.description
    );
    assert!(
        bead.description.contains("waits for the operator"),
        "{}",
        bead.description
    );
    let preview = bead.description.lines().next().unwrap();
    assert!(preview.contains("waits for your answer"), "{preview}");
}

/// One change's proposal, asking for `hours` below the city's line where
/// given. Without them it is what a face passes on in a city with no line.
fn merge(hours: Option<i64>) -> Proposal {
    let mut arguments = serde_json::json!({
        "slug": "mayor-channel",
        "position": "Part 1b is built.",
        "proposal": "Merge it.",
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks."},
            {"label": "Wait", "tradeoff": "Costs a day."},
        ],
        "reason": "The review found nothing open.",
    });
    if let Some(hours) = hours {
        arguments["deadline_hours"] = json!(hours);
        arguments["deadline_reason"] = json!("The next part waits on it.");
    }
    Proposal::from_tool(&arguments).unwrap()
}

/// The text of the last proposal the carrier was given.
fn last_sent(fixture: &Fixture) -> String {
    fixture.stub.requests().pop().unwrap().body
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn repeated_after_the_line_is_taken_out_it_is_the_open_one_and_waits() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let first = fixture.send(&merge(Some(24))).unwrap();
    assert_eq!(first.deadline, Some(now().plus(24 * 3600)));
    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
    fixture.stub.answer_always(200);

    let again = fixture.send(&merge(None)).unwrap();

    assert_eq!(again.bead, first.bead);
    assert_eq!(fixture.store().open_escalations().unwrap().len(), 1);
    assert_eq!(again.deadline, None);
    assert!(again.no_line);
    assert_eq!(again.delivery, Delivery::Delivered);
    let sent = last_sent(&fixture);
    assert!(!sent.contains("consent"), "{sent}");
    assert!(sent.contains("waits for the operator"), "{sent}");
    // The watchdog passes it by this deadline if the line is put back.
    assert!(!sent.contains("never passes"), "{sent}");
    assert!(sent.contains("2026-11-08 18:00 UTC"), "{sent}");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn repeated_after_the_line_is_put_in_it_is_the_open_one_and_still_waits() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
    let first = fixture.send(&merge(None)).unwrap();
    deadline_line(&fixture.city.path, "72h");

    let again = fixture.send(&merge(Some(24))).unwrap();

    assert_eq!(again.bead, first.bead);
    let beads = fixture.store().open_escalations().unwrap();
    assert_eq!(beads.len(), 1);
    assert_eq!(again.deadline, None);
    assert!(!again.no_line);
    assert_eq!(again.deadline_text(), "none");
    let bead = &beads[0];
    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(true));
    assert!(!bead.metadata.contains_key("weforge.escalation.deadline"));
    assert!(!bead.metadata.contains_key("weforge.escalation.remind_at"));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn across_the_line_only_the_same_ask_is_the_open_one() {
    let fixture = Fixture::new();
    // Under one setting another deadline is another proposal.
    let shortened = fixture.send(&merge(Some(24))).unwrap();
    let whole = fixture.send(&merge(None)).unwrap();
    assert_ne!(whole.bead, shortened.bead);
    // One that waits on a hand is not the clocked one, whatever the setting.
    let mut hand = merge(None);
    hand.waits = true;
    hand.window = Window::None;
    let waits_on_a_hand = fixture.send(&hand).unwrap();
    assert_ne!(waits_on_a_hand.bead, shortened.bead);
    assert_ne!(waits_on_a_hand.bead, whole.bead);

    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
    let mut changed = merge(None);
    changed.position = "Part 1c is built.".into();
    fixture.send(&changed).unwrap();
    assert_eq!(fixture.store().open_escalations().unwrap().len(), 4);
    assert_eq!(fixture.send(&hand).unwrap().bead, waits_on_a_hand.bead);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn between_two_deadlines_the_line_no_longer_keeps_none_is_guessed() {
    let fixture = Fixture::new();
    let shortened = fixture.send(&merge(Some(24))).unwrap();
    let whole = fixture.send(&merge(None)).unwrap();
    // A bead an interrupted send left with no record hides neither.
    fixture
        .store()
        .create(&merge(None).title(), "mayor-channel", 1, "partial", None)
        .unwrap();
    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();

    // As a face passes it on in a city with no line: with no deadline asked.
    let error = send_with(&merge(None), &fixture.ctx(), &fixture.carrier()).unwrap_err();

    assert!(matches!(error, SendError::Ambiguous(_)), "{error:?}");
    let said = error.to_string();
    assert!(said.contains(&shortened.bead), "{said}");
    assert!(said.contains(&whole.bead), "{said}");
    assert_eq!(fixture.store().open_escalations().unwrap().len(), 3);

    // With one of them closed there is nothing left to tell apart.
    fixture.city.close(&whole.bead, "the other one is meant");
    assert_eq!(fixture.send(&merge(None)).unwrap().bead, shortened.bead);
}

/// The liaison's button on `bead`, and the text it sent.
fn pressed(fixture: &Fixture, bead: &str) -> (AlertOutcome, String) {
    let pushed = Alert {
        line: "This needs you.".into(),
        bead: Some(bead.into()),
        in_conversation: false,
    };
    let outcome = alert_with(&pushed, &fixture.ctx(), &fixture.carrier()).unwrap();
    (outcome, last_sent(fixture))
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_button_sends_the_proposal_as_it_stands_now() {
    // Its deadline was moved after the first try to send it.
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let queued = fixture.send(&merge(None)).unwrap();
    let moved = now().plus(96 * 3600);
    let key = format!("weforge.escalation.deadline={moved}");
    let update = ["update", &queued.bead, "--set-metadata", &key];
    fixture.city.bd_as("channel-test", &update);
    fixture.stub.answer_always(200);
    let (_, sent) = pressed(&fixture, &queued.bead);
    assert!(sent.contains("2026-11-11 18:00 UTC"), "{sent}");
    assert!(!sent.contains("2026-11-10 18:00 UTC"), "{sent}");

    // The city sets no deadline any more, so silence passes nothing.
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let queued = fixture.send(&merge(None)).unwrap();
    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
    fixture.stub.answer_always(200);
    let (_, sent) = pressed(&fixture, &queued.bead);
    assert!(
        sent.starts_with("From the liaison: This needs you."),
        "{sent}"
    );
    assert!(!sent.contains("consent"), "{sent}");
    assert!(sent.contains("waits for the operator"), "{sent}");
    assert!(!sent.contains("never passes"), "{sent}");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_with_no_record_or_no_deadline_stays_pending() {
    let fixture = Fixture::new();
    let alone = |bead: &str| {
        let line = "From the liaison: This needs you.".to_owned();
        assert_eq!(pressed(&fixture, bead), (AlertOutcome::LineAlone, line));
        let beads = fixture.store().open_escalations().unwrap();
        let bead = beads.iter().find(|open| open.id == bead).unwrap();
        assert!(!bead.metadata.contains_key("weforge.escalation.pinged_at"));
    };

    // As if the call died between the bead's creation and its metadata.
    let asked = merge(None);
    let stored = "Without an answer it passes by lazy consensus.";
    let half = fixture
        .store()
        .create(&asked.title(), "mayor-channel", 1, stored, None)
        .unwrap();
    alone(&half);

    // A repeat completes the record. With no deadline on it the watchdog has
    // nothing to pass it by.
    fixture.stub.answer_always(500);
    let again = fixture.send(&asked).unwrap();
    assert_eq!(again.bead, half);
    let unset = [
        "update",
        &half,
        "--unset-metadata",
        "weforge.escalation.deadline",
    ];
    fixture.city.bd_as("channel-test", &unset);
    fixture.stub.answer_always(200);
    alone(&half);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_the_line_the_deadline_is_the_line_s() {
    let fixture = Fixture::new();
    deadline_line(&fixture.city.path, "48h");
    let receipt = fixture.send(&proposal()).unwrap();
    assert_eq!(receipt.deadline, Some(now().plus(48 * 3600)));
    assert!(!receipt.no_line);
    let bead = &fixture.store().open_escalations().unwrap()[0];
    assert_eq!(
        bead.meta_time("weforge.escalation.remind_at"),
        Some(now().plus(32 * 3600))
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_mayor_shortens_to_no_less_than_24_hours() {
    let fixture = Fixture::new();
    let shortened = |hours: i64| {
        Proposal::from_tool(&serde_json::json!({
            "slug": "mayor-channel",
            "position": "Part 1b is built.",
            "proposal": "Merge it.",
            "options": [
                {"label": "Merge now", "tradeoff": "Unblocks."},
                {"label": "Wait", "tradeoff": "Costs a day."},
            ],
            "reason": "The review found nothing open.",
            "deadline_hours": hours,
            "deadline_reason": "The next part waits on it.",
        }))
    };
    assert!(shortened(23).is_err());
    let receipt = fixture.send(&shortened(24).unwrap()).unwrap();
    assert_eq!(receipt.deadline, Some(now().plus(24 * 3600)));
    let longer = fixture.send(&shortened(73).unwrap()).unwrap_err();
    assert!(matches!(longer, SendError::Invalid(_)), "{longer:?}");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_no_ping_file_a_proposal_is_recorded_and_nothing_pings() {
    let fixture = Fixture::new();
    let context = Context {
        ping_file: None,
        ..fixture.ctx()
    };
    let receipt = send(&proposal(), &context).unwrap();
    assert_eq!(receipt.delivery, Delivery::Recorded);
    let bead = &fixture.store().open_escalations().unwrap()[0];
    assert!(!bead.metadata.contains_key("weforge.escalation.pinged_at"));
    assert!(fixture.stub.requests().is_empty());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_variable_naming_a_deadline_changes_nothing() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
    let mut context = fixture.ctx();
    for name in [
        "WEFORGE_AUTONOMY_PROPOSAL_DEADLINE",
        "WEFORGE_CHANNEL_PROPOSAL_DEADLINE",
        "proposal_deadline",
    ] {
        context.env.insert(os(name), os("72h"));
    }
    let receipt = send(&proposal(), &context).unwrap();
    assert_eq!(receipt.deadline, None);
    assert!(receipt.no_line);
}

// The item's fields: the lapse, the retries of a recorded item and the day
// words.

/// [`proposal`]'s ask on one line, with `fields` over it.
fn item(fields: serde_json::Value) -> Proposal {
    let mut arguments = json!({
        "slug": "mayor-channel",
        "position": "Part 1a is built; Part 1b waits on its merge.",
        "proposal": "Merge part 1a now.",
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks 1b."},
            {"label": "Wait a day", "tradeoff": "Costs a day."},
        ],
        "reason": "The review found nothing open.",
    });
    for (key, value) in fields.as_object().unwrap() {
        arguments[key] = value.clone();
    }
    Proposal::from_tool(&arguments).unwrap()
}

fn time(text: &str) -> Utc {
    Utc::parse(text).unwrap()
}

const LAPSE: &str = "2026-11-20T09:30:00Z";
const AFTER_THE_LAPSE: &str = "2026-11-25T00:00:00Z";

impl Fixture {
    fn send_at(&self, proposal: &Proposal, now: Utc) -> Result<Receipt, SendError> {
        let context = Context { now, ..self.ctx() };
        send_with(proposal, &context, &self.carrier())
    }

    /// An open bead that records `record` as it was written, as an earlier
    /// send left it.
    fn recorded_bead(&self, ask: &Proposal, record: &str) -> String {
        let store = self.store();
        let id = store
            .create(&ask.title(), "mayor-channel", 1, "recorded", None)
            .unwrap();
        store
            .set_metadata(&id, &[("weforge.escalation.proposal", record)])
            .unwrap();
        id
    }
}

fn refused_field(error: SendError) -> String {
    match error {
        SendError::Invalid(invalid) => invalid.field,
        other => panic!("not a refusal: {other}"),
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_lapse_is_the_bead_s_due_date_and_the_fields_are_in_its_record() {
    let fixture = Fixture::new();
    let ask = item(json!({
        "needs": "word",
        "takes_minutes": 5,
        "cause": "decision",
        "lapses_at": LAPSE,
        "send_back": "The code: the city cannot read your phone.",
    }));

    let receipt = fixture.send(&ask).unwrap();

    assert_eq!(receipt.deadline, Some(now().plus(72 * 3600)));
    let bead = fixture.only_bead();
    assert_eq!(bead.due_at, Some(Ok(time(LAPSE))));
    assert_eq!(
        bead.meta_time("weforge.escalation.deadline"),
        receipt.deadline
    );
    let record: Proposal =
        serde_json::from_str(&bead.meta_text("weforge.escalation.proposal").unwrap()).unwrap();
    assert_eq!(
        record,
        Proposal {
            asked_hours: None,
            window: Window::Hours(72),
            ..ask
        }
    );
    let mut labels = bead.labels.clone();
    labels.sort();
    assert_eq!(labels, ["escalation", "mayor-channel"]);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_new_item_whose_lapse_is_past_or_before_its_deadline_creates_nothing() {
    let fixture = Fixture::new();
    for fields in [
        // The clock is at 2026-11-07T18:00:00Z, the deadline 72 hours on.
        json!({"lapses_at": "2026-11-07T18:00:00Z"}),
        json!({"lapses_at": "2026-11-10T17:59:59Z"}),
        json!({"lapses_at": "2026-11-06T00:00:00Z", "waits": true}),
    ] {
        let error = fixture.send(&item(fields.clone())).unwrap_err();
        assert_eq!(refused_field(error), "lapses_at", "{fields}");
    }
    assert!(fixture.store().open_escalations().unwrap().is_empty());
    assert!(fixture.stub.requests().is_empty());

    // A lapse at the deadline is not later than it, and one that waits has no
    // deadline to pass the lapse.
    fixture
        .send(&item(json!({"lapses_at": "2026-11-10T18:00:00Z"})))
        .unwrap();
    fixture
        .send(&item(
            json!({"lapses_at": "2026-11-08T00:00:00Z", "waits": true}),
        ))
        .unwrap();
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_no_line_a_lapse_inside_the_window_asked_for_is_no_refusal() {
    let fixture = Fixture::new();
    fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
    let receipt = fixture
        .send(&item(json!({"lapses_at": "2026-11-08T00:00:00Z"})))
        .unwrap();
    assert_eq!(receipt.deadline, None);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_retry_after_the_lapse_returns_the_item_and_sends_nothing() {
    let fixture = Fixture::new();
    let ask = item(json!({"lapses_at": LAPSE, "cause": "decision"}));
    let first = fixture.send(&ask).unwrap();
    let sent = fixture.stub.requests().len();

    let again = fixture.send_at(&ask, time(AFTER_THE_LAPSE)).unwrap();

    assert_eq!(again, first);
    assert_eq!(fixture.stub.requests().len(), sent);
    fixture.only_bead();
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_retry_keeps_a_deadline_and_a_due_date_that_were_moved() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let ask = item(json!({"lapses_at": LAPSE}));
    let first = fixture.send(&ask).unwrap();
    assert_eq!(first.delivery, Delivery::Queued);
    // The operator moves both, the lapse to before the deadline.
    let moved = "2026-11-12T00:00:00Z";
    let due = "2026-11-11T00:00:00Z";
    fixture
        .store()
        .set_metadata(&first.bead, &[("weforge.escalation.deadline", moved)])
        .unwrap();
    fixture
        .city
        .bd_as("channel-test", &["update", &first.bead, "--due", due]);
    fixture.stub.answer_always(200);

    let again = fixture.send(&ask).unwrap();

    assert_eq!(again.bead, first.bead);
    assert_eq!(again.delivery, Delivery::Delivered);
    // Silence would pass it after its lapse, so it is delivered waiting.
    assert_eq!(again.deadline, None);
    let bead = fixture.only_bead();
    assert_eq!(bead.meta_bool("weforge.escalation.waits"), Some(true));
    assert_eq!(
        bead.meta_time("weforge.escalation.deadline"),
        Some(time(moved))
    );
    assert_eq!(bead.due_at, Some(Ok(time(due))));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_interrupted_create_is_completed_with_its_due_date() {
    let fixture = Fixture::new();
    let ask = item(json!({"lapses_at": LAPSE}));
    let id = fixture
        .store()
        .create(
            &ask.title(),
            "mayor-channel",
            1,
            "partial",
            Some(time(LAPSE)),
        )
        .unwrap();

    let receipt = fixture.send(&ask).unwrap();

    assert_eq!(receipt.bead, id);
    let bead = fixture.only_bead();
    assert_eq!(bead.due_at, Some(Ok(time(LAPSE))));
    assert!(bead.meta_text("weforge.escalation.proposal").is_some());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_record_that_says_unclocked_is_the_same_item_and_is_not_rewritten() {
    let fixture = Fixture::new();
    let ask = item(json!({}));
    let old = serde_json::to_string(&ask.under(None).unwrap())
        .unwrap()
        .replace(r#""needs":"word""#, r#""unclocked":true"#);
    let id = fixture.recorded_bead(&ask, &old);
    fixture
        .store()
        .set_metadata(
            &id,
            &[("weforge.escalation.pinged_at", "2026-11-07T17:00:00Z")],
        )
        .unwrap();

    // With the line set, and with none.
    for lined in [true, false] {
        if !lined {
            fs::remove_file(fixture.city.path.join("weforge.toml")).unwrap();
        }
        let receipt = fixture.send(&ask).unwrap();
        assert_eq!(receipt.bead, id, "line: {lined}");
        assert_eq!(receipt.delivery, Delivery::Delivered);
        assert_eq!(receipt.deadline, None);
    }
    assert!(fixture.stub.requests().is_empty());
    let bead = fixture.only_bead();
    assert_eq!(
        bead.meta_text("weforge.escalation.proposal").as_deref(),
        Some(old.as_str())
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_word_asked_to_wait_is_not_the_clocked_item_of_the_same_text() {
    let fixture = Fixture::new();
    let clocked = fixture.send(&item(json!({}))).unwrap();
    let ask = item(json!({"needs": "word", "waits": true}));

    let waiting = fixture.send(&ask).unwrap();

    assert_ne!(waiting.bead, clocked.bead);
    assert_eq!(waiting.deadline, None);
    assert_eq!(fixture.send(&ask).unwrap().bead, waiting.bead);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_new_ask_that_names_a_relative_day_is_refused_and_creates_nothing() {
    let fixture = Fixture::new();
    let error = fixture
        .send(&item(json!({"proposal": "Merge part 1a today."})))
        .unwrap_err();

    assert!(error.to_string().contains("UTC date"), "{error}");
    assert_eq!(refused_field(error), "proposal");
    assert!(fixture.store().open_escalations().unwrap().is_empty());
    assert!(fixture.stub.requests().is_empty());

    // A position may name one.
    fixture
        .send(&item(json!({"position": "Part 1a is built today."})))
        .unwrap();
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_recorded_ask_that_names_a_relative_day_is_sent_again_as_it_stands() {
    let fixture = Fixture::new();
    let ask = item(json!({"proposal": "Merge part 1a today."}));
    let id = fixture.recorded_bead(&ask, &serde_json::to_string(&ask).unwrap());

    let receipt = fixture.send(&ask).unwrap();

    assert_eq!(receipt.bead, id);
    assert_eq!(receipt.delivery, Delivery::Delivered);
    assert!(last_sent(&fixture).contains("Merge part 1a today."));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_answer_goes_to_the_liaison_where_it_runs_and_else_the_mayor() {
    // Mailed to the running liaison: the mail and the stored text name it.
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);
    fixture.send_with_gc(&gc, &proposal()).unwrap();
    let body = after(&gc.mails()[0], "-m").to_string();
    assert!(body.contains("Tell the liaison:"), "{body}");
    let stored = fixture.only_bead().description;
    assert!(stored.contains("Tell the liaison:"), "{stored}");

    let delivered = |prepare: &dyn Fn(&StubGc)| {
        let fixture = Fixture::new();
        let gc = StubGc::new();
        prepare(&gc);
        let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();
        assert_eq!(receipt.delivery, Delivery::Delivered);
        last_sent(&fixture)
    };
    let sent = delivered(&|gc| gc.sessions(NO_SESSIONS));
    assert!(sent.contains("Tell the Mayor:"), "{sent}");

    // The mail failed and the liaison still runs.
    let sent = delivered(&|gc| {
        gc.sessions(LIAISON_RUNNING);
        gc.mail_fails_saying("gc: the mail store is down");
    });
    assert!(sent.contains("Tell the liaison:"), "{sent}");

    // It was gone by then.
    let sent = delivered(&|gc| {
        gc.sessions(LIAISON_RUNNING);
        gc.liaison_leaves_as_the_mail_fails();
    });
    assert!(sent.contains("Tell the Mayor:"), "{sent}");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_closed_before_it_could_be_delivered_is_not_sent() {
    let fixture = Fixture::new();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);
    gc.proposal_is_closed_as_the_mail_fails(&fixture.city.path);

    let receipt = fixture.send_with_gc(&gc, &proposal()).unwrap();

    assert_eq!(gc.mails().len(), 1, "the mail was tried");
    assert_eq!(receipt.delivery, Delivery::Recorded);
    assert!(fixture.stub.requests().is_empty(), "nothing is sent");
    assert!(fixture.store().open_escalations().unwrap().is_empty());
}

/// A queued item whose due date was then moved, with a second proposal opened
/// beside it, and the carrier answering again.
fn queued_and_moved(fixture: &Fixture, ask: &Proposal) -> String {
    fixture.stub.answer_always(500);
    let first = fixture.send(ask).unwrap();
    assert_eq!(first.delivery, Delivery::Queued);
    fixture.city.bd_as(
        "channel-test",
        &["update", &first.bead, "--due", "2026-11-18T00:00:00Z"],
    );
    fixture.send(&waiting()).unwrap();
    fixture.stub.answer_always(200);
    first.bead
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn what_is_sent_reads_the_due_date_and_the_count_as_they_stand() {
    let ask = item(json!({"lapses_at": LAPSE}));

    // Sent again by the Mayor.
    let fixture = Fixture::new();
    queued_and_moved(&fixture, &ask);
    fixture.send(&ask).unwrap();
    let sent = last_sent(&fixture);
    assert!(sent.contains("Lapses: 2026-11-18 00:00 UTC."), "{sent}");
    assert!(
        sent.lines().next().unwrap().ends_with("| 2 open)"),
        "{sent}"
    );

    // Pressed by the liaison, to whom the answer goes.
    let fixture = Fixture::new();
    let bead = queued_and_moved(&fixture, &ask);
    let (_, sent) = pressed(&fixture, &bead);
    assert!(sent.contains("Lapses: 2026-11-18 00:00 UTC."), "{sent}");
    assert!(sent.contains("| 2 open)"), "{sent}");
    assert!(sent.contains("Tell the liaison:"), "{sent}");
}

/// The liaison records, `hours` after the send, that it put the proposal on
/// `bead` to the operator in conversation.
fn told(fixture: &Fixture, bead: &str, hours: u64) -> AlertOutcome {
    let alert = Alert {
        line: "This needs you.".into(),
        bead: Some(bead.into()),
        in_conversation: true,
    };
    let context = Context {
        now: now().plus(hours * 3600),
        ..fixture.ctx()
    };
    alert_with(&alert, &context, &fixture.carrier()).unwrap()
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_resend_after_a_delay_stamps_a_whole_window_with_its_delivery() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    fixture.send(&merge(Some(24))).unwrap();
    fixture.stub.answer_always(200);
    let later = Context {
        now: now().plus(2 * 3600),
        ..fixture.ctx()
    };

    let receipt = send_with(&merge(Some(24)), &later, &fixture.carrier()).unwrap();

    let deadline = now().plus(26 * 3600);
    assert_eq!(receipt.delivery, Delivery::Delivered);
    assert_eq!(receipt.deadline, Some(deadline));
    let bead = fixture.only_bead();
    assert_eq!(
        bead.meta_time("weforge.escalation.deadline"),
        Some(deadline)
    );
    assert_eq!(
        bead.meta_time("weforge.escalation.remind_at"),
        Some(now().plus(18 * 3600))
    );
    let sent = last_sent(&fixture);
    assert!(sent.contains("2026-11-08 20:00 UTC"), "{sent}");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_conversation_receipt_keeps_gives_back_or_gives_up_the_clock() {
    // The hours after the send, what is answered, the deadline then on the
    // bead and whether it now waits.
    for (hours, outcome, deadline, waits) in [
        (1, AlertOutcome::InConversation, 72, false),
        (48, AlertOutcome::InConversation, 72, false),
        (
            60,
            AlertOutcome::ConversationRenewed {
                deadline: now().plus(132 * 3600),
            },
            132,
            false,
        ),
        (72, AlertOutcome::ConversationWaits, 72, true),
    ] {
        let fixture = Fixture::new();
        fixture.stub.answer_always(500);
        let queued = fixture.send(&merge(None)).unwrap();

        assert_eq!(told(&fixture, &queued.bead, hours), outcome, "{hours} h");

        let bead = fixture.only_bead();
        assert_eq!(
            bead.meta_time("weforge.escalation.deadline"),
            Some(now().plus(deadline * 3600)),
            "{hours} h"
        );
        assert_eq!(
            bead.meta_bool("weforge.escalation.waits"),
            Some(waits),
            "{hours} h"
        );
        assert_eq!(
            bead.meta_time("weforge.escalation.pinged_at"),
            Some(now().plus(hours * 3600))
        );
        assert_eq!(
            bead.meta_text("weforge.escalation.delivered_by").as_deref(),
            Some("conversation")
        );
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn what_has_lapsed_is_not_sent_for_the_first_time() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let asked = item(json!({"lapses_at": "2026-11-10T18:00:00Z"}));
    let queued = fixture.send(&asked).unwrap();
    fixture.stub.answer_always(200);
    let before = fixture.stub.requests().len();
    let later = Context {
        now: now().plus(73 * 3600),
        ..fixture.ctx()
    };

    let receipt = send_with(&asked, &later, &fixture.carrier()).unwrap();

    assert_eq!(receipt.delivery, Delivery::Recorded);
    assert_eq!(fixture.stub.requests().len(), before);
    let pushed = Alert {
        line: "This needs you.".into(),
        bead: Some(queued.bead.clone()),
        in_conversation: false,
    };
    let outcome = alert_with(&pushed, &later, &fixture.carrier()).unwrap();
    assert_eq!(outcome, AlertOutcome::LineAlone);
    let bead = fixture.only_bead();
    assert!(!bead.metadata.contains_key("weforge.escalation.pinged_at"));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_retry_after_the_lapse_mails_no_liaison_about_what_was_never_delivered() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let asked = item(json!({"lapses_at": "2026-11-10T18:00:00Z"}));
    fixture.send(&asked).unwrap();
    let before = fixture.stub.requests().len();
    let gc = StubGc::new();
    gc.sessions(LIAISON_RUNNING);
    let later = Context {
        now: now().plus(73 * 3600),
        ..fixture.ctx()
    };

    let receipt = send_with(&asked, &gc.first_on_path(later), &fixture.carrier()).unwrap();

    assert_eq!(receipt.delivery, Delivery::Recorded);
    assert!(gc.mails().is_empty(), "{:?}", gc.calls());
    assert_eq!(fixture.stub.requests().len(), before);
    let bead = fixture.only_bead();
    assert!(
        !bead
            .metadata
            .contains_key("weforge.escalation.liaison_mailed_at")
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_conversation_receipt_is_refused_where_the_due_date_is_not_a_time() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let queued = fixture
        .send(&item(json!({"lapses_at": "2026-11-20T09:30:00Z"})))
        .unwrap();
    // The real `bd`, but every due date it lists reads as a word.
    let mut context = fixture.ctx();
    let path = context.env[&os("PATH")].clone();
    let real = std::env::split_paths(&path)
        .map(|dir| dir.join("bd"))
        .find(|bd| bd.is_file())
        .expect("bd on PATH");
    let double = TempDir::new().unwrap();
    support::stand_in(
        &double.path().join("bd"),
        &format!(
            "#!/bin/sh\nout=$('{}' \"$@\") || exit $?\nprintf '%s\\n' \"$out\" | sed 's/\"due_at\": *\"[^\"]*\"/\"due_at\": \"soon\"/g'\n",
            real.display()
        ),
    );
    let path = std::env::join_paths(
        std::iter::once(double.path().to_path_buf()).chain(std::env::split_paths(&path)),
    )
    .unwrap();
    context.env.insert(os("PATH"), path);
    let told = Alert {
        line: "This needs you.".into(),
        bead: Some(queued.bead.clone()),
        in_conversation: true,
    };

    let error = alert_with(&told, &context, &fixture.carrier()).unwrap_err();

    assert!(error.to_string().contains("is not a time"), "{error}");
    let bead = fixture.only_bead();
    assert!(!bead.metadata.contains_key("weforge.escalation.pinged_at"));
    assert!(
        !bead
            .metadata
            .contains_key("weforge.escalation.delivered_by")
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_answered_proposal_is_not_rung_by_a_resend_or_by_the_button() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let queued = fixture.send(&proposal()).unwrap();
    assert_eq!(queued.delivery, Delivery::Queued);
    fixture.stub.answer_always(200);
    let sent = fixture.stub.requests().len();
    let button = Alert {
        line: "This needs you.".into(),
        bead: Some(queued.bead.clone()),
        in_conversation: false,
    };
    let push = || alert_with(&button, &fixture.ctx(), &fixture.carrier()).unwrap();

    // The liaison's own note is no answer to what it rings for.
    fixture
        .city
        .comment(&queued.bead, "liaison", "Ringing now.");
    fixture
        .city
        .comment(&queued.bead, "pentaxis93", "Not yet, why?");
    assert_eq!(push(), AlertOutcome::Answered);
    let again = fixture.send(&proposal()).unwrap();
    assert_eq!(again.delivery, Delivery::Recorded);
    assert_eq!(fixture.stub.requests().len(), sent);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_button_waits_its_turn_and_rings_no_proposal_delivered_meanwhile() {
    let fixture = Fixture::new();
    fixture.stub.answer_always(500);
    let queued = fixture.send(&proposal()).unwrap();
    fixture.stub.answer_always(200);
    let sent = fixture.stub.requests().len();
    fixture
        .city
        .comment(&queued.bead, "liaison", "Ringing now.");
    let button = Alert {
        line: "This needs you.".into(),
        bead: Some(queued.bead.clone()),
        in_conversation: false,
    };
    let dir = fixture.city.path.join(".gc/runtime/packs/weforge-method");
    fs::create_dir_all(&dir).unwrap();
    let turn = fs::File::create(dir.join("proposals.lock")).unwrap();
    turn.lock().unwrap();

    let outcome = std::thread::scope(|scope| {
        let pushed =
            scope.spawn(|| alert_with(&button, &fixture.ctx(), &fixture.carrier()).unwrap());
        std::thread::sleep(Duration::from_secs(3));
        assert!(!pushed.is_finished(), "it did not wait its turn");
        assert_eq!(fixture.stub.requests().len(), sent);
        // Another sender delivers it in its turn.
        fixture
            .store()
            .set_metadata(
                &queued.bead,
                &[("weforge.escalation.pinged_at", "2026-11-07T18:00:00Z")],
            )
            .unwrap();
        drop(turn);
        pushed.join().unwrap()
    });

    assert!(
        matches!(outcome, AlertOutcome::Already { .. }),
        "{outcome:?}"
    );
    assert_eq!(fixture.stub.requests().len(), sent);
}
