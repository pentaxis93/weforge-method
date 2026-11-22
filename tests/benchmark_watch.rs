//! `weforge-benchmark watch` reads only files the city writes: the session
//! reconciler's trace for the tick's durations (Decision 21) and the event
//! log's tail for hook timeouts (Decision 22).
//!
//! The event log's tail is tested here on the library: `events` is the one
//! reader of it, and the watch asks it for `hook.timed_out`. A log is made in a temporary directory from the
//! fixtures in `tests/fixtures/benchmark/events/`: `head.jsonl` (sequences 1 to
//! 10), `before-rotation.jsonl` (11 and 12, the first a `hook.timed_out`) and
//! `after-rotation.jsonl` (13 and 14, the second a `hook.timed_out`).

mod support;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use serde_json::{Value, json};
use support::Harness;
use tempfile::TempDir;
use weforge_method::benchmark::watch::{self, Mail, Reason};
use weforge_method::events::Cursor;

/// The log read as the watch reads it: its timeouts counted.
mod events {
    use std::path::Path;

    use weforge_method::events::{self, Cursor, Event};

    pub struct Read {
        pub cursor: Cursor,
        pub timeouts: u64,
        pub gap: bool,
        pub events: Vec<Event>,
        pub earlier: Vec<Event>,
    }

    pub fn read(dir: &Path, cursor: Option<&Cursor>) -> Result<Read, String> {
        let tail = events::read(dir, cursor, &["hook.timed_out"])?;
        Ok(Read {
            cursor: tail.cursor,
            timeouts: tail.events.len() as u64,
            gap: tail.gap,
            events: tail.events,
            earlier: tail.earlier,
        })
    }
}

fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/benchmark/events")
        .join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// A city's `.gc` directory holding an event log of the fixture's head.
struct Log {
    _tmp: TempDir,
    dir: PathBuf,
}

impl Log {
    fn new() -> Log {
        let tmp = tempfile::Builder::new()
            .prefix("weforge-events-")
            .tempdir()
            .expect("temporary directory");
        let dir = tmp.path().to_path_buf();
        fs::write(dir.join("events.jsonl"), fixture("head.jsonl")).expect("the log");
        Log { _tmp: tmp, dir }
    }

    fn append(&self, text: &str) {
        use std::io::Write;
        fs::OpenOptions::new()
            .append(true)
            .open(self.dir.join("events.jsonl"))
            .and_then(|mut file| file.write_all(text.as_bytes()))
            .expect("append to the log");
    }

    /// What gc does at a rotation: the log is renamed to a `.rotating-` file
    /// naming its sequence window, and a new log is started.
    fn rotate(&self, first: u64, last: u64) -> PathBuf {
        let rotating = self.dir.join(format!(
            "events.jsonl.rotating-20261121T091500Z-seq-{first}-{last}"
        ));
        fs::rename(self.dir.join("events.jsonl"), &rotating).expect("rename the log");
        fs::write(self.dir.join("events.jsonl"), "").expect("a new log");
        rotating
    }

    /// What gc does next: the `.rotating-` file is compressed to the archive
    /// named for the same window, and removed.
    fn compress(&self, rotating: &Path, first: u64, last: u64) {
        let status = Command::new("gzip")
            .arg("-k")
            .arg(rotating)
            .status()
            .expect("gzip runs");
        assert!(status.success(), "gzip the rotating file");
        fs::rename(
            format!("{}.gz", rotating.display()),
            self.dir.join(format!(
                "events.jsonl.archive-20261121T091500Z-seq-{first}-{last}.gz"
            )),
        )
        .expect("name the archive");
        fs::remove_file(rotating).expect("remove the rotating file");
    }
}

/// The cursor is kept in the watch's state file between runs, so each run reads
/// it back from JSON as the next run will.
fn kept(cursor: &Cursor) -> Cursor {
    serde_json::from_str(&serde_json::to_string(cursor).expect("the cursor is JSON"))
        .expect("the cursor reads back")
}

