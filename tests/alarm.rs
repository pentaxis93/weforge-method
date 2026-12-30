//! The alarm's runs, on a written log and written state files. `gc`, `tmux`,
//! `pgrep` and `curl` are stand-ins that record what they are asked; times are
//! minutes after `T0`, and `WEFORGE_NOW` is fixed to the run's.

use std::cell::Cell;
use std::fs;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;

use serde_json::json;
use weforge_method::clock::Utc;

const T0: i64 = 1_798_400_000;
const SECRET: &str = "https://ping.invalid/alarm-secret";

/// Each stand-in records its call; a file beside it says how it answers.
const STANDINS: [(&str, &str); 4] = [
    (
        "gc",
        r#"echo "gc $3 $4 $5 $6 $7 $8 $9 ${10}" >>"$S/calls"
[ "$6" != --from ] || [ "$7" = controller ] || exit 1
[ ! -e "$S/on-$4" ] || . "$S/on-$4"
[ ! -e "$S/fail-$4" ]"#,
    ),
    (
        "tmux",
        r#"[ ! -e "$S/no-tmux" ] || exit 1
cat "$S/${3#list-}" 2>/dev/null; true"#,
    ),
    ("pgrep", r#"[ -e "$S/harness" ]"#),
    (
        "curl",
        r#"case " $* " in
*" --config "*) read -r config; echo "ping $config $*" >>"$S/calls" ;;
*) [ ! -e "$S/on-ask" ] || . "$S/on-ask"
   cat "$S/pending" 2>/dev/null || echo '{"supported":true}' ;;
esac"#,
    ),
];

struct City {
    dir: tempfile::TempDir,
    live: bool,
    /// Minutes after `T0` of the watcher's last useful run, when not the run's.
    watched: Option<i64>,
    /// The log's last sequence.
    seq: Cell<u64>,
}

struct Ran {
    success: bool,
    calls: String,
}

impl Ran {
    fn has(&self, words: &str) -> bool {
        self.calls.contains(words)
    }

    /// The reasons of a ring, when the run rang.
    fn rang(&self) -> bool {
        self.has("/fail\"")
    }

    fn quiet(&self) -> bool {
        self.success && !self.has("gc ") && self.has("ping ") && !self.rang()
    }
}

fn at(minute: i64) -> String {
    Utc((T0 + minute * 60) as u64).to_string()
}

fn millis(minute: i64) -> i64 {
    (T0 + minute * 60) * 1000
}

