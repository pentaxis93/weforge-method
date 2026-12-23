//! city-capacity: the read-only card from synthetic stores and readings.

mod support;

use serde_json::{Map, Value, json};
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use support::Harness;

const TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"

[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus" }
codex = { id = "gpt-6.1-sol", name = "Sol" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet" }
codex = { id = "gpt-6.1-terra", name = "Terra" }

[groups.implement]
roles = ["superpowers.implementer"]
min = "middleweight"
max = "heavyweight"
formula = "superpowers-build-from-convoy"
default = "gpt-6.1-sol"
standing = ["gpt-6.1-sol", "claude-sonnet-5-5"]
effort = { claude = "high", codex = "high" }

[groups.review]
roles = ["superpowers.code-reviewer"]
min = "heavyweight"
max = "heavyweight"
formula = "superpowers-build-from-convoy"
default = "gpt-6.1-sol"
standing = ["gpt-6.1-sol", "claude-opus-5-5"]
effort = { claude = "high", codex = "medium" }
"#;

/// The card's time, and the reset of the week every meter is in.
const NOW: &str = "2026-11-12T12:00:00Z";
const RESET: &str = "2026-11-14T12:00:00Z";
/// The arguments the Claude reader runs `curl` with against the tests' address.
const CURL_ARGS: [&str; 12] = [
    "--silent",
    "--show-error",
    "--fail-with-body",
    "--max-time",
    "30",
    "--config",
    "-",
    "-H",
    "anthropic-beta: oauth-2025-04-20",
    "-w",
    "\\n%{http_code}",
    "http://capacity.test/api/oauth/usage",
];
const AGY_ARGS: [&str; 6] = [
    "--output-format",
    "json",
    "--log-file",
    "/dev/null",
    "-p",
    "/usage",
];

struct CardCity {
    h: Harness,
    city: PathBuf,
    /// The home the card's readers find their sign-ins and Codex's sessions in.
    home: PathBuf,
    answers: PathBuf,
    proc: PathBuf,
}

impl CardCity {
    fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        h.link("claude");
        h.link("codex");
        // The card reads each meter now: its readers run these doubles, with
        // a home of the test's own, and never the host's.
        h.link("curl");
        h.link("agy");
        let home = h.root.path().join("home");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::write(
            home.join(".claude/.credentials.json"),
            json!({"claudeAiOauth": {"accessToken": "sk-ant-oat01-made-up-for-tests"}}).to_string(),
        )
        .unwrap();
        fs::create_dir_all(home.join(".gemini/antigravity-cli")).unwrap();
        fs::write(
            home.join(".gemini/antigravity-cli/antigravity-oauth-token"),
            "made-up",
        )
        .unwrap();
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        fs::write(city.join("capacity.toml"), TABLE).unwrap();
        fs::create_dir(city.join("state")).unwrap();
        let readings: Vec<_> = ["claude", "claude:Fable", "codex"]
            .into_iter()
            .map(|meter| {
                json!({
                    "at":"2026-11-12T12:00:00Z",
                    "provider":meter.split(':').next().unwrap(),
                    "meter":meter,
                    "percent":70,
                    "resets_at":"2026-11-14T12:00:00Z",
                    "window_seconds":604800,
                    "gauge_at":"2026-11-12T12:00:00Z"
                })
                .to_string()
            })
            .collect();
        fs::write(
            city.join("state/readings.jsonl"),
            readings.join("\n") + "\n",
        )
        .unwrap();

        let mut fixture = Map::new();
        for (provider, version) in [
            ("claude", "2.1.322 (Claude Code)\n"),
            ("codex", "codex-cli 0.167.0\n"),
        ] {
            fixture.insert(
                json!([provider, ["--version"]]).to_string(),
                json!([{"stdout":version}]),
            );
        }
        for (args, stdout) in [
            (
                vec!["bd", "list", "--all", "--json", "-n", "0"],
                include_str!("fixtures/capacity/phases.json").to_owned(),
            ),
            (
                vec!["rig", "list", "--json"],
                json!({"rigs":[
                    {"name":"hq","prefix":"city","hq":true},
                    {"name":"workshop","prefix":"rig"}
                ]})
                .to_string(),
            ),
            (
                vec![
                    "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
                ],
                "[]".to_owned(),
            ),
            (
                vec!["session", "list", "--json"],
                json!({"sessions": []}).to_string(),
            ),
        ] {
            let mut full = vec!["--city".to_owned(), city.display().to_string()];
            full.extend(args.into_iter().map(str::to_owned));
            fixture.insert(json!(["gc", full]).to_string(), json!([{"stdout":stdout}]));
        }
        let answers = h.root.path().join("answers.json");
        fs::write(&answers, Value::Object(fixture).to_string()).unwrap();
        // The host the card reads: four cores, half of 16 GiB available and
        // the Nix daemon with one client, which builds nothing.
        let proc = h.root.path().join("proc");
        fs::create_dir(&proc).unwrap();
        fs::write(proc.join("loadavg"), "3.21 2.00 1.00 2/300 999\n").unwrap();
        fs::write(
            proc.join("cpuinfo"),
            "processor\t: 0\n\nprocessor\t: 1\n\nprocessor\t: 2\n\nprocessor\t: 3\n",
        )
        .unwrap();
        fs::write(
            proc.join("meminfo"),
            "MemTotal:       16777216 kB\nMemAvailable:    8388608 kB\n",
        )
        .unwrap();
        Self::process(&proc, 524, 1, "nix-daemon");
        Self::process(&proc, 900, 524, "nix-daemon");
        let city = Self {
            h,
            city,
            home,
            answers,
            proc,
        };
        // Now, the meters read as the record's newest readings do.
        city.claude_now(&[(None, 70), (Some("Fable"), 70)]);
        city.codex_now(70, NOW);
        city
    }

    /// The tool's answer to `argv`.
    fn stub(&self, tool: &str, argv: &[&str], answer: Value) {
        let mut fixture: Value = serde_json::from_slice(&fs::read(&self.answers).unwrap()).unwrap();
        fixture[json!([tool, argv]).to_string()] = json!([answer]);
        fs::write(&self.answers, fixture.to_string()).unwrap();
    }

    /// Claude's usage endpoint answers now with these meters, the provider's
    /// own (`None`) or one scoped to a model, in the week that resets at
    /// `RESET`.
    fn claude_now(&self, meters: &[(Option<&str>, u32)]) {
        let limits: Vec<_> = meters
            .iter()
            .map(|(model, percent)| match model {
                None => json!({"kind": "weekly_all", "percent": percent, "resets_at": RESET}),
                Some(name) => json!({"kind": "weekly_scoped", "percent": percent,
                    "resets_at": RESET, "scope": {"model": {"display_name": name}}}),
            })
            .collect();
        let body = json!({"limits": limits, "seven_day_breakdown": {
            "window_started_at": "2026-11-07T12:00:00Z", "as_of": NOW}});
        self.claude_answers(json!({"stdout": format!("{body}\n200")}));
    }

    /// Claude's reader gets `answer` from `curl`.
    fn claude_answers(&self, answer: Value) {
        self.stub("curl", &CURL_ARGS, answer);
    }

    /// Codex's newest report, at `at`, says `percent` of its week is used.
    fn codex_now(&self, percent: u32, at: &str) {
        let dir = self.home.join(".codex/sessions/2026/11/12");
        fs::create_dir_all(&dir).unwrap();
        let reset = weforge_method::clock::Utc::parse(RESET).unwrap().0;
        let event = json!({"timestamp": at, "type": "event_msg", "payload": {
        "type": "token_count", "rate_limits": {
            "primary": {"used_percent": percent, "resets_at": reset, "window_minutes": 10080}
        }}});
        fs::write(dir.join("session.jsonl"), event.to_string() + "\n").unwrap();
    }

    /// agy reads Gemini's week and five hours with these shares used.
    fn gemini_now(&self, week: (u32, &str), five: (u32, &str)) {
        let mut body: Value =
            serde_json::from_str(include_str!("fixtures/capacity/agy-usage.json")).unwrap();
        for bucket in body["command"]["data"]["groups"][0]["buckets"]
            .as_array_mut()
            .unwrap()
        {
            let (used, reset) = if bucket["id"] == "gemini-weekly" {
                week
            } else {
                five
            };
            bucket["remaining_fraction"] = json!(1.0 - f64::from(used) / 100.0);
            bucket["reset_time"] = json!(reset);
        }
        self.stub("agy", &AGY_ARGS, json!({"stdout": body.to_string()}));
    }

    /// Add a process to the host's table.
    fn process(proc: &std::path::Path, pid: u32, ppid: u32, comm: &str) {
        let dir = proc.join(pid.to_string());
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("stat"), format!("{pid} ({comm}) S {ppid} 1 1 0\n")).unwrap();
    }

    fn card(&self, args: &[&str]) -> Output {
        self.card_with(args, &[])
    }

    /// The card, with these variables set beside the test's own.
    fn card_with(&self, args: &[&str], vars: &[(&str, &str)]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_weforge-capacity"))
            .arg("card")
            .args(args)
            .current_dir(&self.city)
            .env_clear()
            .envs(self.h.env())
            .env("HOME", &self.home)
            .env("CODEX_HOME", self.home.join(".codex"))
            .env("WEFORGE_CAPACITY_CLAUDE_URL", "http://capacity.test")
            .env("GC_CITY", &self.city)
            .env("WEFORGE_NOW", NOW)
            .env("WEFORGE_PROC", &self.proc)
            .env("STUB_FIXTURE", &self.answers)
            .env("STUB_LOG", &self.h.log)
            .envs(vars.iter().copied())
            .output()
            .unwrap()
    }

    fn answer(&self, args: &[&str], answer: Value) {
        let mut fixture: Value = serde_json::from_slice(&fs::read(&self.answers).unwrap()).unwrap();
        let mut full = vec!["--city".to_owned(), self.city.display().to_string()];
        full.extend(args.iter().map(|s| s.to_string()));
        fixture[json!(["gc", full]).to_string()] = json!([answer]);
        fs::write(&self.answers, fixture.to_string()).unwrap();
    }

    fn city_rows(&self, rows: Value) {
        self.answer(
            &["bd", "list", "--all", "--json", "-n", "0"],
            json!({"stdout":rows.to_string()}),
        );
    }

    fn gc_calls(&self) -> Vec<Value> {
        self.h
            .calls()
            .into_iter()
            .filter(|call| call["tool"] == "gc")
            .collect()
    }
}

