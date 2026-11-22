//! The trigger starts a timed reading where one is due, at most one per deploy
//! side, none while one runs, and one a week between deploys (Decision 20, and
//! the spec's layer 3). It reads the kept results and the reading's lock, and it
//! starts `weforge-benchmark reading --by order` detached.
//!
//! A city is made in a temporary directory with the results a case needs, written
//! through `benchmark::result`. `gc` is a stand-in that answers `version`, and
//! `weforge-benchmark` is a stand-in on `PATH` that records the arguments it was
//! started with, so no test starts a reading or touches a live city.

mod support;

use std::collections::{BTreeMap, HashMap};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::{Duration, Instant};

use support::Harness;
use weforge_method::benchmark::result::{self, Context, LedgerFigures, Reading};
use weforge_method::benchmark::trigger::{self, Cause, Decision};

/// The deploy side the stand-in `gc` gives: its `version` line, a ` | `, and the
/// pack's pin, which a city with no `packs.lock` gives as `unknown`.
const SIDE: &str = "gc v1.5.1 (test) | unknown | lane=unknown";
const NOW: &str = "2026-11-21T10:00:00Z";

const GC: &str = r#"
echo "gc $*" >> "$TRIGGER_LOG"
case "$*" in
    *"version"*) echo "gc v1.5.1 (test)" ;;
esac
"#;

/// Each start of the program is one line of its arguments.
const BENCHMARK: &str = r#"
echo "benchmark $*" >> "$TRIGGER_LOG"
"#;

const BD: &str = r#"
echo "bd $*" >> "$TRIGGER_LOG"
"#;

struct City {
    h: Harness,
    city: PathBuf,
    log: PathBuf,
}

impl City {
    fn new() -> City {
        let h = Harness::new();
        let city = h.root.path().join("city");
        fs::create_dir_all(city.join(".gc")).unwrap();
        fs::write(city.join("city.toml"), "[workspace]\nname = \"city\"\n").unwrap();
        let city = city.canonicalize().unwrap();
        support::stand_in(&h.bin.join("gc"), GC);
        support::stand_in(&h.bin.join("journalctl"), "exit 0\n");
        support::stand_in(&h.bin.join("bd"), BD);
        support::stand_in(&h.bin.join("weforge-benchmark"), BENCHMARK);
        let log = h.root.path().join("trigger.log");
        City { h, city, log }
    }

    fn env(&self) -> HashMap<OsString, OsString> {
        let mut env: HashMap<String, String> = self.h.env();
        env.insert("HOME".into(), self.h.root.path().display().to_string());
        env.insert(
            "WEFORGE_BENCHMARK_WATCH_SAMPLE_SECONDS".into(),
            "0.001".into(),
        );
        env.insert("TRIGGER_LOG".into(), self.log.display().to_string());
        env.insert("WEFORGE_NOW".into(), NOW.into());
        let proc = self.h.root.path().join("proc");
        fs::create_dir_all(&proc).unwrap();
        env.insert("WEFORGE_BENCHMARK_PROC".into(), proc.display().to_string());
        env.insert("GC_HOME".into(), self.city.display().to_string());
        env.into_iter()
            .map(|(key, value)| (key.into(), value.into()))
            .collect()
    }

    /// Keep a reading started `started`, on `side`, judged or not.
    fn keep(&self, started: &str, side: &str, judged: bool) {
        let reading = Reading {
            order_failures: BTreeMap::new(),
            wake_order_failures: BTreeMap::new(),
            started: started.into(),
            judged,
            not_judged_because: (!judged).then(|| "the load is not normal".to_string()),
            quiet: false,
            no_collapse: None,
            context: Context {
                load_average: vec![1.0, 1.0, 1.0],
                steal_percent: None,
                event_log_bytes: None,
                gc_version: side.split(" | ").next().unwrap().into(),
                pack_pin: side.split(" | ").nth(1).unwrap().into(),
                lane: "unknown".into(),
                deploy_side: side.into(),
                deploy_side_end: None,
                machine: "babbie".into(),
                patrol_seconds: Some(60.0),
                started_by: "order".into(),
            },
            measures: BTreeMap::new(),
            tick_patrol_median: None,
            tick_patrol_count: 0,
            cycle_mix: BTreeMap::new(),
            figures: BTreeMap::new(),
            ledger: LedgerFigures::default(),
            notes: Vec::new(),
            active_seconds: None,
        };
        result::write(&result::directory(&self.city), &reading).expect("keep the reading");
    }