impl City {
    fn new() -> City {
        let dir = tempfile::tempdir().unwrap();
        for path in [
            "bin",
            ".claude/sessions",
            "weforge/.gc/runtime/packs/weforge-method",
        ] {
            fs::create_dir_all(dir.path().join(path)).unwrap();
        }
        for (name, body) in STANDINS {
            let path = dir.path().join("bin").join(name);
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }
        fs::write(dir.path().join("ping"), format!("{SECRET}\n")).unwrap();
        fs::write(dir.path().join("weforge/.gc/events.jsonl"), "").unwrap();
        let city = City {
            dir,
            live: true,
            watched: None,
            seq: Cell::new(0),
        };
        city.event(-1000, "order.completed", "controller", "o", "");
        city
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    fn state(&self, name: &str) -> PathBuf {
        self.path("weforge/.gc/runtime/packs/weforge-method")
            .join(name)
    }

    fn set(&self, file: &str, text: &str) {
        fs::write(self.path(file), text).unwrap();
    }

    /// The harness's file for `name`: a process that started at `started` and
    /// has been in `status` since `since`. The process is the test's own, or
    /// another of the living for a `second` one.
    fn harness(&self, name: &str, status: &str, since: i64, started: i64, second: bool) {
        let pid = if second {
            std::os::unix::process::parent_id()
        } else {
            std::process::id()
        };
        let stat = fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
        let start = stat.rsplit(')').next().unwrap();
        let start = start.split_whitespace().nth(19).unwrap();
        let state = json!({"pid": pid, "procStart": start, "status": status,
            "startedAt": millis(started), "statusUpdatedAt": millis(since),
            "tmux": format!("{name}:@1.%1")});
        self.set(&format!(".claude/sessions/{name}.json"), &state.to_string());
    }

    fn session(&self, name: &str, status: &str, since: i64) {
        self.harness(name, status, since, -600, false);
    }

    fn event(&self, minute: i64, kind: &str, actor: &str, subject: &str, message: &str) {
        self.seq.set(self.seq.get() + 1);
        let event = json!({"seq": self.seq.get(), "ts": at(minute), "type": kind, "actor": actor,
            "subject": subject, "message": message});
        let mut log = fs::OpenOptions::new()
            .append(true)
            .open(self.path("weforge/.gc/events.jsonl"))
            .unwrap();
        writeln!(log, "{event}").unwrap();
    }

    fn mail(&self, minute: i64, id: &str, from: &str, to: &str) {
        self.event(minute, "mail.sent", from, id, to);
    }

    /// A run with the watcher's record as the watcher would leave it.
    fn run(&self, minute: i64) -> Ran {
        let watched = self.watched.unwrap_or(minute);
        let record = json!({"useful_at": at(watched), "event_at": at(minute),
            "unjudged": [{"case": "x", "since": at(0), "why": "the session list failed"}]});
        self.run_over(minute, "watch-record.json", &record.to_string())
    }

    /// A run that finds `text` in the state directory's `file`.
    fn run_over(&self, minute: i64, file: &str, text: &str) -> Ran {
        fs::write(self.state(file), text).unwrap();
        let _ = fs::remove_file(self.path("calls"));
        let path = format!(
            "{}:{}",
            self.path("bin").display(),
            std::env::var("PATH").unwrap()
        );
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-alarm"));
        command
            .env("PATH", path)
            .env("S", self.dir.path())
            .env("HOME", self.dir.path())
            .env("WEFORGE_NOW", at(minute))
            .arg("--city")
            .arg(self.path("weforge"))
            .arg("--ping")
            .arg(self.path("ping"));
        if self.live {
            command.arg("--live");
        }
        let output = command.output().unwrap();
        for stream in [&output.stdout, &output.stderr] {
            assert!(!String::from_utf8_lossy(stream).contains("secret"));
        }
        Ran {
            success: output.status.success(),
            calls: fs::read_to_string(self.path("calls")).unwrap_or_default(),
        }
    }

    fn noted(&self) -> String {
        fs::read_to_string(self.state("alarm-silent.log")).unwrap_or_default()
    }
}

/// A Mayor idle since before a letter that arrived at minute 0.
fn untaken() -> City {
    let city = City::new();
    city.session("mayor", "idle", -5);
    city.session("liaison", "idle", -5);
    city.mail(0, "m1", "controller", "mayor");
    city
}

#[test]
fn a_mayor_that_takes_no_mail_is_nudged_then_restarted_then_rung() {
    let city = untaken();
    assert!(city.run(1).quiet());
    let nudged = city.run(2);
    assert!(nudged.has("gc session nudge mayor"), "{}", nudged.calls);
    assert!(city.run(4).quiet(), "one nudge for one letter");
    assert!(city.run(14).quiet());
    let told = city.run(15);
    assert!(
        told.has("gc mail send liaison --from controller -s"),
        "{}",
        told.calls
    );
    assert!(told.has("gc session reset mayor"), "{}", told.calls);
    assert!(!told.rang() && told.success);
    assert!(
        city.run(17).quiet(),
        "one mail and one restart for one case"
    );
    let rung = city.run(45);
    assert!(rung.rang(), "{}", rung.calls);
    assert!(rung.has("The mayor is stuck: it does not take its mail."));
    assert!(!rung.has("gc "), "{}", rung.calls);
}

#[test]
fn a_liaison_is_told_of_and_never_restarted() {
    let city = City::new();
    city.session("mayor", "idle", -5);
    city.session("liaison", "shell", -500);
    assert!(
        city.run(0).quiet(),
        "hours at rest with a command behind it"
    );
    city.event(1, "mail.replied", "mayor", "r1", "liaison");
    assert!(
        city.run(3).has("gc session nudge liaison"),
        "a reply is mail"
    );
    let told = city.run(16);
    assert!(told.has("gc mail send mayor"), "{}", told.calls);
    assert!(!told.has("reset"), "{}", told.calls);
}

#[test]
fn a_session_in_a_turn_is_neither_nudged_nor_restarted() {
    let city = untaken();
    city.session("mayor", "busy", -1);
    assert!(
        city.run(25).quiet(),
        "a command of 25 minutes is part of the turn"
    );
    let hung = city.run(45);
    assert!(hung.has("gc mail send liaison"), "{}", hung.calls);
    assert!(!hung.has("reset") && !hung.has("nudge"), "{}", hung.calls);
    city.event(46, "bead.updated", "mayor", "wm-1", "");
    assert!(city.run(75).quiet(), "it acted, so the case is over");
}

#[test]
fn the_alarms_letter_is_nudged_for_as_any_other() {
    let city = untaken();
    city.run(2);
    assert!(city.run(15).has("gc mail send liaison"));
    city.mail(15, "a1", "controller", "liaison");
    assert!(city.run(17).has("nudge liaison"));
}

#[test]
fn its_own_note_waits_for_no_turn() {
    let city = City::new();
    city.session("mayor", "idle", -5);
    city.session("liaison", "idle", -5);
    city.mail(0, "m1", "mayor", "mayor");
    assert!(city.run(20).quiet());
}

#[test]
fn a_letter_taken_ends_the_wait() {
    for taken in ["mail.read", "mail.marked_read", "mail.archived"] {
        let city = untaken();
        city.run(2);
        city.event(3, taken, "mayor", "m1", "");
        assert!(city.run(30).quiet(), "{taken}");
    }
}

#[test]
fn a_letter_whose_reading_the_log_never_shows_ends_with_its_turn() {
    let city = untaken();
    city.run(2);
    city.session("mayor", "idle", 3);
    assert!(city.run(4).quiet());
    city.harness("mayor", "idle", 9, 9, true);
    assert!(city.run(30).quiet(), "no nudge for the next process");
    city.session("mayor", "waiting", 31);
    assert!(
        city.run(90).quiet(),
        "nor is it unread where the state is unknown"
    );
}

#[test]
fn a_turn_seen_only_while_it_runs_ends_the_wait_too() {
    let city = untaken();
    city.run(2);
    city.session("mayor", "busy", 3);
    city.run(4);
    city.harness("mayor", "idle", 9, 9, true);
    assert!(city.run(30).quiet());
}

#[test]
fn what_cannot_be_read_is_not_read_as_empty() {
    for (file, words) in [
        ("alarm.json", "it cannot read its state"),
        ("watch-record.json", "The watcher's record cannot be read."),
    ] {
        let city = City::new();
        city.session("mayor", "idle", -5);
        city.session("liaison", "idle", -5);
        city.run(0);
        let run = city.run_over(1, file, "{");
        assert!(run.has(words) && run.rang(), "{file}: {}", run.calls);
    }
    let city = City::new();
    city.set("weforge/.gc/events.jsonl", "");
    assert!(city.run(0).has("it finds no event in the event log"));
    city.set("weforge/.gc/events.jsonl", "not an event\n");
    assert!(city.run(1).has("it cannot read a line of the event log"));
    // One bad line among good ones fails the run, though a restart is due.
    let city = untaken();
    city.run(2);
    let log = fs::read_to_string(city.path("weforge/.gc/events.jsonl")).unwrap();
    city.set("weforge/.gc/events.jsonl", &format!("{log}not an event\n"));
    city.event(3, "order.completed", "controller", "o", "");
    let run = city.run(15);
    assert!(run.rang() && !run.has("gc "), "{}", run.calls);
    // A line still being written waits for its end.
    let city = City::new();
    city.session("mayor", "idle", -5);
    city.session("liaison", "idle", -5);
    let log = fs::read_to_string(city.path("weforge/.gc/events.jsonl")).unwrap();
    city.set("weforge/.gc/events.jsonl", &format!("{log}{{\"seq\""));
    assert!(city.run(0).quiet());
    let garbled = json!({"useful_at": at(1), "event_at": "then"}).to_string();
    let run = city.run_over(1, "watch-record.json", &garbled);
    assert!(
        run.has("The watcher's record cannot be read."),
        "{}",
        run.calls
    );
}

#[test]
fn a_process_that_started_after_the_nudge_is_nudged_anew() {
    let city = untaken();
    city.run(2);
    city.harness("mayor", "idle", 9, 9, true);
    let again = city.run(16);
    assert!(
        again.has("nudge mayor") && !again.has("reset"),
        "{}",
        again.calls
    );
    assert!(city.run(29).has("reset mayor"));
}

#[test]
fn a_command_that_ends_is_no_turn() {
    let city = untaken();
    city.session("mayor", "shell", -5);
    city.run(2);
    city.session("mayor", "idle", 5);
    let again = city.run(16);
    assert!(
        again.has("nudge mayor") && !again.has("reset"),
        "{}",
        again.calls
    );
    assert!(city.run(29).has("reset mayor"));
}

#[test]
fn two_letters_left_after_a_restart_cost_no_second() {
    let city = untaken();
    // Named to come before the first letter.
    city.mail(1, "a", "controller", "mayor");
    city.run(2);
    city.run(4);
    assert!(city.run(16).has("reset mayor"));
    // The new process takes a turn before its first nudge, and then none.
    city.harness("mayor", "busy", 17, 17, false);
    assert!(city.run(18).quiet());
    city.harness("mayor", "idle", 19, 17, false);
    assert!(city.run(20).has("nudge mayor"));
    let left = city.run(34);
    assert!(left.quiet(), "{}", left.calls);
    assert!(city.run(46).rang());
}

#[test]
fn a_gone_mayor_restarted_once_that_does_not_come_back_rings() {
    let city = City::new();
    city.session("liaison", "idle", -5);
    city.set("panes", "mayor 7\n");
    assert!(city.run(0).quiet(), "gone is told after 15 minutes");
    let gone = city.run(15);
    assert!(gone.has("gc mail send liaison"), "{}", gone.calls);
    assert!(gone.has("gc session reset mayor"), "{}", gone.calls);
    assert!(city.run(30).quiet());
    let rung = city.run(45);
    assert!(
        rung.has("The mayor is stuck: it is gone."),
        "{}",
        rung.calls
    );
}

#[test]
fn a_gone_mayor_is_left_while_someone_types_there() {
    let city = City::new();
    city.session("liaison", "idle", -5);
    city.set("panes", "mayor 7\n");
    city.set("clients", &format!("mayor {}\n", T0 + 14 * 60));
    city.run(0);
    assert!(!city.run(15).has("reset"));
    assert!(city.run(29).has("reset mayor"));
}

#[test]
fn a_mayor_that_comes_back_during_the_mail_is_gone_anew_when_it_dies_again() {
    let city = City::new();
    city.session("liaison", "idle", -5);
    city.set("panes", "mayor 7\n");
    city.run(0);
    city.session("mayor", "idle", -5);
    let state = ".claude/sessions/mayor.json";
    fs::rename(city.path(state), city.path("back")).unwrap();
    city.set("on-send", &format!("mv \"$S/back\" \"$S/{state}\""));
    let back = city.run(15);
    assert!(back.has("mail send liaison") && !back.has("reset"));
    fs::remove_file(city.path(state)).unwrap();
    assert!(city.run(17).quiet());
}

#[test]
fn a_mayor_with_its_terminal_gone_is_restarted() {
    let city = City::new();
    city.session("liaison", "idle", -5);
    city.run(0);
    assert!(city.run(15).has("reset mayor"));
}

#[test]
fn a_tmux_that_cannot_be_asked_restarts_nothing() {
    let city = City::new();
    city.session("liaison", "idle", -5);
    city.set("no-tmux", "");
    city.run(0);
    assert!(city.run(60).quiet(), "no terminal is known to be gone");
    let city = untaken();
    city.set("no-tmux", "");
    city.run(2);
    let told = city.run(15);
    assert!(told.has("mail send liaison") && !told.has("reset"));
}

#[test]
fn a_living_mayor_is_left_while_a_prompt_waits_or_cannot_be_asked_about() {
    for answer in [r#"{"supported":true,"pending":{"request_id":"a"}}"#, ""] {
        let city = untaken();
        city.set("pending", answer);
        city.run(2);
        let told = city.run(15);
        assert!(
            told.has("mail send liaison") && !told.has("reset"),
            "{answer}"
        );
    }
}

#[test]
fn a_turn_that_begins_during_the_checks_stops_the_restart() {
    let city = untaken();
    city.run(2);
    city.session("mayor", "busy", 14);
    fs::rename(city.path(".claude/sessions/mayor.json"), city.path("turn")).unwrap();
    city.session("mayor", "idle", -5);
    city.set(
        "on-ask",
        "cp \"$S/turn\" \"$S/.claude/sessions/mayor.json\"\n",
    );
    assert!(!city.run(15).has("reset"));
}

#[test]
fn an_unreadable_file_of_a_living_process_restarts_nothing() {
    for (pid, restarts) in [
        (std::os::unix::process::parent_id(), false),
        (999_999_999, true),
    ] {
        let city = untaken();
        city.run(2);
        city.set(&format!(".claude/sessions/{pid}.json"), "{");
        assert_eq!(city.run(15).has("reset mayor"), restarts, "{pid}");
    }
}

#[test]
fn an_unknown_state_restarts_nothing() {
    let city = untaken();
    city.session("mayor", "waiting", -5);
    assert!(city.run(20).quiet());
    let told = city.run(45);
    assert!(told.has("mail send liaison"), "{}", told.calls);
    assert!(!told.has("reset") && !told.has("nudge"), "{}", told.calls);
    assert!(city.run(75).rang());
}

#[test]
fn a_harness_with_no_file_is_unknown_and_not_gone() {
    let city = City::new();
    city.session("liaison", "idle", -5);
    city.set("panes", "mayor 7\n");
    city.set("harness", "");
    city.run(0);
    assert!(city.run(60).quiet());
}

#[test]
fn a_mail_or_a_restart_that_fails_rings_at_once() {
    for fails in ["send", "reset"] {
        let city = untaken();
        city.set(&format!("fail-{fails}"), "");
        city.run(2);
        let told = city.run(15);
        assert!(told.rang(), "{fails}: {}", told.calls);
    }
}

#[test]
fn both_stuck_rings_at_once() {
    let city = untaken();
    city.mail(0, "l1", "controller", "liaison");
    city.run(2);
    let told = city.run(15);
    assert!(told.rang() && told.has("The mayor is stuck"));
    assert!(told.has("The liaison is stuck"));
}

#[test]
fn a_nudge_that_fails_pings_nothing_and_is_made_again() {
    let city = untaken();
    city.set("fail-nudge", "");
    let failed = city.run(2);
    assert!(!failed.success && !failed.has("ping "), "{}", failed.calls);
    fs::remove_file(city.path("fail-nudge")).unwrap();
    assert!(city.run(4).has("nudge mayor"));
}

#[test]
fn a_nudge_that_no_turn_is_seen_to_follow_is_made() {
    let city = untaken();
    let words = "nudge: submit Enter delivered to tmux but not confirmed";
    city.set("on-nudge", &format!("echo '{words}' >&2; exit 1"));
    let nudged = city.run(2);
    assert!(
        nudged.has("nudge mayor") && nudged.success,
        "{}",
        nudged.calls
    );
    assert!(city.run(4).quiet());
    // Nor does a letter that came since put the restart off: no nudge is made
    // to a session that takes none.
    city.mail(12, "m2", "controller", "mayor");
    let told = city.run(15);
    assert!(told.has("reset mayor"), "{}", told.calls);
    assert!(!told.has("nudge"), "{}", told.calls);
    // Such words excuse no restart that failed.
    let city = untaken();
    city.run(2);
    city.set("on-reset", &format!("echo '{words}' >&2; exit 1"));
    assert!(city.run(15).rang());
}

#[test]
fn a_run_that_cannot_save_its_state_acts_on_nothing_and_says_so() {
    let city = untaken();
    fs::create_dir(city.state("alarm.json.new")).unwrap();
    let run = city.run(2);
    assert!(
        run.has("cannot save its state") && run.rang(),
        "{}",
        run.calls
    );
    assert!(!run.has("gc "), "{}", run.calls);
}

#[test]
fn a_watcher_that_has_stopped_rings_with_its_reason() {
    let mut city = City::new();
    city.session("mayor", "idle", -5);
    city.session("liaison", "idle", -5);
    city.watched = Some(0);
    assert!(city.run(19).quiet());
    let rung = city.run(20);
    assert!(rung.rang(), "{}", rung.calls);
    assert!(rung.has("no useful run for 20 minutes. the session list failed"));
}

#[test]
fn a_silent_run_writes_what_it_would_do_and_does_none_of_it() {
    let mut city = untaken();
    city.live = false;
    city.watched = Some(-30);
    let first = city.run(2);
    assert!(first.quiet() && first.has(SECRET), "{}", first.calls);
    let told = city.run(15);
    assert!(told.quiet(), "{}", told.calls);
    assert!(city.run(17).quiet());
    assert!(city.run(45).quiet(), "it rings nobody");
    let noted = city.noted();
    for words in [
        "would nudge the mayor",
        "would mail the liaison: The mayor is stuck",
        "would restart the mayor",
        "would ring: The watcher",
        "would ring: The mayor is stuck",
    ] {
        assert_eq!(noted.matches(words).count(), 1, "{words} in {noted}");
    }
    city.live = true;
    assert!(
        city.run(46).has("gc session nudge mayor"),
        "the live alarm starts with no mark of the silent one"
    );
}

#[test]
fn a_session_that_acted_and_then_went_is_not_rung_as_hung() {
    let city = untaken();
    city.session("mayor", "busy", -1);
    city.run(45);
    city.event(73, "bead.updated", "mayor", "wm-1", "");
    fs::remove_file(city.path(".claude/sessions/mayor.json")).unwrap();
    assert!(!city.run(75).rang());
}

#[test]
fn a_case_gives_the_reason_that_holds_now() {
    let city = untaken();
    city.session("mayor", "busy", -1);
    city.run(45);
    fs::remove_file(city.path(".claude/sessions/mayor.json")).unwrap();
    city.run(46);
    city.run(61);
    let rung = city.run(75);
    assert!(
        rung.has("The mayor is stuck: it is gone."),
        "{}",
        rung.calls
    );
}

#[test]
fn the_ping_url_goes_to_curl_on_standard_input() {
    let city = City::new();
    city.session("mayor", "idle", -5);
    city.session("liaison", "idle", -5);
    let run = city.run(0);
    let sent = format!("ping url = \"{SECRET}\"");
    assert!(run.success && run.calls.starts_with(&sent), "{}", run.calls);
    // Only there: not among its arguments.
    assert_eq!(run.calls.matches(SECRET).count(), 1, "{}", run.calls);
}