#[test]
fn the_liaison_store_changes_neither_the_card_nor_its_calls() {
    let city = CardCity::new();
    city.h.link("bd");
    let calls = || {
        let mut calls: Vec<_> = city
            .h
            .calls()
            .iter()
            .map(|call| json!([call["tool"], call["argv"], call["cwd"], call["gc_env"]]))
            .collect();
        // Meter reads run alongside store reads, so their log order can vary.
        calls.sort_by_cached_key(Value::to_string);
        calls
    };
    let mut answers: Value = serde_json::from_slice(&fs::read(&city.answers).unwrap()).unwrap();
    let before = city.card(&[]);
    assert!(before.status.success(), "{before:?}");
    let before_calls = calls();
    fs::remove_file(&city.h.log).unwrap();

    fs::create_dir_all(city.city.join(".gc/weforge-liaison/.beads")).unwrap();
    let items = [
        ("lia-observe", "Check the instrument", "open"),
        ("lia-frame", "Mount the frame", "in_progress"),
        ("lia-sample", "Collect the sample", "blocked"),
        ("lia-mark", "Mark the sample", "closed"),
    ]
    .map(|(id, title, status)| {
        json!({
            "id": id, "title": title, "status": status, "labels": ["to:liaison"],
            "due_at": "2026-11-11T05:30:00Z", "priority": 2, "created_at": "2026-11-11T05:00:00Z"
        })
    });
    let list = [
        "list",
        "--json",
        "-n",
        "0",
        "--status",
        "open,in_progress,blocked",
    ];
    answers[json!(["bd", list]).to_string()] = json!([{"stdout": json!(items).to_string()}]);
    fs::write(&city.answers, answers.to_string()).unwrap();

    let after = city.card(&[]);
    assert_eq!(after.status, before.status);
    assert_eq!(after.stdout, before.stdout);
    assert_eq!(after.stderr, before.stderr);
    assert_eq!(calls(), before_calls);
}

#[test]
fn the_card_has_the_spec_s_blocks_in_order() {
    let city = CardCity::new();
    let output = city.card(&[]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        output.status.success(),
        "card must print store facts: status {:?}, stdout {text:?}, stderr {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    let headers: Vec<_> = text
        .lines()
        .filter(|line| !line.starts_with(' '))
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        headers,
        [
            "Next", "Features", "Queues", "Pipeline", "Burn", "Routes", "Running", "Machine"
        ]
    );
    assert!(text.contains("Burn      used now / window gone → at reset · to spare"));
    assert!(
        text.contains(
            "Running   builds 0 · hands 0 · brainstorms 0\n\
             Machine   load 3.2 of 4 cores · 8.0 of 16.0 GiB available · no Nix build\n"
        ),
        "{text}"
    );
    let pipeline = text
        .split("Pipeline\n")
        .nth(1)
        .unwrap()
        .split("Burn")
        .next()
        .unwrap();
    let stages: Vec<_> = pipeline
        .lines()
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(
        stages,
        ["briefed", "brainstorm", "queued", "plan", "build", "merge"]
    );
    let burn = text
        .split("Burn      ")
        .nth(1)
        .unwrap()
        .split("Routes")
        .next()
        .unwrap();
    let meters: Vec<_> = burn
        .lines()
        .skip(1)
        .map(|line| line.split_whitespace().next().unwrap())
        .collect();
    assert_eq!(meters, ["Claude", "of", "Codex"]);
    // Fable is part of Claude's capacity: under it, with its share of its own
    // cap and its purpose.
    assert_eq!(
        burn.lines().nth(2).unwrap(),
        "    of it, Fable  70% of its cap · design only · resets Sat 12:00Z"
    );
    assert_eq!(
        city.gc_calls().len(),
        4,
        "one read per scope, the rig listing, and the sessions"
    );
}

fn successful(output: Output) -> String {
    assert!(
        output.status.success(),
        "{:?}: {}{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn an_empty_stage_shows_its_zero() {
    let city = CardCity::new();
    city.city_rows(json!([]));
    let text = successful(city.card(&[]));
    for stage in ["briefed", "brainstorm", "queued", "plan", "build", "merge"] {
        let row = text
            .lines()
            .find(|line| line.split_whitespace().next() == Some(stage))
            .unwrap();
        assert_eq!(row.split_whitespace().collect::<Vec<_>>(), [stage, "0"]);
    }
}

#[test]
fn the_json_holds_the_same_facts() {
    let city = CardCity::new();
    let data: Value = serde_json::from_str(&successful(city.card(&["--json"]))).unwrap();
    assert_eq!(data["at"], "2026-11-12T12:00:00Z");
    assert_eq!(data["queues"], json!({"briefed":1,"queued":0}));
    assert_eq!(data["pipeline"].as_array().unwrap().len(), 6);
    let line = &data["pipeline"][0]["lines"][0];
    assert_eq!(line["slug"], "city-capacity");
    assert_eq!(line["priority"], 1);
    assert_eq!(line["parts"], json!({"closed":0,"total":0}));
    for key in ["note", "tasks", "reason"] {
        assert!(line.get(key).is_some(), "missing {key}");
    }
    assert!(line.get("deploy").is_none(), "{line}");
    assert_eq!(data["burn"].as_array().unwrap().len(), 3);
    let burn = &data["burn"][0];
    for key in [
        "label",
        "meter",
        "state",
        "percent",
        "gone",
        "projection",
        "spare",
        "word",
        "resets_at",
        "as_of",
        "failure",
    ] {
        assert!(burn.get(key).is_some(), "missing {key}");
    }
    assert_eq!(burn["label"], "Claude");
    assert_eq!(burn["percent"], 70);
    assert_eq!(burn["projection"], 98);
    assert_eq!(burn["spare"], -3);
    assert_eq!(burn["word"], "ahead");
    assert_eq!(burn["within"], Value::Null);
    assert_eq!(burn["use"], Value::Null);
    let fable = &data["burn"][1];
    assert_eq!(fable["label"], "Fable");
    assert_eq!(fable["state"], "fresh");
    assert_eq!(fable["percent"], 70);
    assert_eq!(fable["within"], "claude");
    assert_eq!(fable["use"], "design");
    assert_eq!(fable["projection"], Value::Null);
    assert_eq!(fable["word"], Value::Null);
    assert_eq!(fable["spare"], Value::Null);
    assert_eq!(data["routes"][0]["model"], "heavyweight");
    assert_eq!(data["routes"][0]["alternate"], "Sonnet");
    assert_eq!(data["routes"][0]["proven"], false);
    assert_eq!(data["routes"][0]["proof"], "unproven");
    assert_eq!(
        data["running"],
        json!({"builds":0,"rigs":[],"hands":0,"brainstorms":0})
    );
    assert_eq!(data["warnings"], json!([]));
    assert_eq!(
        data["machine"],
        json!({"load":3.21,"cores":4,"memory_available":8_589_934_592u64,
               "memory_total":17_179_869_184u64,"nix_build":false})
    );
}

#[test]
fn a_child_of_a_nix_daemon_worker_is_a_build_running() {
    // A worker's build hook and its ssh to the remote builder.
    let building = || {
        let city = CardCity::new();
        CardCity::process(&city.proc, 901, 900, "nix");
        CardCity::process(&city.proc, 902, 901, "ssh");
        city
    };
    let text = successful(building().card(&[]));
    assert!(
        text.contains(
            "Machine   load 3.2 of 4 cores · 8.0 of 16.0 GiB available · a Nix build running\n"
        ),
        "{text}"
    );
    let data: Value = serde_json::from_str(&successful(building().card(&["--json"]))).unwrap();
    assert_eq!(data["machine"]["nix_build"], true);
}

#[test]
fn an_unreadable_host_is_named_and_the_card_still_prints() {
    let city = || {
        let city = CardCity::new();
        fs::remove_file(city.proc.join("meminfo")).unwrap();
        city
    };
    let output = city().card(&[]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.contains("Machine   load 3.2 of 4 cores · memory unknown · no Nix build\n")
            && text.ends_with("unreadable: machine\n"),
        "{text}"
    );
    let output = city().card(&["--json"]);
    assert_eq!(output.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(data["machine"]["memory_available"], Value::Null);
    assert!(
        data["warnings"]
            .as_array()
            .unwrap()
            .contains(&json!("unreadable: machine"))
    );
}

#[test]
fn no_store_id_is_printed() {
    let rows: Value = serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        let text = successful(city.card(&args));
        for row in rows.as_array().unwrap() {
            assert!(
                !text.contains(row["id"].as_str().unwrap()),
                "store ID leaked: {text}"
            );
        }
    }
}

/// The text card's row of a top-level meter.
fn burn_row(text: &str, label: &str) -> String {
    text.lines()
        .find(|line| line.trim_start().starts_with(label))
        .unwrap_or_else(|| panic!("no {label} row: {text}"))
        .to_owned()
}

#[test]
fn a_meter_that_cannot_be_read_now_shows_the_record_s_last_as_of_its_time() {
    // The record's newest reading of Claude is from 08:00, and its read now
    // fails: the card shows that reading as of its time, says the read
    // failed, and works nothing from it.
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        fs::write(
            city.city.join("state/readings.jsonl"),
            json!({
                "at":"2026-11-12T08:00:00Z", "provider":"claude", "meter":"claude", "percent":70,
                "resets_at":RESET, "window_seconds":604800, "gauge_at":"2026-11-12T08:00:00Z"
            })
            .to_string()
                + "\n",
        )
        .unwrap();
        city.claude_answers(json!({"stderr": "connection failed", "code": 7}));
        let text = successful(city.card(&args));
        if args.is_empty() {
            let row = burn_row(&text, "Claude");
            assert!(
                row.ends_with("70%  as of Thu 08:00Z · unreachable now"),
                "{row}"
            );
            assert!(!row.contains('→') && !row.contains("ahead"), "{row}");
        } else {
            let value: Value = serde_json::from_str(&text).unwrap();
            let row = &value["burn"][0];
            assert_eq!(row["state"], "old");
            assert_eq!(row["as_of"], "2026-11-12T08:00:00Z");
            assert_eq!(row["failure"], json!({"kind": "unreachable", "since": NOW}));
            for key in ["gone", "projection", "spare", "word"] {
                assert!(row[key].is_null(), "computed {key}");
            }
        }
    }
}

#[test]
fn a_reading_of_an_hour_ago_is_not_shown_as_now() {
    // Within the record's two stale hours, but not the meter now: a reading
    // of 11:00 read at 12:00 is shown as of 11:00, never as the present, and
    // nothing is worked from it.
    let city = CardCity::new();
    fs::write(
        city.city.join("state/readings.jsonl"),
        json!({
            "at":"2026-11-12T11:00:00Z", "provider":"claude", "meter":"claude", "percent":40,
            "resets_at":RESET, "window_seconds":604800, "gauge_at":"2026-11-12T11:00:00Z"
        })
        .to_string()
            + "\n",
    )
    .unwrap();
    city.claude_answers(json!({"stdout": "{}\n500", "code": 22}));
    let row = burn_row(&successful(city.card(&[])), "Claude");
    assert_eq!(row, "  Claude   40%  as of Thu 11:00Z · http-500 now");
}

#[test]
fn a_meter_with_no_reading_shows_its_failure_now_or_since_it_began() {
    let city = CardCity::new();
    fs::write(city.city.join("state/readings.jsonl"), "").unwrap();
    city.claude_answers(json!({"stdout": "{}\n500", "code": 22}));
    let row = burn_row(&successful(city.card(&[])), "Claude");
    assert!(row.ends_with("Claude  missing: http-500 now"), "{row}");
    let city = CardCity::new();
    fs::write(
        city.city.join("state/readings.jsonl"),
        json!({"at":"2026-11-12T11:00:00Z", "provider":"claude", "failure":"unreachable"})
            .to_string()
            + "\n",
    )
    .unwrap();
    city.claude_answers(json!({"stdout": "{}\n500", "code": 22}));
    let row = burn_row(&successful(city.card(&[])), "Claude");
    assert!(
        row.ends_with("Claude  missing: http-500 since Thu 11:00Z"),
        "{row}"
    );
}

