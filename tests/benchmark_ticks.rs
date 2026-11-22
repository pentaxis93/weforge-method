//! Tick figures over a named span are read from a temporary city's trace alone.
mod support;

use std::fs;
use std::process::{Command, Output};

use serde_json::{Value, json};
use support::Harness;

fn cycle(at: &str, millis: u64, fields: Value) -> Value {
    json!({"record_type": "cycle_result", "ts": at, "duration_ms": millis, "fields": fields})
}

fn run(records: Option<&[Value]>, from: &str, to: &str) -> Output {
    let h = Harness::new();
    h.link("gc");
    h.link("bd");
    let city = h.root.path().join("city");
    fs::create_dir_all(&city).unwrap();
    if let Some(records) = records {
        let day = city.join(".gc/runtime/session-reconciler-trace/segments/2026/11/21");
        fs::create_dir_all(&day).unwrap();
        let text: String = records.iter().map(|record| format!("{record}\n")).collect();
        fs::write(day.join("segment-000001.jsonl"), text).unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
        .args(["ticks", "--city"])
        .arg(&city)
        .args(["--from", from, "--to", to])
        .env_clear()
        .envs(h.env())
        .env("STUB_LOG", &h.log)
        .output()
        .unwrap();
    assert!(h.calls().is_empty(), "ticks reads files alone");
    output
}

#[test]
fn ticks_prints_the_tick_patrol_and_phases() {
    let at = "2026-11-21T09:30:00Z";
    let records = [
        cycle(at, 20_000, json!({"phase": "tick", "trigger": "patrol"})),
        cycle(at, 10_000, json!({"phase": "tick", "trigger": "poke"})),
        cycle(
            at,
            15_000,
            json!({"phase": "tick", "trigger": "startup-poke"}),
        ),
        cycle(at, 90_000, json!({"phase": "startup"})),
        cycle(at, 120_000, json!({"phase": "orders"})),
        cycle(at, 60_000, json!({"phase": "orders"})),
        cycle("2026-11-21T08:59:59Z", 999_000, json!({})),
        cycle("2026-11-21T10:00:01Z", 999_000, json!({})),
    ];
    let output = run(
        Some(&records),
        "2026-11-21T09:00:00Z",
        "2026-11-21T10:00:00Z",
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8(output.stdout).unwrap();
    let rows: Vec<Vec<&str>> = text
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();
    assert_eq!(
        rows,
        [
            vec!["tick", "3", "median", "15", "p95", "20"],
            vec!["patrol", "1", "median", "20"],
            vec!["phase", "orders", "2", "180", "90"],
            vec!["phase", "startup", "1", "90", "90"],
        ]
    );
}

#[test]
fn ticks_refuses_an_unreadable_trace() {
    let output = run(None, "2026-11-21T09:00:00Z", "2026-11-21T10:00:00Z");
    assert_eq!(output.status.code(), Some(1));
    assert!(!output.stderr.is_empty());
    assert!(output.stdout.is_empty());
}

#[test]
fn ticks_accepts_rfc3339_offsets_and_includes_both_bounds() {
    let records = [
        cycle("2026-11-21T09:00:00Z", 10_000, json!({})),
        cycle("2026-11-21T10:00:00Z", 20_000, json!({})),
    ];
    let output = run(
        Some(&records),
        "2026-11-21T10:00:00+01:00",
        "2026-11-21T08:00:00-02:00",
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "tick 2 median 15 p95 20\npatrol 0 median unknown\n"
    );
}

#[test]
fn ticks_keeps_the_mix_without_tick_samples() {
    let records = [cycle(
        "2026-11-21T09:30:00Z",
        2_000,
        json!({"phase": "orders"}),
    )];
    let output = run(
        Some(&records),
        "2026-11-21T09:00:00Z",
        "2026-11-21T10:00:00Z",
    );
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "tick 0 median unknown p95 unknown\npatrol 0 median unknown\nphase orders 1 2 2\n"
    );
}

#[test]
fn a_schema_one_trace_omits_zero_millisecond_durations() {
    let mut record = cycle(
        "2026-11-21T09:30:00Z",
        0,
        json!({"phase": "runtime_inventory"}),
    );
    record["trace_schema_version"] = json!(1);
    record.as_object_mut().unwrap().remove("duration_ms");
    let output = run(
        Some(&[record.clone()]),
        "2026-11-21T09:00:00Z",
        "2026-11-21T10:00:00Z",
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .any(|line| line == "phase runtime_inventory 1 0 0")
    );

    for invalid in [json!(null), json!("zero")] {
        record["duration_ms"] = invalid;
        let output = run(
            Some(&[record.clone()]),
            "2026-11-21T09:00:00Z",
            "2026-11-21T10:00:00Z",
        );
        assert_eq!(output.status.code(), Some(1));
    }
}

#[test]
fn ticks_refuses_invalid_or_reversed_bounds() {
    for (from, to) in [
        ("invalid", "2026-11-21T10:00:00Z"),
        ("2026-11-21T10:00:00Z", "2026-11-21T09:00:00Z"),
        ("2026-11-21T09:00:00+24:00", "2026-11-21T10:00:00Z"),
    ] {
        let output = run(Some(&[]), from, to);
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
    }
}
