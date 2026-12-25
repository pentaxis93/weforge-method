//! The watchdog's condition 3, the first half of the lifecycle's clock: the
//! operator's answers reported to the Mayor, a proposal whose ping failed
//! delivered, and the escalation check kept up between proposals. The store
//! is a real embedded one; `gc` is the test double in answers mode (strict:
//! every mail the watchdog sends is in the fixture), and the dead-man's check
//! and the escalation check are two `StubEndpoint`s.

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::{Map, Value, json};
use support::{Harness, RealCity, StubEndpoint, Supervisor};
use weforge_method::channel::carrier::Healthchecks;
use weforge_method::channel::message::{
    Choice, CommandArgs, Proposal, Rendering, Window, render, render_reminder,
};
use weforge_method::channel::store::{Bead, Store};
use weforge_method::channel::{
    ACKNOWLEDGED_AT, CLOSED_BY, Context, DEADLINE, DELIVERED_BY, Delivery, LIAISON_MAILED_AT,
    PASSED_MAILED_AT, PINGED_AT, REMIND_AT, REMINDED_AT, REPORTED_THROUGH, SENT_AT, WAITS,
    send_with,
};
use weforge_method::clock::Utc;

const NOW: &str = "2026-11-07T18:00:00Z";
const DEAD_MAN_SECRET: &str = "dead-man-secret-path";
const CARRIER_SECRET: &str = "escalation-secret-path";
const SLUG: &str = "mayor-channel";

fn now() -> Utc {
    Utc::parse(NOW).unwrap()
}

fn proposal(slug: &str, first_line: &str) -> Proposal {
    Proposal::from_tool(&json!({
        "slug": slug,
        "position": "Part 1b is built.",
        "proposal": format!("{first_line}\nIt changes no public contract."),
        "options": [
            {"label": "Merge now", "tradeoff": "Unblocks the next part."},
            {"label": "Wait a day", "tradeoff": "Costs a day."},
        ],
        "reason": "The review found nothing open.",
    }))
    .unwrap()
}

struct Outcome {
    code: i32,
    stdout: String,
    stderr: String,
}

impl Outcome {
    /// The line of condition 3.
    fn escalations(&self) -> &str {
        self.stdout
            .lines()
            .find(|line| line.starts_with("3. "))
            .unwrap_or_else(|| panic!("no line for condition 3 in {:?}", self.stdout))
    }
}

/// One mail the watchdog is expected to send.
struct Mail {
    bead: String,
    slug: String,
    first_line: String,
    /// `(time, kind, text)`, oldest first; the kind is `comment by <author>`
    /// or `closed`.
    events: Vec<(Utc, String, String)>,
}

impl Mail {
    fn subject(&self) -> String {
        format!("weforge-watchdog: {}: the proposal was answered", self.slug)
    }

    fn body(&self, city: &Path) -> String {
        let mut body = format!(
            "The proposal of {} was answered: {}\n\n",
            self.slug, self.first_line
        );
        for (at, kind, text) in &self.events {
            body.push_str(&format!("{at} {kind}: {text}\n"));
        }
        body.push_str(&format!(
            "\nTo find it: gc bd --city {} list --label escalation --label {}\n(add --all if it is closed)\n",
            city.display(),
            self.slug
        ));
        body
    }

    fn key(&self) -> String {
        let newest = self.events.iter().map(|event| event.0).max().unwrap();
        format!("weforge-watchdog:{}:report:{newest}", self.bead)
    }
}

/// The mail that says a proposal passed.
struct Passed {
    bead: String,
    slug: String,
    first_line: String,
    deadline: Utc,
}

impl Passed {
    fn subject(&self) -> String {
        format!(
            "weforge-watchdog: {}: the proposal passed by lazy consensus",
            self.slug
        )
    }

    fn body(&self, city: &Path) -> String {
        format!(
            "The proposal of {} passed by lazy consensus: {}\n\nSilence became consent at {}.\n\nTo find it: gc bd --city {} list --label escalation --label {}\n",
            self.slug,
            self.first_line,
            self.deadline,
            city.display(),
            self.slug
        )
    }

    fn key(&self) -> String {
        format!("weforge-watchdog:{}:passed", self.bead)
    }
}

struct Life {
    h: Harness,
    city: RealCity,
    dead_man: StubEndpoint,
    carrier: StubEndpoint,
    dead_man_file: PathBuf,
    carrier_file: PathBuf,
    state: PathBuf,
    /// `WEFORGE_NOW` of the next run.
    clock: Utc,
    answers: Map<String, Value>,
    /// Variables the next runs set in the watchdog's environment.
    settings: Vec<(String, String)>,
    /// The supervisor's API, which says the city is ready.
    supervisor: Supervisor,
}

impl Life {
    fn new() -> Life {
        let h = Harness::new();
        h.link("gc");
        let root = h.root.path().canonicalize().unwrap();
        let dead_man = StubEndpoint::new();
        let carrier = StubEndpoint::new();
        fs::create_dir_all(root.join("dead-man")).unwrap();
        fs::create_dir_all(root.join("carrier")).unwrap();
        let dead_man_file = dead_man.ping_file(&root.join("dead-man"), DEAD_MAN_SECRET);
        let carrier_file = carrier.ping_file(&root.join("carrier"), CARRIER_SECRET);
        let city = RealCity::new();
        fs::write(
            city.path.join("weforge.toml"),
            "[autonomy]\nproposal_deadline = \"72h\"\n",
        )
        .unwrap();
        // The pack's own directory in the city; the order is given the one a
        // pinned cache names, which each move of the pin changes.
        let state = city.path.join(".gc/runtime/packs/weforge-method");
        fs::create_dir_all(&state).unwrap();
        Life {
            h,
            city,
            dead_man,
            carrier,
            dead_man_file,
            carrier_file,
            state,
            clock: now(),
            answers: Map::new(),
            settings: Vec::new(),
            supervisor: Supervisor::new(&root),
        }
    }

    /// The next runs are `secs` after the proposals were sent.
    fn after(&mut self, secs: u64) {
        self.clock = now().plus(secs);
    }

    fn store(&self) -> Store {
        Store::new(&self.city.path, &self.city.env)
    }

    /// A send, as the Mayor's tool does it, with a millisecond between the
    /// pings; the carrier answers `status` meanwhile.
    fn send(&self, proposal: &Proposal, status: u16) -> Delivery {
        self.carrier.answer_always(status);
        let context = Context {
            city: self.city.path.clone(),
            ping_file: Some(self.carrier_file.clone()),
            env: self.city.env.clone(),
            now: now(),
        };
        let carrier = Healthchecks {
            ping_file: self.carrier_file.clone(),
            env: self.city.env.clone(),
            pause: Duration::from_millis(1),
            deadline: None,
        };
        let receipt = send_with(proposal, &context, &carrier).unwrap();
        self.carrier.answer_always(200);
        receipt.delivery
    }

    fn open_beads(&self) -> Vec<Bead> {
        self.store().open_escalations().unwrap()
    }

    fn bead_for(&self, slug: &str) -> Bead {
        self.open_beads()
            .into_iter()
            .find(|bead| bead.labels.contains(&slug.to_string()))
            .unwrap_or_else(|| panic!("no open escalation for {slug}"))
    }

    fn closed_bead_for(&self, slug: &str) -> Bead {
        self.store()
            .closed_escalations_since(Utc(0))
            .unwrap()
            .into_iter()
            .find(|bead| bead.labels.contains(&slug.to_string()))
            .unwrap_or_else(|| panic!("no closed escalation for {slug}"))
    }

