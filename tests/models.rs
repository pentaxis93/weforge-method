//! `weforge-models`: what the Mayor reads of the accounts. Each harness is a
//! stand-in that gives an answer of the shape the real one gives, with figures
//! made up for the test.

mod support;

use serde_json::{Value, json};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::{Command, Output};
use support::{Harness, stand_in, stand_in_script};

/// A Sunday.
const NOW: &str = "2026-11-15T23:41:00Z";
const CLAUDE_WEEK: &str = "2026-11-19T14:00:00+00:00";
const AGY_WEEK: &str = "2026-11-20T09:00:00Z";
const AGY_FIVE: &str = "2026-11-16T03:00:00Z";

struct Host {
    h: Harness,
    city: PathBuf,
}

impl Host {
    fn new() -> Self {
        let h = Harness::new();
        let home = h.root.path().join("home");
        fs::create_dir_all(home.join(".claude")).unwrap();
        fs::write(
            home.join(".claude/.credentials.json"),
            r#"{"claudeAiOauth":{"accessToken":"sk-ant-oat01-made-up"}}"#,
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
        let host = Host { h, city };
        host.claude(38, false);
        host.codex(100, true);
        host.gemini(29, 0);
        host.gc("case \"$*\" in *'rig list'*) echo '{\"rigs\":[]}' ;; *) echo '[]' ;; esac");
        host
    }

    fn program(&self, name: &str, script: &str) {
        stand_in(&self.h.bin.join(name), script);
    }

    fn gc(&self, script: &str) {
        self.program("gc", script);
    }

    fn answer(&self, name: &str, status: u16, body: &Value) {
        // The real one is `curl`, which must read no settings file of its own.
        self.program(
            name,
            &format!("[ \"$1\" = --disable ] || exit 2\ncat <<'END'\n{body}\n{status}\nEND\n"),
        );
    }

    /// Claude's week is `used`, its five hours a fifth and one model's week all;
    /// `paid` is its switch for extra usage.
    fn claude(&self, used: u32, paid: bool) {
        let window = |kind: &str, group: &str, percent, resets_at: &str| {
            json!({"kind": kind, "group": group, "percent": percent,
                "resets_at": resets_at, "scope": null})
        };
        let mut scoped = window("weekly_scoped", "weekly", 100, CLAUDE_WEEK);
        // With a control character, which the page must not pass on.
        scoped["scope"] = json!({"model": {"display_name": "Fab\u{1b}le"}});
        self.answer(
            "curl",
            200,
            &json!({
                "limits": [
                    window("weekly_all", "weekly", used, CLAUDE_WEEK),
                    window("session", "session", 20, "2026-11-16T01:00:00+00:00"),
                    scoped,
                ],
                "extra_usage": {"is_enabled": paid,
                    "credits_can_pay": if paid { "yes" } else { "no" }},
            }),
        );
    }

    fn codex(&self, used: u32, allowed: impl Into<Value>) {
        let resets = weforge_method::clock::Utc::parse("2026-11-17T00:00:00Z")
            .unwrap()
            .0;
        let answer = json!({"id": 2, "result": {
            "ordinaryUsageAllowed": allowed.into(),
            "rateLimits": {
                "primary": {"usedPercent": used, "windowDurationMins": 10080,
                    "resetsAt": resets},
                "secondary": null,
                "credits": {"hasCredits": true, "unlimited": false, "balance": "1"},
            },
        }});
        self.program("codex", &format!("cat <<'END'\n{answer}\nEND\n"));
    }

    /// agy's Gemini week is `used`, and its account holds `credits`.
    fn gemini(&self, used: u32, credits: u64) {
        let bucket = |id: &str, used: u32, resets: &str| {
            json!({"id": id, "remaining_fraction": 1.0 - f64::from(used) / 100.0,
                "reset_time": resets})
        };
        let usage = json!({"status": "SUCCESS", "command": {"data": {"groups": [
            {"buckets": [bucket("gemini-weekly", used, AGY_WEEK),
                bucket("gemini-5h", 5, AGY_FIVE)]},
            {"buckets": [bucket("3p-weekly", 100, AGY_WEEK)]},
        ]}}});
        let credits = json!({"status": "SUCCESS",
            "command": {"data": {"remaining_credits": credits}}});
        self.program(
            "agy",
            &format!(
                "case \"$*\" in *'/credits') cat <<'END'\n{credits}\nEND\n;; *) cat <<'END'\n{usage}\nEND\n;; esac\n"
            ),
        );
    }

    fn command(&self, now: &str, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-models"));
        command
            .args(args)
            .env_clear()
            .envs(self.h.env())
            .env("HOME", self.h.root.path().join("home"))
            .env("WEFORGE_NOW", now);
        command
    }

    fn look(&self, now: &str) -> Output {
        self.command(now, &[])
            .env("GC_CITY", &self.city)
            .output()
            .unwrap()
    }

    fn json(&self, now: &str) -> Value {
        let output = self
            .command(now, &["--json"])
            .env("GC_CITY", &self.city)
            .output()
            .unwrap();
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn readings(&self) -> PathBuf {
        self.city.join(".gc/weforge-models/readings.jsonl")
    }
}

/// The page's lines with each run of spaces as one.
fn lines(output: &Output) -> Vec<String> {
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|line| line.split_whitespace().collect::<Vec<_>>().join(" "))
        .collect()
}

#[track_caller]
fn has(lines: &[String], expected: &[&str]) {
    assert!(
        lines.windows(expected.len()).any(|at| at == expected),
        "{expected:#?} is not in {lines:#?}"
    );
}

fn account<'a>(json: &'a Value, name: &str) -> &'a Value {
    json["accounts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|account| account["account"] == name)
        .unwrap()
}

