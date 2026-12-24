//! `policy room`: which provider has the most left to take a kind of work.
mod support;

use serde_json::json;
use std::fs;
use std::process::Command;
use support::{Harness, stand_in};

const TABLE: &str = r#"dir = "state"
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2
[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"
[providers.gemini]
reader = "agy-usage"
[providers.antigravity]
reader = "none"
[meters."gemini:Five-hour"]
within = "gemini"
[classes.heavyweight]
claude = { id = "claude-opus-5-6", name = "Opus", effort = "high" }
codex = { id = "gpt-6.2-sol", name = "Sol", effort = "high" }
antigravity = { id = "gemini-4-neon-high", name = "Neon", effort = "high" }
[policy]
speed = "standard"
second = "none"
[kinds.review]
tier = "heavyweight"
why = "A review carries the merge."
"#;

const FRIDAY: &str = "2026-12-25T14:00:00Z";
const SATURDAY: &str = "2026-12-26T21:57:26Z";
const TUESDAY: &str = "2026-12-29T04:42:02Z";

/// The points used that the meter read on 23 December at 05:43Z.
const THE_23RD: (&str, [u32; 4]) = ("2026-12-23T05:43:31Z", [9, 69, 40, 11]);
/// And on the 24th at 04:56Z, with Codex used up.
const THE_24TH: (&str, [u32; 4]) = ("2026-12-24T04:56:50Z", [62, 100, 62, 8]);

/// Ask who has room for a review, with these meters read, and give the exit
/// status, standard output and standard error.
fn ask(
    (at, used): (&str, [u32; 4]),
    read: &[&str],
    codex_says: &str,
    authors: &[&str],
) -> (i32, String, String) {
    let h = Harness::new();
    let city = h.root.path();
    fs::write(city.join("capacity.toml"), TABLE).unwrap();
    fs::create_dir(city.join("state")).unwrap();
    let lines: String = [
        ("claude", "claude", FRIDAY, 604_800),
        ("codex", "codex", SATURDAY, 604_800),
        ("gemini", "gemini", TUESDAY, 604_800),
        ("gemini", "gemini:Five-hour", "2026-12-24T08:43:53Z", 18_000),
    ]
    .iter()
    .zip(used)
    .filter(|((provider, ..), _)| read.contains(provider))
    .map(|((provider, meter, reset, window), percent)| {
        json!({"at": at, "provider": provider, "meter": meter, "percent": percent,
            "resets_at": reset, "window_seconds": window, "gauge_at": at})
        .to_string()
            + "\n"
    })
    .collect();
    fs::write(city.join("state/readings.jsonl"), lines).unwrap();
    stand_in(
        &h.bin.join("codex"),
        &format!(
            "[ '{codex_says}' != 'no answer' ] || exit 0\nwhile read -r line; do case \"$line\" in *rateLimits/read*) echo '{codex_says}' ;; esac; done\n"
        ),
    );
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
        .arg("--city")
        .arg(city)
        .args(["room", "review"])
        .args(authors.iter().flat_map(|author| ["--author", author]))
        .env_clear()
        .env("PATH", &h.bin)
        .env("WEFORGE_NOW", at)
        .output()
        .unwrap();
    let text = |bytes: &[u8]| String::from_utf8_lossy(bytes).into_owned();
    (
        output.status.code().unwrap(),
        text(&output.stdout),
        text(&output.stderr),
    )
}

const ALL: &[&str] = &["claude", "codex", "gemini"];
const ALLOWED: &str = r#"{"id":2,"result":{"ordinaryUsageAllowed":true}}"#;
const REFUSED: &str = r#"{"id":2,"result":{"ordinaryUsageAllowed":false,"rateLimits":{"primary":{"usedPercent":100,"resetsAt":1798322246}}}}"#;

#[test]
fn a_review_of_claude_s_work_goes_where_the_most_is_left() {
    for (day, left) in [(THE_23RD, 60), (THE_24TH, 38)] {
        let (code, out, err) = ask(day, ALL, ALLOWED, &["claude"]);
        assert_eq!(
            (code, out, err),
            (
                0,
                format!("antigravity gemini-4-neon-high: {left}% left until Tue 04:42Z\n"),
                String::new()
            )
        );
    }
}

#[test]
fn with_nobody_left_the_next_reset_is_named() {
    let next = "no provider has room for review; the next reset is Sat 21:57Z";
    let (code, out, err) = ask(THE_24TH, ALL, ALLOWED, &["claude", "gemini"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains(next), "{err}");
    // The record's hour-old points do not outweigh Codex's own word.
    let (code, out, err) = ask(THE_23RD, ALL, REFUSED, &["claude", "gemini"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(err.contains(next), "{err}");
    // With another left, that one is named, though the record gives it less.
    let codex_most = (THE_23RD.0, [9, 10, 40, 11]);
    for (codex_says, named) in [
        (REFUSED, "antigravity gemini-4-neon-high: 60% left"),
        ("no answer", "codex gpt-6.2-sol: 90% left"),
    ] {
        let (code, out, err) = ask(codex_most, ALL, codex_says, &["claude"]);
        assert_eq!(code, 0, "{err}");
        assert!(out.starts_with(named), "{out}");
    }
}

#[test]
fn a_provider_with_no_reading_is_named_and_the_rest_answer() {
    let (code, out, err) = ask(THE_23RD, &["claude", "codex"], ALLOWED, &["claude"]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(out, "codex gpt-6.2-sol: 31% left until Sat 21:57Z\n");
    assert!(
        err.contains("antigravity's reading is missing or too old"),
        "{err}"
    );
}

#[test]
fn an_author_of_no_family_of_the_city_is_refused() {
    let (code, out, err) = ask(THE_23RD, ALL, ALLOWED, &["claud"]);
    assert_eq!((code, out.as_str()), (1, ""));
    assert!(
        err.contains("claud is not a family of this city; they are claude, codex, gemini"),
        "{err}"
    );
}