    /// Answer `gc --city <city> <args>` once.
    fn gc(&mut self, args: &[&str], stdout: &str, code: i64) {
        let mut full = vec!["--city".to_string(), self.city.path.display().to_string()];
        full.extend(args.iter().map(|arg| arg.to_string()));
        let key = serde_json::to_string(&json!(["gc", full])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout, "code": code}));
    }

    /// Conditions 1, 2 and 4 hold.
    fn healthy(&mut self) {
        self.healthy_with(&[]);
    }

    /// Conditions 1, 2 and 4 hold, and the session list holds `others` beside
    /// the Mayor's session.
    fn healthy_with(&mut self, others: &[Value]) {
        let mut rows = vec![
            json!({"template": "mayor", "alias": "mayor", "state": "active", "closed": false}),
        ];
        rows.extend(others.iter().cloned());
        let sessions = json!({ "sessions": rows });
        self.healthy_sessions(&sessions.to_string(), 0);
    }

    /// The rest of the healthy fixture, with `gc session list --json`
    /// answering `stdout` and exiting `code`. The sweep's last run completed
    /// at the test's clock, so condition 4 holds however far that has moved.
    fn healthy_sessions(&mut self, stdout: &str, code: i64) {
        let sweep = json!({"last_complete": self.clock.to_string()});
        fs::write(self.state.join("wake-sweep.json"), sweep.to_string()).unwrap();
        self.gc(&["session", "list", "--json"], stdout, code);
        self.gc(
            &["mail", "inbox", "mayor", "--json"],
            &json!({"messages": []}).to_string(),
            0,
        );
        self.gc(&["bd", "list", "-n", "1"], "", 0);
        self.gc(
            &["order", "list", "--json"],
            &json!({"orders": [{"name": "reaper", "enabled": true}]}).to_string(),
            0,
        );
    }

    /// This mail is expected, once.
    fn expect_mail(&mut self, mail: &Mail) {
        let subject = mail.subject();
        let body = mail.body(&self.city.path);
        let key = mail.key();
        self.gc(
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "-s",
                &subject,
                "-m",
                &body,
                "--dedup",
                &key,
            ],
            "",
            0,
        );
    }

    /// This pass mail is expected, once.
    fn expect_passed(&mut self, mail: &Passed) {
        let subject = mail.subject();
        let body = mail.body(&self.city.path);
        let key = mail.key();
        self.gc(
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "-s",
                &subject,
                "-m",
                &body,
                "--dedup",
                &key,
            ],
            "",
            0,
        );
    }

    /// A run in which nothing but the healthy conditions, these report
    /// mails and these pass mails happen.
    fn run_with_mails(&mut self, reports: &[&Mail], passes: &[&Passed]) -> Outcome {
        self.healthy();
        for mail in reports {
            self.expect_mail(mail);
        }
        for mail in passes {
            self.expect_passed(mail);
        }
        self.run()
    }

    /// The watchdog run over the fixture built so far.
    fn run(&mut self) -> Outcome {
        self.run_with(&self.carrier_file.clone())
    }

    fn run_with(&mut self, carrier_file: &Path) -> Outcome {
        let fixture = self.h.root.path().join("answers.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        self.answers.clear();
        let mut env = self.h.env();
        env.insert("HOME".into(), self.city.path.display().to_string());
        env.insert("GC_CITY".into(), self.city.path.display().to_string());
        env.insert("GC_HOME".into(), self.supervisor.home.display().to_string());
        env.insert(
            "GC_PACK_STATE_DIR".into(),
            self.city
                .path
                .join(".gc/runtime/packs")
                .join("d".repeat(64))
                .display()
                .to_string(),
        );
        env.insert("BEADS_ACTOR".into(), "order:watchdog".into());
        env.insert(
            "WEFORGE_WATCHDOG_CITY_PING".into(),
            self.dead_man_file.display().to_string(),
        );
        env.insert(
            "WEFORGE_CHANNEL_ESCALATION_PING".into(),
            carrier_file.display().to_string(),
        );
        env.insert("WEFORGE_NOW".into(), self.clock.to_string());
        for (name, value) in &self.settings {
            env.insert(name.into(), value.into());
        }
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        let output = Command::new(env!("CARGO_BIN_EXE_weforge-watchdog"))
            .current_dir(&self.city.path)
            .env_clear()
            .envs(&env)
            .output()
            .unwrap();
        Outcome {
            code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
    }

    /// A run in which nothing but the healthy conditions and these mails
    /// happen.
    fn run_expecting(&mut self, mails: &[&Mail]) -> Outcome {
        self.healthy();
        for mail in mails {
            self.expect_mail(mail);
        }
        self.run()
    }

    /// The mails the double has seen, as `(subject, body)`.
    fn mails_sent(&self) -> Vec<(String, String)> {
        self.h
            .calls()
            .iter()
            .filter_map(|call| {
                let argv: Vec<&str> = call["argv"]
                    .as_array()?
                    .iter()
                    .filter_map(Value::as_str)
                    .collect();
                if !argv.windows(2).any(|pair| pair == ["mail", "send"]) {
                    return None;
                }
                let after = |flag: &str| {
                    argv.iter()
                        .position(|arg| *arg == flag)
                        .and_then(|at| argv.get(at + 1))
                        .map(|text| text.to_string())
                };
                Some((after("-s")?, after("-m")?))
            })
            .collect()
    }

    fn dead_man_paths(&self) -> Vec<String> {
        self.dead_man
            .requests()
            .into_iter()
            .map(|request| request.path)
            .collect()
    }

    fn carrier_paths(&self) -> Vec<String> {
        self.carrier
            .requests()
            .into_iter()
            .map(|request| request.path)
            .collect()
    }

    fn state_file(&self) -> Map<String, Value> {
        match fs::read_to_string(self.state.join("watchdog.json")) {
            Ok(text) => serde_json::from_str(&text).unwrap(),
            Err(_) => Map::new(),
        }
    }

    /// Everything the program said or pinged, to be searched for a secret.
    fn everything(&self, outcome: &Outcome) -> String {
        let mut text = format!("{}{}", outcome.stdout, outcome.stderr);
        for request in self.dead_man.requests() {
            text.push_str(&request.body);
        }
        text
    }
}

fn success() -> String {
    format!("/ping/{CARRIER_SECRET}")
}

fn fail() -> String {
    format!("/ping/{CARRIER_SECRET}/fail")
}

fn assert_held(outcome: &Outcome) {
    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    assert!(
        outcome.escalations().ends_with(": held"),
        "{}",
        outcome.escalations()
    );
}

/// The comment on `bead` that says `author_text`, as a mail event naming its
/// author.
fn comment_event(life: &Life, bead: &str, author_text: &str) -> (Utc, String, String) {
    let comment = life
        .store()
        .comments(bead)
        .unwrap()
        .into_iter()
        .find(|comment| comment.text == author_text)
        .unwrap_or_else(|| panic!("no comment {author_text:?}"));
    (
        comment.created_at,
        format!("comment by {}", comment.author),
        comment.text,
    )
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_no_escalation_the_carrier_gets_one_success_ping_and_nothing_else() {
    let mut life = Life::new();
    let outcome = life.run_expecting(&[]);
    assert_held(&outcome);
    assert_eq!(life.carrier_paths(), vec![success()]);
    assert_eq!(
        life.dead_man_paths(),
        vec![format!("/ping/{DEAD_MAN_SECRET}")]
    );

    // And every run keeps it up.
    let again = life.run_expecting(&[]);
    assert_held(&again);
    assert_eq!(life.carrier_paths(), vec![success(), success()]);
    assert_eq!(
        life.state_file().get("last_run").and_then(Value::as_str),
        Some(NOW)
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_bead_whose_ping_failed_is_delivered_and_marked_and_the_carrier_is_not_kept_quiet() {
    let mut life = Life::new();
    let delivery = life.send(&proposal(SLUG, "Merge part 1b now."), 500);
    assert_eq!(delivery, Delivery::Queued);
    let bead = life.bead_for(SLUG);
    assert!(bead.meta_time(PINGED_AT).is_none());
    let before = life.carrier.requests().len();

    let outcome = life.run_expecting(&[]);
    assert_held(&outcome);

    let requests = life.carrier.requests();
    let sent = &requests[before..];
    assert_eq!(sent.len(), 2, "success then /fail, no quiet ping: {sent:?}");
    assert_eq!(sent[0].path, success());
    assert_eq!(sent[0].body, "");
    assert_eq!(sent[1].path, fail());
    assert_eq!(sent[1].body, bead.description);
    assert_eq!(life.bead_for(SLUG).meta_time(PINGED_AT), Some(now()));

    // Delivered once: the next run pings nothing while the bead is open.
    let again = life.run_expecting(&[]);
    assert_held(&again);
    assert_eq!(life.carrier.requests().len(), before + 2);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_operators_comment_is_mailed_once_and_the_mayors_and_orders_are_not() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    life.city.comment(&bead.id, "mayor", "Noted, waiting.");
    life.city
        .comment(&bead.id, "order:watchdog", "A reminder went out.");
    life.city.comment(
        &bead.id,
        "pentaxis93",
        "Go with the second option: it costs a day.",
    );

    let event = comment_event(
        &life,
        &bead.id,
        "Go with the second option: it costs a day.",
    );
    let mail = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![event.clone()],
    };
    let outcome = life.run_expecting(&[&mail]);
    assert_held(&outcome);
    assert_eq!(life.mails_sent().len(), 1);
    let (subject, body) = &life.mails_sent()[0];
    assert_eq!(subject, &mail.subject());
    assert!(body.contains("Go with the second option: it costs a day."));
    assert!(!body.contains("Noted, waiting."));
    assert!(!body.contains("A reminder went out."));
    assert_eq!(
        life.bead_for(SLUG).meta_time(REPORTED_THROUGH),
        Some(event.0)
    );

    // The next run has nothing to say: the strict double would refuse a mail.
    let again = life.run_expecting(&[]);
    assert_held(&again);
    assert_eq!(life.mails_sent().len(), 1);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_comment_after_the_report_is_reported_in_its_turn() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    life.city.comment(&bead.id, "pentaxis93", "First thought.");
    let first = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(&life, &bead.id, "First thought.")],
    };
    assert_held(&life.run_expecting(&[&first]));

    // bd stamps seconds; leave one so that the second comment is newer.
    std::thread::sleep(Duration::from_millis(1100));
    life.city.comment(&bead.id, "pentaxis93", "Second thought.");
    let second = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(&life, &bead.id, "Second thought.")],
    };
    assert_held(&life.run_expecting(&[&second]));
    assert_eq!(life.mails_sent().len(), 2);
    assert!(!life.mails_sent()[1].1.contains("First thought."));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_close_without_closed_by_is_mailed_once() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    life.city.close(&bead.id, "Merge now; I read the review.");

    let closed = life.closed_bead_for(SLUG);
    let mail = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![(
            closed.closed_at.unwrap(),
            "closed".to_string(),
            closed.close_reason.clone().unwrap(),
        )],
    };
    let outcome = life.run_expecting(&[&mail]);
    assert_held(&outcome);
    assert_eq!(life.mails_sent().len(), 1);
    assert!(
        life.mails_sent()[0]
            .1
            .contains("Merge now; I read the review.")
    );
    assert_eq!(
        life.closed_bead_for(SLUG).meta_time(REPORTED_THROUGH),
        closed.closed_at
    );

    let again = life.run_expecting(&[]);
    assert_held(&again);
    assert_eq!(life.mails_sent().len(), 1);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_close_after_closed_by_mayor_is_not_mailed_and_the_quiet_ping_resumes() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let before = life.carrier.requests().len();

    // Open: no quiet ping.
    assert_held(&life.run_expecting(&[]));
    assert_eq!(life.carrier.requests().len(), before);

    let bead = life.bead_for(SLUG);
    life.store()
        .set_metadata(&bead.id, &[(CLOSED_BY, "mayor")])
        .unwrap();
    life.city.close(&bead.id, "Settled: merged.");

    let outcome = life.run_expecting(&[]);
    assert_held(&outcome);
    assert!(life.mails_sent().is_empty());
    let requests = life.carrier.requests();
    assert_eq!(requests.len(), before + 1, "the quiet ping resumes");
    assert_eq!(requests[before].path, success());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_the_state_file_removed_nothing_is_reported_twice() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    life.send(&proposal("other-change", "Merge part 2 now."), 200);
    let commented = life.bead_for(SLUG);
    life.city.comment(&commented.id, "pentaxis93", "Go ahead.");
    let closed_bead = life.bead_for("other-change");
    life.city.close(&closed_bead.id, "Not now.");

    let comment_mail = Mail {
        bead: commented.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(&life, &commented.id, "Go ahead.")],
    };
    let closed = life.closed_bead_for("other-change");
    let close_mail = Mail {
        bead: closed_bead.id.clone(),
        slug: "other-change".into(),
        first_line: "Merge part 2 now.".into(),
        events: vec![(
            closed.closed_at.unwrap(),
            "closed".to_string(),
            closed.close_reason.clone().unwrap(),
        )],
    };
    assert_held(&life.run_expecting(&[&comment_mail, &close_mail]));
    assert_eq!(life.mails_sent().len(), 2);

    fs::remove_file(life.state.join("watchdog.json")).unwrap();
    let outcome = life.run_expecting(&[]);
    assert_held(&outcome);
    assert_eq!(life.mails_sent().len(), 2);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn no_mail_line_or_ping_holds_a_secret_or_a_bead_id() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    life.city.comment(&bead.id, "pentaxis93", "Go ahead.");
    let mail = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(&life, &bead.id, "Go ahead.")],
    };
    let outcome = life.run_expecting(&[&mail]);
    assert_held(&outcome);

    for (subject, body) in life.mails_sent() {
        for text in [&subject, &body] {
            assert!(!text.contains(&bead.id), "{text}");
            assert!(!text.contains(CARRIER_SECRET), "{text}");
            assert!(!text.contains(DEAD_MAN_SECRET), "{text}");
        }
    }
    let everything = life.everything(&outcome);
    assert!(!everything.contains(&bead.id), "{everything}");
    assert!(!everything.contains(CARRIER_SECRET));
    assert!(!everything.contains(DEAD_MAN_SECRET));
    for request in life.carrier.requests() {
        assert!(!request.body.contains(&bead.id), "{}", request.body);
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_mail_that_fails_fails_the_condition_by_slug_and_step_and_the_other_beads_are_handled() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    life.send(&proposal("other-change", "Merge part 2 now."), 500);
    let commented = life.bead_for(SLUG);
    life.city.comment(&commented.id, "pentaxis93", "Go ahead.");
    let before = life.carrier.requests().len();

    // No mail is expected: the double refuses the one the watchdog sends.
    let outcome = life.run_expecting(&[]);
    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    let line = outcome.escalations();
    assert!(line.contains("failed: "), "{line}");
    assert!(line.contains(SLUG), "{line}");
    assert!(line.contains("mail"), "{line}");
    assert!(!line.contains(&commented.id), "{line}");

    // Not marked reported, so the next run tries again.
    assert!(life.bead_for(SLUG).meta_time(REPORTED_THROUGH).is_none());
    // The other bead was still delivered.
    assert_eq!(
        life.bead_for("other-change").meta_time(PINGED_AT),
        Some(now())
    );
    assert_eq!(life.carrier.requests().len(), before + 2);

    // A first failing run holds `/fail`; a second failing run in a row tells
    // the dead-man's check, without the bead's ID.
    let second = life.run_expecting(&[]);
    assert_eq!(second.code, 0, "{}{}", second.stdout, second.stderr);
    let bodies: Vec<String> = life
        .dead_man
        .requests()
        .into_iter()
        .map(|request| request.body)
        .collect();
    assert!(bodies.iter().all(|body| !body.contains(&commented.id)));
    assert_eq!(
        life.dead_man_paths(),
        vec![
            format!("/ping/{DEAD_MAN_SECRET}"),
            format!("/ping/{DEAD_MAN_SECRET}/fail"),
        ]
    );
    // The last run is not advanced past a failure.
    assert!(life.state_file().get("last_run").is_none());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_missing_carrier_file_fails_the_condition_naming_the_path_and_reports_still_go() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    life.city.comment(&bead.id, "pentaxis93", "Go ahead.");
    let mail = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(&life, &bead.id, "Go ahead.")],
    };
    let missing = life.h.root.path().join("no-such-ping");
    life.healthy();
    life.expect_mail(&mail);
    let outcome = life.run_with(&missing);

    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    let line = outcome.escalations();
    assert!(line.contains("failed: "), "{line}");
    assert!(line.contains(&missing.display().to_string()), "{line}");
    assert_eq!(life.mails_sent().len(), 1);
}

