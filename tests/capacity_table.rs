//! The city-capacity table and persistent readings foundation.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use weforge_method::capacity;
use weforge_method::capacity::readings::{self, Reading};
use weforge_method::capacity::table::{self, Class};
use weforge_method::clock::Utc;

const TABLE: &str = r#"dir = "state"
target = 95
ahead = 97          # a projection above it is ahead
behind = 90         # a projection below it is behind
stale_hours = 2
mayor_provider = "claude"
meters = { "claude:Fable" = { within = "claude", use = "design" } }
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"
[providers.codex]
reader = "codex-session-files"

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable" }
codex = { id = "gpt-6-astra", name = "Astra" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus" }
codex = { id = "gpt-6.1-sol", name = "Sol" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet" }
codex = { id = "gpt-6.1-terra", name = "Terra" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku" }
codex = { id = "gpt-6-luna", name = "Luna" }

[groups.implement]
roles = ["gc.run-operator", "gc.implementation-worker", "gc.publisher",
         "superpowers.implementer", "superpowers.finisher",
         "superpowers.review-fixer"]
min = "middleweight"
max = "heavyweight"
formula = "superpowers-build-from-convoy"
default = "gpt-6.1-sol"
standing = ["gpt-6.1-sol", "claude-sonnet-5-5"]
effort = { claude = "high", codex = "high" }

[groups.review]
roles = ["gc.implementation-reviewer", "gc.design-implementation-reviewer",
         "gc.design-test-risk-reviewer", "gc.quality-judge",
         "gc.review-synthesizer", "superpowers.code-reviewer",
         "superpowers.code-quality-reviewer", "superpowers.plan-reviewer",
         "superpowers.spec-reviewer"]
min = "heavyweight"
max = "heavyweight"
formula = "superpowers-build-from-convoy"
default = "gpt-6.1-sol"
standing = ["gpt-6.1-sol", "claude-opus-5-5"]
effort = { claude = "high", codex = "medium" }

[groups.janitor]
roles = ["dog"]
min = "lightweight"
max = "middleweight"
formula = "the dog's orders"
default = "claude-sonnet-5-5"
standing = ["claude-sonnet-5-5"]
effort = { claude = "high", codex = "high" }
"#;

#[test]
fn the_weforge_table_loads_with_its_groups_and_classes() {
    let city = tempfile::tempdir().unwrap();
    fs::write(city.path().join("capacity.toml"), TABLE).unwrap();

    let table = table::load(city.path()).unwrap();
    let model = table.model("gpt-6.1-terra").unwrap();
    assert_eq!(model.id, "gpt-6.1-terra");
    assert_eq!(model.name, "Terra");
    assert_eq!(model.provider, "codex");
    assert_eq!(model.class, Class::Middleweight);
    assert_eq!(table.group_of_role("dog"), Some("janitor"));
}

fn load_text(text: &str) -> Result<table::Table, String> {
    let city = tempfile::tempdir().unwrap();
    fs::write(city.path().join("capacity.toml"), text).unwrap();
    table::load(city.path())
}

#[test]
fn a_table_that_still_counts_builds_loads() {
    // A city's table drops `builds` after the program that stops reading it
    // is installed; between the two the key is there and is not read.
    let text = TABLE.replace(
        "stale_hours = 2\n",
        "stale_hours = 2\nbuilds = 2          # rig builds Babbie carries at once\n",
    );
    assert!(text.contains("builds = 2"));
    assert!(load_text(&text).is_ok());
}

#[test]
fn a_meter_within_another_is_read_with_its_use() {
    let table = load_text(TABLE).unwrap();
    let fable = &table.meters["claude:Fable"];
    assert_eq!(fable.within, "claude");
    assert_eq!(fable.purpose.as_deref(), Some("design"));
    assert!(table.warnings.is_empty());
}

#[test]
fn a_table_that_still_names_a_gated_meter_loads_with_a_warning() {
    // A city's table drops `gated` after the program that retires it is
    // installed; between the two the meter is read as within its provider's
    // meter, with no use, and the warning says what to write instead.
    let text = TABLE.replace(
        "meters = { \"claude:Fable\" = { within = \"claude\", use = \"design\" } }",
        "gated = \"claude:Fable\"",
    );
    assert!(text.contains("gated = "));
    let table = load_text(&text).unwrap();
    let fable = &table.meters["claude:Fable"];
    assert_eq!(fable.within, "claude");
    assert_eq!(fable.purpose, None);
    assert_eq!(table.warnings.len(), 1);
    assert!(
        table.warnings[0].contains(
            "`gated`, which is retired: replace it with a [meters.\"claude:Fable\"] \
             table holding within = \"claude\" and use = \"<its use>\""
        ),
        "{}",
        table.warnings[0]
    );
}

#[test]
fn a_gated_meter_that_cannot_be_within_its_provider_s_is_dropped_with_a_warning() {
    // An older table loaded whatever `gated` named; one naming a provider's
    // main meter or another provider's still loads, with nothing declared.
    for gated in ["claude", "other:X"] {
        let text = TABLE.replace(
            "meters = { \"claude:Fable\" = { within = \"claude\", use = \"design\" } }",
            &format!("gated = \"{gated}\""),
        );
        let table = load_text(&text).unwrap();
        assert!(table.meters.is_empty(), "{gated}");
        assert_eq!(table.warnings.len(), 1);
        assert!(
            table.warnings[0].contains("`gated`, which is retired and is not read: remove it"),
            "{}",
            table.warnings[0]
        );
    }
}

#[test]
fn a_misspelt_key_in_a_meter_s_declaration_is_refused() {
    let text = TABLE.replace("use = \"design\"", "uses = \"design\"");
    assert!(load_text(&text).unwrap_err().contains("uses"));
}

#[test]
fn a_meter_within_another_provider_s_or_a_nested_meter_is_refused() {
    let declared = "meters = { \"claude:Fable\" = { within = \"claude\", use = \"design\" } }";
    for (meters, error) in [
        (
            "meters = { \"claude:Fable\" = { within = \"codex\" } }",
            "another provider's meter",
        ),
        (
            "meters = { \"other:Fable\" = { within = \"other\" } }",
            "a meter of no provider in the table",
        ),
        (
            "meters = { \"claude:Fable\" = { within = \"claude:Fable\" } }",
            "itself declared within a meter",
        ),
        (
            "meters = { \"claude:Fable\" = { within = \"claude\" }, \"claude:Quick\" = { within = \"claude:Fable\" } }",
            "itself declared within a meter",
        ),
    ] {
        let error_text = load_text(&TABLE.replace(declared, meters)).unwrap_err();
        assert!(error_text.contains(error), "{meters}: {error_text}");
    }
}

#[test]
fn a_default_outside_its_range_is_refused() {
    let text = TABLE.replace("default = \"gpt-6.1-sol\"", "default = \"gpt-6-luna\"");
    assert!(load_text(&text).is_err());
}

#[test]
fn a_standing_model_outside_its_range_is_refused() {
    let text = TABLE.replace(
        "standing = [\"gpt-6.1-sol\", \"claude-sonnet-5-5\"]",
        "standing = [\"gpt-6-luna\"]",
    );
    assert!(load_text(&text).is_err());
}

#[test]
fn an_unknown_reader_is_refused() {
    assert!(load_text(&TABLE.replace("codex-session-files", "not-a-reader")).is_err());
}

#[test]
fn an_unknown_default_or_standing_model_is_refused() {
    for text in [
        TABLE.replace("default = \"gpt-6.1-sol\"", "default = \"unknown\""),
        TABLE.replace(
            "standing = [\"claude-sonnet-5-5\"]",
            "standing = [\"unknown\"]",
        ),
    ] {
        assert!(load_text(&text).is_err());
    }
}

#[test]
fn a_reversed_class_range_is_refused() {
    let text = TABLE.replace("min = \"lightweight\"", "min = \"premium\"");
    assert!(load_text(&text).is_err());
}

#[test]
fn a_provider_without_a_gauge_is_allowed() {
    assert!(load_text(&TABLE.replace("codex-session-files", "none")).is_ok());
}

#[test]
fn an_unreadable_or_malformed_table_is_refused() {
    let city = tempfile::tempdir().unwrap();
    assert!(table::load(city.path()).is_err());
    assert!(load_text("[not toml").is_err());
}

#[test]
fn a_relative_dir_is_the_city_s() {
    let table = load_text(TABLE).unwrap();
    assert_eq!(table.dir(Path::new("/city")), Path::new("/city/state"));
    let table = load_text(&TABLE.replace("dir = \"state\"", "dir = \"/absolute/state\"")).unwrap();
    assert_eq!(table.dir(Path::new("/city")), Path::new("/absolute/state"));
}

#[test]
fn the_city_comes_from_the_flag_else_gc_city_else_refused() {
    let mut env = HashMap::<OsString, OsString>::new();
    assert!(capacity::city(None, &env).is_err());
    env.insert("GC_PACK_STATE_DIR".into(), "/not-the-city".into());
    assert!(capacity::city(None, &env).is_err());
    env.insert("GC_CITY".into(), "/env-city".into());
    assert_eq!(capacity::city(None, &env).unwrap(), Path::new("/env-city"));
    assert_eq!(
        capacity::city(Some(Path::new("/flag-city")), &env).unwrap(),
        Path::new("/flag-city")
    );
}

fn at(text: &str) -> Utc {
    Utc::parse(text).unwrap()
}

fn failure(at: Utc) -> Reading {
    Reading::Failure {
        at,
        provider: "claude".into(),
        failure: "shape".into(),
    }
}

fn meter(at: Utc) -> Reading {
    Reading::Meter {
        at,
        provider: "codex".into(),
        meter: "codex".into(),
        percent: 23,
        resets_at: Some(at.plus(3600)),
        window_seconds: None,
        gauge_at: None,
    }
}

#[test]
fn readings_use_the_untagged_json_form_and_whole_second_utc() {
    let now = at("2026-11-12T23:00:00.987Z");
    let value = serde_json::to_value(meter(now)).unwrap();
    assert_eq!(
        value,
        serde_json::json!({
            "at": "2026-11-12T23:00:00Z", "provider": "codex", "meter": "codex",
            "percent": 23, "resets_at": "2026-11-13T00:00:00Z"
        })
    );
    let failure_value = serde_json::to_value(failure(now)).unwrap();
    assert_eq!(
        failure_value,
        serde_json::json!({
            "at": "2026-11-12T23:00:00Z", "provider": "claude", "failure": "shape"
        })
    );
    let fractional = value.to_string().replace("23:00:00Z", "23:00:00.123Z");
    assert_eq!(
        serde_json::from_str::<Reading>(&fractional).unwrap(),
        meter(now)
    );
}

#[test]
fn readings_append_and_load_in_order() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().join("private/state");
    let now = at("2026-11-12T23:00:00Z");
    let first = meter(now);
    let second = failure(now.plus(1));
    readings::append(&dir, std::slice::from_ref(&first), now).unwrap();
    readings::append(&dir, std::slice::from_ref(&second), now.plus(1)).unwrap();
    assert_eq!(readings::load(&dir).unwrap(), [first, second]);
    assert_eq!(
        fs::metadata(&dir).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert!(dir.join("readings.jsonl.lock").is_file());
}

#[test]
fn readings_older_than_eight_weeks_are_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let now = at("2026-11-12T23:00:00Z");
    let boundary = Utc(now.0 - 56 * 86400);
    let keep = [failure(boundary), meter(now)];
    readings::append(
        dir.path(),
        &[failure(Utc(boundary.0 - 1)), keep[0].clone()],
        now,
    )
    .unwrap();
    readings::append(dir.path(), &[keep[1].clone()], now).unwrap();
    assert_eq!(readings::load(dir.path()).unwrap(), keep);
}

#[test]
fn an_unparsable_line_is_skipped() {
    let dir = tempfile::tempdir().unwrap();
    let now = at("2026-11-12T23:00:00Z");
    let first = failure(now);
    let mut bytes = serde_json::to_vec(&first).unwrap();
    bytes.extend_from_slice(b"\nnot json\n{\"at\":\"bad-time\",\"provider\":\"claude\",\"failure\":\"shape\"}\n\xff\n{truncated");
    fs::write(dir.path().join("readings.jsonl"), bytes).unwrap();
    assert_eq!(
        readings::load(dir.path()).unwrap(),
        std::slice::from_ref(&first)
    );
    let second = meter(now.plus(1));
    readings::append(dir.path(), std::slice::from_ref(&second), now.plus(1)).unwrap();
    assert_eq!(readings::load(dir.path()).unwrap(), [first, second]);
}

#[test]
fn a_missing_readings_file_is_empty_but_other_io_errors_propagate() {
    let dir = tempfile::tempdir().unwrap();
    assert!(readings::load(dir.path()).unwrap().is_empty());
    fs::create_dir(dir.path().join("readings.jsonl")).unwrap();
    assert!(readings::load(dir.path()).is_err());
    assert!(readings::append(dir.path(), &[], at("2026-11-12T23:00:00Z")).is_err());
}

#[test]
fn class_order_is_lightweight_through_premium() {
    assert!(Class::Lightweight < Class::Middleweight);
    assert!(Class::Middleweight < Class::Heavyweight);
    assert!(Class::Heavyweight < Class::Premium);
}

#[test]
fn an_invalid_table_is_refused_before_state_is_created() {
    let city = tempfile::tempdir().unwrap();
    fs::write(
        city.path().join("capacity.toml"),
        TABLE.replace("codex-session-files", "unknown"),
    )
    .unwrap();
    let args = capacity::Args {
        city: Some(city.path().to_path_buf()),
        command: capacity::Command::Meter,
    };
    assert_eq!(capacity::run(args, &HashMap::new()), 2);
    assert!(!city.path().join("state").exists());
}

#[test]
fn concurrent_appends_survive_retention_renames() {
    use std::sync::{Arc, Barrier};
    let dir = tempfile::tempdir().unwrap();
    let now = at("2026-11-12T23:00:00Z");
    let barrier = Arc::new(Barrier::new(8));
    let workers: Vec<_> = (0..8)
        .map(|i| {
            let dir = dir.path().to_path_buf();
            let barrier = barrier.clone();
            std::thread::spawn(move || {
                barrier.wait();
                readings::append(&dir, &[failure(now.plus(i))], now).unwrap();
            })
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    let readings = readings::load(dir.path()).unwrap();
    assert_eq!(readings.len(), 8);
    for i in 0..8 {
        assert!(readings.contains(&failure(now.plus(i))));
    }
}

#[test]
fn the_separate_lock_blocks_an_append() {
    use std::os::fd::AsRawFd;
    use std::sync::mpsc;
    use std::time::Duration;
    let dir = tempfile::tempdir().unwrap();
    let lock = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.path().join("readings.jsonl.lock"))
        .unwrap();
    // SAFETY: lock owns the descriptor until it is dropped below.
    assert_eq!(unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) }, 0);
    let (started_tx, started_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let path = dir.path().to_path_buf();
    let worker = std::thread::spawn(move || {
        started_tx.send(()).unwrap();
        let now = at("2026-11-12T23:00:00Z");
        done_tx
            .send(readings::append(&path, &[failure(now)], now))
            .unwrap();
    });
    started_rx.recv().unwrap();
    assert!(done_rx.recv_timeout(Duration::from_millis(100)).is_err());
    assert!(!dir.path().join("readings.jsonl").exists());
    drop(lock);
    done_rx
        .recv_timeout(Duration::from_secs(5))
        .unwrap()
        .unwrap();
    worker.join().unwrap();
    assert_eq!(readings::load(dir.path()).unwrap().len(), 1);
}
