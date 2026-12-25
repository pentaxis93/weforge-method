//! `weforge-benchmark reading` times the city's measures under normal load,
//! judges them against the figures (Decision 16) and keeps one result per
//! reading (Decision 19).
//!
//! The judging is tested here on the library: `benchmark::figures` reads
//! `assets/benchmark/figures.toml`, `benchmark::result` reads and writes a
//! reading's result file, and the baseline's readings are a fixture in the
//! result's form (`tests/fixtures/benchmark/r0/reading.json`), transcribed from
//! the investigation's raw readings of 2026-11-20 with no store ID.

mod support;

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::Value;
use support::Harness;
use weforge_method::benchmark::figures::{Figures, Verdict};
use weforge_method::benchmark::reading::{
    self, Probe, Run, Timed, World, assemble, load_problems, session_rows,
};
use weforge_method::benchmark::result::{self, Reading};
use weforge_method::clock::Utc;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn figures() -> Figures {
    let text = fs::read_to_string(root().join("assets/benchmark/figures.toml"))
        .expect("the figures file exists");
    Figures::from_toml(&text).expect("the figures file parses")
}

fn baseline() -> Reading {
    let text = fs::read_to_string(root().join("tests/fixtures/benchmark/r0/reading.json"))
        .expect("the baseline fixture exists");
    Reading::from_json(&text).expect("the baseline fixture is in the result's form")
}

/// The baseline was taken before the fixes, so it breaks every figure it has a
/// sample for. That it has a sample for each of these is part of the test: a
/// fixture that dropped a measure would otherwise pass by saying nothing. The
/// ledger did not attend it, so it has no wait share and the coordination wait
/// figure is not in the answer. Judging a figure is separate from whether the
/// run was judged: the baseline's counts are far under the sampling rule, and
/// its figures are read all the same.
#[test]
fn the_baseline_fails_its_figures() {
    let verdicts = figures().judge(&baseline());
    let mut names: Vec<&str> = verdicts.iter().map(|judged| judged.name.as_str()).collect();
    names.sort();
    assert_eq!(
        names,
        [
            "bead_read",
            "capacity_card",
            "coordination_cpu",
            "gc_call",
            "hooks",
            "tick",
        ],
        "the figures the baseline has a sample for"
    );
    for judged in &verdicts {
        assert_eq!(
            judged.verdict,
            Verdict::Fails,
            "the baseline against `{}`",
            judged.name
        );
    }
}

/// Match the hostname the reading records and keep Babbie's 1.5-core
/// ceiling separate from the reference machine's one core.
#[test]
fn the_reference_machines_cpu_is_judged_on_the_reference_machine() {
    let judged = |machine: &str, cores: f64| {
        let mut reading = baseline();
        reading.context.machine = machine.to_string();
        reading.ledger.coordination_cpu_cores = Some(cores);
        figures()
            .judge(&reading)
            .into_iter()
            .find(|judged| judged.name == "coordination_cpu")
            .map(|judged| judged.verdict)
    };
    assert_eq!(judged("reference-1", 1.93), Some(Verdict::Fails));
    assert_eq!(judged("reference-1", 0.88), Some(Verdict::Holds));
    assert_eq!(judged("reference-1", 1.0), Some(Verdict::Holds));
    assert_eq!(judged("reference-1", 1.01), Some(Verdict::Fails));
    assert_eq!(judged("babbie", 1.2), Some(Verdict::Holds));
    assert_eq!(
        judged("another", 1.2),
        None,
        "no bound is for a machine unnamed"
    );
}

/// The bead read's figure, set by the operator on 2026-11-22 from part 1's full
/// reading: `gc bd show` at a median of at most 1 s and a p95 of at most 2 s, as
/// a `gc` call, and a bare `bd show` at a median of at most 0.5 s. Part 1's
/// reading holds it; either read over its bound breaks it.
#[test]
fn the_bead_read_is_judged_against_the_operators_figure() {
    let judged = |gc: (f64, f64), bare: (f64, f64)| {
        let mut reading = baseline();
        for (name, (median, p95)) in [("gc_bd_show", gc), ("bd_show", bare)] {
            let measure = reading.measures.get_mut(name).expect("the baseline has it");
            measure.median = median;
            measure.p95 = Some(p95);
        }
        figures()
            .judge(&reading)
            .into_iter()
            .find(|judged| judged.name == "bead_read")
            .map(|judged| judged.verdict)
    };
    // Part 1's full reading on Babbie.
    assert_eq!(judged((0.82, 1.79), (0.25, 0.48)), Some(Verdict::Holds));
    assert_eq!(judged((1.01, 1.79), (0.25, 0.48)), Some(Verdict::Fails));
    assert_eq!(judged((0.82, 2.01), (0.25, 0.48)), Some(Verdict::Fails));
    assert_eq!(judged((0.82, 1.79), (0.51, 0.6)), Some(Verdict::Fails));
    // The bare read's figure bounds its median alone.
    assert_eq!(judged((0.82, 1.79), (0.25, 0.9)), Some(Verdict::Holds));
}

/// The exit's measure, the coordination wait share, is judged from the ledger
/// against the operator's figure of 2%, set on 2026-11-22 from part 1's full
/// reading. A reading the ledger gave no share has no sample for it, and the
/// latency from assignment to claim stays reported with no figure.
#[test]
fn the_coordination_wait_share_is_judged_against_two_percent() {
    let judged = |share: Option<f64>| {
        let mut reading = baseline();
        reading.ledger.wait_share = share;
        reading.ledger.claims = Some(4);
        reading.ledger.claim_latency_median = Some(600.0);
        reading.ledger.claim_latency_p95 = Some(3600.0);
        figures()
            .judge(&reading)
            .into_iter()
            .find(|judged| judged.name == "coordination_wait")
            .map(|judged| judged.verdict)
    };
    // Part 1's full reading on Babbie.
    assert_eq!(judged(Some(0.0067)), Some(Verdict::Holds));
    assert_eq!(judged(Some(0.02)), Some(Verdict::Holds));
    assert_eq!(judged(Some(0.021)), Some(Verdict::Fails));
    assert_eq!(judged(None), None, "no share, no sample");
    let text = fs::read_to_string(root().join("assets/benchmark/figures.toml")).unwrap();
    assert!(
        !text.contains("measure = \"claim_latency"),
        "the latency from assignment to claim has no figure"
    );
}

/// Every measure at its count, so the run's figures are judged on all of them.
const FULL: [(Probe, usize); 7] = [
    (Probe::GcVersion, 100),
    (Probe::GcBdShow, 100),
    (Probe::BdShow, 100),
    (Probe::GcEventsSeq, 100),
    (Probe::GcEventsSince, 100),
    (Probe::CapacityCard, 30),
    (Probe::HookPair, 30),
];

/// The result the program writes holds each figure's verdict, coordination's CPU
/// among them, and not only the measures'. The figure tests above judge through
/// `Figures::judge`; this one goes through `assemble`, the path the program takes.
#[test]
fn a_judged_reading_records_each_figures_verdict() {
    let judged = |machine: &str, cores: f64| {
        let mut taken = outcome(run_of(&FULL, 0), false);
        taken.context.machine = machine.to_string();
        taken.ledger.coordination_cpu_cores = Some(cores);
        taken.run.samples.insert(Probe::GcBdShow, vec![0.379; 100]);
        taken.run.samples.insert(Probe::BdShow, vec![0.248; 100]);
        taken.ledger.wait_share = Some(0.071);
        assemble(&figures(), taken, None)
    };
    let on_reference = judged("reference-1", 1.93);
    assert!(on_reference.judged);
    assert_eq!(on_reference.figures["bead_read"].verdict, "holds");
    assert_eq!(on_reference.figures["coordination_wait"].verdict, "fails");
    let cpu = &on_reference.figures["coordination_cpu"];
    assert_eq!(cpu.verdict, "fails");
    assert!(!cpu.provisional);
    assert_eq!(on_reference.figures["gc_call"].verdict, "holds");
    assert_eq!(on_reference.figures["capacity_card"].verdict, "holds");
    assert_eq!(on_reference.figures["hooks"].verdict, "holds");
    assert_eq!(
        judged("reference-1", 0.88).figures["coordination_cpu"].verdict,
        "holds"
    );
    let on_babbie = judged("babbie", 1.2);
    assert_eq!(on_babbie.figures["coordination_cpu"].verdict, "holds");
    assert!(!on_babbie.figures["coordination_cpu"].provisional);
    // The tick is not timed by the reading until the trace reader feeds it, so
    // it has no sample and no verdict.
    assert!(!on_reference.figures.contains_key("tick"));
    // The verdicts are in the file that is kept.
    let text = on_reference.to_json();
    assert!(text.contains("\"coordination_cpu\""), "{text}");
}