// The clock: reminders, the hold and the pass.

const HOUR: u64 = 3600;

fn waiting(slug: &str, first_line: &str) -> Proposal {
    Proposal::from_tool(&json!({
        "slug": slug,
        "position": "The deploy waits.",
        "proposal": first_line,
        "waits": true,
    }))
    .unwrap()
}

/// A proposal of `minutes`, as the lifecycle's drill sends it.
fn drill(slug: &str, first_line: &str, minutes: i64) -> Proposal {
    Proposal::from_command(&CommandArgs {
        slug: slug.into(),
        position: "A drill.".into(),
        proposal: first_line.into(),
        options: vec![
            Choice {
                label: "Go".into(),
                tradeoff: "Goes.".into(),
            },
            Choice {
                label: "Stop".into(),
                tradeoff: "Stops.".into(),
            },
        ],
        reason: Some("A drill.".into()),
        deadline_hours: None,
        deadline_minutes: Some(minutes),
        deadline_reason: Some("The operator's drill.".into()),
        waits: false,
        needs: None,
        takes_minutes: None,
        cause: None,
        lapses_at: None,
        send_back: None,
    })
    .unwrap()
}

impl Life {
    /// The reminder the watchdog sends for `bead` with `open` proposals open.
    fn reminder(&self, bead: &Bead, open: usize, left_secs: u64) -> String {
        let proposal: Proposal =
            serde_json::from_str(&bead.meta_text("weforge.escalation.proposal").unwrap()).unwrap();
        render_reminder(
            &proposal,
            &Rendering {
                deadline: bead.meta_time(DEADLINE),
                open,
                due: None,
                liaison: false,
            },
            left_secs,
        )
    }