/// A run with no cursor starts at the log's head and counts nothing; the next
/// counts the timeouts written since, once.
#[test]
fn a_timeout_in_the_log_is_counted_once() {
    let log = Log::new();
    let first = events::read(&log.dir, None).expect("the first read");
    assert_eq!(first.timeouts, 0, "a first run starts at the head");
    assert!(!first.gap);

    log.append(&fixture("before-rotation.jsonl"));
    let second = events::read(&log.dir, Some(&kept(&first.cursor))).expect("the second read");
    assert_eq!(second.timeouts, 1);
    assert!(!second.gap);

    let third = events::read(&log.dir, Some(&kept(&second.cursor))).expect("the third read");
    assert_eq!(third.timeouts, 0, "an event is counted by one run only");
}

/// A whole line that is not an event, or has no sequence, is an error and never
/// skipped: were `seq` renamed, a reader that skipped every line would count no
/// timeout and say nothing. The watch tells an error as a breach.
#[test]
fn a_changed_event_log_is_unreadable() {
    let log = Log::new();
    let first = events::read(&log.dir, None).expect("the first read");

    log.append("not json\n");
    assert!(
        events::read(&log.dir, Some(&kept(&first.cursor))).is_err(),
        "a whole line that is not JSON"
    );

    let log = Log::new();
    let first = events::read(&log.dir, None).expect("the first read");
    log.append("{\"sequence\":11,\"type\":\"hook.timed_out\"}\n");
    assert!(
        events::read(&log.dir, Some(&kept(&first.cursor))).is_err(),
        "a whole line with no seq"
    );

    // A line still being written is left for the next run, not an error.
    let log = Log::new();
    let first = events::read(&log.dir, None).expect("the first read");
    log.append("{\"seq\":11,\"ty");
    let partial = events::read(&log.dir, Some(&kept(&first.cursor))).expect("a partial line");
    assert_eq!(partial.timeouts, 0);
    assert_eq!(
        partial.cursor, first.cursor,
        "the partial line is not passed"
    );

    // A rotated file in a changed form is unreadable too.
    let log = Log::new();
    let first = events::read(&log.dir, None).expect("the first read");
    let rotating = log.rotate(1, 12);
    fs::write(&rotating, "not json\n").expect("a changed rotated file");
    log.append(&event(13, "bead.updated"));
    assert!(
        events::read(&log.dir, Some(&kept(&first.cursor))).is_err(),
        "a rotated file that is not in the form"
    );
}