/// The two figures set on 2026-11-22 are judged on the path the program takes
/// and kept in the result: the bead read from the timed reads, and the wait
/// share from the ledger. A reading the ledger gave no share holds no verdict
/// for it, and the latency from assignment to claim is kept with no verdict.
#[test]
fn a_judged_reading_records_the_bead_read_and_the_wait_share() {
    let judged = |gc: f64, bare: f64, share: Option<f64>| {
        let mut taken = outcome(run_of(&FULL, 0), false);
        taken.run.samples.insert(Probe::GcBdShow, vec![gc; 100]);
        taken.run.samples.insert(Probe::BdShow, vec![bare; 100]);
        taken.ledger.wait_share = share;
        taken.ledger.claims = Some(3);
        taken.ledger.claim_latency_median = Some(600.0);
        taken.ledger.claim_latency_p95 = Some(3600.0);
        assemble(&figures(), taken, None)
    };
    let reading = judged(0.82, 0.25, Some(0.0067));
    assert!(reading.judged);
    assert_eq!(reading.figures["bead_read"].verdict, "holds");
    assert_eq!(reading.figures["coordination_wait"].verdict, "holds");
    assert_eq!(
        reading.measures["bd_show"].verdict.as_deref(),
        Some("holds")
    );
    assert_eq!(reading.ledger.claim_latency_median, Some(600.0));
    let names: Vec<&str> = reading.figures.keys().map(String::as_str).collect();
    assert!(
        names.iter().all(|name| !name.contains("claim")),
        "the claim latency has no figure: {names:?}"
    );
    let text = reading.to_json();
    assert!(text.contains("\"coordination_wait\""), "{text}");
    assert!(text.contains("\"bead_read\""), "{text}");

    let slow = judged(1.2, 0.6, Some(0.03));
    assert_eq!(slow.figures["bead_read"].verdict, "fails");
    assert_eq!(slow.figures["coordination_wait"].verdict, "fails");
    assert_eq!(slow.measures["bd_show"].verdict.as_deref(), Some("fails"));

    let unread = judged(0.82, 0.25, None);
    assert!(!unread.figures.contains_key("coordination_wait"));
}

/// A figure is judged on the measures that reached their count only.
#[test]
fn a_figure_is_judged_only_on_measures_at_their_count() {
    let mut counts = FULL;
    counts[6] = (Probe::HookPair, 29);
    // A hook pair far over its bound, but short of its count.
    let mut taken = outcome(run_of(&counts, 0), false);
    taken.run.samples.insert(Probe::HookPair, vec![9.0; 29]);
    let reading = assemble(&figures(), taken, None);
    assert!(
        !reading.figures.contains_key("hooks"),
        "a figure with no counted sample is not judged: {:?}",
        reading.figures
    );
    assert!(reading.figures.contains_key("gc_call"));
}

/// The quiet run and a run over its active time are not judged, so they hold no
/// figure verdicts.
#[test]
fn a_run_not_judged_holds_no_figure_verdicts() {
    let quiet = assemble(&figures(), outcome(run_of(&FULL, 0), true), None);
    assert!(quiet.figures.is_empty());
}

/// The figures file is edited by hand, so what it cannot read it refuses.
#[test]
fn a_mistyped_figures_file_is_refused() {
    let text = fs::read_to_string(root().join("assets/benchmark/figures.toml")).unwrap();
    let with = |from: &str, to: &str| {
        assert!(text.contains(from), "the file has `{from}`");
        text.replacen(from, to, 1)
    };
    assert!(Figures::from_toml(&text).is_ok());
    // A statistic misspelt applies nothing.
    let misspelt = with("p95_max = 5.0", "p95max = 5.0");
    assert!(Figures::from_toml(&misspelt).is_err());
    // A bound with no statistic would let a figure hold whatever was measured.
    let bare = with("p95_max = 5.0\ntimeouts_max = 0", "timeouts_max_unset = 0");
    assert!(Figures::from_toml(&bare).is_err());
    let none = with(
        "measure = \"capacity_card\"\nmedian_max = 5.0\np95_max = 10.0",
        "measure = \"capacity_card\"",
    );
    let error = Figures::from_toml(&none).unwrap_err();
    assert!(error.contains("names no statistic"), "{error}");
    // A key the program does not know is not dropped in silence.
    let extra = with("factor = 2.0", "factor = 2.0\nfactr = 3.0");
    assert!(Figures::from_toml(&extra).is_err());
    // The wait share's statistic, misspelt, applies nothing either.
    let share = with("share_max = 0.02", "sharemax = 0.02");
    assert!(Figures::from_toml(&share).is_err());
}

/// Each timed measure has a required count, so a rename of a probe cannot leave
/// a measure judged at any count.
#[test]
fn every_timed_measure_has_a_required_count() {
    let figures = figures();
    for probe in Probe::CHEAP.iter().chain(&Probe::EVERY_THIRD) {
        let need = figures.required(probe.name());
        let expected = match probe {
            Probe::CapacityCard => figures.sampling.card_samples,
            Probe::HookPair => figures.sampling.hook_samples,
            _ => figures.sampling.cheap_samples,
        };
        assert_eq!(need, Some(expected), "{}", probe.name());
    }
}

// The sessions a load check reads: a recorded `bd list` of the session beads,
// of the claimed beads, and `tmux list-sessions`.