#[test]
fn a_reading_a_week_old_is_shown_with_its_date() {
    let city = CardCity::new();
    fs::write(
        city.city.join("state/readings.jsonl"),
        json!({
            "at":"2026-11-04T12:00:00Z", "provider":"claude", "meter":"claude", "percent":40,
            "resets_at":"2026-11-07T12:00:00Z", "window_seconds":604800,
            "gauge_at":"2026-11-04T12:00:00Z"
        })
        .to_string()
            + "\n",
    )
    .unwrap();
    city.claude_answers(json!({"stdout": "{}\n500", "code": 22}));
    let row = burn_row(&successful(city.card(&[])), "Claude");
    assert!(
        row.ends_with("40%  as of 2026-11-04 Wed 12:00Z · http-500 now"),
        "{row}"
    );
}

#[test]
fn a_meter_read_now_is_shown_now_whatever_the_record_holds() {
    // The record's newest reading says 40%, an hour ago; the read now says
    // 80%, and the card's figures are the read's, worked against now, with
    // the day's rate from the record's reading of a day ago.
    let city = CardCity::new();
    let readings: Vec<_> = [("2026-11-11T12:00:00Z", 60), ("2026-11-12T11:00:00Z", 40)]
        .into_iter()
        .map(|(at, percent)| {
            json!({"at":at, "provider":"claude", "meter":"claude", "percent":percent,
                "resets_at":RESET, "window_seconds":604800, "gauge_at":at})
            .to_string()
        })
        .collect();
    fs::write(
        city.city.join("state/readings.jsonl"),
        readings.join("\n") + "\n",
    )
    .unwrap();
    city.claude_now(&[(None, 80)]);
    let row = burn_row(&successful(city.card(&[])), "Claude");
    assert_eq!(
        row,
        "  Claude   80% / 71% → 116% · -21   over      resets Sat 12:00Z"
    );
}

#[test]
fn a_read_that_runs_past_its_bound_shows_as_a_timeout() {
    let city = CardCity::new();
    city.claude_answers(json!({"stdout": "{}\n200", "sleep_secs": 3}));
    let started = std::time::Instant::now();
    let output = city.card_with(&[], &[("WEFORGE_CAPACITY_CLAUDE_TIMEOUT_MS", "200")]);
    assert!(started.elapsed() < std::time::Duration::from_secs(3));
    let row = burn_row(&successful(output), "Claude");
    // The record's reading, even one of the card's own second, is not the
    // meter now: it is shown as of its time, beside the read that timed out.
    assert!(row.ends_with("%  as of Thu 12:00Z · timeout now"), "{row}");
}

#[test]
fn codex_s_newest_report_is_shown_as_of_its_time() {
    // Codex's meter is the newest report in its sessions: with none since
    // 10:30, the card says so and works nothing from it.
    let city = CardCity::new();
    city.codex_now(76, "2026-11-12T10:30:00Z");
    let row = burn_row(&successful(city.card(&[])), "Codex");
    assert_eq!(row, "  Codex    76%  as of Thu 10:30Z");
    let city = CardCity::new();
    city.codex_now(76, "2026-11-12T11:58:00Z");
    let row = burn_row(&successful(city.card(&[])), "Codex");
    assert!(row.starts_with("  Codex    76% / 71% →"), "{row}");
}

fn closed_proof() -> Value {
    json!({"id":"closed-proof", "status":"closed", "labels":["route-proof"], "metadata":{}})
}

#[test]
fn a_closed_proof_s_entries_are_warned_on_the_routes_line() {
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        city.city_rows(json!([closed_proof()]));
        fs::write(city.city.join("state/routes.json"), json!({"proofs":{"closed-proof":{"rig":"workshop","pairs":{"implement":"claude-sonnet-5-5"}}}}).to_string()).unwrap();
        let text = successful(city.card(&args));
        assert!(!text.contains("closed-proof"));
        if args.is_empty() {
            assert!(
                text.lines().any(|l| l.starts_with("Routes    warning:")
                    && l.contains("workshop")
                    && l.contains("closed")
                    && l.contains("implement")),
                "{text}"
            );
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            assert!(
                data["warnings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|w| w.as_str().unwrap().contains("workshop"))
            );
        }
    }
}

#[test]
fn one_provider_has_no_routes_line() {
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        let mut table: toml::Value = toml::from_str(TABLE).unwrap();
        table["providers"].as_table_mut().unwrap().remove("claude");
        table.as_table_mut().unwrap().remove("meters");
        for (_, group) in table["groups"].as_table_mut().unwrap().iter_mut() {
            group["standing"] = toml::Value::Array(vec![toml::Value::String("gpt-6.1-sol".into())]);
        }
        fs::write(
            city.city.join("capacity.toml"),
            toml::to_string(&table).unwrap(),
        )
        .unwrap();
        let text = successful(city.card(&args));
        assert!(city.h.calls().iter().all(|call| call["tool"] == "gc"));
        if args.is_empty() {
            assert!(!text.contains("Routes"));
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(data["routes"], json!([]));
            assert_eq!(data["warnings"], json!([]));
        }
    }
}

/// A table of the new shape: classes with an effort, `[policy]`, the convoy
/// kinds at their tiers, and no groups.
fn kinds_table() -> String {
    let mut table: toml::Value = toml::from_str(TABLE).unwrap();
    table.as_table_mut().unwrap().remove("groups");
    for (_, class) in table["classes"].as_table_mut().unwrap().iter_mut() {
        for (_, model) in class.as_table_mut().unwrap().iter_mut() {
            model
                .as_table_mut()
                .unwrap()
                .insert("effort".into(), toml::Value::String("high".into()));
        }
    }
    let table = table.as_table_mut().unwrap();
    table.insert(
        "policy".into(),
        toml::from_str("speed = \"standard\"\nsecond = \"none\"").unwrap(),
    );
    table.insert(
        "kinds".into(),
        toml::from_str(
            "implement = { tier = \"middleweight\" }\n\
             review = { tier = \"heavyweight\" }\n\
             upkeep = { tier = \"middleweight\" }",
        )
        .unwrap(),
    );
    toml::to_string(&table).unwrap()
}

#[test]
fn the_card_of_a_table_of_kinds_shows_each_kind_its_tier_its_providers_and_the_assignments() {
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        fs::write(city.city.join("capacity.toml"), kinds_table()).unwrap();
        // Sonnet proven for implement; Terra proven at an effort the table has
        // since changed; Sol proven for review; nothing for Opus or upkeep.
        city.city_rows(json!([{
            "id":"proved-pair", "status":"closed", "labels":["route-proof"],
            "created_at":"2026-11-11T00:00:00Z", "metadata":{
                "weforge.capacity.proof.result":"proved",
                "weforge.capacity.proof.pairs":
                    "implement=claude-sonnet-5-5@high implement=gpt-6.1-terra@medium review=gpt-6.1-sol@high",
                "weforge.capacity.proof.merge":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            }
        }]));
        fs::write(
            city.city.join("state/routes.json"),
            json!({"assignments":{
                "workshop":{"implement":"codex","review":"claude","part":"rig-abc","at":"2026-11-12T10:00:00Z"},
                "annex":{"implement":"codex","moves":{"implement":"up"},"part":"rig-def","at":"2026-11-12T10:30:00Z"},
                "city":{"upkeep":"claude","part":"city-xyz","at":"2026-11-12T09:00:00Z"}
            },"proofs":{
                // Over the workshop's ordinary review assignment on claude.
                "proof-task-1":{"rig":"workshop","pairs":{"review":"claude-sonnet-5-5"}},
                // A rig with no ordinary assignment, running its first proof.
                "proof-task-2":{"rig":"newcomer","pairs":{"implement":"gpt-6.1-terra"}},
                // The city's upkeep, over its ordinary assignment.
                "proof-task-3":{"rig":"city","pairs":{"janitor":"gpt-6.1-terra"}}
            }})
            .to_string(),
        )
        .unwrap();
        let text = successful(city.card(&args));
        // The part an assignment was made for is a store id, the Mayor's.
        assert!(
            !["rig-abc", "rig-def", "city-xyz", "proof-task"]
                .iter()
                .any(|id| text.contains(id)),
            "{text}"
        );
        assert!(
            !text.contains("proved-pair") && !text.contains("aaaaaaaa"),
            "{text}"
        );
        if args.is_empty() {
            let routes: Vec<_> = text
                .lines()
                .filter(|l| l.starts_with("Routes    "))
                .collect();
            assert!(!routes.is_empty(), "{text}");
            let routes = routes.join("\n");
            for expected in [
                "implement: middleweight (Sonnet proven, Terra smoke test due)",
                "review: heavyweight (Opus unproven, Sol proven)",
                "upkeep: middleweight (Sonnet unproven, Terra unproven)",
                // A proof's model stands over the ordinary assignment's.
                "workshop: implement on codex (Terra, middleweight, high), review on claude (Sonnet, middleweight, high, proof)",
                // A move reaches the model of the tier above, not the kind's own.
                "annex: implement on codex (Sol, heavyweight, high, moved up)",
                "newcomer: implement on codex (Terra, middleweight, high, proof)",
                "city: upkeep on codex (Terra, middleweight, high, proof)",
            ] {
                assert!(routes.contains(expected), "{expected}\n{text}");
            }
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            let kinds = data["kinds"].as_array().unwrap();
            let names: Vec<_> = kinds.iter().map(|k| k["kind"].as_str().unwrap()).collect();
            assert_eq!(names, ["implement", "review", "upkeep"]);
            assert_eq!(kinds[0]["tier"], "middleweight");
            assert_eq!(kinds[1]["tier"], "heavyweight");
            assert_eq!(
                kinds[0]["providers"],
                json!([
                    {"provider":"claude","model":"Sonnet","effort":"high","proof":"proven"},
                    {"provider":"codex","model":"Terra","effort":"high","proof":"smoke test due"}
                ])
            );
            assert_eq!(kinds[1]["providers"][0]["proof"], "unproven");
            assert_eq!(kinds[1]["providers"][1]["proof"], "proven");
            let given = &data["assignments"];
            assert_eq!(
                given["workshop"]["implement"],
                json!({"provider":"codex","tier":"middleweight","model":"Terra","effort":"high","move":null,"proof":false})
            );
            assert_eq!(
                given["workshop"]["review"],
                json!({"provider":"claude","tier":"middleweight","model":"Sonnet","effort":"high","move":null,"proof":true})
            );
            assert_eq!(
                given["annex"]["implement"],
                json!({"provider":"codex","tier":"heavyweight","model":"Sol","effort":"high","move":"up","proof":false})
            );
            assert_eq!(
                given["newcomer"]["implement"],
                json!({"provider":"codex","tier":"middleweight","model":"Terra","effort":"high","move":null,"proof":true})
            );
            assert_eq!(
                given["city"]["upkeep"],
                json!({"provider":"codex","tier":"middleweight","model":"Terra","effort":"high","move":null,"proof":true})
            );
            assert_eq!(given["city"].as_object().unwrap().len(), 1);
            assert!(given["workshop"]["implement"].get("part").is_none());
            // Today's `routes` stays, empty, for a reader of today's JSON.
            assert_eq!(data["routes"], json!([]));
        }
    }
}

/// A table of kinds with Sonnet proven for implement at the table's effort,
/// the proof recorded under an older claude.
fn kinds_city_proved_under_an_older_claude() -> CardCity {
    let city = CardCity::new();
    fs::write(city.city.join("capacity.toml"), kinds_table()).unwrap();
    city.city_rows(json!([{
        "id":"proved-pair", "status":"closed", "labels":["route-proof"],
        "created_at":"2026-11-11T00:00:00Z", "metadata":{
            "weforge.capacity.proof.result":"proved",
            "weforge.capacity.proof.pairs":"implement=claude-sonnet-5-5@high",
            "weforge.capacity.proof.merge":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "weforge.capacity.proof.harness":"claude=claude@2.1.300"
        }
    }]));
    city
}