#[test]
fn every_window_is_a_line_and_room_is_what_stops_a_run() {
    let host = Host::new();
    let output = host.look(NOW);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let page = lines(&output);
    has(
        &page,
        &[
            "23:41Z left until last 3 h a run there",
            "Claude week 62% Thu 14:00Z, in 3 d free",
            "5 hours 80% 01:00Z, in 1 h",
            "week, Fable 0% Thu 14:00Z, in 3 d",
            "Codex week 0% Tue 00:00Z, in 1 d WOULD BE PAID",
            "Gemini week 71% Fri 09:00Z, in 4 d free",
            "5 hours 95% 03:00Z, in 3 h",
        ],
    );
    let json = host.json(NOW);
    let claude = account(&json, "claude");
    // One model's window does not stop the account's other runs.
    assert_eq!(claude["room"], 57);
    assert_eq!(claude["read_at"], NOW);
    assert_eq!(claude["run"], "free");
    assert_eq!(claude["windows"][1]["until"], "2026-11-16T01:00:00Z");
    assert_eq!(account(&json, "codex")["room"], 0);
    assert_eq!(account(&json, "antigravity")["room"], 71);
}

#[test]
fn a_used_up_account_says_whether_a_run_would_be_paid() {
    let host = Host::new();
    let run = |name: &str| account(&host.json(NOW), name)["run"].clone();
    host.claude(100, false);
    host.gemini(100, 0);
    assert_eq!(run("claude"), "stops");
    assert_eq!(run("antigravity"), "stops");
    host.claude(100, true);
    host.gemini(100, 5);
    assert_eq!(run("claude"), "paid");
    assert_eq!(run("antigravity"), "unknown");
    has(
        &lines(&host.look(NOW)),
        &["Gemini week 0% Fri 09:00Z, in 4 d used up, credit not known"],
    );
    // An account that does not say whether credits can pay is not said to stop.
    host.answer(
        "curl",
        200,
        &json!({"limits": [{"group": "weekly", "percent": 100,
            "resets_at": CLAUDE_WEEK, "scope": null}],
            "extra_usage": {"is_enabled": false}}),
    );
    assert_eq!(run("claude"), "unknown");
    // Codex says itself that ordinary use has ended, whatever its window says.
    host.codex(40, false);
    assert_eq!(run("codex"), "paid");
    assert_eq!(account(&host.json(NOW), "codex")["room"], 0);
    // Where it cannot say, its windows' room is not taken for leave to run.
    host.codex(40, Value::Null);
    assert_eq!(account(&host.json(NOW), "codex")["room"], Value::Null);
    assert_eq!(run("codex"), Value::Null);
}

#[test]
fn a_failed_read_shows_the_old_figures_with_their_age_and_no_room() {
    let host = Host::new();
    host.look(NOW);
    host.answer("curl", 500, &json!({"error": "never shown"}));
    fs::remove_file(
        host.h
            .root
            .path()
            .join("home/.gemini/antigravity-cli/antigravity-oauth-token"),
    )
    .unwrap();
    let later = "2026-11-16T02:12:00Z";
    let output = host.look(later);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("never shown"));
    let page = lines(&output);
    has(
        &page,
        &[
            "Claude NO READING NOW: answered http 500",
            "week 62% Thu 14:00Z, in 3 d read 2 h 31 min ago",
            "5 hours renewed 01:00Z, not read since",
        ],
    );
    has(
        &page,
        &[
            "Gemini NO READING NOW: is not signed in",
            "week 71% Fri 09:00Z, in 4 d read 2 h 31 min ago",
        ],
    );
    let json = host.json(later);
    let claude = account(&json, "claude");
    assert_eq!(claude.get("room"), None);
    assert_eq!(claude["read_at"], NOW);
    assert_eq!(claude["failure"], "answered http 500");
    assert_eq!(claude["windows"][1].get("left"), None);
}