fn recorded(name: &str) -> String {
    fs::read_to_string(root().join("tests/fixtures/benchmark/sessions").join(name))
        .unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn rows(claimed: &str) -> Vec<reading::SessionRow> {
    let alive: Vec<String> = recorded("tmux.txt").lines().map(str::to_string).collect();
    let sessions: Value = serde_json::from_str(&recorded("sessions.json")).unwrap();
    let claimed: Value = serde_json::from_str(&recorded(claimed)).unwrap();
    session_rows(&sessions, &claimed, &alive)
}

#[test]
fn the_quiet_check_reads_a_recorded_session_list() {
    // The recorded city: the Mayor, the liaison and a worker, two hands, the
    // benchmark's own session and a closed hand, with the worker and both
    // hands holding claims (one by session bead, one by name, one by alias).
    let busy = rows("claimed-normal.json");
    assert!(
        load_problems(&busy, false).is_empty(),
        "normal load: {:?}",
        load_problems(&busy, false)
    );
    assert!(
        !load_problems(&busy, true).is_empty(),
        "claimed work is not a quiet run"
    );
    // The same sessions with no claim: quiet, and not normal.
    let idle = rows("claimed-none.json");
    assert!(
        load_problems(&idle, true).is_empty(),
        "{:?}",
        load_problems(&idle, true)
    );
    assert!(!load_problems(&idle, false).is_empty());
    // The benchmark's own session and a closed one are no part of the load.
    assert!(
        idle.iter()
            .all(|row| row.name != "benchmark" && row.name != "hand-z")
    );
}

#[test]
fn a_session_not_alive_does_not_count_as_loaded() {
    // The Mayor is in the store but its tmux session is gone.
    let sessions: Value = serde_json::from_str(&recorded("sessions.json")).unwrap();
    let claimed: Value = serde_json::from_str(&recorded("claimed-normal.json")).unwrap();
    let alive: Vec<String> = ["liaison", "implementer-1", "hand-a", "hand-b"]
        .map(String::from)
        .to_vec();
    let problems = load_problems(&session_rows(&sessions, &claimed, &alive), false);
    assert_eq!(problems.len(), 1, "{problems:?}");
}

// A reading's result.

fn run_of(counts: &[(Probe, usize)], timeouts: u64) -> Run {
    let mut samples = BTreeMap::new();
    for (probe, n) in counts {
        samples.insert(*probe, (0..*n).map(|i| 0.5 + i as f64 * 0.001).collect());
    }
    Run {
        stopped: false,
        samples,
        failed: BTreeMap::new(),
        capped: BTreeSet::new(),
        timeouts,
        active: 100.0,
        elapsed: 3700.0,
    }
}

fn outcome(run: Run, quiet: bool) -> reading::Outcome {
    reading::Outcome {
        started: Utc::parse("2026-11-21T10:00:00Z").unwrap(),
        context: baseline().context,
        quiet,
        run,
        ledger: Default::default(),
        ticks: Err("no trace is read in this test".into()),
        notes: Vec::new(),
    }
}

#[test]
fn a_measure_short_of_its_count_is_not_judged() {
    let full = [
        (Probe::GcVersion, 100),
        (Probe::GcBdShow, 100),
        (Probe::BdShow, 100),
        (Probe::GcEventsSeq, 100),
        (Probe::GcEventsSince, 100),
        (Probe::CapacityCard, 30),
        (Probe::HookPair, 29),
    ];
    let reading = assemble(&figures(), outcome(run_of(&full, 0), false), None);
    assert!(reading.judged, "the run itself was judged");
    let hooks = &reading.measures["hook_pair"];
    assert_eq!(hooks.count, 29, "the count it reached is recorded");
    assert_eq!(hooks.verdict.as_deref(), Some("not judged"));
    let card = &reading.measures["capacity_card"];
    assert_eq!(card.count, 30);
    assert_eq!(
        card.verdict.as_deref(),
        Some("holds"),
        "a measure at its count is judged"
    );
    // The bead read has its figure, so a read at its count is judged.
    assert_eq!(
        reading.measures["gc_bd_show"].verdict.as_deref(),
        Some("holds")
    );
    assert_eq!(
        reading.no_collapse.as_deref().map(|text| &text[..10]),
        Some("not judged"),
        "no quiet run to compare with"
    );
}

#[test]
fn the_quiet_run_gives_the_medians_the_no_collapse_figure_compares_with() {
    let counts = [
        (Probe::GcVersion, 100),
        (Probe::GcBdShow, 100),
        (Probe::BdShow, 100),
        (Probe::GcEventsSeq, 100),
        (Probe::GcEventsSince, 100),
        (Probe::CapacityCard, 30),
        (Probe::HookPair, 30),
    ];
    let quiet = assemble(&figures(), outcome(run_of(&counts, 0), true), None);
    assert!(!quiet.judged && quiet.quiet);
    // At normal load every median is three times the quiet machine's.
    let mut slow = run_of(&counts, 0);
    for samples in slow.samples.values_mut() {
        for sample in samples.iter_mut() {
            *sample *= 3.0;
        }
    }
    let loaded = assemble(&figures(), outcome(slow, false), Some(&quiet));
    assert_eq!(loaded.no_collapse.as_deref(), Some("fails"));
    let same = assemble(&figures(), outcome(run_of(&counts, 0), false), Some(&quiet));
    assert_eq!(same.no_collapse.as_deref(), Some("holds"));
}

#[test]
fn a_result_is_never_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let first = baseline();
    let path = result::write(dir.path(), &first).unwrap();
    let before = fs::read_to_string(&path).unwrap();
    let mut other = first.clone();
    other.judged = !other.judged;
    assert!(
        result::write(dir.path(), &other).is_err(),
        "a second result with the same start is refused"
    );
    assert_eq!(fs::read_to_string(&path).unwrap(), before);
    // A reading with another start is kept beside it.
    other.started = "2026-11-20T21:30:00Z".into();
    result::write(dir.path(), &other).unwrap();
    assert_eq!(result::read_all(dir.path()).unwrap().len(), 2);
}

/// The pattern of a store's bead ID: a short prefix, a hyphen and a short
/// hash, with the dotted children's suffixes.
fn store_id() -> Regex {
    Regex::new(r"\b[a-z]{2,4}-[a-z0-9]{4,}(\.[0-9]+)*\b").unwrap()
}

#[test]
fn a_result_holds_no_store_id() {
    // The pattern finds what it is meant to.
    for id in ["wm-ab12cd", "wf-obib.1", "wm-hewcnj"] {
        assert!(store_id().is_match(id), "{id}");
    }
    // The baseline fixture, and a full result built from a run.
    let counts = [
        (Probe::GcVersion, 100),
        (Probe::GcBdShow, 100),
        (Probe::BdShow, 100),
        (Probe::GcEventsSeq, 100),
        (Probe::GcEventsSince, 100),
        (Probe::CapacityCard, 30),
        (Probe::HookPair, 30),
    ];
    let full = assemble(&figures(), outcome(run_of(&counts, 0), false), None).to_json();
    let fixture =
        fs::read_to_string(root().join("tests/fixtures/benchmark/r0/reading.json")).unwrap();
    for (what, text) in [("a result", full), ("the baseline", fixture)] {
        if let Some(found) = store_id().find(&text) {
            panic!("{what} holds {:?}", found.as_str());
        }
    }
}

// The schedule, on a clock of the test's own.

struct Clock {
    now: f64,
    /// What each probe takes.
    cost: HashMap<Probe, f64>,
    /// Probes whose calls fail (`answered: false`), or after how many successes.
    succeed_first: HashMap<Probe, usize>,
    /// Each call as it began: the probe, the active time before it and when.
    calls: Vec<(Probe, f64, f64)>,
    seen: HashMap<Probe, usize>,
    active: f64,
}

impl Clock {
    fn new(cost: &[(Probe, f64)]) -> Clock {
        Clock {
            now: 0.0,
            cost: cost.iter().copied().collect(),
            succeed_first: HashMap::new(),
            calls: Vec::new(),
            seen: HashMap::new(),
            active: 0.0,
        }
    }

    fn failing(mut self, probe: Probe, succeed_first: usize) -> Self {
        self.succeed_first.insert(probe, succeed_first);
        self
    }
}

impl World for Clock {
    fn elapsed(&mut self) -> f64 {
        self.now
    }
    fn wait_until(&mut self, seconds: f64) {
        self.now = self.now.max(seconds);
    }
    fn time(&mut self, probe: Probe) -> Timed {
        let count = self.seen.entry(probe).or_default();
        let index = *count;
        *count += 1;
        let seconds = self.cost[&probe];
        self.calls.push((probe, self.active, self.now));
        self.now += seconds;
        self.active += seconds;
        let answered = self
            .succeed_first
            .get(&probe)
            .is_none_or(|&limit| index < limit);
        Timed {
            seconds,
            answered,
            timeouts: 0,
        }
    }
}