#[test]
fn a_changed_version_shows_a_kind_s_provider_due() {
    for args in [vec![], vec!["--json"]] {
        let city = kinds_city_proved_under_an_older_claude();
        let text = successful(city.card(&args));
        if args.is_empty() {
            assert!(
                text.contains("implement: middleweight (Sonnet smoke test due, Terra unproven)"),
                "{text}"
            );
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(data["kinds"][0]["providers"][0]["proof"], "smoke test due");
            assert_eq!(data["kinds"][0]["providers"][1]["proof"], "unproven");
            assert_eq!(data["warnings"], json!([]));
        }
    }
}

#[test]
fn an_unreadable_harness_is_a_warning_on_the_card_of_kinds() {
    for args in [vec![], vec!["--json"]] {
        let city = kinds_city_proved_under_an_older_claude();
        let mut fixture: Value = serde_json::from_slice(&fs::read(&city.answers).unwrap()).unwrap();
        fixture[json!(["claude", ["--version"]]).to_string()] =
            json!([{"code":1,"stderr":"version unavailable"}]);
        fs::write(&city.answers, fixture.to_string()).unwrap();
        let text = successful(city.card(&args));
        let warning = "cannot read claude's harness version; its pairs are read by effort alone";
        if args.is_empty() {
            assert!(
                text.contains(&format!("Routes    warning: {warning}\n")),
                "{text}"
            );
            assert!(
                text.contains("implement: middleweight (Sonnet proven,"),
                "{text}"
            );
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(data["warnings"], json!([warning]));
            assert_eq!(data["kinds"][0]["providers"][0]["proof"], "proven");
        }
    }
}

#[test]
fn an_unreadable_rig_is_named_and_exits_1() {
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        city.answer(
            &[
                "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
            ],
            json!({"code":1,"stderr":"opaque-store-id"}),
        );
        let output = city.card(&args);
        assert_eq!(output.status.code(), Some(1));
        let text = String::from_utf8(output.stdout).unwrap();
        assert!(text.contains("unreadable: workshop"), "{text}");
        assert!(!text.contains("opaque-store-id"));
        if !args.is_empty() {
            serde_json::from_str::<Value>(&text).unwrap();
        }
        assert_eq!(city.gc_calls().len(), 4);
    }
}

#[test]
fn the_card_writes_nothing_even_with_no_state_directory() {
    let city = CardCity::new();
    fs::remove_dir_all(city.city.join("state")).unwrap();
    let before = fs::read(city.city.join("capacity.toml")).unwrap();
    let text = successful(city.card(&[]));
    // With no record, the card's own reads are the meters now.
    assert!(text.contains("  Claude   70% / 71%"), "{text}");
    assert!(!text.contains("as of"), "{text}");
    assert!(!city.city.join("state").exists());
    assert_eq!(fs::read(city.city.join("capacity.toml")).unwrap(), before);
    assert_eq!(fs::read_dir(&city.city).unwrap().count(), 1);
}

#[test]
fn routes_show_proof_validity_and_count_different_role_and_rig_entries() {
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        city.city_rows(json!([{"id":"proved-pair", "status":"closed", "labels":["route-proof"], "created_at":"2026-11-11T00:00:00Z", "metadata":{
            "weforge.capacity.proof.result":"proved", "weforge.capacity.proof.pairs":"implement=claude-sonnet-5-5@high",
            "weforge.capacity.proof.merge":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        }}]));
        fs::write(city.city.join("state/routes.json"), json!({
            "roles":{"superpowers.implementer":"claude-sonnet-5-5"},
            "rigs":{"workshop":{"groups":{"implement":"gpt-6.1-terra"},"roles":{"superpowers.code-reviewer":"gpt-6.1-sol"}}}
        }).to_string()).unwrap();
        let text = successful(city.card(&args));
        if args.is_empty() {
            assert!(
                text.contains("implement: heavyweight (Sonnet proven), 2 set apart"),
                "{text}"
            );
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(data["routes"][0]["proven"], true);
            assert_eq!(data["routes"][0]["proof"], "proven");
            assert_eq!(data["routes"][0]["set_apart"], 2);
            assert_eq!(data["routes"][1]["set_apart"], 0);
        }
        assert!(!text.contains("proved-pair") && !text.contains("aaaaaaaa"));
    }
}

#[test]
fn a_running_build_is_resolved_without_relisting_a_scope() {
    let city = CardCity::new();
    let mut rows: Value =
        serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    rows[1]["status"] = "closed".into();
    rows[2]["status"] = "closed".into();
    rows[3]["status"] = "in_progress".into();
    city.city_rows(rows);
    let rig = json!([
        {"id":"rig-part", "issue_type":"epic", "status":"open", "labels":["city-capacity","member:workshop"],"assignee":"weforge-method.worker"},
        {"id":"rig-task", "issue_type":"task", "status":"closed", "parent":"rig-part", "labels":["city-capacity"]},
        {"id":"rig-task2", "issue_type":"task", "status":"in_progress", "parent":"rig-part", "labels":["city-capacity"]},
        {"id":"rig-root", "status":"open", "metadata":{"gc.kind":"workflow","gc.input_convoy_id":"rig-convoy"}}
    ]);
    city.answer(
        &[
            "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
        ],
        json!({"stdout":rig.to_string()}),
    );
    city.answer(
        &[
            "bd",
            "--rig",
            "workshop",
            "dep",
            "list",
            "rig-convoy",
            "--type",
            "tracks",
            "--json",
        ],
        json!({"stdout":"[{\"id\":\"rig-task\"}]"}),
    );
    let text = successful(city.card(&[]));
    assert!(
        text.contains("1 of 2 tasks") && text.contains("▮▯"),
        "{text}"
    );
    assert!(
        text.contains("Running   builds 1: workshop · hands 1"),
        "{text}"
    );
    assert!(!text.contains("idle") && !text.contains("rig-root"));
    let calls = city.gc_calls();
    assert_eq!(
        calls.len(),
        5,
        "listings and sessions once, and the convoy's tracks"
    );
    assert!(
        calls.iter().all(|call| call["argv"][0] == "--city"
            && call["argv"][1] == city.city.display().to_string())
    );
}

#[test]
fn a_build_line_that_still_carries_a_hold_reads_idle() {
    let city = || {
        let city = CardCity::new();
        let mut rows: Value =
            serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
        rows[1]["status"] = "closed".into();
        rows[2]["status"] = "closed".into();
        rows[3]["status"] = "in_progress".into();
        rows[0]["metadata"] = json!({"weforge.capacity.hold":"operator: the upgrade's pause"});
        city.city_rows(rows);
        city
    };
    let text = successful(city().card(&[]));
    let data = successful(city().card(&["--json"]));
    for output in [&text, &data] {
        for old in ["the upgrade", "held by", "capacity.hold", "owner_stated"] {
            assert!(!output.contains(old), "{old}: {output}");
        }
    }
    let data: Value = serde_json::from_str(&data).unwrap();
    assert_eq!(
        data["pipeline"][4]["lines"][0]["reason"],
        json!({"kind":"idle", "text":null})
    );
    assert!(text.lines().any(|line| line.ends_with("· idle")), "{text}");
}

#[test]
fn a_changed_version_shows_the_alternate_due() {
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        city.city_rows(json!([{
            "id":"proved-pair", "status":"closed", "labels":["route-proof"],
            "created_at":"2026-11-11T00:00:00Z", "metadata":{
                "weforge.capacity.proof.result":"proved",
                "weforge.capacity.proof.pairs":"implement=claude-sonnet-5-5@high",
                "weforge.capacity.proof.merge":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "weforge.capacity.proof.harness":"claude=claude@2.1.300"
            }
        }]));
        let text = successful(city.card(&args));
        if args.is_empty() {
            assert!(text.contains("(Sonnet smoke test due)"), "{text}");
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(data["routes"][0]["proof"], "smoke test due");
            assert_eq!(data["routes"][0]["proven"], false);
        }
    }
}

#[test]
fn an_unreadable_harness_is_a_routes_warning() {
    for args in [vec![], vec!["--json"]] {
        let city = CardCity::new();
        city.city_rows(json!([{
            "id":"proved-pair", "status":"closed", "labels":["route-proof"],
            "created_at":"2026-11-11T00:00:00Z", "metadata":{
                "weforge.capacity.proof.result":"proved",
                "weforge.capacity.proof.pairs":"implement=claude-sonnet-5-5@high",
                "weforge.capacity.proof.merge":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "weforge.capacity.proof.harness":"claude=claude@2.1.300"
            }
        }]));
        let mut fixture: Value = serde_json::from_slice(&fs::read(&city.answers).unwrap()).unwrap();
        fixture[json!(["claude", ["--version"]]).to_string()] =
            json!([{"code":1,"stderr":"version unavailable"}]);
        fs::write(&city.answers, fixture.to_string()).unwrap();
        let text = successful(city.card(&args));
        let warning = "cannot read claude's harness version; its pairs are read by effort alone";
        if args.is_empty() {
            assert!(
                text.contains(&format!("Routes    warning: {warning}\n")),
                "{text}"
            );
            assert!(text.contains("(Sonnet proven)"), "{text}");
        } else {
            let data: Value = serde_json::from_str(&text).unwrap();
            assert_eq!(data["warnings"], json!([warning]));
            assert_eq!(data["routes"][0]["proof"], "proven");
            assert_eq!(data["routes"][0]["proven"], true);
        }
    }
}

#[test]
fn a_newer_audit_leaves_the_standing_alternate_proven() {
    let city = CardCity::new();
    city.city_rows(json!([
        {"id":"old-proof", "status":"closed", "labels":["route-proof"], "created_at":"2026-11-10T00:00:00Z", "metadata":{
            "weforge.capacity.proof.result":"proved", "weforge.capacity.proof.pairs":"implement=claude-sonnet-5-5@high",
            "weforge.capacity.proof.merge":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}},
        {"id":"new-audit", "labels":["route-audit"], "created_at":"2026-11-11T00:00:00Z"}
    ]));
    let data: Value = serde_json::from_str(&successful(city.card(&["--json"]))).unwrap();
    assert_eq!(data["routes"][0]["proven"], true);
    assert_eq!(data["routes"][0]["proof"], "proven");
}

#[test]
fn unreadable_readings_do_not_hide_the_store_facts() {
    let city = CardCity::new();
    fs::remove_file(city.city.join("state/readings.jsonl")).unwrap();
    fs::create_dir(city.city.join("state/readings.jsonl")).unwrap();
    let output = city.card(&[]);
    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.contains("city-capacity") && text.contains("unreadable: readings"),
        "{text}"
    );
    assert_eq!(city.gc_calls().len(), 4);
}

#[test]
fn invalid_route_state_is_reported_and_never_replaced() {
    let city = CardCity::new();
    fs::write(city.city.join("state/routes.json"), "broken state").unwrap();
    let output = city.card(&["--json"]);
    assert_eq!(output.status.code(), Some(1));
    let data: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(
        data["warnings"]
            .as_array()
            .unwrap()
            .contains(&json!("unreadable: routes"))
    );
    assert_eq!(
        fs::read_to_string(city.city.join("state/routes.json")).unwrap(),
        "broken state"
    );
    assert!(!city.city.join("state/routes.toml").exists());
}