/// An event log the watch cannot read is a breach of its own, never a clear.
#[test]
fn an_unreadable_event_log_is_a_breach() {
    let t = Watch::new();
    t.run("2026-11-21T10:00:00Z");
    let log = t.gc().join("events.jsonl");
    let mut text = fs::read_to_string(&log).unwrap();
    text.push_str("{\"sequence\":11,\"type\":\"hook.timed_out\"}\n");
    fs::write(&log, text).unwrap();
    t.answer(&watch::breach_mail(&[Reason::EventLogUnreadable]));
    t.run("2026-11-21T10:15:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY]);
}

/// An event written just before a rotation is found by the run after it, in the
/// archive once the rotation has compressed the old log, and in the `.rotating-`
/// file while it has not. Either way, the events of the new log are read after
/// it, and none is read twice.
#[test]
fn no_event_is_missed_across_a_rotation() {
    for compressed in [false, true] {
        let log = Log::new();
        let before = events::read(&log.dir, None).expect("the read before");
        log.append(&fixture("before-rotation.jsonl"));
        let rotating = log.rotate(1, 12);
        log.append(&fixture("after-rotation.jsonl"));
        if compressed {
            log.compress(&rotating, 1, 12);
        }
        let which = if compressed {
            "the archive"
        } else {
            "the rotating file"
        };

        let after = events::read(&log.dir, Some(&kept(&before.cursor)))
            .unwrap_or_else(|error| panic!("the read after, from {which}: {error}"));
        assert_eq!(
            after.timeouts, 2,
            "the timeout at 11 from {which} and the one at 14 from the new log"
        );
        assert!(!after.gap, "no gap with {which} to read");

        let again = events::read(&log.dir, Some(&kept(&after.cursor))).expect("the read again");
        assert_eq!(again.timeouts, 0, "none is read twice, with {which}");
        assert!(!again.gap);
    }
}

/// A read returns the events of the kinds asked for, with their fields, in
/// sequence order across a rotation; a first read returns none as new, and
/// gives what the log already held as earlier.
#[test]
fn a_read_gives_the_events_of_the_kinds_asked_for() {
    let log = Log::new();
    log.append(&event(11, "hook.timed_out"));
    let first = events::read(&log.dir, None).expect("the first read");
    assert!(first.events.is_empty(), "a first read finds nothing new");
    let earlier: Vec<u64> = first.earlier.iter().map(|event| event.seq).collect();
    assert_eq!(earlier, vec![11], "the timeout the log held is earlier");

    log.append(&event(12, "bead.updated"));
    let rotating = log.rotate(1, 12);
    log.append(&fixture("after-rotation.jsonl"));
    log.compress(&rotating, 1, 12);
    let second = events::read(&log.dir, Some(&kept(&first.cursor))).expect("the second read");
    assert!(
        second.earlier.is_empty(),
        "only a first read gives earlier events"
    );
    assert_eq!(second.events.len(), 1, "{:?}", second.events);
    let timeout = &second.events[0];
    assert_eq!(timeout.seq, 14);
    assert_eq!(timeout.kind, "hook.timed_out");
    assert_eq!(timeout.ts, "2026-11-21T09:14:00Z");
    assert_eq!(timeout.subject, "scratch-14");
    assert_eq!(timeout.message, "", "a field the event lacks is empty");
}

/// One event line, as the log holds it.
fn event(seq: u64, kind: &str) -> String {
    format!(
        "{{\"seq\":{seq},\"type\":\"{kind}\",\"ts\":\"2026-11-21T09:00:00Z\",\"actor\":\"gc\"}}\n"
    )
}

/// Where the log has been rotated more than once since the last run and the
/// oldest archive kept starts after the cursor, the events between are gone.
/// That is told as a gap, and the read starts again at the log's head, so what
/// the log still holds is counted.
#[test]
fn a_cursor_older_than_every_archive_is_a_gap() {
    let log = Log::new();
    let before = events::read(&log.dir, None).expect("the read before");
    assert_eq!(before.cursor, kept(&before.cursor));

    // The log and the archive of 20 to 30 are all that is kept of 11 to 40.
    let archive = log
        .dir
        .join("events.jsonl.rotating-20261121T080000Z-seq-20-30");
    let body: String = (20..=30).map(|seq| event(seq, "bead.updated")).collect();
    fs::write(&archive, body).expect("the rotated file");
    log.compress(&archive, 20, 30);
    let newer: String = (31..=40)
        .map(|seq| {
            event(
                seq,
                if seq == 35 {
                    "hook.timed_out"
                } else {
                    "bead.updated"
                },
            )
        })
        .collect();
    // A new log, as a rotation makes one: another inode than the cursor's.
    fs::remove_file(log.dir.join("events.jsonl")).expect("remove the old log");
    fs::write(log.dir.join("events.jsonl"), newer).expect("the new log");

    let after = events::read(&log.dir, Some(&kept(&before.cursor))).expect("the read after");
    assert!(
        after.gap,
        "the cursor is older than the oldest archive kept"
    );
    assert_eq!(after.timeouts, 1, "the read starts again at the log's head");
    let again = events::read(&log.dir, Some(&kept(&after.cursor))).expect("the read again");
    assert!(!again.gap, "a gap is told by one run only");
    assert_eq!(again.timeouts, 0);
}

/// A rotation that no event followed is not a gap: nothing is lost, and the
/// next run reads the new log from its start.
#[test]
fn a_rotation_with_nothing_after_it_is_not_a_gap() {
    let log = Log::new();
    let before = events::read(&log.dir, None).expect("the read before");
    let rotating = log.rotate(1, 10);
    log.compress(&rotating, 1, 10);

    let quiet = events::read(&log.dir, Some(&kept(&before.cursor))).expect("the quiet read");
    assert!(!quiet.gap);
    assert_eq!(quiet.timeouts, 0);

    log.append(&event(11, "hook.timed_out"));
    let next = events::read(&log.dir, Some(&kept(&quiet.cursor))).expect("the next read");
    assert!(!next.gap);
    assert_eq!(next.timeouts, 1, "the new log is read from its start");
}

use weforge_method::benchmark::trace;
use weforge_method::clock::Utc;

/// A recorded trace root: one day's segment of the session reconciler's trace,
/// with a cycle outside the hour, other record types inside it, and three
/// cycles inside it (20 s, 30 s and 45 s).
fn recorded() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/benchmark/trace")
}