#[test]
fn the_active_time_stays_under_its_cap() {
    let sampling = figures().sampling;
    // The baseline's slow calls: the cap is what keeps the reading from being
    // the load it measures.
    let mut slow = Clock::new(&[
        (Probe::GcVersion, 2.4),
        (Probe::GcBdShow, 20.0),
        (Probe::BdShow, 0.44),
        (Probe::GcEventsSeq, 2.0),
        (Probe::GcEventsSince, 18.9),
        (Probe::CapacityCard, 105.0),
        (Probe::HookPair, 16.0),
    ]);
    let run = reading::schedule(&mut slow, &sampling, 60);
    assert!(
        run.active <= sampling.active_share * run.elapsed,
        "{} s active in {} s",
        run.active,
        run.elapsed
    );
    assert!(run.elapsed <= (sampling.ceiling_minutes * 60) as f64 + 200.0);
    // Past a kind's first call, none began that its last duration would put
    // over its share of the elapsed run.
    let mut seen: HashMap<Probe, f64> = HashMap::new();
    for (probe, active, at) in &slow.calls {
        if let Some(last) = seen.get(probe) {
            assert!(
                active + last <= sampling.active_share * at + 1e-9,
                "{probe:?} began at {at} s with {active} s active and {last} s last"
            );
        }
        seen.insert(*probe, slow.cost[probe]);
    }
    assert!(
        run.samples.values().any(|samples| !samples.is_empty()),
        "something was timed"
    );
}

#[test]
fn a_fast_city_is_timed_to_every_count_in_the_minimum_time() {
    let sampling = figures().sampling;
    let mut fast = Clock::new(&[
        (Probe::GcVersion, 0.2),
        (Probe::GcBdShow, 0.6),
        (Probe::BdShow, 0.4),
        (Probe::GcEventsSeq, 0.3),
        (Probe::GcEventsSince, 0.3),
        (Probe::CapacityCard, 2.0),
        (Probe::HookPair, 1.5),
    ]);
    let run = reading::schedule(&mut fast, &sampling, 60);
    assert!(
        run.elapsed >= 3600.0 && run.elapsed < 3700.0,
        "{}",
        run.elapsed
    );
    for probe in Probe::CHEAP {
        assert_eq!(run.samples[&probe].len(), 100, "{probe:?}");
    }
    assert!(run.samples[&Probe::CapacityCard].len() >= 30);
    assert!(run.samples[&Probe::HookPair].len() >= 30);
}

#[test]
fn every_measure_reaches_its_count_spread_over_the_reading_when_the_share_allows_it() {
    let figures = figures();
    let sampling = &figures.sampling;
    let cases = [
        (
            "r0",
            [
                (Probe::GcVersion, 0.44),
                (Probe::GcBdShow, 0.82),
                (Probe::BdShow, 0.25),
                (Probe::GcEventsSeq, 0.64),
                (Probe::GcEventsSince, 1.90),
                (Probe::CapacityCard, 4.10),
                (Probe::HookPair, 5.72),
            ],
        ),
        (
            "r1",
            [
                (Probe::GcVersion, 0.80),
                (Probe::GcBdShow, 1.31),
                (Probe::BdShow, 0.38),
                (Probe::GcEventsSeq, 1.61),
                (Probe::GcEventsSince, 1.42),
                (Probe::CapacityCard, 5.97),
                (Probe::HookPair, 2.37),
            ],
        ),
    ];
    for (name, costs) in cases {
        let mut clock = Clock::new(&costs);
        let run = reading::schedule(&mut clock, sampling, 60);
        assert!(
            run.active <= sampling.active_share * run.elapsed,
            "{name}: {} s active in {} s",
            run.active,
            run.elapsed
        );
        assert!(
            run.elapsed <= sampling.ceiling_minutes as f64 * 60.0 + 30.0,
            "{name}: ran {} s",
            run.elapsed
        );
        let mut seen: HashMap<Probe, f64> = HashMap::new();
        for (probe, active, at) in &clock.calls {
            if let Some(last) = seen.get(probe) {
                assert!(
                    active + last <= sampling.active_share * at + 1e-9,
                    "{name}: {probe:?} began at {at} s with {active} s active and {last} s last"
                );
            }
            seen.insert(*probe, clock.cost[probe]);
        }
        let minimum = 60.0 * 60.0;
        for probe in Probe::CHEAP.iter().chain(&Probe::EVERY_THIRD) {
            let need = figures.required(probe.name()).unwrap() as usize;
            let got = run.samples.get(probe).map_or(0, Vec::len);
            assert!(
                got >= need,
                "{name}: {:?} got {got} of {need} samples",
                probe
            );
            let times: Vec<f64> = clock
                .calls
                .iter()
                .filter(|(p, _, _)| p == probe)
                .map(|(_, _, at)| *at)
                .collect();
            let first = *times.first().unwrap();
            let last = *times.last().unwrap();
            assert!(
                first <= 300.0 && last >= minimum - 300.0,
                "{name}: {:?} span {first:.0}..{last:.0}s does not cover {minimum:.0}s",
                probe
            );
            let midpoint = (first + last) / 2.0;
            let first_half = times.iter().filter(|&&at| at < midpoint).count();
            let second_half = times.iter().filter(|&&at| at >= midpoint).count();
            assert!(
                first_half >= need / 4 && second_half >= need / 4,
                "{name}: {:?} samples bunched ({first_half} before {midpoint:.0}s, {second_half} after)",
                probe
            );
        }
        let reading = assemble(&figures, outcome(run, false), None);
        assert!(reading.judged, "{name}");
        for figure in ["gc_call", "bead_read", "capacity_card", "hooks"] {
            assert!(
                reading.figures.contains_key(figure),
                "{name}: missing {figure} verdict: {:?}",
                reading.figures
            );
        }
    }
}

#[test]
fn a_slow_probe_does_not_starve_lighter_measures_and_says_why_it_fell_short() {
    let figures = figures();
    let sampling = &figures.sampling;
    let mut clock = Clock::new(&[
        (Probe::GcVersion, 0.5),
        (Probe::GcBdShow, 0.5),
        (Probe::BdShow, 0.5),
        (Probe::GcEventsSeq, 0.5),
        (Probe::GcEventsSince, 0.5),
        (Probe::CapacityCard, 105.0),
        (Probe::HookPair, 2.0),
    ]);
    let run = reading::schedule(&mut clock, sampling, 60);
    assert!(
        run.active <= sampling.active_share * run.elapsed,
        "{} s active in {} s",
        run.active,
        run.elapsed
    );
    for probe in Probe::CHEAP {
        assert!(
            run.samples.get(&probe).map_or(0, Vec::len) >= 100,
            "{probe:?} was starved"
        );
    }
    assert!(
        run.samples.get(&Probe::HookPair).map_or(0, Vec::len) >= 30,
        "hook_pair was starved"
    );
    let card_count = run.samples.get(&Probe::CapacityCard).map_or(0, Vec::len);
    assert!(card_count > 0 && card_count < 30, "card got {card_count}");

    let reading = assemble(&figures, outcome(run, false), None);
    assert!(reading.judged);
    assert_eq!(
        reading.measures["capacity_card"].verdict.as_deref(),
        Some("not judged")
    );
    assert!(
        reading.notes.iter().any(|note| {
            note.contains("capacity_card")
                && note.contains(&format!("{card_count} of 30"))
                && note.contains("active time share")
        }),
        "missing note for short capacity_card: {:?}",
        reading.notes
    );
    assert!(
        store_id().find(&reading.to_json()).is_none(),
        "{}",
        reading.to_json()
    );
}