#[test]
fn burn_words_and_reset_times_keep_the_spec_s_columns() {
    let city = CardCity::new();
    city.claude_now(&[(None, 65), (Some("Fable"), 70)]);
    let text = successful(city.card(&[]));
    let columns: Vec<_> = text
        .lines()
        .filter(|line| !line.starts_with("    of "))
        .filter_map(|line| line.find("resets ").map(|at| line[..at].chars().count()))
        .collect();
    assert_eq!(columns.len(), 2);
    assert!(
        columns.iter().all(|column| *column == columns[0]),
        "unaligned resets: {text}"
    );
}

#[test]
fn a_table_that_still_names_a_gated_meter_shows_it_within_its_provider_and_warns() {
    // A city's table drops `gated` after the program that retires it is
    // installed; between the two the meter reads as within its provider's,
    // with no use, and the program says what to change.
    let city = CardCity::new();
    let path = city.city.join("capacity.toml");
    let table = fs::read_to_string(&path).unwrap().replace(
        "meters = { \"claude:Fable\" = { within = \"claude\", use = \"design\" } }",
        "gated = \"claude:Fable\"",
    );
    assert!(table.contains("gated = "));
    fs::write(&path, table).unwrap();
    let output = city.card(&[]);
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let text = successful(output);
    assert!(
        text.contains("\n    of it, Fable  70% of its cap · resets Sat 12:00Z\n"),
        "{text}"
    );
    assert!(
        stderr.contains(
            "`gated`, which is retired: replace it with a [meters.\"claude:Fable\"] table"
        ),
        "{stderr}"
    );
}

#[test]
fn gemini_shows_its_week_with_its_five_hours_under_it_and_no_route() {
    // Gemini holds no model: its line is a meter alone, with no route, and
    // no harness of its is read, so the card warns of none.
    let city = CardCity::new();
    let path = city.city.join("capacity.toml");
    let table = fs::read_to_string(&path).unwrap().replace(
        "meters = { \"claude:Fable\" = { within = \"claude\", use = \"design\" } }",
        "meters = { \"claude:Fable\" = { within = \"claude\", use = \"design\" }, \
         \"gemini:Five-hour\" = { within = \"gemini\" } }",
    ) + "[providers.gemini]\nreader = \"agy-usage\"\n";
    fs::write(&path, table).unwrap();
    let path = city.city.join("state/readings.jsonl");
    let mut readings = fs::read_to_string(&path).unwrap();
    for (meter, percent, reset, window) in [
        ("gemini", 50, "2026-11-14T12:00:00Z", 604800),
        ("gemini:Five-hour", 30, "2026-11-12T14:00:00Z", 18000),
    ] {
        readings.push_str(
            &json!({"at":"2026-11-12T12:00:00Z", "provider":"gemini", "meter":meter,
                "percent":percent, "resets_at":reset, "window_seconds":window,
                "gauge_at":"2026-11-12T12:00:00Z"})
            .to_string(),
        );
        readings.push('\n');
    }
    fs::write(&path, readings).unwrap();
    city.gemini_now((50, RESET), (30, "2026-11-12T14:00:00Z"));
    let output = city.card(&[]);
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let text = successful(output);
    let burn: Vec<_> = text
        .split("Burn      ")
        .nth(1)
        .unwrap()
        .split("Routes")
        .next()
        .unwrap()
        .lines()
        .skip(1)
        .collect();
    assert_eq!(burn.len(), 5, "{text}");
    assert_eq!(
        burn[3],
        "  Gemini   50% / 71% →  70% ·  25   behind    resets Sat 12:00Z"
    );
    assert_eq!(
        burn[4],
        "    of it, Five-hour  30% of its cap · resets Thu 14:00Z"
    );
    assert!(!text.contains("gemini's harness"), "{text}");
    assert!(!stderr.contains("gemini"), "{stderr}");
}

#[test]
fn a_meter_within_one_with_no_row_names_the_whole_it_is_part_of() {
    let city = CardCity::new();
    let path = city.city.join("state/readings.jsonl");
    let readings: Vec<_> = fs::read_to_string(&path)
        .unwrap()
        .lines()
        .filter(|line| !line.contains("\"meter\":\"claude\""))
        .map(str::to_owned)
        .collect();
    fs::write(&path, readings.join("\n") + "\n").unwrap();
    city.claude_now(&[(Some("Fable"), 70)]);
    let text = successful(city.card(&[]));
    assert!(
        text.contains("\n    of Claude, Fable  70% of its cap · design only · resets Sat 12:00Z\n"),
        "{text}"
    );
}

#[test]
fn a_contained_meter_shows_its_cap_and_the_allowance_shows_spare() {
    let now = "2026-11-13T06:00:00Z";
    let body = json!({
        "limits": [
            {"kind": "weekly_all", "percent": 79, "resets_at": RESET},
            {"kind": "weekly_scoped", "percent": 45, "resets_at": RESET,
             "scope": {"model": {"display_name": "Fable"}}}
        ],
        "seven_day_breakdown": {"window_started_at": "2026-11-07T12:00:00Z", "as_of": now}
    });
    for (target, spare) in [(95, -1), (100, 4)] {
        let city = CardCity::new();
        fs::write(city.city.join("state/readings.jsonl"), "").unwrap();
        city.claude_answers(json!({"stdout": format!("{body}\n200")}));
        fs::write(
            city.city.join("capacity.toml"),
            TABLE.replace("target = 95", &format!("target = {target}")),
        )
        .unwrap();
        let text = successful(city.card_with(&[], &[("WEFORGE_NOW", now)]));
        let claude = burn_row(&text, "Claude");
        assert!(
            claude.contains(&format!("79% / 82% →  96% · {spare:>3}")),
            "{claude}"
        );
        assert_eq!(
            burn_row(&text, "of it, Fable").trim(),
            "of it, Fable  45% of its cap · design only · resets Sat 12:00Z"
        );
    }
}

#[test]
fn a_contained_meter_warns_when_it_projects_over_its_cap() {
    let city = CardCity::new();
    city.claude_now(&[(None, 65), (Some("Fable"), 90)]);
    let text = successful(city.card(&[]));
    assert_eq!(
        burn_row(&text, "of it, Fable").trim(),
        "of it, Fable  90% of its cap · projected over cap · design only · resets Sat 12:00Z"
    );
    let json_city = CardCity::new();
    json_city.claude_now(&[(None, 65), (Some("Fable"), 90)]);
    let data: Value = serde_json::from_str(&successful(json_city.card(&["--json"]))).unwrap();
    let fable = &data["burn"][1];
    assert_eq!(fable["word"], "over");
    assert_eq!(fable["projection"], Value::Null);
    assert_eq!(fable["spare"], Value::Null);
}

#[test]
fn a_meter_within_another_keeps_out_of_the_burn_columns_and_shows_an_old_reading_as_of() {
    // A label longer than every top-level one moves no column, and an old
    // reading is shown with its time in place of its reset.
    let city = CardCity::new();
    let path = city.city.join("capacity.toml");
    let table = fs::read_to_string(&path)
        .unwrap()
        .replace("\"claude:Fable\" =", "\"claude:Longer than any\" =");
    fs::write(&path, table).unwrap();
    let path = city.city.join("state/readings.jsonl");
    let mut readings = fs::read_to_string(&path).unwrap();
    readings.push_str(
        &json!({
            "at":"2026-11-12T08:00:00Z",
            "provider":"claude",
            "meter":"claude:Longer than any",
            "percent":40,
            "resets_at":"2026-11-14T12:00:00Z",
            "window_seconds":604800,
            "gauge_at":"2026-11-12T08:00:00Z"
        })
        .to_string(),
    );
    readings.push('\n');
    fs::write(&path, readings).unwrap();
    let text = successful(city.card(&[]));
    assert!(
        text.contains(
            "\n    of it, Longer than any  40% of its cap as of Thu 08:00Z · design only\n"
        ),
        "{text}"
    );
    let claude = text
        .lines()
        .find(|line| line.starts_with("  Claude"))
        .unwrap();
    assert!(claude.starts_with("  Claude  "), "{claude}");
    let codex = text
        .lines()
        .find(|line| line.starts_with("  Codex"))
        .unwrap();
    assert!(codex.starts_with("  Codex   "), "{codex}");
}

#[test]
fn the_json_carries_the_stage_what_waits_and_the_time() {
    let city = CardCity::new();
    let mut rows: Value =
        serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    rows[1]["status"] = "closed".into();
    rows[2]["status"] = "in_progress".into();
    rows[2]["metadata"] = json!({
        "weforge.wait.proposal":"plan-proposal",
        "weforge.wait.since":"2026-11-12T10:00:00Z",
        "weforge.wait.reported":"merged@2026-11-12T11:00:00Z owner-unnamed@2026-11-12T11:00:00Z"
    });
    city.city_rows(rows);
    let data: Value = serde_json::from_str(&successful(city.card(&["--json"]))).unwrap();
    let stage = &data["pipeline"][5];
    assert_eq!(stage["stage"], "merge");
    assert_eq!(
        stage["lines"][0]["wait"],
        json!({
            "what":"plan", "since":"2026-11-12T10:00:00Z", "declined":false,
            "notes":["merged", "word-unread"]
        })
    );
    assert!(stage["lines"][0]["reason"].is_null());
}

/// A `credit-ledger` provider, `gemini-api`, with its socket under the test's
/// directory and the label `Gemini API`, or the `label` given. It adds the
/// provider to whichever table the city holds and returns the socket, on which
/// nothing listens until a [`gate`] is started.
fn credit(city: &CardCity, label: Option<&str>) -> PathBuf {
    let socket = city.h.root.path().join("gate.sock");
    let path = city.city.join("capacity.toml");
    let mut table = fs::read_to_string(&path).unwrap();
    table.push_str(&format!(
        "[providers.gemini-api]\nreader = \"credit-ledger\"\nsocket = \"{}\"\nlabel = \"{}\"\n",
        socket.display(),
        label.unwrap_or("Gemini API")
    ));
    fs::write(path, table).unwrap();
    socket
}

/// A gate on `socket` that answers the one connection a card makes with
/// `data`, in the ledger's `{"ok":true,"data":…}` line, and then ends, so
/// that no listener or thread outlives its test's card.
fn gate(socket: &Path, data: &Value) {
    let listener = UnixListener::bind(socket).unwrap();
    let reply = json!({"ok": true, "data": data}).to_string();
    std::thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let mut line = String::new();
        let _ = BufReader::new(stream.try_clone().unwrap()).read_line(&mut line);
        let _ = writeln!(stream, "{reply}");
    });
}

/// The gate's `status` data for a pool in the ledger's estimate, with the
/// `fields` laid over what a quiet pool says.
fn ledger(fields: Value) -> Value {
    let mut data = json!({
        "remaining_micros": 40_200_000u64,
        "burn_24h_micros": 1_200_000u64,
        "burn_7d_micros": 8_400_000u64,
        "daily_rate_micros": 1_200_000u64,
        "anchored_at": "2026-11-10T00:00:00Z",
        "basis": "ledger-est",
        "assumed_grants": 0,
        "burn_anomaly": false,
        "model_drift": [],
        // The gate says more than the card takes.
        "catalog_version": "2026-12-18",
        "spend_10m_micros": 0,
        "latched_402": false,
    });
    for (name, value) in fields.as_object().unwrap() {
        data[name] = value.clone();
    }
    data
}