    /// A reading is running: its lock names a live process, this test's own.
    fn running(&self) {
        let dir = weforge_method::state::city_dir(&self.city).join("benchmark");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("lock"), format!("{}\n", std::process::id())).unwrap();
    }

    fn decide(&self) -> Decision {
        trigger::run(&self.city, &self.env()).expect("the trigger runs")
    }

    /// What the programs on `PATH` were called with, in order, one call a line.
    fn calls(&self) -> Vec<String> {
        fs::read_to_string(&self.log)
            .map(|text| text.lines().map(str::to_string).collect())
            .unwrap_or_default()
    }

    /// The reading is started detached, so its first line can come after the
    /// trigger has returned.
    fn started(&self) -> Vec<String> {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            let started: Vec<String> = self
                .calls()
                .into_iter()
                .filter(|call| call.starts_with("benchmark "))
                .collect();
            if !started.is_empty() || Instant::now() > deadline {
                return started;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// The program the order runs, with `args`.
    fn program(&self, args: &[&str]) -> Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"));
        command.args(args).env_clear();
        for (key, value) in self.env() {
            command.env(key, value);
        }
        command.output().expect("the program runs")
    }
}

fn started_a_reading(calls: &[String]) -> bool {
    calls
        .iter()
        .any(|call| call.contains("reading") && call.contains("--by order"))
}

#[test]
fn a_restarted_supervisor_makes_the_trigger_ask_again() {
    let city = City::new();
    let supervisor = city.h.root.path().join("proc/400");
    fs::create_dir_all(&supervisor).unwrap();
    fs::write(supervisor.join("cmdline"), b"gc\0supervisor\0run\0").unwrap();
    let restart = |start: u64, lane: &str| {
        fs::write(
            supervisor.join("stat"),
            format!("400 (gc) S 1 400 400 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {start} 1 1 0\n"),
        )
        .unwrap();
        fs::write(
            supervisor.join("environ"),
            format!(
                "GC_HOME={}\0GC_BEADS_PROXIED_NATIVE={lane}\0",
                city.city.display()
            ),
        )
        .unwrap();
    };
    restart(100, "0");
    city.keep(
        "2026-11-19T10:00:00Z",
        "gc v1.5.1 (test) | unknown | lane=off",
        true,
    );
    assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
    assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
    let asks = || {
        city.calls()
            .iter()
            .filter(|call| call.contains("version"))
            .count()
    };
    assert_eq!(asks(), 1);
    // Same binary, pin and pid; a new start identifies a new supervisor.
    restart(200, "1");
    assert_eq!(city.decide(), Decision::Start(Cause::NewSide));
    assert_eq!(asks(), 2);
    assert!(started_a_reading(&city.started()));
}

#[test]
fn an_old_side_without_a_lane_matches_no_new_side() {
    let city = City::new();
    city.keep("2026-11-19T10:00:00Z", "gc v1.5.1 (test) | unknown", true);
    assert_eq!(city.decide(), Decision::Start(Cause::NewSide));
}

/// A judged reading of the deploy side the city is on, taken two days ago,
/// leaves it alone.
#[test]
fn no_second_reading_for_a_judged_side() {
    let city = City::new();
    city.keep("2026-11-19T10:00:00Z", SIDE, true);
    assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
    // Nothing is started, and a moment later still nothing.
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        city.calls()
            .iter()
            .all(|call| !call.starts_with("benchmark "))
    );
}

/// `gc version` loads the whole city config, so the order asks it once a deploy,
/// not at every run: with a judged side, an unchanged `gc` and an unchanged pin,
/// the next run makes no `gc` call. A new pin, or a new `gc`, asks again.
#[test]
fn the_steady_state_run_makes_no_gc_call() {
    let city = City::new();
    city.keep("2026-11-19T10:00:00Z", SIDE, true);
    let asks = |city: &City| {
        city.calls()
            .iter()
            .filter(|call| call.starts_with("gc "))
            .count()
    };

    // The first run asks, and keeps the side it was told.
    assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
    assert_eq!(asks(&city), 1, "{:?}", city.calls());

    // The runs after it ask nothing.
    for _ in 0..3 {
        assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
    }
    assert_eq!(
        asks(&city),
        1,
        "a judged side, the same gc and the same pin ask no gc: {:?}",
        city.calls()
    );

    // A deploy that moves the pack's pin changes the side: the run asks again,
    // and finds the side has no judged reading.
    fs::write(
        city.city.join("pack.toml"),
        "[imports.weforge-method]\nsource = \"https://example.test/pack\"\n",
    )
    .unwrap();
    fs::write(
        city.city.join("packs.lock"),
        "[packs.\"https://example.test/pack\"]\ncommit = \"abc123\"\n",
    )
    .unwrap();
    assert_eq!(city.decide(), Decision::Start(Cause::NewSide));
    assert_eq!(asks(&city), 2, "{:?}", city.calls());

    // A deploy that replaces `gc` asks again, whatever the pin.
    let city = City::new();
    city.keep("2026-11-19T10:00:00Z", SIDE, true);
    assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
    assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
    assert_eq!(asks(&city), 1);
    // The deploy puts a new `gc` at a new path, and the link on `PATH` follows it.
    let deployed = city.h.root.path().join("deployed");
    fs::create_dir(&deployed).unwrap();
    let fixture = deployed.join("gc");
    fs::copy(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stand-in.sh"),
        &fixture,
    )
    .unwrap();
    let link = city.h.bin.join("gc");
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&fixture, &link).unwrap();
    fs::write(
        support::stand_in_script(&link),
        "echo \"gc $*\" >> \"$TRIGGER_LOG\"\necho \"gc v1.5.2 (newer)\"\n",
    )
    .unwrap();
    assert_eq!(city.decide(), Decision::Start(Cause::NewSide));
    assert_eq!(asks(&city), 2, "{:?}", city.calls());
}