#[test]
fn a_failing_probe_does_not_starve_other_measures_and_says_why_it_fell_short() {
    let figures = figures();
    let sampling = &figures.sampling;
    for succeed_first in [0usize, 10] {
        let mut clock = Clock::new(&[
            (Probe::GcVersion, 0.5),
            (Probe::GcBdShow, 0.5),
            (Probe::BdShow, 0.5),
            (Probe::GcEventsSeq, 0.5),
            (Probe::GcEventsSince, 0.5),
            (Probe::CapacityCard, 2.0),
            (Probe::HookPair, 2.0),
        ])
        .failing(Probe::HookPair, succeed_first);
        let run = reading::schedule(&mut clock, sampling, 60);
        for probe in Probe::CHEAP {
            assert!(
                run.samples.get(&probe).map_or(0, Vec::len) >= 100,
                "succeed_first={succeed_first}: {probe:?} starved"
            );
        }
        assert!(
            run.samples.get(&Probe::CapacityCard).map_or(0, Vec::len) >= 30,
            "succeed_first={succeed_first}: capacity_card starved"
        );
        let failed = run.failed.get(&Probe::HookPair).copied().unwrap_or(0);
        assert!(failed > 0, "succeed_first={succeed_first}");

        let reading = assemble(&figures, outcome(run, false), None);
        assert!(reading.judged);
        assert!(!reading.figures.contains_key("hooks"));
        if succeed_first == 0 {
            assert!(!reading.measures.contains_key("hook_pair"));
        } else {
            assert_eq!(reading.measures["hook_pair"].count, 10);
            assert_eq!(reading.measures["hook_pair"].failed, Some(failed));
            assert_eq!(
                reading.measures["hook_pair"].verdict.as_deref(),
                Some("not judged")
            );
        }
        assert!(
            reading.notes.iter().any(|note| {
                note.contains("hook_pair")
                    && note.contains(&format!("{succeed_first} of 30"))
                    && note.contains(&format!("{failed} call(s) did not answer"))
            }),
            "succeed_first={succeed_first}: missing note: {:?}",
            reading.notes
        );
        assert!(
            store_id().find(&reading.to_json()).is_none(),
            "{}",
            reading.to_json()
        );
    }
}

// The binary, on stand-in programs.

/// What the stand-in `bd` does: the session bead, the lists the load check reads.
const BD: &str = r#"
echo "bd $* [BEADS_DIR=${BEADS_DIR-}]" >> "$BD_LOG"
case "$1 $*" in
    "show "*) echo '[{"id":"wm-ab12cd","status":"open","metadata":{"state":"benchmark-fixture"}}]' ;;
    # The session beads are wisp-plane rows: `bd list` hides them without the flag.
    "list "*"-t session"*"--include-ephemeral"*) cat "$FIXTURES/sessions.json" ;;
    "list "*"-t session"*) echo '[]' ;;
    # The claims are in the rig's store; the city's holds a bead nobody claimed.
    "list "*"--status in_progress"*)
        case "$BEADS_DIR" in
            */rig/.beads) cat "$FIXTURES/$CLAIMED" ;;
            *) echo '[{"id":"c-1","status":"in_progress","assignee":""}]' ;;
        esac ;;
    "list "*) echo '[]' ;;
    *) echo "unexpected bd call: $*" >&2; exit 99 ;;
esac
"#;

const TMUX: &str = r#"
echo "tmux $*" >> "$BD_LOG"
case "$*" in
    *list-sessions*) cat "$FIXTURES/tmux.txt" ;;
    *) ;;
esac
"#;

/// A `gc` that answers `version`, and logs every call with the session
/// identity it ran under.
const GC: &str = r#"
echo "gc $* [GC_SESSION_ID=${GC_SESSION_ID-} GC_ALIAS=${GC_ALIAS-}]" >> "$BD_LOG"
case "$*" in
    *"version"*)
        if [ -e "$BD_LOG.version-fails" ]; then exit 1; fi
        echo "gc v1.5.1 (test)" ;;
    *"hook run"*) sleep 0.1 ;;
esac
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
        fs::create_dir(&city).unwrap();
        fs::write(city.join("city.toml"), "[workspace]\nname = \"city\"\n").unwrap();
        let city = city.canonicalize().unwrap();
        // The city names one rig, whose store holds the claims.
        let rig = h.root.path().join("rig");
        fs::create_dir_all(rig.join(".beads")).unwrap();
        let rig = rig.canonicalize().unwrap();
        fs::create_dir_all(city.join(".gc")).unwrap();
        fs::write(
            city.join(".gc/site.toml"),
            format!("[[rig]]\nname = \"rig\"\npath = \"{}\"\n", rig.display()),
        )
        .unwrap();
        support::stand_in(&h.bin.join("bd"), BD);
        support::stand_in(&h.bin.join("tmux"), TMUX);
        support::stand_in(&h.bin.join("gc"), GC);
        support::stand_in(&h.bin.join("journalctl"), "exit 0\n");
        // The benchmark's session is made: its ID is kept.
        let kept = city.join(".gc/runtime/packs/weforge-method/benchmark");
        fs::create_dir_all(&kept).unwrap();
        fs::write(kept.join("session"), "wm-ab12cd\n").unwrap();
        let log = h.root.path().join("calls.log");
        City { h, city, log }
    }

    fn command(&self, claimed: &str, args: &[&str]) -> Command {
        let mut env: HashMap<String, String> = self.h.env();
        env.insert("BD_LOG".into(), self.log.display().to_string());
        env.insert(
            "FIXTURES".into(),
            root()
                .join("tests/fixtures/benchmark/sessions")
                .display()
                .to_string(),
        );
        env.insert("CLAIMED".into(), claimed.into());
        env.insert("GC_HOME".into(), self.city.display().to_string());
        env.insert("WEFORGE_NOW".into(), "2026-11-21T10:00:00Z".into());
        let proc = self.h.root.path().join("proc");
        fs::create_dir_all(&proc).unwrap();
        env.insert("WEFORGE_BENCHMARK_PROC".into(), proc.display().to_string());
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"));
        command
            .args(args)
            .arg("--city")
            .arg(&self.city)
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(env);
        command
    }

    fn run(&self, claimed: &str, args: &[&str]) -> Output {
        self.command(claimed, args).output().unwrap()
    }

    fn supervisor(&self, lane: Option<&str>) {
        let dir = self.h.root.path().join("proc/400");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("stat"),
            "400 (gc) S 1 400 400 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 100 1 1 0\n",
        )
        .unwrap();
        fs::write(dir.join("cmdline"), b"gc\0supervisor\0run\0").unwrap();
        let mut environ = format!("GC_HOME={}\0", self.city.display());
        if let Some(lane) = lane {
            environ.push_str(&format!("GC_BEADS_PROXIED_NATIVE={lane}\0"));
        }
        fs::write(dir.join("environ"), environ).unwrap();
    }

    fn readings(&self) -> Vec<PathBuf> {
        let dir = result::directory(&self.city);
        let mut files: Vec<PathBuf> = fs::read_dir(dir)
            .map(|entries| entries.flatten().map(|entry| entry.path()).collect())
            .unwrap_or_default();
        files.sort();
        files
    }

    fn calls(&self) -> String {
        fs::read_to_string(&self.log).unwrap_or_default()
    }
}

#[test]
fn a_run_off_normal_load_is_not_judged() {
    let city = City::new();
    // Nothing holds a claim, so the city is quiet, not at normal load.
    let output = city.run("claimed-none.json", &["reading"]);
    assert!(output.status.success(), "{output:?}");
    let files = city.readings();
    assert_eq!(files.len(), 1, "one result was kept");
    let kept: Value = serde_json::from_str(&fs::read_to_string(&files[0]).unwrap()).unwrap();
    assert_eq!(kept["judged"], false);
    assert!(kept["not_judged_because"].is_string());
    assert_eq!(kept["measures"], serde_json::json!({}), "nothing was timed");
    // Nothing was timed: only `version` ran, for the start and end sides.
    let calls = city.calls();
    let gc: Vec<&str> = calls
        .lines()
        .filter(|line| line.starts_with("gc "))
        .collect();
    assert_eq!(gc.len(), 2, "{gc:?}");
    assert!(gc[0].contains("version"));
    // The load was read by bd and tmux, never through gc.
    assert!(calls.contains("bd list") && calls.contains("tmux -L"));
    assert!(!calls.contains("session list"), "no `gc session list`");
    // The result names no store.
    let text = fs::read_to_string(&files[0]).unwrap();
    assert!(!text.contains("wm-ab12cd"));
    assert!(store_id().find(&text).is_none(), "{text}");
}