/// The card, as the city has it, with a gate answering `data`; the pool's line
/// under Burn, whole.
fn credit_line(data: &Value) -> String {
    let city = CardCity::new();
    let socket = credit(&city, None);
    gate(&socket, data);
    let text = successful(city.card(&[]));
    pool_line(&text, "Gemini API")
}

/// The one line of the card's text that begins with `label`, as the card
/// pads it, with the other rows' labels at their longest.
fn pool_line(text: &str, label: &str) -> String {
    let lines: Vec<_> = text
        .lines()
        .filter(|line| line.starts_with(&format!("  {label}  ")))
        .collect();
    assert_eq!(lines.len(), 1, "{label}: {text}");
    lines[0].to_owned()
}

#[test]
fn a_credit_pool_under_a_months_grant_a_day_shows_its_run_rate_without_a_runway() {
    assert_eq!(
        credit_line(&ledger(json!({}))),
        "  Gemini API  ~$40.20 left · $1.20/d · est from ledger, anchored Nov 10"
    );
}

#[test]
fn a_credit_pool_spending_above_a_months_grant_shows_its_net_runway() {
    assert_eq!(
        credit_line(&ledger(json!({
            "remaining_micros": 35_000_000u64,
            "daily_rate_micros": 2_500_000u64,
            "days_remaining_est": 30,
        }))),
        "  Gemini API  ~$35.00 left · $2.50/d (~30d est) · est from ledger, anchored Nov 10"
    );
}

#[test]
fn a_credit_pool_with_assumed_grants_says_how_many() {
    assert_eq!(
        credit_line(&ledger(json!({
            "remaining_micros": 52_400_000u64,
            "daily_rate_micros": 2_000_000u64,
            "days_remaining_est": 78,
            "assumed_grants": 2,
        }))),
        "  Gemini API  ~$52.40 left (+2 assumed) · $2.00/d (~78d est) · est from ledger, anchored Nov 10"
    );
}

#[test]
fn a_credit_pool_with_no_spend_yet_shows_a_zero_rate() {
    assert_eq!(
        credit_line(&ledger(json!({
            "remaining_micros": 45_000_000u64,
            "burn_24h_micros": 0,
            "burn_7d_micros": 0,
            "daily_rate_micros": 0,
        }))),
        "  Gemini API  ~$45.00 left · $0.00/d · est from ledger, anchored Nov 10"
    );
}

#[test]
fn a_spike_in_a_credit_pools_spend_is_marked() {
    assert_eq!(
        credit_line(&ledger(json!({"burn_anomaly": true}))),
        "  Gemini API  ~$40.20 left · $1.20/d · est from ledger, anchored Nov 10 · spike"
    );
}

#[test]
fn a_credit_pool_with_spend_but_no_rate_yet_omits_the_rate_and_the_runway() {
    // Under twelve hours since the anchor, the gate gives no daily rate.
    let mut data = ledger(json!({"remaining_micros": 44_980_000u64}));
    data.as_object_mut().unwrap().remove("daily_rate_micros");
    assert_eq!(
        credit_line(&data),
        "  Gemini API  ~$44.98 left · est from ledger, anchored Nov 10"
    );
}

#[test]
fn the_card_rounds_the_credit_left_down_and_the_spend_up_to_the_cent() {
    assert_eq!(
        credit_line(&ledger(json!({
            "remaining_micros": 40_209_999u64,
            "daily_rate_micros": 1_200_001u64,
        }))),
        "  Gemini API  ~$40.20 left · $1.21/d · est from ledger, anchored Nov 10"
    );
}

#[test]
fn the_anchors_day_has_no_leading_zero() {
    assert_eq!(
        credit_line(&ledger(json!({"anchored_at": "2026-11-02T08:30:00Z"}))),
        "  Gemini API  ~$40.20 left · $1.20/d · est from ledger, anchored Nov 2"
    );
}

#[test]
fn a_pool_latched_on_a_402_shows_it_exhausted() {
    assert_eq!(
        credit_line(&ledger(json!({
            "remaining_micros": 0,
            "basis": "exhausted-402",
            "latched_402": true,
        }))),
        "  Gemini API  exhausted (http 402) · est from ledger, anchored Nov 10"
    );
}

#[test]
fn a_pool_before_the_operators_act_shows_it_unconfigured() {
    let data = json!({
        "remaining_micros": 0,
        "burn_24h_micros": 0,
        "burn_7d_micros": 0,
        "daily_rate_micros": 0,
        "basis": "unconfigured",
        "assumed_grants": 0,
        "burn_anomaly": false,
        "model_drift": [],
    });
    assert_eq!(credit_line(&data), "  Gemini API  unconfigured (no key)");
}

#[test]
fn a_gate_that_is_down_with_no_reading_in_the_record_is_missing() {
    let city = CardCity::new();
    credit(&city, None);
    let text = successful(city.card(&[]));
    assert_eq!(
        pool_line(&text, "Gemini API"),
        "  Gemini API  missing: unreachable now"
    );
}

#[test]
fn a_credit_pool_the_gate_has_never_answered_is_a_credit_row_in_the_json() {
    let city = CardCity::new();
    credit(&city, None);
    let data = card_json(&city);
    let row = json_burn_row(&data, "gemini-api");
    assert_eq!(row["kind"], "credit");
    assert_eq!(row["state"], "missing");
    assert_eq!(row["failure"]["kind"], "unreachable");
    assert!(row["credit"].is_null(), "{row}");
}

#[test]
fn the_tables_label_names_the_credit_row_and_pads_the_others_to_it() {
    let city = CardCity::new();
    let socket = credit(&city, Some("Gemini credit"));
    gate(&socket, &ledger(json!({})));
    let text = successful(city.card(&[]));
    assert_eq!(
        pool_line(&text, "Gemini credit"),
        "  Gemini credit  ~$40.20 left · $1.20/d · est from ledger, anchored Nov 10"
    );
    assert!(!text.contains("Gemini API"), "{text}");
    assert!(
        text.lines()
            .any(|line| line.starts_with("  Claude         ")),
        "{text}"
    );
}

/// The credit reading the record holds, an hour before the card's time.
fn recorded_credit(city: &CardCity) {
    let path = city.city.join("state/readings.jsonl");
    let mut readings = fs::read_to_string(&path).unwrap();
    readings.push_str(
        &json!({
            "at": "2026-11-12T11:00:00Z", "provider": "gemini-api", "meter": "gemini-api",
            "remaining_micros": 40_200_000u64, "burn_24h_micros": 1_200_000u64,
            "burn_7d_micros": 8_400_000u64, "daily_rate_micros": 1_200_000u64,
            "anchored_at": "2026-11-10T00:00:00Z", "basis": "ledger-est",
            "assumed_grants": 0, "burn_anomaly": false, "model_drift": [],
            "gauge_at": "2026-11-12T11:00:00Z",
        })
        .to_string(),
    );
    readings.push('\n');
    fs::write(&path, readings).unwrap();
}

/// The card's JSON.
fn card_json(city: &CardCity) -> Value {
    serde_json::from_str(&successful(city.card(&["--json"]))).unwrap()
}

/// The burn row of `meter` in the card's JSON.
fn json_burn_row(data: &Value, meter: &str) -> Value {
    data["burn"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["meter"] == meter)
        .unwrap_or_else(|| panic!("no burn row for {meter}: {data}"))
        .clone()
}

/// A city whose gate is down and whose record holds an hour-old credit
/// reading; each card read of a city's doubles answers once, so one is made
/// for each read.
fn city_with_a_recorded_credit() -> CardCity {
    let city = CardCity::new();
    credit(&city, None);
    recorded_credit(&city);
    city
}

#[test]
fn an_hour_old_credit_reading_is_old_on_the_card_when_the_gate_does_not_answer() {
    // The card reads each meter now: a record's reading, whatever its age
    // against `stale_hours`, is from before now, so it is old.
    let data = card_json(&city_with_a_recorded_credit());
    let row = json_burn_row(&data, "gemini-api");
    assert_eq!(row["kind"], "credit");
    assert_eq!(row["state"], "old");
    assert_eq!(row["as_of"], "2026-11-12T11:00:00Z");
    assert_eq!(row["failure"]["kind"], "unreachable");
    assert_eq!(row["credit"]["remaining_usd"], json!(40.2));
    let text = successful(city_with_a_recorded_credit().card(&[]));
    let line = pool_line(&text, "Gemini API");
    assert!(
        line.starts_with("  Gemini API  ~$40.20 left · $1.20/d"),
        "{line}"
    );
    assert!(line.contains("as of Thu 11:00Z"), "{line}");
    assert!(line.ends_with(" · unreachable now"), "{line}");
}

#[test]
fn an_old_no_key_reading_is_still_a_missing_key_and_not_a_balance_of_zero() {
    // The meter recorded the gate's `unconfigured` reply; the gate is down
    // when the card runs, so the reading is old and the pool still has no key.
    let city = CardCity::new();
    credit(&city, None);
    let path = city.city.join("state/readings.jsonl");
    let mut readings = fs::read_to_string(&path).unwrap();
    readings.push_str(
        &json!({
            "at": "2026-11-12T11:00:00Z", "provider": "gemini-api", "meter": "gemini-api",
            "remaining_micros": 0, "burn_24h_micros": 0, "burn_7d_micros": 0,
            "daily_rate_micros": 0, "basis": "unconfigured",
            "assumed_grants": 0, "burn_anomaly": false, "model_drift": [],
            "gauge_at": "2026-11-12T11:00:00Z",
        })
        .to_string(),
    );
    readings.push('\n');
    fs::write(&path, readings).unwrap();
    let text = successful(city.card(&[]));
    let line = pool_line(&text, "Gemini API");
    assert!(
        line.starts_with("  Gemini API  unconfigured (no key) · as of "),
        "{line}"
    );
    assert!(line.ends_with(" · unreachable now"), "{line}");
    assert!(!line.contains("left"), "{line}");
}

#[test]
fn a_credit_reading_after_a_failure_clears_it_and_one_before_does_not() {
    // `burn::rows` is the record's rule: a failure is the streak since the
    // provider's last good reading, and a credit reading is one.
    use weforge_method::capacity::{burn, readings::Reading, table};
    let table: table::Table = toml::from_str(
        r#"
dir = "unused"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
classes = {}
groups = {}
[providers.gemini-api]
reader = "credit-ledger"
socket = "/run/weforge-gemini/api.sock"
"#,
    )
    .unwrap();
    let at = weforge_method::clock::Utc::parse("2026-11-12T10:00:00Z").unwrap();
    let credit = |at: weforge_method::clock::Utc| Reading::Credit {
        at,
        provider: "gemini-api".into(),
        meter: "gemini-api".into(),
        remaining_micros: 40_200_000,
        burn_24h_micros: 0,
        burn_7d_micros: 0,
        daily_rate_micros: None,
        days_remaining_est: None,
        anchored_at: None,
        basis: "ledger-est".into(),
        assumed_grants: 0,
        burn_anomaly: false,
        model_drift: vec![],
        gauge_at: Some(at),
    };
    let failure = |at: weforge_method::clock::Utc| Reading::Failure {
        at,
        provider: "gemini-api".into(),
        failure: "unreachable".into(),
    };
    let now = at.plus(3600);
    let after = [failure(at), credit(at.plus(60))];
    let rows = burn::rows(&table, &after, now);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].failure, None);
    let before = [credit(at), failure(at.plus(60))];
    let rows = burn::rows(&table, &before, now);
    assert_eq!(rows[0].failure.as_ref().unwrap().kind, "unreachable");
}

