//! The order `wheel-entry`: the program `weforge-wheel-entry` with a `gc` that
//! writes down what it is asked, a working record in a temporary repository and
//! a temporary city, so that nothing reaches the city of the machine the tests
//! run on.

mod support;

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::{Value, json};

/// Every call is a line of `calls`; the entry bead and its comment are files.
const GC: &str = r#"
shift 2
root=${0%/bin/gc}
printf '%s\n' "$*" >> "$root/calls"
case "$1 $2" in
'bd list')
    holder=weforge-method.wheel-entry-trial
    test ! -f "$root/holder" || holder=$(cat "$root/holder")
    if test -f "$root/bead"; then
        printf '[{"id":"wf-trial","status":"open","assignee":"%s","labels":["wheel-entry","wheel-entry-trial"]}]\n' "$holder"
    else
        printf '%s\n' '[]'
    fi
    ;;
'bd create') touch "$root/bead"; printf 'wf-trial\n' ;;
'bd comments') test "$3" = add || printf '%s\n' '[]' ;;
'bd update') ;;
'session list') printf '%s\n' '{"sessions":[]}' ;;
'weforge-method hand' | 'session nudge') ;;
'mail send') printf '%s\n' '{"id":"m-1"}' ;;
*) exit 7 ;;
esac
"#;

const NOW: &str = "2026-12-26T12:00:00Z";

/// A city whose Wheel and circle checkouts are one repository, which holds one
/// working that answers a face with its Field Notes closed.
struct City {
    temp: tempfile::TempDir,
}

impl City {
    fn new(wear: &str) -> Self {
        let city = Self {
            temp: tempfile::tempdir().unwrap(),
        };
        for directory in ["record/workings/5-trial", "in", "bin"] {
            fs::create_dir_all(city.path(directory)).unwrap();
        }
        support::stand_in(&city.path("bin/gc"), &format!("#!/bin/sh\nset -eu\n{GC}"));
        let working = format!("answers = \"Trial\"\n{wear}\n[song]\ntitle = \"Trial\"\n");
        fs::write(city.path("record/workings/5-trial/working.toml"), working).unwrap();
        fs::write(
            city.path("record/workings/5-trial/field-notes.closed"),
            "none\n",
        )
        .unwrap();
        for args in [
            &["init", "-q"][..],
            &["add", "-A"],
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "Record the synthetic working",
            ],
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
            &["update-ref", "refs/remotes/rad/main", "HEAD"],
        ] {
            let output = Command::new("git")
                .current_dir(city.path("record"))
                .args(args)
                .output()
                .unwrap();
            assert!(output.status.success(), "git {args:?}: {output:?}");
        }
        city
    }

    fn path(&self, name: &str) -> PathBuf {
        self.temp.path().join(name)
    }

    fn state(&self, file: &str) -> PathBuf {
        self.path(".gc/runtime/packs/weforge-method").join(file)
    }

    /// One run of the program, with `live` as the order's env sets it.
    fn run(&self, live: Option<&str>) -> Output {
        let mut path = vec![self.path("bin")];
        path.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap()));
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-wheel-entry"));
        command
            .env_clear()
            .env("PATH", std::env::join_paths(path).unwrap())
            .env("GC_CITY", self.temp.path())
            .env("GC_HOME", self.temp.path())
            .env("WEFORGE_NOW", NOW)
            .env("WEFORGE_WAKE_WHEEL_REPO", self.path("record"))
            .env("WEFORGE_WAKE_WORKINGS_REPO", self.path("record"))
            .env("WEFORGE_WAKE_SEALING_INBOX", self.path("in"));
        if let Some(live) = live {
            command.env("WEFORGE_WHEEL_ENTRY_LIVE", live);
        }
        command.output().unwrap()
    }

    /// The calls of `gc` so far that open with `prefix`.
    fn calls(&self, prefix: &str) -> usize {
        let calls = fs::read_to_string(self.path("calls")).unwrap_or_default();
        calls
            .lines()
            .filter(|call| call.starts_with(prefix))
            .count()
    }
}

fn success(output: &Output) -> String {
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout.clone()).unwrap()
}

const CLOSED: &str = "wear_closed = 2026-12-25\n";

#[test]
fn until_it_is_live_it_looks_and_neither_starts_nor_mails() {
    let due = City::new(CLOSED);
    let out = success(&due.run(None));
    assert!(
        out.contains("looked through the record: 1 answering"),
        "{out}"
    );

    let waiting = City::new("");
    success(&waiting.run(Some("false")));

    for city in [due, waiting] {
        assert_eq!(fs::read_to_string(city.path("calls")).ok(), None);
        assert!(!city.state("wheel-entry.json").exists());
    }
}

#[test]
fn live_it_starts_the_hand_of_a_due_entry() {
    let city = City::new(CLOSED);
    let out = success(&city.run(Some("true")));
    assert!(out.contains("looked through the record"), "{out}");
    assert_eq!(city.calls("weforge-method hand city wheel-entry-trial"), 1);
    assert_eq!(city.calls("mail send"), 0);
}

#[test]
fn an_entry_its_hand_set_down_is_left_to_the_mayor_until_nobody_holds_it() {
    let city = City::new(CLOSED);
    success(&city.run(Some("true")));
    // As `gc weforge-method clear --set-down` leaves the entry's bead.
    fs::write(city.path("holder"), "mayor").unwrap();

    success(&city.run(Some("true")));
    success(&city.run(Some("true")));

    assert_eq!(city.calls("weforge-method hand"), 1);
    assert_eq!(city.calls("mail send"), 0);

    fs::write(city.path("holder"), "").unwrap();
    success(&city.run(Some("true")));

    assert_eq!(city.calls("weforge-method hand"), 2);
}

#[test]
fn live_it_tells_once_what_waits_and_keeps_it() {
    let city = City::new("");
    success(&city.run(Some("true")));
    success(&city.run(Some("true")));
    assert_eq!(city.calls("mail send liaison"), 1);
    let kept: Value =
        serde_json::from_slice(&fs::read(city.state("wheel-entry.json")).unwrap()).unwrap();
    assert!(kept["told"]["wheel:close:trial"].is_object(), "{kept}");
}

/// A city where the sweep told of the close that is waited on, and left
/// `letters` unsent.
fn after_the_sweep(letters: Value) -> City {
    let city = City::new("");
    fs::create_dir_all(city.state("")).unwrap();
    let told = json!({"at": NOW, "to": "liaison", "subject": "s", "line": "l", "next": ""});
    let sweep = json!({"told": {"wheel:close:trial": told, "session:x:held": told},
        "letters": letters, "last_complete": NOW});
    fs::write(city.state("wake-sweep.json"), sweep.to_string()).unwrap();
    city
}

#[test]
fn its_first_live_run_takes_up_what_the_sweep_told_of_the_wheel() {
    let city = after_the_sweep(json!([]));

    success(&city.run(Some("true")));

    assert_eq!(city.calls("mail send"), 0);
    let kept: Value =
        serde_json::from_slice(&fs::read(city.state("wheel-entry.json")).unwrap()).unwrap();
    let keys: Vec<&String> = kept["told"].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["wheel:close:trial"]);
}

#[test]
fn what_the_sweep_never_sent_is_told_again() {
    let city = after_the_sweep(json!([
        {"to": "liaison", "key": "k", "subject": "s", "body": "b"}
    ]));

    success(&city.run(Some("true")));

    assert_eq!(city.calls("mail send liaison"), 1);
}

#[test]
fn a_switch_that_says_neither_is_refused() {
    let city = City::new(CLOSED);
    let output = city.run(Some("yes"));
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(city.calls(""), 0);
}