/// A city with no judged reading starts one, and so does a deploy that changed
/// the side, though the old side's reading is only a day old.
#[test]
fn a_new_side_starts_one() {
    let city = City::new();
    assert_eq!(city.decide(), Decision::Start(Cause::NoJudgedReading));
    let started = city.started();
    assert_eq!(started.len(), 1, "one start: {started:?}");
    assert!(
        started_a_reading(&started),
        "the program is started as the order starts a reading: {started:?}"
    );

    let city = City::new();
    city.keep("2026-11-20T10:00:00Z", "gc v1.5.0 (older) | unknown", true);
    assert_eq!(city.decide(), Decision::Start(Cause::NewSide));
    assert!(started_a_reading(&city.started()));
}

/// The same side, judged seven days ago, is read again.
#[test]
fn a_week_old_reading_starts_one() {
    let city = City::new();
    city.keep("2026-11-14T10:00:00Z", SIDE, true);
    assert_eq!(city.decide(), Decision::Start(Cause::Week));
    assert!(started_a_reading(&city.started()));

    // Six days and a few hours is not yet a week.
    let city = City::new();
    city.keep("2026-11-14T22:00:00Z", SIDE, true);
    assert_eq!(city.decide(), Decision::Leave(Cause::SideJudged));
}

/// A reading holds its lock for its whole run; while a live process holds it,
/// nothing is started, whatever the kept results say.
#[test]
fn none_while_a_reading_runs() {
    let city = City::new();
    city.running();
    assert_eq!(city.decide(), Decision::Leave(Cause::Running));
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        city.calls()
            .iter()
            .all(|call| !call.starts_with("benchmark "))
    );
}

/// A reading that ended at its load check timed nothing and is kept as not
/// judged. It is not a reading of its side: the next run starts one again.
#[test]
fn a_reading_off_its_load_is_tried_again() {
    let city = City::new();
    city.keep("2026-11-21T09:45:00Z", SIDE, false);
    assert_eq!(city.decide(), Decision::Start(Cause::NoJudgedReading));
    assert!(started_a_reading(&city.started()));

    // With a judged reading of an older side behind it, the side is new.
    let city = City::new();
    city.keep("2026-11-20T10:00:00Z", "gc v1.5.0 (older) | unknown", true);
    city.keep("2026-11-21T09:45:00Z", SIDE, false);
    assert_eq!(city.decide(), Decision::Start(Cause::NewSide));
}

/// The order is off until the city's override turns it on: with the variable
/// unset, `watch --order` makes no call and starts nothing; with it set to `on`,
/// the trigger runs after the watch.
#[test]
fn the_order_is_off_without_the_override() {
    let city = City::new();
    let city_dir = city.city.display().to_string();
    let output = city.program(&["watch", "--order", "--city", &city_dir]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    std::thread::sleep(Duration::from_millis(300));
    assert!(
        city.calls().is_empty(),
        "an order that is off calls nothing: {:?}",
        city.calls()
    );

    // The override says anything but `on`: still off.
    let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"));
    command
        .args(["watch", "--order", "--city", &city_dir])
        .env_clear()
        .env("WEFORGE_BENCHMARK", "off");
    for (key, value) in city.env() {
        command.env(key, value);
    }
    assert_eq!(command.output().unwrap().status.code(), Some(0));
    std::thread::sleep(Duration::from_millis(300));
    assert!(city.calls().is_empty());

    // On: the watch runs, whatever it finds, and the trigger starts the reading
    // a city with no judged reading is owed.
    let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"));
    command
        .args(["watch", "--order", "--city", &city_dir])
        .env_clear()
        .env("WEFORGE_BENCHMARK", "on");
    for (key, value) in city.env() {
        command.env(key, value);
    }
    command.output().expect("the order runs");
    assert!(
        started_a_reading(&city.started()),
        "the order that is on starts the reading: {:?}",
        city.calls()
    );
}