fn at(text: &str) -> Utc {
    Utc::parse(text).expect("a time")
}

/// The tick's durations are the cycle records' of the last hour, and no other
/// record's, in seconds.
#[test]
fn the_hours_cycles_are_read_from_the_segments() {
    let mut cycles = trace::cycles(&recorded(), at("2026-11-21T10:00:00Z")).expect("the cycles");
    cycles.sort_by(f64::total_cmp);
    assert_eq!(cycles, [20.0, 30.0, 45.0]);
    let later = trace::cycles(&recorded(), at("2026-11-21T11:30:00Z")).expect("the cycles");
    assert!(later.is_empty(), "no cycle ended in the hour before 11:30");
}

#[test]
fn a_trace_that_names_phases_counts_tick_cycles_alone() {
    let tmp = tempfile::tempdir().expect("temporary trace");
    let day = tmp.path().join("segments/2026/11/21");
    fs::create_dir_all(&day).expect("the day's directory");
    let records = [
        ("tick", "patrol", 20_000),
        ("tick", "poke", 10_000),
        ("orders", "", 120_000),
        ("startup", "", 90_000),
    ];
    let segment: String = records
        .iter()
        .map(|(phase, trigger, millis)| {
            format!(
                "{}\n",
                json!({
                    "record_type": "cycle_result",
                    "ts": "2026-11-21T09:30:00Z",
                    "duration_ms": millis,
                    "fields": {"phase": phase, "trigger": trigger}
                })
            )
        })
        .collect();
    fs::write(day.join("segment-000001.jsonl"), segment).expect("a segment");

    let mut cycles =
        trace::cycles(tmp.path(), at("2026-11-21T10:00:00Z")).expect("the tick cycles");
    cycles.sort_by(f64::total_cmp);
    assert_eq!(cycles, [10.0, 20.0]);
    let cycles = trace::cycles_between(
        tmp.path(),
        at("2026-11-21T09:00:00Z"),
        at("2026-11-21T10:00:00Z"),
    )
    .unwrap();
    assert_eq!(cycles.patrol, [20.0]);
    assert_eq!(cycles.mix["orders"].count, 1);
    assert_eq!(cycles.mix["orders"].seconds, 120.0);
    assert_eq!(cycles.mix["orders"].durations, [120.0]);
    assert_eq!(cycles.mix["startup"].count, 1);
    assert_eq!(cycles.mix["startup"].seconds, 90.0);
}

#[test]
fn a_trace_without_phases_counts_every_cycle() {
    let mut cycles = trace::cycles_between(
        &recorded(),
        at("2026-11-21T09:00:00Z"),
        at("2026-11-21T10:00:00Z"),
    )
    .unwrap();
    cycles.tick.sort_by(f64::total_cmp);
    assert_eq!(cycles.tick, [20.0, 30.0, 45.0]);
    assert!(cycles.patrol.is_empty());
    assert!(cycles.mix.is_empty());
}