#[test]
fn the_json_marks_each_row_window_or_credit_and_gives_the_credit_in_dollars() {
    let city = CardCity::new();
    let socket = credit(&city, None);
    gate(
        &socket,
        &ledger(json!({
            "assumed_grants": 2,
            "days_remaining_est": 78,
            "burn_anomaly": true,
            "model_drift": ["gemini-4-carbon"],
        })),
    );
    let data = card_json(&city);
    for row in data["burn"].as_array().unwrap() {
        let expected = if row["meter"] == "gemini-api" {
            "credit"
        } else {
            "window"
        };
        assert_eq!(row["kind"], expected, "{row}");
    }
    let row = json_burn_row(&data, "gemini-api");
    assert_eq!(row["label"], "Gemini API");
    assert_eq!(row["state"], "fresh");
    assert_eq!(
        row["credit"],
        json!({
            "remaining_usd": 40.2,
            "burn_24h_usd": 1.2,
            "burn_7d_usd": 8.4,
            "daily_rate_usd": 1.2,
            "days_remaining_est": 78,
            "anchored_at": "2026-11-10T00:00:00Z",
            "basis": "ledger-est",
            "assumed_grants": 2,
            "burn_anomaly": true,
            "model_drift": ["gemini-4-carbon"],
        })
    );
    // A window row has no credit object.
    assert!(json_burn_row(&data, "claude").get("credit").is_none());
}

#[test]
fn an_unconfigured_pool_is_its_own_state_in_the_json() {
    let city = CardCity::new();
    let socket = credit(&city, None);
    gate(
        &socket,
        &json!({
            "remaining_micros": 0, "burn_24h_micros": 0, "burn_7d_micros": 0,
            "daily_rate_micros": 0, "basis": "unconfigured", "assumed_grants": 0,
            "burn_anomaly": false, "model_drift": [],
        }),
    );
    let row = json_burn_row(&card_json(&city), "gemini-api");
    assert_eq!(row["state"], "unconfigured");
    assert_eq!(row["kind"], "credit");
    assert_eq!(row["credit"]["anchored_at"], Value::Null);
}

#[test]
fn an_existing_rows_json_is_what_it_was_but_for_its_kind() {
    let city = CardCity::new();
    let data = card_json(&city);
    let rows = data["burn"].as_array().unwrap();
    assert!(!rows.is_empty());
    for row in rows {
        let mut keys: Vec<_> = row
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(
            keys,
            [
                "as_of",
                "failure",
                "gone",
                "kind",
                "label",
                "meter",
                "percent",
                "projection",
                "resets_at",
                "spare",
                "state",
                "use",
                "within",
                "word"
            ],
            "{row}"
        );
        assert_eq!(row["kind"], "window");
    }
}

/// A city with the credit pool, in the table of groups or the table of
/// kinds, whose gate answers a quiet pool.
fn city_with_a_pool(kinds: bool) -> CardCity {
    let city = CardCity::new();
    if kinds {
        fs::write(city.city.join("capacity.toml"), kinds_table()).unwrap();
        city.city_rows(json!([]));
    }
    let socket = credit(&city, None);
    gate(&socket, &ledger(json!({})));
    city
}

#[test]
fn the_credit_pool_is_no_route_and_the_card_of_kinds_and_routes_do_not_name_it() {
    for kinds in [false, true] {
        let output = city_with_a_pool(kinds).card(&[]);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        let text = successful(output);
        assert!(!stderr.contains("gemini-api"), "{stderr}");
        // The pool has a burn row, and no other line names it.
        assert!(text.contains("  Gemini API  ~$40.20 left"), "{text}");
        for line in text
            .lines()
            .filter(|line| !line.starts_with("  Gemini API"))
        {
            assert!(
                !line.contains("gemini-api") && !line.contains("Gemini API"),
                "{line}\n{text}"
            );
        }
        let data = card_json(&city_with_a_pool(kinds));
        for key in ["routes", "kinds", "assignments"] {
            if let Some(value) = data.get(key) {
                assert!(!value.to_string().contains("gemini-api"), "{key}: {value}");
            }
        }
    }
}

/// The fixture's change with its build in progress.
fn live_build(city: &CardCity) {
    let mut rows: Value =
        serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
    rows[1]["status"] = "closed".into();
    rows[2]["status"] = "closed".into();
    rows[3]["status"] = "in_progress".into();
    city.city_rows(rows);
}

#[test]
fn the_card_prints_three_stages_and_no_deploy_row() {
    let city = CardCity::new();
    live_build(&city);
    let text = successful(city.card(&[]));
    assert!(!text.contains("deploy"), "{text}");
    // A fixture's answers serve one run.
    let again = CardCity::new();
    live_build(&again);
    let data = card_json(&again);
    let stages: Vec<_> = data["pipeline"]
        .as_array()
        .unwrap()
        .iter()
        .map(|stage| stage["stage"].as_str().unwrap())
        .collect();
    // The three phases, among the queues before them and the merge after.
    assert_eq!(
        stages,
        ["briefed", "brainstorm", "queued", "plan", "build", "merge"]
    );
}

/// The fixture's change with its phases at `statuses`, with or without its
/// `phase:deploy` bead, as the card prints it in text and in JSON.
fn printed(statuses: [&str; 3], deploy: bool) -> (String, String) {
    let [text, json] = [&[][..], &["--json"]].map(|args: &[&str]| {
        // A fixture's answers serve one run.
        let city = CardCity::new();
        let mut rows: Vec<Value> =
            serde_json::from_str(include_str!("fixtures/capacity/phases.json")).unwrap();
        for (row, status) in rows[1..].iter_mut().zip(statuses) {
            row["status"] = status.into();
        }
        assert_eq!(rows[4]["labels"], json!(["phase:deploy"]));
        if !deploy {
            rows.remove(4);
        }
        city.city_rows(Value::Array(rows));
        successful(city.card(args))
    });
    (text, json)
}

#[test]
fn a_phase_deploy_bead_changes_nothing_the_card_prints() {
    for statuses in [
        ["closed", "closed", "in_progress"],
        ["closed", "closed", "closed"],
    ] {
        assert_eq!(
            printed(statuses, true),
            printed(statuses, false),
            "{statuses:?}"
        );
    }
}

// The queue's blocks at the card's head.

/// A listed bead with `extra`'s keys over an open task's.
fn row(id: &str, title: &str, extra: Value) -> Value {
    let mut row = json!({
        "id": id, "title": title, "status": "open", "priority": 1, "issue_type": "task",
        "labels": [], "metadata": {}, "dependencies": [],
        "created_at": "2026-11-01T00:00:00Z", "updated_at": "2026-11-01T00:00:00Z",
    });
    for (key, value) in extra.as_object().unwrap() {
        row[key] = value.clone();
    }
    row
}

/// The change `s`'s epic and its three phases at `statuses`, `-` for none.
fn change(statuses: [&str; 3]) -> Vec<Value> {
    let mut rows = vec![row(
        "city-zz0",
        "A change",
        json!({"issue_type": "epic", "labels": ["s"]}),
    )];
    for (at, (name, status)) in ["brainstorm", "plan", "build"]
        .into_iter()
        .zip(statuses)
        .enumerate()
    {
        if status != "-" {
            rows.push(row(
                &format!("city-zz{}", at + 1),
                &format!("{name} of s"),
                json!({"parent": "city-zz0", "status": status,
                    "labels": [format!("phase:{name}"), "s"]}),
            ));
        }
    }
    rows
}

/// A numbered part of `s` in the workshop rig with its two tasks and the
/// convoy that tracks them.
fn rig_part() -> Vec<Value> {
    let edge = |from: &str, to: &str, kind: &str| {
        json!({"issue_id": from, "depends_on_id": to, "type": kind,
            "created_at": "2026-11-01T00:00:00Z"})
    };
    vec![
        row(
            "rig-zz1",
            "Part one",
            json!({"issue_type": "epic", "labels": ["s", "member:workshop"],
                "metadata": {"weforge.plan.part": "1", "weforge.wait.for": "none"}}),
        ),
        row(
            "rig-zz2",
            "Task one",
            json!({"parent": "rig-zz1", "labels": ["s"]}),
        ),
        row(
            "rig-zz3",
            "Convoy",
            json!({"issue_type": "convoy", "metadata": {"gc.plan.kind": "convoy"},
                "dependencies": [edge("rig-zz3", "rig-zz2", "tracks")]}),
        ),
    ]
}

impl CardCity {
    /// A card after which the doubles hold their answers as before it, so
    /// that a case can run it again.
    fn peek(&self, args: &[&str]) -> Output {
        let answers = fs::read(&self.answers).unwrap();
        let output = self.card(args);
        fs::write(&self.answers, answers).unwrap();
        output
    }

    fn scopes(&self, city: &[Value], rig: &[Value]) {
        self.city_rows(json!(city));
        self.answer(
            &[
                "bd", "--rig", "workshop", "list", "--all", "--json", "-n", "0",
            ],
            json!({"stdout": json!(rig).to_string()}),
        );
    }

    fn sessions(&self, sessions: Value) {
        self.answer(
            &["session", "list", "--json"],
            json!({"stdout": json!({"sessions": sessions}).to_string()}),
        );
    }

    /// The sweep's record of when it first found each piece and finding.
    fn found(&self, ready: Value, faults: Value) {
        let dir = self.city.join(".gc/runtime/packs/weforge-method");
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("wake-sweep.json"),
            json!({"last_seq": null, "ready": ready, "faults": faults}).to_string(),
        )
        .unwrap();
    }

    fn queue(&self) -> Value {
        let text = successful(self.peek(&["--json"]));
        serde_json::from_str::<Value>(&text).unwrap()["queue"].clone()
    }

    /// The first piece's kind and its command's lines.
    fn next(&self) -> (String, Vec<String>) {
        let next = self.queue()["next"].clone();
        let by = next["by"]
            .as_array()
            .unwrap_or_else(|| panic!("no next piece: {}", self.queue()))
            .iter()
            .map(|line| line.as_str().unwrap().to_owned())
            .collect();
        (next["kind"].as_str().unwrap().to_owned(), by)
    }

    /// `command` as the card words it: with the city, and `scope` before `list`.
    fn list(&self, scope: &str, filters: &str) -> String {
        format!("gc --city {} bd{scope} list{filters}", self.city.display())
    }
}