#[test]
fn the_last_three_hours_are_a_difference_of_two_readings_kept_eight_weeks() {
    let host = Host::new();
    host.look(NOW);
    // The record's directory is the owner's alone.
    let kept_in = fs::metadata(host.readings().parent().unwrap()).unwrap();
    assert_eq!(kept_in.permissions().mode() & 0o777, 0o700);
    let old = json!({"at": "2026-09-01T00:00:00Z", "accounts": []});
    fs::write(host.readings(), format!("{old}\n")).unwrap();
    host.look(NOW);
    let kept = fs::read_to_string(host.readings()).unwrap();
    assert!(!kept.contains("2026-09-01"), "{kept}");
    host.claude(42, false);
    let json = host.json("2026-11-16T02:50:00Z");
    let windows = &account(&json, "claude")["windows"];
    assert_eq!(windows[0]["change"], -4);
    // The five hours renewed between the two: they are no difference.
    assert_eq!(windows[1].get("change"), None);
    // The newest line of the record is the look itself.
    let kept = fs::read_to_string(host.readings()).unwrap();
    let newest: Value = serde_json::from_str(kept.lines().last().unwrap()).unwrap();
    assert_eq!(newest["accounts"], json["accounts"]);
}

#[test]
fn the_accounts_print_without_a_city_and_with_one_that_cannot_be_read() {
    let host = Host::new();
    host.gc("exit 1");
    let output = host.look(NOW);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let page = lines(&output);
    has(&page, &["Claude week 62% Thu 14:00Z, in 3 d free"]);
    has(&page, &["unreadable: rigs", "unreadable: the city"]);
    fs::remove_file(stand_in_script(&host.h.bin.join("gc"))).unwrap();
    let output = host.command(NOW, &[]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let page = lines(&output);
    has(&page, &["Claude week 62% Thu 14:00Z, in 3 d free"]);
    assert!(!page.iter().any(|line| line.starts_with("Next")));
}

#[test]
fn print_review_returns_only_an_answer_whose_record_proves_the_other_maker() {
    let host = Host::new();
    fs::write(
        host.city.join("models.toml"),
        r#"
effort = "high"
[start]
tier = "heavyweight"
on = "claude"
[models.claude]
heavyweight = "claude-opus-test"
[models.antigravity]
heavyweight = "gemini-neon-high"
[kinds.implement]
tier = "heavyweight"
on = "antigravity"
why = "w"
[kinds.review]
tier = "heavyweight"
on = "claude"
why = "w"
[kinds.research]
tier = "heavyweight"
why = "A fresh inquiry."
"#,
    )
    .unwrap();
    let moves = host.city.join(".gc/weforge-models/for-now.toml");
    fs::create_dir_all(moves.parent().unwrap()).unwrap();
    fs::write(
        &moves,
        r#"
[[move]]
kind = "review"
on = "claude"
since = "2026-11-15T00:00:00Z"
until = "2026-11-16T00:00:00Z"
reason = "Use Claude before its reset."
"#,
    )
    .unwrap();
    let agy = host.h.bin.join("agy");
    let usage = fs::read_to_string(stand_in_script(&agy)).unwrap();
    host.program(
        "agy",
        &format!(
            r#"
case "$*" in
    *'--print=Read this'*)
        echo '{{"status":"SUCCESS","conversation_id":"review-id","response":"the answer"}}'
        exit 0 ;;
esac
{usage}
"#
        ),
    );
    let record = host.h.root.path().join(
        "home/.gemini/antigravity-cli/brain/review-id/.system_generated/logs/transcript_full.jsonl",
    );
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    for (model, expected) in [
        (None, false),
        (Some("gemini-other"), false),
        (Some("gemini-neon-high"), true),
    ] {
        if let Some(model) = model {
            fs::write(&record, json!({"model": model}).to_string()).unwrap();
        }
        let output = host
            .command(
                NOW,
                &["run", "review", "--not-by", "claude", "--", "Read this"],
            )
            .env("GC_CITY", &host.city)
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), expected, "{stderr}");
        assert_eq!(stdout.contains("the answer"), expected, "{stdout}");
        if expected {
            assert!(!stderr.contains("Use Claude before its reset."), "{stderr}");
            assert!(
                stderr.contains("gemini-neon-high (session review-id)"),
                "{stderr}"
            );
        }
    }
    host.program("claude", "exit 99");
    let output = host
        .command(NOW, &["run", "research", "--", "Read this"])
        .env("GC_CITY", &host.city)
        .env("GC_PROVIDER", "claude")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(
        stderr.contains("antigravity answered on gemini-neon-high"),
        "{stderr}"
    );
}
