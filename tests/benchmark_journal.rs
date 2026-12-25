//! The supervisor journal is read through the command double, never the host.
mod support;

use std::fs;

use serde_json::json;
use std::process::Command;
use support::Harness;
use weforge_method::clock::Utc;
use weforge_method::state;

#[test]
fn an_exit_after_a_long_supervisor_message_is_counted() {
    let h = Harness::new();
    h.link("journalctl");
    let since = Utc::parse("2026-11-14T10:00:00Z").unwrap();
    let at = Utc::parse("2026-11-21T09:30:00Z").unwrap();
    let key = json!([
        "journalctl",
        [
            "--user",
            "-u",
            "gascity",
            "-o",
            "json",
            "--since",
            since.to_string(),
            "--no-pager",
            "--all"
        ]
    ])
    .to_string();
    let long = record(&"x".repeat(6395));
    let line = json!({
        "__REALTIME_TIMESTAMP": (at.0 * 1_000_000).to_string(),
        "MESSAGE": "gascity.service: Main process exited, code=exited, status=2/INVALIDARGUMENT"
    });
    let fixture = h.root.path().join("answers.json");
    fs::write(
        &fixture,
        json!({key: [{"stdout": format!("{long}\n{line}\n")}]}).to_string(),
    )
    .unwrap();
    let city = h.root.path().join("city");
    let gc = city.join(".gc");
    let segment =
        gc.join("runtime/session-reconciler-trace/segments/2026/11/21/segment-000001.jsonl");
    fs::create_dir_all(segment.parent().unwrap()).unwrap();
    fs::write(
        &segment,
        format!(
            "{}\n",
            json!({
                "record_type": "cycle_result", "ts": "2026-11-21T09:59:50Z",
                "duration_ms": 10_000, "fields": {"phase": "tick", "trigger": "patrol"}
            })
        ),
    )
    .unwrap();
    fs::write(gc.join("events.jsonl"), "").unwrap();
    let mut env = h.env();
    env.insert(
        "WEFORGE_BENCHMARK_PROC".into(),
        h.root.path().display().to_string(),
    );
    env.insert(
        "WEFORGE_BENCHMARK_WATCH_SAMPLE_SECONDS".into(),
        "0.001".into(),
    );
    env.insert("GC_CITY".into(), city.display().to_string());
    env.insert("HOME".into(), h.root.path().display().to_string());
    env.insert("WEFORGE_NOW".into(), "2026-11-21T10:00:00Z".into());
    env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
    env.insert("STUB_LOG".into(), h.log.display().to_string());
    h.link("gc");
    h.link("bd");
    let _output = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
        .arg("watch")
        .env_clear()
        .envs(env)
        .current_dir(h.root.path())
        .output()
        .unwrap();
    let state: serde_json::Value = serde_json::from_slice(
        &fs::read(state::city_dir(&city).join("benchmark/watch.json")).unwrap(),
    )
    .unwrap();
    let exits = state["exits"].as_array().cloned().unwrap_or_default();
    assert_eq!(
        exits.len(),
        1,
        "a nonzero journal exit must be retained by the watch"
    );
    assert_eq!(exits[0]["at"], at.to_string());
    assert_eq!(exits[0]["status"], "2/INVALIDARGUMENT");
    assert!(exits[0]["fatal"].is_null());
    assert_eq!(
        h.calls()
            .iter()
            .filter(|call| call["tool"] == "journalctl")
            .count(),
        1
    );
}

fn record(message: &str) -> serde_json::Value {
    json!({"MESSAGE":message,"__REALTIME_TIMESTAMP":"1795253400000000"})
}
fn parse(records: &[serde_json::Value]) -> weforge_method::benchmark::journal::Journal {
    weforge_method::benchmark::journal::parse(
        &records.iter().map(|r| format!("{r}\n")).collect::<String>(),
        "gascity",
    )
    .unwrap()
}
#[test]
fn a_clean_stop_is_not_an_exit() {
    assert!(
        parse(&[record(
            "gascity.service: Main process exited, code=exited, status=0/SUCCESS"
        )])
        .exits
        .is_empty()
    );
}
#[test]
fn a_fatal_exit_counts_once() {
    let mut fatal = record("fatal error: found pointer to free object");
    fatal["_SYSTEMD_INVOCATION_ID"] = json!("run-one");
    let mut exit =
        record("gascity.service: Main process exited, code=exited, status=2/INVALIDARGUMENT");
    exit["USER_INVOCATION_ID"] = json!("run-one");
    exit["_PID"] = json!("100");
    let j = parse(&[fatal, exit]);
    assert_eq!(j.exits.len(), 1);
    assert_eq!(
        j.exits[0].fatal.as_deref(),
        Some("fatal error: found pointer to free object")
    );
}
#[test]
fn a_fallback_token_is_found_inside_the_message() {
    let j = parse(&[
        record("2026/11/21 16:11:44 WARN proxied_native_head_moved site=open"),
        record("WARN proxied_native_post_open_unobserved site=read"),
        record("proxied_native_success"),
    ]);
    assert_eq!(j.fallbacks.len(), 2);
}
#[test]
fn an_order_failure_is_read_by_name() {
    let j = parse(&[
        record("gc: order exec wake-crashed failed: timeout"),
        record("gc: order exec other failed: exit status 1"),
    ]);
    assert_eq!(
        j.order_failures
            .iter()
            .map(|(_, n)| n.as_str())
            .collect::<Vec<_>>(),
        ["wake-crashed", "other"]
    );
}

