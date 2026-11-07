//! The watchdog's condition 3, the first half of the lifecycle's clock: the
//! operator's answers reported to the Mayor, a proposal whose ping failed
//! delivered, and the escalation check kept up between proposals. The store
//! is a real embedded one; `gc` is the test double in answers mode (strict:
//! every mail the watchdog sends is in the fixture), and the dead-man's check
//! and the escalation check are two `StubEndpoint`s.

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::{Map, Value, json};
use support::{Harness, RealCity, StubEndpoint};
use weforge_method::channel::carrier::Healthchecks;
use weforge_method::channel::message::Proposal;
use weforge_method::channel::store::{Bead, Store};
use weforge_method::channel::{
    CLOSED_BY, Context, Delivery, PINGED_AT, REPORTED_THROUGH, send_with,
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
    /// `(time, kind, text)`, oldest first; the kind is `comment` or `closed`.
    events: Vec<(Utc, &'static str, String)>,
}

impl Mail {
    fn subject(&self) -> String {
        format!(
            "weforge-watchdog: {}: the operator answered the proposal",
            self.slug
        )
    }

    fn body(&self, city: &Path) -> String {
        let mut body = format!(
            "The operator answered the proposal of {}: {}\n\n",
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

struct Life {
    h: Harness,
    city: RealCity,
    dead_man: StubEndpoint,
    carrier: StubEndpoint,
    dead_man_file: PathBuf,
    carrier_file: PathBuf,
    state: PathBuf,
    answers: Map<String, Value>,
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
        let state = root.join("state");
        fs::create_dir_all(&state).unwrap();
        Life {
            h,
            city: RealCity::new(),
            dead_man,
            carrier,
            dead_man_file,
            carrier_file,
            state,
            answers: Map::new(),
        }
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
            ping_file: self.carrier_file.clone(),
            env: self.city.env.clone(),
            now: now(),
        };
        let carrier = Healthchecks {
            ping_file: self.carrier_file.clone(),
            env: self.city.env.clone(),
            pause: Duration::from_millis(1),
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
        let sessions = json!({"sessions": [
            {"template": "mayor", "alias": "mayor", "state": "active", "closed": false},
        ]});
        self.gc(&["session", "list", "--json"], &sessions.to_string(), 0);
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
                "mail", "send", "mayor", "--notify", "-s", &subject, "-m", &body, "--dedup", &key,
            ],
            "",
            0,
        );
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
        env.insert("GC_PACK_STATE_DIR".into(), self.state.display().to_string());
        env.insert("BEADS_ACTOR".into(), "order:watchdog".into());
        env.insert(
            "WEFORGE_WATCHDOG_CITY_PING".into(),
            self.dead_man_file.display().to_string(),
        );
        env.insert(
            "WEFORGE_CHANNEL_ESCALATION_PING".into(),
            carrier_file.display().to_string(),
        );
        env.insert("WEFORGE_NOW".into(), NOW.into());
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

/// The operator's comment on `bead` as a mail event.
fn comment_event(life: &Life, bead: &str, author_text: &str) -> (Utc, &'static str, String) {
    let comment = life
        .store()
        .comments(bead)
        .unwrap()
        .into_iter()
        .find(|comment| comment.text == author_text)
        .unwrap_or_else(|| panic!("no comment {author_text:?}"));
    (comment.created_at, "comment", comment.text)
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
            "closed",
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
    life.send(&proposal("other-change", "Restart the host."), 200);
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
        first_line: "Restart the host.".into(),
        events: vec![(
            closed.closed_at.unwrap(),
            "closed",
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
    life.send(&proposal("other-change", "Restart the host."), 500);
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

    // The dead-man's check is told, without the bead's ID.
    let bodies: Vec<String> = life
        .dead_man
        .requests()
        .into_iter()
        .map(|request| request.body)
        .collect();
    assert!(bodies.iter().all(|body| !body.contains(&commented.id)));
    assert_eq!(
        life.dead_man_paths(),
        vec![format!("/ping/{DEAD_MAN_SECRET}/fail")]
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