/// A trace that is missing, or a record that no longer has the fields the watch
/// reads, is an error and never an empty hour: a Gas City bump can change the
/// form without notice, and an error is told as a breach.
#[test]
fn a_missing_or_changed_trace_is_unreadable() {
    let tmp = tempfile::tempdir().expect("temporary directory");
    assert!(
        trace::cycles(tmp.path(), at("2026-11-21T10:00:00Z")).is_err(),
        "no segments directory"
    );
    let day = tmp.path().join("segments/2026/11/21");
    fs::create_dir_all(&day).expect("the day's directory");
    fs::write(
        day.join("segment-000001.jsonl"),
        "{\"record_type\":\"cycle_result\",\"ts\":\"2026-11-21T09:30:00Z\",\"took\":\"20s\"}\n",
    )
    .expect("a segment");
    assert!(
        trace::cycles(tmp.path(), at("2026-11-21T10:00:00Z")).is_err(),
        "a cycle record with no duration"
    );
    fs::write(day.join("segment-000001.jsonl"), "not json\n").expect("a segment");
    assert!(
        trace::cycles(tmp.path(), at("2026-11-21T10:00:00Z")).is_err(),
        "a line that is not JSON"
    );
    fs::write(
        day.join("segment-000001.jsonl"),
        "{\"record_type\":\"cycle_result\",\"ts\":\"2026-11-21T09:30:00Z\",\"duration_ms\":2000}\n{\"record_type\":\"cyc",
    )
    .expect("a segment");
    assert_eq!(
        trace::cycles(tmp.path(), at("2026-11-21T10:00:00Z")).expect("a half-written last line"),
        [2.0],
        "the line being written is left for the next run"
    );
}

/// A city for the program's runs: `.gc/events.jsonl` holding the fixture's head,
/// a trace with a healthy hour, and the test double as `gc`, which answers only
/// the mail the test says the run may send.
struct Watch {
    h: Harness,
    city: PathBuf,
}

/// A healthy hour: the tick is far under 75% of the default patrol of 30 s.
const HEALTHY: [(&str, u64); 2] = [
    ("2026-11-21T09:40:00Z", 10_000),
    ("2026-11-21T09:50:00Z", 12_000),
];
/// An hour with a tick over the line: 40 s and 50 s against 22.5 s.
const SLOW: [(&str, u64); 2] = [
    ("2026-11-21T09:40:00Z", 40_000),
    ("2026-11-21T09:50:00Z", 50_000),
];

impl Watch {
    fn new() -> Watch {
        let h = Harness::new();
        h.link("gc");
        h.link("bd");
        let city = h.root.path().join("city");
        fs::create_dir_all(city.join(".gc")).unwrap();
        let city = city.canonicalize().unwrap();
        fs::write(city.join(".gc/events.jsonl"), fixture("head.jsonl")).unwrap();
        fs::write(h.root.path().join("answers.json"), "{}").unwrap();
        let watch = Watch { h, city };
        watch.trace(&HEALTHY);
        watch
    }

    fn gc(&self) -> PathBuf {
        self.city.join(".gc")
    }

    fn segment(&self) -> PathBuf {
        self.gc()
            .join("runtime/session-reconciler-trace/segments/2026/11/21/segment-000001.jsonl")
    }

    /// Make the trace hold exactly these cycles, each as `(ended, duration_ms)`.
    fn trace(&self, cycles: &[(&str, u64)]) {
        let segment = self.segment();
        fs::create_dir_all(segment.parent().unwrap()).unwrap();
        let text: String = cycles
            .iter()
            .map(|(ended, millis)| {
                format!(
                    "{{\"record_type\":\"cycle_result\",\"ts\":\"{ended}\",\"duration_ms\":{millis}}}\n"
                )
            })
            .collect();
        fs::write(segment, text).unwrap();
    }

    /// Answer the one send of `mail` that a run may make.
    fn answer(&self, mail: &Mail) {
        let path = self.h.root.path().join("answers.json");
        let mut answers: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        let key = json!([
            "gc",
            [
                "--city",
                self.city.to_str().unwrap(),
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "--dedup",
                mail.dedup,
                "-s",
                mail.subject,
                "-m",
                mail.body,
                "--json"
            ]
        ])
        .to_string();
        let sent = json!({"stdout": json!({"id": "notice-one", "notified": true}).to_string()});
        answers
            .as_object_mut()
            .unwrap()
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(sent);
        fs::write(path, answers.to_string()).unwrap();
    }

    fn run(&self, now: &str) -> Output {
        let output = self.run_raw(now);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    fn run_raw(&self, now: &str) -> Output {
        let mut env = self.h.env();
        env.insert("GC_CITY".into(), self.city.display().to_string());
        env.insert("WEFORGE_NOW".into(), now.into());
        env.insert(
            "STUB_FIXTURE".into(),
            self.h
                .root
                .path()
                .join("answers.json")
                .display()
                .to_string(),
        );
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
            .arg("watch")
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env)
            .output()
            .unwrap()
    }