#[test]
fn a_doubled_order_failure_is_counted_once() {
    let dated_slightly_later = json!({
        "MESSAGE": "2026/12/25 07:09:06 gc: order exec jsonl-export failed: context canceled",
        "__REALTIME_TIMESTAMP": "1795253401000000"
    });
    let j = parse(&[
        record("2026/12/25 07:09:06 gc: order exec jsonl-export failed: context canceled"),
        record("gc: order exec jsonl-export failed: context canceled"),
        record("gc: order exec jsonl-export failed: context canceled"),
        dated_slightly_later,
    ]);
    assert_eq!(
        j.order_failures
            .iter()
            .map(|(_, n)| n.as_str())
            .collect::<Vec<_>>(),
        ["jsonl-export", "jsonl-export"]
    );
}
#[test]
fn a_signal_exit_is_counted_and_other_process_fatals_are_not_attached() {
    let mut fatal = record("fatal error: other process");
    fatal["_SYSTEMD_INVOCATION_ID"] = json!("other");
    let mut exit = record("gascity.service: Main process exited, code=killed, status=15/TERM");
    exit["USER_INVOCATION_ID"] = json!("own");
    exit["_PID"] = json!("100");
    let j = parse(&[fatal, exit]);
    assert_eq!(j.exits.len(), 1);
    assert_eq!(j.exits[0].fatal, None);
}
#[test]
fn a_user_manager_exit_takes_its_own_fatal_from_multiple_invocations() {
    let mut other = record("fatal error: other process");
    other["_SYSTEMD_INVOCATION_ID"] = json!("other");
    other["_PID"] = json!("200");
    let mut own = record("fatal error: found pointer to free object");
    own["_SYSTEMD_INVOCATION_ID"] = json!("own");
    own["_PID"] = json!("300");
    let mut exit =
        record("gascity.service: Main process exited, code=exited, status=2/INVALIDARGUMENT");
    exit["USER_INVOCATION_ID"] = json!("own");
    exit["_PID"] = json!("100");
    let j = parse(&[other, own, exit]);
    assert_eq!(j.exits.len(), 1);
    assert_eq!(
        j.exits[0].fatal.as_deref(),
        Some("fatal error: found pointer to free object")
    );
    assert_eq!(j.incomplete_since, Some(Utc(1_795_253_400)));
}
#[test]
fn a_changed_journal_is_an_error() {
    use weforge_method::benchmark::journal;
    assert!(journal::parse("not json\n", "gascity").is_err());
    assert!(
        journal::parse(
            &json!({"MESSAGE":"WARN proxied_native_head_moved"}).to_string(),
            "gascity"
        )
        .is_err()
    );
    assert!(journal::parse("{\"MESSAGE\":3}\n", "gascity").is_err());
}

#[test]
fn an_unmatched_fatal_keeps_the_next_reads_start_before_it() {
    let j = parse(&[record("fatal error: found pointer to free object")]);
    assert!(j.exits.is_empty());
    assert_eq!(j.incomplete_since, Some(Utc(1_795_253_400)));
}

#[test]
fn a_systemd_manager_pid_is_not_the_exited_process_pid() {
    let mut fatal = record("fatal error: found pointer to free object");
    fatal["_PID"] = json!("200");
    let mut exit =
        record("gascity.service: Main process exited, code=exited, status=2/INVALIDARGUMENT");
    exit["_PID"] = json!("100");
    let j = parse(&[fatal, exit]);
    assert_eq!(
        j.exits[0].fatal.as_deref(),
        Some("fatal error: found pointer to free object")
    );
}