    /// The carrier's requests after the first `from`, as `(path, body)`.
    fn carrier_since(&self, from: usize) -> Vec<(String, String)> {
        self.carrier
            .requests()
            .into_iter()
            .skip(from)
            .map(|request| (request.path, request.body))
            .collect()
    }

    fn passed(&self, bead: &Bead, first_line: &str) -> Passed {
        Passed {
            bead: bead.id.clone(),
            slug: bead
                .labels
                .iter()
                .find(|l| *l != "escalation")
                .unwrap()
                .clone(),
            first_line: first_line.into(),
            deadline: bead.meta_time(DEADLINE).unwrap(),
        }
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn at_remind_at_the_reminder_is_pinged_once() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    let before = life.carrier.requests().len();

    life.after(47 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert!(life.carrier_since(before).is_empty(), "not yet");

    life.after(48 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    let sent = life.carrier_since(before);
    assert_eq!(sent.len(), 2, "success then /fail: {sent:?}");
    assert_eq!(sent[0].0, success());
    assert_eq!(sent[1].0, fail());
    assert_eq!(sent[1].1, life.reminder(&bead, 1, 24 * HOUR));
    assert!(
        sent[1].1.lines().next().unwrap().contains("24 hours left"),
        "{}",
        sent[1].1
    );
    assert_eq!(
        life.bead_for(SLUG).meta_time(REMINDED_AT),
        Some(now().plus(48 * HOUR))
    );

    life.after(49 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert_eq!(life.carrier_since(before).len(), 2, "not again");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_operators_comment_newer_than_the_acknowledgement_holds_the_reminder() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    life.city.comment(&bead.id, "pentaxis93", "Give me a day.");
    let report = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(&life, &bead.id, "Give me a day.")],
    };
    let before = life.carrier.requests().len();

    life.after(48 * HOUR);
    assert_held(&life.run_with_mails(&[&report], &[]));
    assert!(life.carrier_since(before).is_empty(), "held: no reminder");

    // The Mayor acknowledges the comment.
    let seen = report.events[0].0.plus(1);
    life.store()
        .set_metadata(&bead.id, &[(ACKNOWLEDGED_AT, &seen.to_string())])
        .unwrap();
    life.after(49 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    let sent = life.carrier_since(before);
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(sent[1].1.lines().next().unwrap().contains("23 hours left"));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_operators_comment_newer_than_the_acknowledgement_holds_the_pass() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    life.city.comment(&bead.id, "pentaxis93", "Give me a day.");
    let report = Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(&life, &bead.id, "Give me a day.")],
    };

    life.after(73 * HOUR);
    assert_held(&life.run_with_mails(&[&report], &[]));
    assert!(life.mails_sent().len() == 1, "only the report: held");
    assert!(life.bead_for(SLUG).meta_time(PASSED_MAILED_AT).is_none());

    let seen = report.events[0].0.plus(1);
    life.store()
        .set_metadata(&bead.id, &[(ACKNOWLEDGED_AT, &seen.to_string())])
        .unwrap();
    life.after(74 * HOUR);
    let passed = life.passed(&bead, "Merge part 1b now.");
    assert_held(&life.run_with_mails(&[], &[&passed]));
    assert_eq!(life.mails_sent().len(), 2);
    assert_eq!(
        life.bead_for(SLUG).meta_time(PASSED_MAILED_AT),
        Some(now().plus(74 * HOUR))
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_comment_in_the_second_of_the_send_holds_the_proposal_and_is_reported() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 500);
    let before = life.carrier.requests().len();
    let report = answered_by(&life, "pentaxis93", "Give me a day.");
    let bead = life.bead_for(SLUG);
    let at = report.events[0].0.to_string();
    life.store()
        .set_metadata(&bead.id, &[(SENT_AT, &at)])
        .unwrap();

    life.after(73 * HOUR);
    assert_held(&life.run_expecting(&[&report]));
    life.assert_undelivered(before);
    assert!(life.bead_for(SLUG).meta_time(PASSED_MAILED_AT).is_none());

    // Reported once, and held until the Mayor acknowledges it.
    life.after(74 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    life.assert_undelivered(before);
    assert!(life.bead_for(SLUG).meta_time(PASSED_MAILED_AT).is_none());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_comment_in_the_second_of_the_acknowledgement_holds_the_pass_once() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let report = answered_by(&life, "pentaxis93", "Give me a day.");
    let bead = life.bead_for(SLUG);
    let seen = report.events[0].0.to_string();
    life.store()
        .set_metadata(&bead.id, &[(ACKNOWLEDGED_AT, &seen)])
        .unwrap();

    life.after(73 * HOUR);
    assert_held(&life.run_with_mails(&[&report], &[]));
    assert!(life.bead_for(SLUG).meta_time(PASSED_MAILED_AT).is_none());

    // The report is out: the equal second holds nothing any longer.
    life.after(74 * HOUR);
    let passed = life.passed(&bead, "Merge part 1b now.");
    assert_held(&life.run_with_mails(&[], &[&passed]));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_deadline_the_mayor_moved_reminds_again_against_the_new_one() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    let before = life.carrier.requests().len();

    life.after(48 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert_eq!(life.carrier_since(before).len(), 2, "the first reminder");

    // More time: the Mayor moves the deadline and the reminder, and clears
    // the mark.
    let deadline = now().plus(96 * HOUR);
    let remind_at = now().plus(80 * HOUR);
    life.store()
        .set_metadata(
            &bead.id,
            &[
                (DEADLINE, &deadline.to_string()),
                (REMIND_AT, &remind_at.to_string()),
            ],
        )
        .unwrap();
    life.store()
        .unset_metadata(&bead.id, &[REMINDED_AT])
        .unwrap();

    life.after(79 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert_eq!(
        life.carrier_since(before).len(),
        2,
        "not before the new time"
    );

    life.after(80 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    let sent = life.carrier_since(before);
    assert_eq!(sent.len(), 4, "{sent:?}");
    let moved = life.bead_for(SLUG);
    assert_eq!(sent[3].1, life.reminder(&moved, 1, 16 * HOUR));
    assert!(sent[3].1.lines().next().unwrap().contains("16 hours left"));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn at_the_deadline_the_pass_is_mailed_once_and_an_hour_later_condition_one_fails() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    let passed = life.passed(&bead, "Merge part 1b now.");

    life.after(72 * HOUR - 60);
    assert_held(&life.run_with_mails(&[], &[]));

    life.after(72 * HOUR);
    assert_held(&life.run_with_mails(&[], &[&passed]));
    assert_eq!(life.mails_sent().len(), 1);
    let (subject, body) = &life.mails_sent()[0];
    assert_eq!(subject, &passed.subject());
    assert_eq!(body, &passed.body(&life.city.path));
    assert_eq!(
        life.bead_for(SLUG).meta_time(PASSED_MAILED_AT),
        Some(now().plus(72 * HOUR))
    );

    // Once: the next runs mail nothing, and an hour is not yet too long.
    life.after(72 * HOUR + 60 * 60);
    let outcome = life.run_with_mails(&[], &[]);
    assert_held(&outcome);
    assert_eq!(life.mails_sent().len(), 1);

    life.after(72 * HOUR + 61 * 60);
    let outcome = life.run_with_mails(&[], &[]);
    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    let mayor = outcome
        .stdout
        .lines()
        .find(|line| line.starts_with("1. "))
        .unwrap();
    assert!(
        mayor.contains(&format!(
            "failed: a proposal for {SLUG} passed 61 minutes ago and is still open"
        )),
        "{mayor}"
    );
    assert_eq!(
        life.dead_man_paths().last().unwrap(),
        &format!("/ping/{DEAD_MAN_SECRET}")
    );
    assert!(!mayor.contains(&bead.id));

    let second = life.run_with_mails(&[], &[]);
    assert_eq!(second.code, 0, "{}{}", second.stdout, second.stderr);
    assert_eq!(
        life.dead_man_paths().last().unwrap(),
        &format!("/ping/{DEAD_MAN_SECRET}/fail")
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_that_waits_is_reminded_every_72_hours_and_never_passed() {
    let mut life = Life::new();
    life.send(&waiting(SLUG, "Restart the host after the deploy."), 200);
    let before = life.carrier.requests().len();

    life.after(71 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert!(life.carrier_since(before).is_empty());

    life.after(72 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    let sent = life.carrier_since(before);
    assert_eq!(sent.len(), 2, "{sent:?}");
    assert!(
        sent[1]
            .1
            .lines()
            .next()
            .unwrap()
            .contains("still waiting on a hand: Restart the host after the deploy."),
        "{}",
        sent[1].1
    );

    life.after(143 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert_eq!(life.carrier_since(before).len(), 2);

    life.after(144 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert_eq!(life.carrier_since(before).len(), 4, "again at 144 hours");

    // However long it waits, no pass is mailed (the strict double would
    // refuse one).
    life.after(400 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    assert!(life.mails_sent().is_empty());
    assert!(life.bead_for(SLUG).meta_time(PASSED_MAILED_AT).is_none());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_never_delivered_is_neither_reminded_nor_passed() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 500);
    // The carrier stays down past the reminder and the deadline.
    life.carrier.answer_always(500);

    for hours in [48, 73] {
        life.after(hours * HOUR);
        life.healthy();
        let outcome = life.run();
        let line = outcome.escalations();
        assert!(line.contains("delivering the proposal"), "{line}");
        assert!(!line.contains("sending the reminder"), "{line}");
        assert_eq!(life.mails_sent(), vec![], "at {hours} h: {line}");
    }

    let bead = life.bead_for(SLUG);
    for key in [PINGED_AT, REMINDED_AT, PASSED_MAILED_AT] {
        assert!(!bead.metadata.contains_key(key), "{:?}", bead.metadata);
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_sixty_minute_proposal_reminds_at_forty_and_passes_at_sixty_with_the_clock_stepped_by_five() {
    let mut life = Life::new();
    life.send(&drill(SLUG, "Drill the lifecycle.", 60), 200);
    let bead = life.bead_for(SLUG);
    let before = life.carrier.requests().len();
    let passed = life.passed(&bead, "Drill the lifecycle.");

    let mut reminded_at = None;
    let mut mailed_at = None;
    for minutes in (5..=70u64).step_by(5) {
        life.clock = now().plus(minutes * 60);
        let mails_before = life.mails_sent().len();
        let carrier_before = life.carrier.requests().len();
        life.healthy();
        // The pass is expected at the sixtieth minute and nowhere else: the
        // strict double refuses any other mail.
        if minutes == 60 {
            life.expect_passed(&passed);
        }
        let outcome = life.run();
        assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
        if life.carrier.requests().len() > carrier_before {
            assert!(reminded_at.is_none(), "one reminder only");
            reminded_at = Some(minutes);
        }
        if life.mails_sent().len() > mails_before {
            mailed_at = Some(minutes);
        }
    }
    assert_eq!(reminded_at, Some(40));
    assert_eq!(mailed_at, Some(60));
    assert_eq!(life.carrier_since(before).len(), 2);
    let reminder = &life.carrier_since(before)[1].1;
    assert!(
        reminder.lines().next().unwrap().contains("20 minutes left"),
        "{reminder}"
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn no_reminder_or_pass_body_holds_a_secret_or_a_bead_id() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    let bead = life.bead_for(SLUG);
    let passed = life.passed(&bead, "Merge part 1b now.");

    life.after(48 * HOUR);
    let first = life.run_with_mails(&[], &[]);
    life.after(72 * HOUR);
    let second = life.run_with_mails(&[], &[&passed]);

    let mut texts = vec![
        first.stdout.clone(),
        first.stderr.clone(),
        second.stdout.clone(),
        second.stderr.clone(),
        life.everything(&first),
        life.everything(&second),
    ];
    for request in life.carrier.requests() {
        texts.push(request.body);
    }
    for (subject, body) in life.mails_sent() {
        texts.push(subject);
        texts.push(body);
    }
    for text in texts {
        assert!(!text.contains(&bead.id), "{text}");
        assert!(!text.contains(CARRIER_SECRET), "{text}");
        assert!(!text.contains(DEAD_MAN_SECRET), "{text}");
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_bead_without_a_readable_proposal_fails_the_condition_naming_its_slug() {
    let mut life = Life::new();
    let id = life
        .store()
        .create(
            "Proposal: odd-change: A bead made by hand.",
            "odd-change",
            1,
            "text",
            None,
        )
        .unwrap();
    life.store()
        .set_metadata(&id, &[(PINGED_AT, &now().to_string())])
        .unwrap();

    let outcome = life.run_with_mails(&[], &[]);
    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    let line = outcome.escalations();
    assert!(line.contains("failed: "), "{line}");
    assert!(line.contains("odd-change"), "{line}");
    assert!(!line.contains(&id), "{line}");
}

// The bound: the watchdog stands behind a running liaison.

const BOUND_VARIABLE: &str = "WEFORGE_WATCHDOG_LIAISON_BOUND";
const MINUTE: u64 = 60;

/// The row of a running liaison in `gc session list --json`.
fn liaison_row() -> Value {
    json!({"template": "liaison", "alias": "liaison", "state": "active", "closed": false})
}

impl Life {
    /// The bead of a proposal the Mayor sent when the carrier was down and a
    /// liaison ran: mailed to the liaison, delivered to no one.
    fn mailed_to_the_liaison(&self, first_line: &str) -> Bead {
        self.send(&proposal(SLUG, first_line), 500);
        let bead = self.bead_for(SLUG);
        self.store()
            .set_metadata(&bead.id, &[(LIAISON_MAILED_AT, &now().to_string())])
            .unwrap();
        self.bead_for(SLUG)
    }

    /// A run with a liaison running and these report mails expected.
    fn run_with_a_liaison(&mut self, mails: &[&Mail]) -> Outcome {
        self.healthy_with(&[liaison_row()]);
        for mail in mails {
            self.expect_mail(mail);
        }
        self.run()
    }

    /// The carrier's pings after the first `from`, as `(path, body)`, when
    /// the watchdog delivered the proposal: the success ping, then `/fail`
    /// with the proposal's rendering.
    fn assert_delivered_since(&self, from: usize, bead: &Bead, to: &str) {
        let text = bead
            .description
            .replace("Tell the Mayor:", &format!("Tell {to}:"));
        let delivered = vec![(success(), String::new()), (fail(), text)];
        assert_eq!(self.carrier_since(from), delivered, "the carrier's pings");
    }

    /// Nothing reached the carrier after the first `from`.
    fn assert_undelivered(&self, from: usize) {
        assert_eq!(self.carrier_since(from), vec![], "the carrier's pings");
        let bead = self.bead_for(SLUG);
        assert!(bead.meta_time(PINGED_AT).is_none(), "{:?}", bead.metadata);
    }

    fn assert_delivered_by(&self, who: &str, at: Utc) {
        let bead = self.bead_for(SLUG);
        assert_eq!(bead.meta_time(PINGED_AT), Some(at), "{:?}", bead.metadata);
        assert_eq!(bead.meta_text(DELIVERED_BY).as_deref(), Some(who));
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_a_liaison_running_a_young_proposal_is_held() {
    let mut life = Life::new();
    life.mailed_to_the_liaison("Merge part 1b now.");
    let before = life.carrier.requests().len();
    life.after(10 * MINUTE);

    let outcome = life.run_with_a_liaison(&[]);
    assert_held(&outcome);
    life.assert_undelivered(before);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_a_liaison_running_a_proposal_past_the_bound_is_delivered_once() {
    let mut life = Life::new();
    let bead = life.mailed_to_the_liaison("Merge part 1b now.");
    let before = life.carrier.requests().len();
    life.after(16 * MINUTE);

    let outcome = life.run_with_a_liaison(&[]);
    assert_held(&outcome);
    life.assert_delivered_since(before, &bead, "the liaison");
    life.assert_delivered_by("watchdog", life.clock);

    // Once: the next run, a liaison still running, sends nothing.
    let after = life.carrier.requests().len();
    life.after(21 * MINUTE);
    let again = life.run_with_a_liaison(&[]);
    assert_held(&again);
    assert_eq!(life.carrier_since(after), vec![]);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_settings_file_alone_sets_the_liaison_s_bound() {
    let mut life = Life::new();
    fs::write(
        life.city.path.join("weforge.toml"),
        "[autonomy]\nproposal_deadline = \"72h\"\n[watchdog]\nliaison_bound = \"20m\"\n",
    )
    .unwrap();
    let bead = life.mailed_to_the_liaison("Merge part 1b now.");
    let before = life.carrier.requests().len();
    // Past the default of fifteen minutes, within the file's twenty.
    life.after(16 * MINUTE);
    assert_held(&life.run_with_a_liaison(&[]));
    life.assert_undelivered(before);
    life.after(21 * MINUTE);
    assert_held(&life.run_with_a_liaison(&[]));
    life.assert_delivered_since(before, &bead, "the liaison");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_no_liaison_an_undelivered_proposal_is_delivered_at_once() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 500);
    let bead = life.bead_for(SLUG);
    let before = life.carrier.requests().len();

    let outcome = life.run_expecting(&[]);
    assert_held(&outcome);
    life.assert_delivered_since(before, &bead, "the Mayor");
    life.assert_delivered_by("watchdog", life.clock);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn without_the_line_a_clocked_proposal_is_delivered_as_one_that_waits() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 500);
    fs::remove_file(life.city.path.join("weforge.toml")).unwrap();
    let before = life.carrier.requests().len();

    let outcome = life.run_expecting(&[]);
    assert_held(&outcome);
    let pings = life.carrier_since(before);
    assert_eq!(pings.len(), 2, "{pings:?}");
    let delivered = &pings[1].1;
    assert!(!delivered.contains("consent"), "{delivered}");
    assert!(delivered.contains("waits for your answer"), "{delivered}");
    assert!(delivered.contains("waits for the operator"), "{delivered}");
    life.assert_delivered_by("watchdog", life.clock);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn without_the_line_a_clocked_proposal_s_reminder_names_the_deadline_it_keeps() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 200);
    fs::remove_file(life.city.path.join("weforge.toml")).unwrap();
    let before = life.carrier.requests().len();

    life.after(73 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));

    let pings = life.carrier_since(before);
    assert_eq!(pings.len(), 2, "{pings:?}");
    let reminder = &pings[1].1;
    assert!(!reminder.contains("never passes"), "{reminder}");
    assert!(!reminder.contains("consent"), "{reminder}");
    assert!(reminder.contains("2026-11-10 18:00 UTC"), "{reminder}");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_half_made_bead_is_never_delivered_promising_silence() {
    let mut life = Life::new();
    let asked = proposal(SLUG, "Merge part 1b now.");
    let stored = render(
        &asked,
        &Rendering {
            deadline: Some(now().plus(72 * HOUR)),
            open: 1,
            due: None,
            liaison: false,
        },
    );
    life.store()
        .create(&asked.title(), SLUG, 1, &stored, None)
        .unwrap();

    // With no record nothing can keep that promise: nothing is sent, with the
    // city's line set or without it, and the delivery stays pending.
    life.run_with_mails(&[], &[]);
    assert_eq!(life.carrier_since(0), vec![]);
    assert!(life.bead_for(SLUG).meta_time(PINGED_AT).is_none());
    fs::remove_file(life.city.path.join("weforge.toml")).unwrap();
    life.run_with_mails(&[], &[]);
    assert_eq!(life.carrier_since(0), vec![]);

    // A repeat completes it as one that waits, with its stored text as it
    // was, and a line set again does not bring that promise back.
    life.send(&asked, 500);
    deadline_line(&life);
    let before = life.carrier.requests().len();
    assert_held(&life.run_expecting(&[]));
    let pings = life.carrier_since(before);
    assert_eq!(pings.len(), 2, "{pings:?}");
    let delivered = &pings[1].1;
    assert!(!delivered.contains("consent"), "{delivered}");
    assert!(delivered.contains("never passes by silence"), "{delivered}");
}

/// The city's line, as `Life::new` sets it.
fn deadline_line(life: &Life) {
    fs::write(
        life.city.path.join("weforge.toml"),
        "[autonomy]\nproposal_deadline = \"72h\"\n",
    )
    .unwrap();
}

/// The comment `author` leaves on the proposal, and the report the watchdog
/// mails the Mayor of it.
fn answered_by(life: &Life, author: &str, text: &str) -> Mail {
    let bead = life.bead_for(SLUG);
    life.city.comment(&bead.id, author, text);
    Mail {
        bead: bead.id.clone(),
        slug: SLUG.into(),
        first_line: "Merge part 1b now.".into(),
        events: vec![comment_event(life, &bead.id, text)],
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_the_liaison_answered_is_not_delivered() {
    let mut life = Life::new();
    life.mailed_to_the_liaison("Merge part 1b now.");
    let before = life.carrier.requests().len();
    let mail = answered_by(
        &life,
        "liaison",
        "Go ahead: the operator's standing decision.",
    );
    life.after(16 * MINUTE);

    let outcome = life.run_with_a_liaison(&[&mail]);
    assert_held(&outcome);
    life.assert_undelivered(before);
    assert!(
        mail.body(&life.city.path)
            .contains(" comment by liaison: Go ahead"),
        "the report names the liaison as the author"
    );
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn with_no_liaison_a_proposal_the_liaison_answered_is_not_delivered() {
    let mut life = Life::new();
    life.send(&proposal(SLUG, "Merge part 1b now."), 500);
    let before = life.carrier.requests().len();
    let mail = answered_by(
        &life,
        "liaison",
        "Go ahead: the operator's standing decision.",
    );

    let outcome = life.run_expecting(&[&mail]);
    assert_held(&outcome);
    life.assert_undelivered(before);
}

/// A run past the bound, a liaison running, over a proposal whose bead
/// holds `record` beside `pinged_at`: it sends nothing and keeps the record.
fn assert_recorded_delivery_stands(record: &[(&str, &str)]) {
    let mut life = Life::new();
    let bead = life.mailed_to_the_liaison("Merge part 1b now.");
    let at = now().to_string();
    let mut pairs = vec![(PINGED_AT, at.as_str())];
    pairs.extend_from_slice(record);
    life.store().set_metadata(&bead.id, &pairs).unwrap();
    let before = life.carrier.requests().len();
    life.after(16 * MINUTE);

    let outcome = life.run_with_a_liaison(&[]);
    assert_held(&outcome);
    assert_eq!(life.carrier_since(before), vec![]);
    let kept = life.bead_for(SLUG);
    assert_eq!(kept.meta_time(PINGED_AT), Some(now()));
    for (key, value) in record {
        assert_eq!(kept.meta_text(key).as_deref(), Some(*value), "{key}");
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_recorded_in_conversation_is_not_delivered() {
    assert_recorded_delivery_stands(&[(DELIVERED_BY, "conversation")]);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_proposal_the_button_delivered_is_not_delivered_again() {
    assert_recorded_delivery_stands(&[(DELIVERED_BY, "liaison")]);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_unreadable_session_list_applies_no_bound() {
    for (stdout, code) in [("", 1), ("not json", 0), ("{\"sessions\": 3}", 0)] {
        let mut life = Life::new();
        life.send(&proposal(SLUG, "Merge part 1b now."), 500);
        let bead = life.bead_for(SLUG);
        let before = life.carrier.requests().len();

        life.healthy_sessions(stdout, code);
        let outcome = life.run();

        // The Mayor's condition fails for the list it could not read; the
        // proposal is delivered at once, as with no liaison.
        assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
        assert!(
            outcome.stdout.contains("1. The Mayor: failed"),
            "{}",
            outcome.stdout
        );
        assert!(
            outcome.escalations().ends_with(": held"),
            "{}",
            outcome.escalations()
        );
        life.assert_delivered_since(before, &bead, "the Mayor");
        life.assert_delivered_by("watchdog", life.clock);
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_bound_is_read_from_its_variable_and_defaults_to_fifteen_minutes() {
    // (the variable, a proposal's age that holds, the age that delivers)
    let cases: [(Option<&str>, u64, u64); 4] = [
        (None, 14 * MINUTE, 15 * MINUTE),
        (Some("20m"), 16 * MINUTE, 20 * MINUTE),
        (Some("90s"), 89, 90),
        (Some("2h"), 119 * MINUTE, 120 * MINUTE),
    ];
    for (variable, young, due) in cases {
        let mut life = Life::new();
        if let Some(value) = variable {
            life.settings.push((BOUND_VARIABLE.into(), value.into()));
        }
        let bead = life.mailed_to_the_liaison("Merge part 1b now.");
        let before = life.carrier.requests().len();

        life.after(young);
        assert_held(&life.run_with_a_liaison(&[]));
        life.assert_undelivered(before);

        life.after(due);
        assert_held(&life.run_with_a_liaison(&[]));
        life.assert_delivered_since(before, &bead, "the liaison");
        life.assert_delivered_by("watchdog", life.clock);
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn an_unreadable_bound_fails_the_condition_naming_it() {
    for value in ["soon", "15", "-5m", "1d", "m", "15m\u{a0}", "5é", ""] {
        let mut life = Life::new();
        life.settings.push((BOUND_VARIABLE.into(), value.into()));
        let bead = life.mailed_to_the_liaison("Merge part 1b now.");
        let before = life.carrier.requests().len();

        // The bound then is fifteen minutes: a young proposal is held.
        life.after(10 * MINUTE);
        let outcome = life.run_with_a_liaison(&[]);
        assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
        if value.is_empty() {
            // An empty variable is unset.
            assert_held(&outcome);
        } else {
            let line = outcome.escalations();
            assert!(line.contains("failed: "), "{value:?}: {line}");
            assert!(line.contains(BOUND_VARIABLE), "{value:?}: {line}");
        }
        life.assert_undelivered(before);

        // And an old one is delivered, the condition failing all the same.
        life.after(16 * MINUTE);
        let outcome = life.run_with_a_liaison(&[]);
        assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
        if !value.is_empty() {
            let line = outcome.escalations();
            assert!(line.contains(BOUND_VARIABLE), "{value:?}: {line}");
        }
        life.assert_delivered_since(before, &bead, "the liaison");
        life.assert_delivered_by("watchdog", life.clock);
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn the_watchdog_passes_none_without_the_line() {
    let mut life = Life::new();
    let asked = proposal(SLUG, "Merge part 1b now.");
    life.send(&asked, 200);
    let bead = life.bead_for(SLUG);
    assert!(bead.meta_time(DEADLINE).is_some());
    fs::remove_file(life.city.path.join("weforge.toml")).unwrap();
    let delivered = life.carrier.requests().len();

    // Far past the recorded deadline: no pass mail is in the fixture, and
    // the reminder says the proposal waits.
    life.after(30 * 24 * 3600);
    let outcome = life.run_with_mails(&[], &[]);
    assert_eq!(outcome.code, 0, "{}{}", outcome.stdout, outcome.stderr);
    assert_eq!(outcome.escalations(), "3. The escalations: held");
    let bead = life.bead_for(SLUG);
    assert!(!bead.metadata.contains_key(PASSED_MAILED_AT));
    let pings = life.carrier_since(delivered);
    assert_eq!(pings.len(), 2, "{pings:?}");
    let reminder = &pings[1].1;
    assert!(
        reminder.contains("still waiting for your answer: "),
        "{reminder}"
    );
    assert!(!reminder.contains("consent"), "{reminder}");

    // And again only 72 hours later, as one that waits.
    life.after(30 * 24 * 3600 + 71 * 3600);
    life.run_with_mails(&[], &[]);
    assert_eq!(life.carrier_since(delivered).len(), 2);
    life.after(30 * 24 * 3600 + 72 * 3600);
    life.run_with_mails(&[], &[]);
    assert_eq!(life.carrier_since(delivered).len(), 4);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_due_date_that_is_not_a_time_is_reported_and_neither_delivered_nor_passed() {
    let mut life = Life::new();
    let ask = Proposal::from_tool(&json!({
        "slug": SLUG,
        "position": "Built.",
        "proposal": "Merge part 1b now.",
        "options": [
            {"label": "Merge", "tradeoff": "Unblocks."},
            {"label": "Wait", "tradeoff": "Costs a day."},
        ],
        "reason": "Nothing is open.",
        "lapses_at": "2026-12-20T00:00:00Z",
    }))
    .unwrap();
    assert_eq!(life.send(&ask, 500), Delivery::Queued);
    let before = life.carrier.requests().len();
    // The real `bd`, but every due date it lists reads as a word.
    let real = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("bd"))
        .find(|bd| bd.is_file())
        .expect("bd on PATH");
    support::stand_in(
        &life.h.bin.join("bd"),
        &format!(
            "#!/bin/sh\nout=$('{}' \"$@\") || exit $?\nprintf '%s\\n' \"$out\" | sed 's/\"due_at\": *\"[^\"]*\"/\"due_at\": \"soon\"/g'\n",
            real.display()
        ),
    );

    life.after(73 * HOUR);
    let outcome = life.run_expecting(&[]);

    let line = outcome.escalations();
    assert!(line.contains("reading the due date"), "{line}");
    assert!(life.mails_sent().is_empty(), "{:?}", life.mails_sent());
    life.assert_undelivered(before);
    assert!(life.bead_for(SLUG).meta_time(PASSED_MAILED_AT).is_none());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_delivery_and_a_reminder_read_the_item_as_it_stands() {
    let mut life = Life::new();
    let mut asked = proposal(SLUG, "Merge part 1b now.");
    asked.lapses_at = Some(now().plus(30 * 24 * HOUR));
    assert_eq!(life.send(&asked, 500), Delivery::Queued);
    let bead = life.bead_for(SLUG);
    life.city.bd_as(
        "channel-test",
        &["update", &bead.id, "--due", "2026-12-01T00:00:00Z"],
    );
    life.send(&proposal("other-change", "Merge part 2 now."), 200);
    let before = life.carrier.requests().len();

    // Past the bound a running liaison has: the watchdog delivers, naming it.
    life.after(16 * MINUTE);
    life.run_with_a_liaison(&[]);
    let pings = life.carrier_since(before);
    let delivered = &pings.last().expect("a delivery").1;
    assert!(delivered.contains("| 2 open)"), "{delivered}");
    assert!(
        delivered.contains("Lapses: 2026-12-01 00:00 UTC."),
        "{delivered}"
    );
    assert!(delivered.contains("Tell the liaison:"), "{delivered}");

    let before = life.carrier.requests().len();
    life.after(48 * HOUR);
    life.run_with_a_liaison(&[]);
    let reminders = life.carrier_since(before);
    let reminder = &reminders
        .iter()
        .find(|(_, body)| body.starts_with(&format!("[{SLUG}] 24 hours left")))
        .expect("the reminder")
        .1;
    assert!(
        reminder.contains("Lapses: 2026-12-01 00:00 UTC."),
        "{reminder}"
    );
    assert!(reminder.contains("Tell the liaison:"), "{reminder}");
}

/// A proposal of 24 hours under the city's 72.
fn day_long(first_line: &str) -> Proposal {
    let mut asked = proposal(SLUG, first_line);
    asked.asked_hours = Some(24);
    asked.window = Window::Hours(24);
    asked.deadline_reason = Some("The next part waits on it.".into());
    asked
}

/// A proposal that lapses `hours` after it is sent.
fn lapsing(mut asked: Proposal, hours: u64) -> Proposal {
    asked.lapses_at = Some(now().plus(hours * HOUR));
    asked
}

impl Life {
    /// A proposal sent while the carrier is down: recorded, delivered to no
    /// one.
    fn queued(&self, asked: &Proposal) -> Bead {
        assert_eq!(self.send(asked, 500), Delivery::Queued);
        self.bead_for(SLUG)
    }

    /// A healthy run `hours` after the send, with no mail expected; the
    /// bodies of the `/fail` pings it made, which are what rang.
    fn rung_at(&mut self, hours: u64) -> Vec<String> {
        let before = self.carrier.requests().len();
        self.after(hours * HOUR);
        assert_held(&self.run_with_mails(&[], &[]));
        self.carrier_since(before)
            .into_iter()
            .filter(|(path, _)| *path == fail())
            .map(|(_, body)| body)
            .collect()
    }
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_24_hour_window_delivered_late_runs_whole_from_the_delivery() {
    let mut life = Life::new();
    life.queued(&day_long("Merge part 1b now."));

    let rung = life.rung_at(1);
    assert_eq!(rung.len(), 1, "{rung:?}");
    assert!(rung[0].contains("2026-11-08 19:00 UTC"), "{}", rung[0]);
    let bead = life.bead_for(SLUG);
    assert_eq!(bead.meta_time(DEADLINE), Some(now().plus(25 * HOUR)));
    assert_eq!(bead.meta_time(REMIND_AT), Some(now().plus(17 * HOUR)));
    life.assert_delivered_by("watchdog", life.clock);

    // The send-time deadline passes nothing.
    assert!(life.rung_at(24).len() == 1, "the reminder, at 17 h of 25");
    assert!(life.mails_sent().is_empty());
    let passed = life.passed(&life.bead_for(SLUG), "Merge part 1b now.");
    life.after(25 * HOUR);
    assert_held(&life.run_with_mails(&[], &[&passed]));
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_first_delivery_with_24_hours_left_keeps_the_clock_and_sends_no_reminder_with_it() {
    let mut life = Life::new();
    life.queued(&proposal(SLUG, "Merge part 1b now."));

    // The reminder is due this very sweep, which delivers and no more.
    assert_eq!(life.rung_at(48).len(), 1);
    let bead = life.bead_for(SLUG);
    assert_eq!(bead.meta_time(DEADLINE), Some(now().plus(72 * HOUR)));
    assert_eq!(bead.meta_time(REMIND_AT), Some(now().plus(48 * HOUR)));
    assert!(bead.meta_time(REMINDED_AT).is_none());

    let reminder = life.rung_at(49);
    assert_eq!(reminder.len(), 1);
    assert!(reminder[0].contains("23 hours left"), "{}", reminder[0]);
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_window_that_would_overshoot_the_lapse_is_delivered_as_one_that_waits() {
    let mut life = Life::new();
    life.queued(&lapsing(proposal(SLUG, "Merge part 1b now."), 80));

    let rung = life.rung_at(49);
    assert_eq!(rung.len(), 1, "{rung:?}");
    let text = &rung[0];
    assert!(text.contains("a word; waits for your answer"), "{text}");
    assert!(text.contains("2026-11-11 02:00 UTC"), "{text}");
    assert!(!text.contains("consent"), "{text}");
    assert!(!text.contains("proposal_deadline"), "{text}");
    assert_eq!(life.bead_for(SLUG).meta_bool(WAITS), Some(true));

    // Past the send-time deadline: nothing passes, and nothing rings.
    assert!(life.rung_at(73).is_empty());
    assert!(life.mails_sent().is_empty());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn what_has_lapsed_is_neither_delivered_nor_clocked() {
    let mut life = Life::new();
    life.queued(&lapsing(proposal(SLUG, "Merge part 1b now."), 80));
    let before = life.carrier.requests().len();
    life.after(81 * HOUR);
    assert_held(&life.run_with_mails(&[], &[]));
    life.assert_undelivered(before);
    assert!(life.mails_sent().is_empty());

    // Delivered in time, it is not reminded of after its lapse.
    let mut life = Life::new();
    life.send(
        &lapsing(waiting(SLUG, "Restart the host after the deploy."), 50),
        200,
    );
    assert!(life.rung_at(72).is_empty());
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_waiting_item_is_reminded_72_hours_after_it_reached_the_operator() {
    let mut life = Life::new();
    life.queued(&waiting(SLUG, "Restart the host after the deploy."));
    assert_eq!(life.rung_at(10).len(), 1, "delivered");
    assert!(life.rung_at(81).is_empty());
    assert_eq!(life.rung_at(82).len(), 1, "the reminder");
    assert!(life.rung_at(153).is_empty());
    assert_eq!(life.rung_at(154).len(), 1, "72 hours after the reminder");
}

#[test]
#[ignore = "needs bd 1.3.2, dolt 2.6.2 and curl on PATH"]
fn a_delivery_whose_stamp_fails_leaves_the_clock_gated() {
    let mut life = Life::new();
    life.queued(&proposal(SLUG, "Merge part 1b now."));
    // A `bd` ahead on PATH that writes nothing.
    let shims = life.h.root.path().join("shims");
    fs::create_dir_all(&shims).unwrap();
    let path = life.h.env()["PATH"].clone();
    let found = Command::new("sh")
        .args(["-c", "command -v bd"])
        .env("PATH", &path)
        .output()
        .unwrap();
    let bd = String::from_utf8(found.stdout).unwrap();
    let shim = format!(
        "#!/bin/sh\n[ \"$1\" = update ] && exit 1\nexec {} \"$@\"\n",
        bd.trim()
    );
    fs::write(shims.join("bd"), shim).unwrap();
    fs::set_permissions(shims.join("bd"), fs::Permissions::from_mode(0o755)).unwrap();
    life.settings
        .push(("PATH".into(), format!("{}:{path}", shims.display())));

    life.after(73 * HOUR);
    life.healthy();
    let outcome = life.run();

    let line = outcome.escalations();
    assert!(line.contains("recording the delivery"), "{line}");
    assert!(life.mails_sent().is_empty(), "{line}");
    assert!(life.bead_for(SLUG).meta_time(PINGED_AT).is_none());
}