    /// The `--dedup` key of each mail the runs sent, in order.
    fn keys(&self) -> Vec<String> {
        self.h
            .calls()
            .iter()
            .filter(|call| call["argv"][2] == "mail" && call["argv"][3] == "send")
            .map(|call| {
                let argv = call["argv"].as_array().unwrap();
                let at = argv.iter().position(|arg| arg == "--dedup").unwrap();
                argv[at + 1].as_str().unwrap().to_string()
            })
            .collect()
    }
}

fn slow() -> Mail {
    watch::breach_mail(&[Reason::TickOverLine {
        p95: 50.0,
        line: 22.5,
    }])
}

#[test]
fn the_watch_judges_the_tick_p95() {
    let t = Watch::new();
    let write = |poke| {
        let records = [
            json!({"record_type": "cycle_result", "ts": "2026-11-21T09:30:00Z", "duration_ms": 10_000, "fields": {"phase": "tick", "trigger": "patrol"}}),
            json!({"record_type": "cycle_result", "ts": "2026-11-21T09:40:00Z", "duration_ms": poke, "fields": {"phase": "tick", "trigger": "poke"}}),
            json!({"record_type": "cycle_result", "ts": "2026-11-21T09:50:00Z", "duration_ms": 120_000, "fields": {"phase": "orders"}}),
        ];
        let text: String = records.iter().map(|record| format!("{record}\n")).collect();
        fs::write(t.segment(), text).unwrap();
    };
    write(12_000);
    t.run("2026-11-21T10:00:00Z");
    assert!(
        t.keys().is_empty(),
        "orders must not breach the tick figure"
    );
    write(40_000);
    t.answer(&watch::breach_mail(&[Reason::TickOverLine {
        p95: 40.0,
        line: 22.5,
    }]));
    t.run("2026-11-21T10:00:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY], "poke ticks must enter p95");
}

/// While a breach holds, each run sends the same mail under one key; gc's dedup
/// suppresses it while the mail is open (Decision 23).
#[test]
fn a_breach_is_told_with_one_key_while_it_holds() {
    let t = Watch::new();
    t.trace(&SLOW);
    t.answer(&slow());
    t.answer(&slow());
    t.run("2026-11-21T10:00:00Z");
    t.run("2026-11-21T10:15:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY, watch::BREACH_KEY]);
    assert_eq!(t.h.calls().len(), 2, "one gc call a run and no other");
}

/// An hour with no breach after it ends it, and the clear is told once, with the
/// count of the runs that found the breach, not of every run while it held, under
/// a key of its own.
#[test]
fn a_clear_is_told_once_with_the_count() {
    let t = Watch::new();
    t.trace(&SLOW);
    t.answer(&slow());
    t.answer(&slow());
    t.run("2026-11-21T10:00:00Z");
    t.run("2026-11-21T10:15:00Z");

    // The tick is healthy again, but the hour since the last breach is not over.
    t.trace(&[
        ("2026-11-21T10:00:00Z", 10_000),
        ("2026-11-21T10:25:00Z", 12_000),
    ]);
    t.run("2026-11-21T10:30:00Z");
    assert_eq!(
        t.keys(),
        [watch::BREACH_KEY, watch::BREACH_KEY],
        "nothing is sent before the hour is over"
    );

    t.trace(&[
        ("2026-11-21T10:30:00Z", 10_000),
        ("2026-11-21T11:10:00Z", 12_000),
    ]);
    // Two runs found the breach; the clean run at 10:30 and this one did not.
    t.answer(&watch::clear_mail("2026-11-21T10:00:00Z", 2));
    t.run("2026-11-21T11:15:00Z");
    assert_eq!(
        t.keys(),
        [
            watch::BREACH_KEY,
            watch::BREACH_KEY,
            "weforge.benchmark.clear.2026-11-21T10:00:00Z"
        ]
    );

    t.run("2026-11-21T11:30:00Z");
    assert_eq!(t.keys().len(), 3, "a clear is told once");
}

/// A trace that cannot be read is a breach, never a clear.
#[test]
fn an_unreadable_trace_is_a_breach() {
    let t = Watch::new();
    fs::remove_dir_all(t.gc().join("runtime")).unwrap();
    t.answer(&watch::breach_mail(&[Reason::TraceUnreadable]));
    t.run("2026-11-21T10:00:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY]);
}

/// An hour with no cycle record in it is a breach too: a controller that wrote
/// none is not a healthy one.
#[test]
fn an_empty_hour_of_trace_is_a_breach() {
    let t = Watch::new();
    t.trace(&[("2026-11-21T07:00:00Z", 10_000)]);
    t.answer(&watch::breach_mail(&[Reason::TraceEmpty]));
    t.run("2026-11-21T10:00:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY]);
}

/// Any hook timeout since the last run is a breach, however fast the tick is.
#[test]
fn a_hook_timeout_is_a_breach() {
    let t = Watch::new();
    t.run("2026-11-21T10:00:00Z");
    assert!(
        t.keys().is_empty(),
        "the first run starts at the log's head"
    );
    let log = t.gc().join("events.jsonl");
    let mut text = fs::read_to_string(&log).unwrap();
    text.push_str(&fixture("before-rotation.jsonl"));
    fs::write(&log, text).unwrap();
    t.answer(&watch::breach_mail(&[Reason::HookTimeouts(1)]));
    t.run("2026-11-21T10:15:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY]);
}

/// A cursor older than every archive kept is a breach of its own: events between
/// were lost, and a log that lost events cannot be said to hold none.
#[test]
fn a_cursor_older_than_every_archive_is_a_breach() {
    let t = Watch::new();
    t.run("2026-11-21T10:00:00Z");
    let archive = t
        .gc()
        .join("events.jsonl.rotating-20261121T080000Z-seq-20-30");
    let body: String = (20..=30).map(|seq| event(seq, "bead.updated")).collect();
    fs::write(&archive, body).unwrap();
    assert!(
        Command::new("gzip")
            .arg(&archive)
            .status()
            .unwrap()
            .success()
    );
    fs::rename(
        format!("{}.gz", archive.display()),
        t.gc()
            .join("events.jsonl.archive-20261121T080000Z-seq-20-30.gz"),
    )
    .unwrap();
    fs::remove_file(t.gc().join("events.jsonl")).unwrap();
    let newer: String = (31..=40).map(|seq| event(seq, "bead.updated")).collect();
    fs::write(t.gc().join("events.jsonl"), newer).unwrap();
    t.answer(&watch::breach_mail(&[Reason::EventGap]));
    t.run("2026-11-21T10:15:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY]);
}

/// The watch reads files. On an hour with nothing to tell it runs no `gc` or
/// `bd`, however many times it runs.
#[test]
fn the_watch_makes_no_gc_or_bd_call_without_a_send() {
    let t = Watch::new();
    for now in [
        "2026-11-21T10:00:00Z",
        "2026-11-21T10:15:00Z",
        "2026-11-21T10:30:00Z",
    ] {
        t.run(now);
    }
    assert!(t.h.calls().is_empty(), "calls: {:?}", t.h.calls());
}

/// A breach whose mail did not go through is sent at the next run, though the
/// hook timeout that began it is behind the cursor by then.
#[test]
fn a_breach_not_told_is_told_at_the_next_run() {
    let t = Watch::new();
    t.run("2026-11-21T10:00:00Z");
    let log = t.gc().join("events.jsonl");
    let mut text = fs::read_to_string(&log).unwrap();
    text.push_str(&fixture("before-rotation.jsonl"));
    fs::write(&log, text).unwrap();

    // gc is not answering this mail: the double fails the call.
    let failed = t.run_raw("2026-11-21T10:15:00Z");
    assert_eq!(
        failed.status.code(),
        Some(1),
        "a send that failed is a failed run"
    );
    assert_eq!(t.keys(), [watch::BREACH_KEY], "the send was tried");

    t.answer(&watch::breach_mail(&[Reason::HookTimeouts(1)]));
    t.run("2026-11-21T10:30:00Z");
    assert_eq!(t.keys(), [watch::BREACH_KEY, watch::BREACH_KEY]);
}