#[test]
fn a_host_with_another_supervisor_unit_has_its_journal_read() {
    for unit in ["weforge-factory.service", "weforge-factory"] {
        let h = Harness::new();
        h.link("journalctl");
        h.link("gc");
        h.link("bd");
        let since = Utc::parse("2026-11-14T10:00:00Z").unwrap();
        let at = Utc::parse("2026-11-21T09:30:00Z").unwrap();
        let key = json!([
            "journalctl",
            [
                "--user",
                "-u",
                unit,
                "-o",
                "json",
                "--since",
                since.to_string(),
                "--no-pager",
                "--all"
            ]
        ])
        .to_string();
        let own_exit = json!({
            "__REALTIME_TIMESTAMP": (at.0 * 1_000_000).to_string(),
            "MESSAGE": "weforge-factory.service: Main process exited, code=exited, status=2/INVALIDARGUMENT"
        });
        let other_exit = json!({
            "__REALTIME_TIMESTAMP": (at.0 * 1_000_000).to_string(),
            "MESSAGE": "gascity.service: Main process exited, code=exited, status=2/INVALIDARGUMENT"
        });
        let fallback = json!({
            "__REALTIME_TIMESTAMP": (at.0 * 1_000_000).to_string(),
            "MESSAGE": "WARN proxied_native_head_moved site=open"
        });
        let order_failure = json!({
            "__REALTIME_TIMESTAMP": (at.0 * 1_000_000).to_string(),
            "MESSAGE": "gc: order exec wake-crashed failed: timeout"
        });
        let stdout = format!("{own_exit}\n{other_exit}\n{fallback}\n{order_failure}\n");
        let fixture = h.root.path().join("answers.json");
        fs::write(
            &fixture,
            json!({key: [{"stdout": stdout}, {"stdout": stdout}]}).to_string(),
        )
        .unwrap();
        let city = h.root.path().join("city");
        let gc = city.join(".gc");
        let segment =
            gc.join("runtime/session-reconciler-trace/segments/2026/11/21/segment-000001.jsonl");
        fs::create_dir_all(segment.parent().unwrap()).unwrap();
        fs::write(
            &segment,
            format!(
                "{}\n",
                json!({
                    "record_type": "cycle_result", "ts": "2026-11-21T09:59:50Z",
                    "duration_ms": 10_000, "fields": {"phase": "tick", "trigger": "patrol"}
                })
            ),
        )
        .unwrap();
        fs::write(gc.join("events.jsonl"), "").unwrap();
        let mut env = h.env();
        env.insert("GC_SUPERVISOR_SYSTEMD_UNIT".into(), unit.into());
        env.insert(
            "WEFORGE_BENCHMARK_PROC".into(),
            h.root.path().display().to_string(),
        );
        env.insert(
            "WEFORGE_BENCHMARK_WATCH_SAMPLE_SECONDS".into(),
            "0.001".into(),
        );
        env.insert("GC_CITY".into(), city.display().to_string());
        env.insert("HOME".into(), h.root.path().display().to_string());
        env.insert("WEFORGE_NOW".into(), "2026-11-21T10:00:00Z".into());
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), h.log.display().to_string());

        let _output = Command::new(env!("CARGO_BIN_EXE_weforge-benchmark"))
            .arg("watch")
            .env_clear()
            .envs(&env)
            .current_dir(h.root.path())
            .output()
            .unwrap();
        let state: serde_json::Value = serde_json::from_slice(
            &fs::read(state::city_dir(&city).join("benchmark/watch.json")).unwrap(),
        )
        .unwrap();
        let exits = state["exits"].as_array().cloned().unwrap_or_default();
        assert_eq!(
            exits.len(),
            1,
            "{unit}: only the configured unit's exit counts: {exits:?}"
        );
        assert_eq!(exits[0]["status"], "2/INVALIDARGUMENT");
        assert_eq!(state["fallbacks"].as_array().unwrap().len(), 1, "{unit}");

        let os_env: std::collections::HashMap<std::ffi::OsString, std::ffi::OsString> =
            env.into_iter().map(|(k, v)| (k.into(), v.into())).collect();
        let journal = weforge_method::benchmark::journal::read(&os_env, since).unwrap();
        assert_eq!(journal.exits.len(), 1, "{unit}");
        assert_eq!(journal.fallbacks.len(), 1, "{unit}");
        assert_eq!(
            journal.order_failures,
            [(at, "wake-crashed".into())],
            "{unit}"
        );
    }
}