/// A run's result, read back.
fn kept(city: &City) -> Value {
    let files = city.readings();
    assert_eq!(files.len(), 1, "one result was kept");
    serde_json::from_str(&fs::read_to_string(&files[0]).unwrap()).unwrap()
}

#[test]
fn the_side_names_the_lane_on() {
    let city = City::new();
    city.supervisor(Some("1"));

    // An off-load run keeps its start context without taking timed samples.
    let output = city.run("claimed-none.json", &["reading"]);
    assert!(output.status.success(), "{output:?}");
    let reading = kept(&city);
    assert_eq!(reading["context"]["lane"], "on");
    assert_eq!(
        reading["context"]["deploy_side"],
        "gc v1.5.1 (test) | unknown | lane=on"
    );
}

#[test]
fn a_reading_records_its_end_side_when_the_load_check_ends_it() {
    let city = City::new();
    city.supervisor(Some("1"));
    assert!(city.run("claimed-none.json", &["reading"]).status.success());
    let reading = kept(&city);
    assert_eq!(
        reading["context"]["deploy_side_end"],
        reading["context"]["deploy_side"]
    );
}

#[test]
fn the_side_names_the_lane_off_when_unset() {
    for lane in [None, Some(""), Some("0"), Some("true")] {
        let city = City::new();
        city.supervisor(lane);
        let output = city.run("claimed-none.json", &["reading"]);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(kept(&city)["context"]["lane"], "off");
        assert_eq!(
            kept(&city)["context"]["deploy_side"],
            "gc v1.5.1 (test) | unknown | lane=off"
        );
    }
}

#[test]
fn the_side_is_unknown_without_a_supervisor() {
    let city = City::new();
    assert!(city.run("claimed-none.json", &["reading"]).status.success());
    assert_eq!(kept(&city)["context"]["lane"], "unknown");
    assert_eq!(
        kept(&city)["context"]["deploy_side"],
        "gc v1.5.1 (test) | unknown | lane=unknown"
    );
}

#[test]
fn an_unreadable_supervisor_environment_leaves_the_lane_unknown() {
    let city = City::new();
    city.supervisor(Some("1"));
    fs::remove_file(city.h.root.path().join("proc/400/environ")).unwrap();
    assert!(city.run("claimed-none.json", &["reading"]).status.success());
    assert_eq!(kept(&city)["context"]["lane"], "unknown");
}

#[test]
fn a_side_changed_during_a_run_is_not_judged() {
    let mut taken = outcome(run_of(&FULL, 0), false);
    let mut context = serde_json::to_value(&taken.context).unwrap();
    context["deploy_side_end"] = Value::String("gc changed | unknown | lane=on".into());
    taken.context = serde_json::from_value(context).unwrap();
    let reading = assemble(&figures(), taken, None);
    assert!(!reading.judged);
    assert!(reading.not_judged_because.is_some());
    assert!(reading.figures.is_empty());
    assert!(
        reading
            .measures
            .values()
            .all(|measure| measure.verdict.is_none())
    );
    assert_eq!(reading.measures["gc_version"].count, 100);
}

#[test]
fn stop_without_a_reading_does_nothing() {
    let city = City::new();
    for stale in [None, Some("2147483646\n"), Some("0\n"), Some("-1\n")] {
        let lock = city
            .city
            .join(".gc/runtime/packs/weforge-method/benchmark/lock");
        if let Some(pid) = stale {
            fs::write(&lock, pid).unwrap();
        }
        let output = city.run("claimed-none.json", &["reading", "--stop"]);
        assert!(output.status.success(), "{output:?}");
        assert!(city.readings().is_empty());
        assert!(city.calls().is_empty(), "stopping runs no probe");
    }
}

#[test]
fn a_stopped_reading_keeps_its_result_not_judged() {
    let city = City::new();
    let reading = stopped_reading(&city, false);
    assert!(reading["context"]["deploy_side_end"].is_string());
}

#[test]
fn a_stopped_reading_is_kept_when_its_end_side_cannot_be_read() {
    let city = City::new();
    let reading = stopped_reading(&city, true);
    assert!(reading["context"]["deploy_side_end"].is_null());
    assert!(!reading["notes"].as_array().unwrap().is_empty());
}