#[test]
fn the_first_piece_comes_with_the_command_that_finds_it() {
    let city = CardCity::new();
    let check = |rows: &[Value], rig: &[Value], kind: &str, first: String| {
        city.scopes(rows, rig);
        let (found, by) = city.next();
        assert_eq!(
            (found.as_str(), by[0].as_str()),
            (kind, first.as_str()),
            "{by:?}"
        );
    };
    let rig = " --rig workshop";

    check(
        &change(["closed", "open", "open"]),
        &[],
        "plan",
        city.list("", " --label s --label phase:plan"),
    );
    // A plan's phase whose merge was read is settled.
    let mut merged = change(["closed", "in_progress", "open"]);
    merged[2]["metadata"] = json!({"weforge.wait.proposal": "p",
        "weforge.wait.merged": "a".repeat(40)});
    check(
        &merged,
        &[],
        "settle",
        city.list("", " --label s --label phase:plan"),
    );
    check(
        &change(["closed", "closed", "open"]),
        &[],
        "phase",
        city.list("", " --label s --label phase:build"),
    );
    let building = change(["closed", "closed", "open"]);
    check(
        &building,
        &rig_part(),
        "build",
        "gc weforge-method derive <the plan> --part 1 --dry-run".into(),
    );
    let mut hand = rig_part();
    hand.truncate(2);
    check(
        &building,
        &hand,
        "hand-part",
        city.list(rig, " --label s --label member:workshop"),
    );
    // A part that carries neither label is found by its title.
    let bare = [row(
        "city-zz7",
        "The city's part",
        json!({"parent": "city-zz0", "issue_type": "epic",
            "metadata": {"weforge.plan.part": "2", "weforge.wait.for": "none"}}),
    )];
    let mut bare_change = building.clone();
    bare_change.extend(bare);
    bare_change.push(row("city-zz8", "A task", json!({"parent": "city-zz7"})));
    check(
        &bare_change,
        &[],
        "hand-part",
        city.list("", " --title 'The city'\\''s part'"),
    );
    let mut settled = rig_part();
    settled[0]["metadata"]["weforge.close.merged_commit"] = "0123abc".into();
    check(
        &building,
        &settled,
        "settle",
        city.list(rig, " --label s --label member:workshop"),
    );
    let mut deploy = settled.clone();
    deploy[1]["labels"] = json!(["s", "deploy"]);
    check(
        &building,
        &deploy,
        "deploy",
        city.list(rig, " --label s --label deploy"),
    );
    // A deploy task with neither the change's slug nor its label to filter by.
    let mut task = change(["closed", "closed", "closed"]);
    task.push(row(
        "city-zz7",
        "Deliver it",
        json!({"parent": "city-zz0", "labels": ["deploy"]}),
    ));
    check(&task, &[], "deploy", city.list("", " --label deploy"));
    // One filed on its own is found by its title, since its label also lists
    // the deploys that wait.
    let filed = [
        row(
            "city-zz5",
            "Deliver the pins",
            json!({"labels": ["deploy"]}),
        ),
        row(
            "city-zz6",
            "Deliver the rest",
            json!({"labels": ["deploy"], "due_at": "2099-01-01T00:00:00Z"}),
        ),
    ];
    check(
        &filed,
        &[],
        "deploy",
        city.list("", " --title 'Deliver the pins'"),
    );
    check(
        &[],
        &[row(
            "rig-zz9",
            "Broken",
            json!({"metadata": {"weforge.stage": "expedite"}}),
        )],
        "expedite",
        city.list(rig, " --metadata-field weforge.stage=expedite"),
    );
    check(
        &[],
        &[row(
            "rig-zz9",
            "A fault",
            json!({"metadata": {"weforge.stage": "accepted"}}),
        )],
        "fixes",
        city.list(
            rig,
            " --metadata-field weforge.stage=accepted --status open --no-assignee --sort created",
        ),
    );
    city.sessions(json!([{"alias": "weforge-method.s", "state": "suspended", "closed": false}]));
    let mut waiting = change(["closed", "closed", "in_progress"]);
    waiting.push(row(
        "city-zz7",
        "Held",
        json!({"parent": "city-zz0", "status": "in_progress",
            "assignee": "weforge-method.s", "started_at": "2026-11-02T00:00:00Z",
            "due_at": "2026-11-10T00:00:00Z"}),
    ));
    check(
        &waiting,
        &[],
        "wake",
        format!(
            "gc --city {} session wake weforge-method.s",
            city.city.display()
        ),
    );
}

#[test]
fn a_table_of_kinds_assigns_a_part_s_route_before_it_is_derived() {
    let city = CardCity::new();
    fs::write(city.city.join("capacity.toml"), kinds_table()).unwrap();
    city.scopes(&change(["closed", "closed", "open"]), &rig_part());

    let (kind, by) = city.next();

    assert_eq!(kind, "build");
    assert_eq!(
        &by[..3],
        [
            city.list(" --rig workshop", " --label s --label member:workshop"),
            "gc weforge-method route assign <part>".to_owned(),
            "gc weforge-method derive <the plan> --part 1 --dry-run".to_owned(),
        ]
    );
}

#[test]
fn nothing_ready_is_said() {
    let city = CardCity::new();
    city.scopes(&change(["open", "open", "open"]), &[]);

    let text = successful(city.peek(&[]));

    assert!(text.starts_with("Next      nothing is ready\n"), "{text}");
    assert!(
        !text.contains("Overdue") && !text.contains("Stranded"),
        "{text}"
    );
    assert_eq!(city.queue()["next"], Value::Null);
}

#[test]
fn a_piece_the_sweep_found_a_day_ago_is_overdue() {
    let city = CardCity::new();
    let expedites: Vec<_> = (1..=7)
        .map(|n| {
            row(
                &format!("rig-zz{n}"),
                "Urgent",
                json!({"labels": [format!("e{n}")], "metadata": {"weforge.stage": "expedite"}}),
            )
        })
        .collect();
    city.scopes(&[], &expedites);
    let text = successful(city.peek(&[]));
    assert!(!text.contains("Overdue"), "no record, no time: {text}");
    assert_eq!(city.queue()["overdue"], json!([]));

    let ready: Map<String, Value> = (1..=7)
        .map(|n| {
            // The first found long ago, the last an hour before the card.
            let at = if n == 7 {
                "2026-11-12T11:00:00Z".to_owned()
            } else {
                format!("2026-11-0{n}T12:00:00Z")
            };
            (format!("expedite:rig-zz{n}"), json!(at))
        })
        .collect();
    city.found(Value::Object(ready), json!({}));

    let text = successful(city.peek(&[]));
    let block: Vec<_> = text
        .lines()
        .skip_while(|line| !line.starts_with("Overdue"))
        .take_while(|line| line.starts_with("Overdue") || line.starts_with(' '))
        .collect();
    assert_eq!(block.len(), 5, "{text}");
    for (line, slug) in block.iter().zip(["e1", "e2", "e3", "e4", "e5"]) {
        assert!(line.contains(slug), "{block:?}");
    }
    assert!(block[0].contains("Sun 1 Nov"), "{block:?}");
    let queue = city.queue();
    assert_eq!(queue["overdue"].as_array().unwrap().len(), 6);
    assert_eq!(queue["overdue"][0]["since"], "2026-11-01T12:00:00Z");
    assert_eq!(queue["overdue"][0]["holds"], 0);
}

#[test]
fn a_finding_comes_with_its_remedy_and_parts_of_a_class_share_an_entry() {
    let city = CardCity::new();
    let mut rows = change(["closed", "closed", "open"]);
    for n in [1, 2] {
        rows.push(row(
            &format!("city-zz{}", n + 6),
            "A part",
            json!({"parent": "city-zz0", "issue_type": "epic", "labels": ["member:workshop"],
                "metadata": {"weforge.plan.part": n.to_string()}}),
        ));
    }
    city.scopes(&rows, &[]);
    city.found(json!({}), json!({"order:city-zz0": "2026-11-09T00:00:00Z"}));

    let text = successful(city.peek(&[]));

    let stranded: Vec<_> = text
        .lines()
        .filter(|line| line.starts_with("Stranded"))
        .collect();
    assert_eq!(stranded.len(), 1, "{text}");
    assert!(
        stranded[0].contains("s (part 1, workshop; part 2, workshop)")
            && stranded[0].contains("Mon 9 Nov"),
        "{text}"
    );
    let fix = weforge_method::capacity::queue::Class::Order.remedy();
    assert!(text.contains(&format!("fix    {fix}")), "{text}");
    let entry = &city.queue()["stranded"][0];
    assert_eq!(entry["class"], "order");
    assert_eq!(entry["slug"], "s");
    assert_eq!(entry["parts"].as_array().unwrap().len(), 2);
    assert_eq!(entry["since"], "2026-11-09T00:00:00Z");
    assert_eq!(entry["fix"], fix);
}

#[test]
fn every_part_of_an_entry_is_named_and_like_names_are_counted() {
    let city = CardCity::new();
    let mut rows = change(["closed", "closed", "open"]);
    // Two parts with neither a number nor a repository, each known for a part
    // by its task, and two parts that read alike.
    for (n, labels) in [
        json!([]),
        json!([]),
        json!(["member:workshop"]),
        json!(["member:workshop"]),
    ]
    .into_iter()
    .enumerate()
    {
        let id = format!("city-zz{}", n + 6);
        if labels == json!([]) {
            rows.push(row(&format!("{id}.1"), "A task", json!({"parent": id})));
        }
        rows.push(row(
            &id,
            "A part",
            json!({"parent": "city-zz0", "issue_type": "epic", "labels": labels}),
        ));
    }
    city.scopes(&rows, &[]);

    let text = successful(city.peek(&[]));

    let entry = text
        .lines()
        .find(|line| line.starts_with("Stranded"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(
        entry.contains("s (unlabeled \u{d7}2; workshop \u{d7}2)"),
        "{text}"
    );
    let parts = &city.queue()["stranded"][0]["parts"];
    assert_eq!(
        parts.as_array().unwrap().len(),
        4,
        "the JSON keeps each part"
    );
}

#[test]
fn an_epic_with_two_plain_labels_is_named_by_its_title_on_the_card_alone() {
    let city = CardCity::new();
    let mut rows = change(["closed", "closed", "open"]);
    rows[0]["labels"] = json!(["s", "t"]);
    rows[0]["title"] = "The unnamed change".into();
    city.scopes(&rows, &[]);

    let text = successful(city.peek(&[]));
    let queue = city.queue();

    assert!(text.contains("The unnamed change"), "{text}");
    assert_eq!(queue["stranded"][0]["slug"], Value::Null);
    assert_eq!(queue["changes"][0]["slug"], Value::Null);
    assert!(!queue.to_string().contains("The unnamed change"), "{queue}");
}

#[test]
fn the_queue_prints_no_store_id() {
    let city = CardCity::new();
    let mut rows = change(["closed", "closed", "open"]);
    rows.push(row(
        "city-zz7",
        "A part",
        json!({"parent": "city-zz0", "issue_type": "epic", "labels": ["member:workshop"],
            "metadata": {"weforge.wait.for": "city-zz9:merged"}}),
    ));
    let mut rig = rig_part();
    rig[0]["metadata"]["weforge.plan.part"] = "2".into();
    city.scopes(&rows, &rig);

    let text = successful(city.peek(&[]));
    let queue = city.queue().to_string();

    assert!(queue.contains("wait-broken"), "{queue}");
    assert!(
        !text.contains("-zz") && !queue.contains("-zz"),
        "{text}\n{queue}"
    );
}

#[test]
fn a_session_list_that_fails_is_named_and_the_blocks_still_print() {
    let city = CardCity::new();
    city.scopes(&change(["closed", "open", "open"]), &[]);
    city.answer(
        &["session", "list", "--json"],
        json!({"code": 1, "stderr": "no"}),
    );

    let output = city.peek(&[]);

    assert_eq!(output.status.code(), Some(1));
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.starts_with("Next      start    s · plan\n"), "{text}");
    assert!(text.contains("unreadable: sessions"), "{text}");
}