fn stopped_reading(city: &City, fail_end_side: bool) -> Value {
    city.supervisor(Some("1"));
    let mut child = city
        .command("claimed-normal.json", &["reading"])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let until = Instant::now() + Duration::from_secs(55);
    // The next probe starts only after the first version sample was retained.
    while !city
        .calls()
        .lines()
        .any(|line| line.starts_with("gc ") && line.contains(" bd show "))
    {
        if Instant::now() >= until || child.try_wait().unwrap().is_some() {
            let _ = child.kill();
            let _ = child.wait();
            panic!(
                "the reading did not reach its first sample: {}",
                city.calls()
            );
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    if fail_end_side {
        fs::write(city.log.with_extension("log.version-fails"), "").unwrap();
    }
    let output = city.run("claimed-none.json", &["reading", "--stop"]);
    if !output.status.success() {
        let _ = child.kill();
        let _ = child.wait();
        panic!("stop failed: {output:?}");
    }
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            assert!(status.success(), "{status:?}");
            break;
        }
        if Instant::now() >= until {
            let _ = child.kill();
            let _ = child.wait();
            panic!("stop did not interrupt the reading's wait");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let reading = kept(city);
    assert_eq!(reading["judged"], false);
    assert!(reading["not_judged_because"].is_string());
    assert_eq!(reading["figures"], Value::Null);
    assert!(reading["measures"]["gc_version"]["count"].as_u64().unwrap() >= 1);
    assert!(
        !city
            .city
            .join(".gc/runtime/packs/weforge-method/benchmark/lock")
            .exists()
    );
    reading
}

#[test]
fn the_session_beads_are_read_with_the_wisp_plane_rows() {
    let city = City::new();
    // Without the flag the stand-in answers no session, as `bd list` does of a
    // city whose sessions are wisp-plane rows. The Mayor and the liaison are
    // found, so the one thing wanting is claims.
    let output = city.run("claimed-none.json", &["reading"]);
    assert!(output.status.success(), "{output:?}");
    assert!(city.calls().contains("-t session --include-ephemeral"));
    let why = kept(&city)["not_judged_because"].to_string();
    assert!(!why.contains("Mayor") && !why.contains("liaison"), "{why}");
    assert!(why.contains("pool worker"), "{why}");
}

#[test]
fn claims_in_a_rigs_store_are_the_loads_claims() {
    let city = City::new();
    // The claims are in the rig's store alone. A quiet run finds the worker and
    // the hands holding them, so it is not quiet.
    let output = city.run("claimed-normal.json", &["reading", "--quiet"]);
    assert!(output.status.success(), "{output:?}");
    let why = kept(&city)["not_judged_because"].to_string();
    assert!(why.contains("hold claimed work"), "{why}");
    assert!(!why.contains("Mayor") && !why.contains("liaison"), "{why}");
    // Each store was read, the rig's by its own `BEADS_DIR`.
    assert!(
        city.calls()
            .matches("list --json --status in_progress")
            .count()
            >= 2
    );
}

#[test]
fn a_second_reading_of_the_same_second_is_not_written_over_the_first() {
    let city = City::new();
    assert!(city.run("claimed-none.json", &["reading"]).status.success());
    let first = fs::read_to_string(&city.readings()[0]).unwrap();
    // The clock is fixed, so the second reading has the same start.
    // It asks for a quiet run while claims are held, so it is off its load and
    // times nothing.
    let again = city.run("claimed-normal.json", &["reading", "--quiet"]);
    assert_eq!(again.status.code(), Some(1), "{again:?}");
    assert_eq!(city.readings().len(), 1);
    assert_eq!(fs::read_to_string(&city.readings()[0]).unwrap(), first);
}

#[test]
fn a_run_shorter_than_the_least_is_refused_before_any_call() {
    let city = City::new();
    let output = city.run("claimed-normal.json", &["reading", "--minutes", "30"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(city.calls(), "");
    assert!(city.readings().is_empty());
}

#[test]
fn a_held_lock_ends_a_second_reading() {
    let city = City::new();
    // The lock is held by a process that is running: this test's.
    let lock = city
        .city
        .join(".gc/runtime/packs/weforge-method/benchmark/lock");
    fs::write(&lock, format!("{}\n", std::process::id())).unwrap();
    let output = city.run("claimed-normal.json", &["reading"]);
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(!output.stderr.is_empty(), "it says why");
    assert_eq!(city.calls(), "", "nothing was called");
    assert!(city.readings().is_empty());
    assert!(lock.exists(), "the holder's lock is not taken from it");
    // A lock left by a process that is gone is taken over.
    fs::write(&lock, "2147483646\n").unwrap();
    let output = city.run("claimed-none.json", &["reading"]);
    assert!(output.status.success(), "{output:?}");
    assert!(!lock.exists(), "released when the reading ended");
}

#[test]
fn the_hooks_run_under_the_benchmark_session() {
    let city = City::new();
    let mut env = city.h.env();
    env.insert("BD_LOG".into(), city.log.display().to_string());
    let env: HashMap<_, _> = env
        .into_iter()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();
    let proc = city.h.root.path().join("proc");
    fs::create_dir_all(&proc).unwrap();
    let mut env: HashMap<std::ffi::OsString, std::ffi::OsString> = env;
    env.insert("WEFORGE_BENCHMARK_PROC".into(), proc.into());
    let mut world = reading::RealWorld::new(&env, &city.city, "wm-ab12cd", HashMap::new());
    let timed = world.time(Probe::HookPair);
    let _ = world.finish();
    assert!(timed.answered, "{timed:?}");
    let calls = city.calls();
    let hooks: Vec<&str> = calls
        .lines()
        .filter(|line| line.contains("hook run"))
        .collect();
    assert_eq!(hooks.len(), 2, "the pair: {hooks:?}");
    for hook in hooks {
        assert!(
            hook.contains("GC_SESSION_ID=wm-ab12cd GC_ALIAS=benchmark"),
            "{hook}"
        );
        assert!(hook.contains("--inject"), "{hook}");
        assert!(
            hook.contains("--timeout 15s --timeout-exit-code 0"),
            "{hook}"
        );
    }
}

#[test]
fn the_help_exists() {
    let command = root().join("commands/reading");
    assert!(command.join("help.md").is_file());
    let run = command.join("run.sh");
    assert!(run.is_file());
    use std::os::unix::fs::PermissionsExt;
    assert_ne!(fs::metadata(&run).unwrap().permissions().mode() & 0o111, 0);
    // The program parses the form the help describes.
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
        .args(["reading", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
}

// The tick and the ledger's limits, which a result states.

#[test]
fn the_patrol_figure_is_reported_beside_the_tick() {
    let tmp = tempfile::tempdir().unwrap();
    let day = tmp.path().join("segments/2026/11/21");
    fs::create_dir_all(&day).unwrap();
    let records = [
        ("tick", "patrol", 20_000),
        ("tick", "poke", 10_000),
        ("orders", "", 120_000),
        ("orders", "", 60_000),
        ("startup", "", 90_000),
    ];
    let text: String = records
        .iter()
        .map(|(phase, trigger, millis)| {
            format!(
                "{}\n",
                serde_json::json!({
                    "record_type": "cycle_result", "ts": "2026-11-21T09:30:00Z",
                    "duration_ms": millis, "fields": {"phase": phase, "trigger": trigger}
                })
            )
        })
        .collect();
    fs::write(day.join("segment-000001.jsonl"), text).unwrap();
    let mut outcome = outcome(run_of(&FULL, 0), false);
    outcome.ticks = weforge_method::benchmark::trace::cycles_between(
        tmp.path(),
        Utc::parse("2026-11-21T09:00:00Z").unwrap(),
        Utc::parse("2026-11-21T10:00:00Z").unwrap(),
    );
    let reading = assemble(&figures(), outcome, None);
    let kept: Value = serde_json::from_str(&reading.to_json()).unwrap();
    assert_eq!(kept["tick_patrol_count"], 1);
    assert_eq!(kept["tick_patrol_median"], 20.0);
    assert_eq!(kept["cycle_mix"]["orders"]["count"], 2);
    assert_eq!(kept["cycle_mix"]["orders"]["seconds"], 180.0);
    assert_eq!(kept["cycle_mix"]["orders"]["median"], 90.0);
    assert_eq!(kept["cycle_mix"]["startup"]["count"], 1);
    assert_eq!(kept["cycle_mix"]["startup"]["seconds"], 90.0);
    assert_eq!(kept["measures"]["tick"]["count"], 2);
    assert_eq!(kept["measures"]["tick"]["median"], 15.0);
    assert_eq!(Reading::from_json(&reading.to_json()).unwrap(), reading);
}

#[test]
fn an_old_reading_has_no_patrol_or_mix_samples() {
    let reading = baseline();
    assert_eq!(reading.tick_patrol_count, 0);
    assert_eq!(reading.tick_patrol_median, None);
    assert!(reading.cycle_mix.is_empty());
}

#[test]
fn an_old_reading_without_lane_and_end_side_still_reads() {
    let reading = baseline();
    assert!(reading.context.lane.is_empty());
    assert!(reading.context.deploy_side_end.is_none());
    assert!(!reading.context.deploy_side.contains("lane="));
}

/// A normal run whose context sets the patrol to `patrol` seconds and whose
/// trace gave `ticks`.
fn with_ticks(ticks: Result<Vec<f64>, String>, patrol: f64) -> Reading {
    let mut outcome = outcome(run_of(&FULL, 0), false);
    outcome.context.patrol_seconds = Some(patrol);
    outcome.ticks = ticks.map(|tick| weforge_method::benchmark::trace::Cycles {
        tick,
        ..Default::default()
    });
    assemble(&figures(), outcome, None)
}

#[test]
fn a_judged_reading_holds_the_tick_figure() {
    // Twenty ticks of 10 s and one of 12 s: the p95 is 10 s, under 75% of 30 s.
    let mut cycles = vec![10.0; 20];
    cycles.push(12.0);
    let reading = with_ticks(Ok(cycles.clone()), 30.0);

    assert!(reading.judged);
    let tick = &reading.measures["tick"];
    assert_eq!(tick.count, 21);
    assert_eq!(tick.median, 10.0);
    assert_eq!(tick.p95, Some(10.0));
    assert_eq!(tick.verdict.as_deref(), Some("holds"));
    assert_eq!(reading.figures["tick"].verdict, "holds");

    // The same ticks on a patrol of 10 s: p95 10 s is over 75% of it.
    let slow = with_ticks(Ok(cycles), 10.0);
    assert_eq!(slow.measures["tick"].verdict.as_deref(), Some("fails"));
    assert_eq!(slow.figures["tick"].verdict, "fails");
}

#[test]
fn an_unreadable_trace_leaves_the_tick_not_judged_and_says_why() {
    let reading = with_ticks(Err("segments does not exist".into()), 30.0);

    assert!(reading.judged, "the run's other figures are judged");
    assert!(!reading.measures.contains_key("tick"));
    assert!(!reading.figures.contains_key("tick"));
    assert!(
        reading
            .notes
            .iter()
            .any(|note| note.contains("the tick was not judged")
                && note.contains("segments does not exist")),
        "{:?}",
        reading.notes
    );

    let empty = with_ticks(Ok(Vec::new()), 30.0);
    assert!(!empty.figures.contains_key("tick"));
    assert!(
        empty.notes.iter().any(|note| note.contains("no cycle")),
        "{:?}",
        empty.notes
    );
}

#[test]
fn the_trace_is_read_over_the_runs_own_span() {
    let trace = root().join("tests/fixtures/benchmark/trace");
    let at = |text: &str| Utc::parse(text).unwrap();
    // The fixture's cycles end at 08:30, 09:02, 09:32 and 09:59:59.
    let inside = weforge_method::benchmark::trace::cycles_between(
        &trace,
        at("2026-11-21T09:00:00Z"),
        at("2026-11-21T10:30:00Z"),
    )
    .unwrap();
    assert_eq!(inside.tick, [20.0, 30.0, 45.0]);
    // A run that crosses midnight reads both days; the one with no segments is
    // not an error.
    let across = weforge_method::benchmark::trace::cycles_between(
        &trace,
        at("2026-11-20T23:00:00Z"),
        at("2026-11-21T08:45:00Z"),
    )
    .unwrap();
    assert_eq!(across.tick, [90.0]);
}

#[test]
fn a_result_states_the_ledgers_limits_and_the_claims_it_could_not_read() {
    let mut outcome = outcome(run_of(&FULL, 0), false);
    outcome.ledger.claims_unreadable = Some(2);
    outcome
        .notes
        .push("the claim latency was not read: bd sql failed".into());
    let reading = assemble(&figures(), outcome, None);

    for caveat in weforge_method::benchmark::ledger::CAVEATS {
        assert!(reading.notes.iter().any(|note| note == caveat), "{caveat}");
    }
    assert!(
        reading
            .notes
            .iter()
            .any(|note| note.contains("bd sql failed"))
    );
    // It reaches the file, and reads back.
    let json: Value = serde_json::from_str(&reading.to_json()).unwrap();
    assert_eq!(json["ledger"]["claims_unreadable"], 2);
    assert!(json["notes"].as_array().unwrap().len() >= 4);
    assert_eq!(Reading::from_json(&reading.to_json()).unwrap(), reading);
}

#[test]
fn the_bd_show_probe_reads_the_citys_own_store() {
    let city = City::new();
    let mut env: HashMap<std::ffi::OsString, std::ffi::OsString> = city
        .h
        .env()
        .into_iter()
        .map(|(key, value)| (key.into(), value.into()))
        .collect();
    env.insert("BD_LOG".into(), city.log.clone().into_os_string());
    // The caller's `BEADS_DIR` names another store, as every session's does.
    env.insert("BEADS_DIR".into(), "/somewhere/else/.beads".into());
    let proc = city.h.root.path().join("proc");
    fs::create_dir_all(&proc).unwrap();
    env.insert("WEFORGE_BENCHMARK_PROC".into(), proc.into());
    let mut world = reading::RealWorld::new(&env, &city.city, "wm-ab12cd", HashMap::new());

    let timed = world.time(Probe::BdShow);
    let _ = world.finish();

    assert!(timed.answered, "{timed:?}");
    let want = format!("[BEADS_DIR={}]", city.city.join(".beads").display());
    let shows: Vec<String> = city
        .calls()
        .lines()
        .filter(|line| line.starts_with("bd show"))
        .map(str::to_string)
        .collect();
    assert_eq!(shows.len(), 1, "{shows:?}");
    assert!(shows[0].ends_with(&want), "{shows:?} should end {want}");
}

#[test]
fn a_reading_reports_bd_per_minute() {
    let city = City::new();
    let proc = city.h.root.path().join("proc");
    for (pid, verb) in [
        (410, "list"),
        (411, "show"),
        (412, "update"),
        (413, "close"),
        (414, "sql"),
    ] {
        let dir = proc.join(pid.to_string());
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("stat"),
            format!("{pid} (bd) S 400 {pid} {pid} 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 {pid} 1 1 0\n"),
        )
        .unwrap();
        fs::write(dir.join("cmdline"), format!("bd\0{verb}\0")).unwrap();
    }
    let reading = stopped_reading(&city, false);
    let ledger = &reading["ledger"];
    let reads = ledger["supervisor_bd_reads_per_minute"]
        .as_f64()
        .expect("reading carries bd rates");
    assert!(reads > 0.0 && reads.is_finite());
    assert_eq!(ledger["supervisor_bd_writes_per_minute"], reads);
    // The rates round-trip through JSON independently; the rational ratio
    // need not retain the same last bit as dividing the parsed read rate.
    for key in [
        "supervisor_bd_sql_per_minute",
        "supervisor_bd_show_query_per_minute",
    ] {
        let rate = ledger[key].as_f64().expect("a saved numeric rate");
        assert!(
            (rate - reads / 2.0).abs() <= reads * 1e-12,
            "{key}: {rate} versus {reads}/2"
        );
    }
    Reading::from_json(&reading.to_string()).unwrap();
    let old = serde_json::to_value(baseline()).unwrap();
    assert!(old["ledger"]["supervisor_bd_reads_per_minute"].is_null());
}

#[test]
fn a_reading_reports_order_failures_by_name() {
    let city = City::new();
    let records = [
        (
            "2026-11-21T09:59:59Z",
            "gc: order exec outside failed: timeout",
        ),
        (
            "2026-11-21T10:00:00Z",
            "gc: order exec wake-crashed failed: timeout",
        ),
        (
            "2026-11-21T10:00:00Z",
            "gc: order exec wake-closed failed: timeout",
        ),
        (
            "2026-11-21T10:00:00Z",
            "gc: order exec other failed: exit status 1",
        ),
        (
            "2026-11-21T10:00:00Z",
            "gc: order exec other failed: exit status 1",
        ),
        (
            "2026-11-21T10:00:01Z",
            "gc: order exec after failed: timeout",
        ),
    ];
    let text: String=records.iter().map(|(at,msg)|format!("{}\n",serde_json::json!({"__REALTIME_TIMESTAMP":(Utc::parse(at).unwrap().0*1_000_000).to_string(),"MESSAGE":msg}))).collect();
    let fixture = city.h.root.path().join("journal.jsonl");
    fs::write(&fixture, text).unwrap();
    support::stand_in(
        &city.h.bin.join("journalctl"),
        &format!("cat '{}'\n", fixture.display()),
    );
    let reading = stopped_reading(&city, false);
    assert_eq!(
        reading["order_failures"],
        serde_json::json!({"wake-crashed":1,"wake-closed":1,"other":2})
    );
    assert_eq!(
        reading["wake_order_failures"],
        serde_json::json!({"wake-crashed":1,"wake-closed":1})
    );
    let old = baseline();
    let serialized = serde_json::to_value(old).unwrap();
    assert!(
        serialized["order_failures"].is_null()
            || serialized["order_failures"] == serde_json::json!({})
    );
}

#[test]
fn a_lane_read_limit_must_be_finite_and_nonnegative() {
    let original = fs::read_to_string(root().join("assets/benchmark/figures.toml")).unwrap();
    for value in ["-1", "nan", "inf"] {
        assert!(
            Figures::from_toml(&format!("lane_bd_reads_per_minute = {value}\n{original}")).is_err(),
            "{value}"
        );
    }
    assert!(Figures::from_toml(&format!("lane_bd_reads_per_minute = 0\n{original}")).is_ok());
}

#[test]
fn the_deploy_side_names_the_factory_s_revision_through_the_link() {
    let city = City::new();
    city.supervisor(Some("1"));
    let factory = city.h.root.path().join("factory");
    let release = factory.join("share/weforge-factory");
    fs::create_dir_all(&release).unwrap();
    fs::write(
        release.join("release.toml"),
        "revision = \"ffffffffffffffffffffffffffffffffffffffff\"\n",
    )
    .unwrap();
    std::os::unix::fs::symlink(&factory, city.city.join("factory")).unwrap();

    assert!(city.run("claimed-none.json", &["reading"]).status.success());

    let side = kept(&city)["context"]["deploy_side"].to_string();
    assert!(side.contains("ffffffffffff"), "{side}");
}
