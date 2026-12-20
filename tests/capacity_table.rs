//! The city-capacity table and persistent readings foundation.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use weforge_method::capacity;
use weforge_method::capacity::readings::{self, Reading};
use weforge_method::capacity::table::{self, Class, Shape};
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

/// The same head, providers and meters as `TABLE`, in the new shape: each
/// class entry holds its effort, `[policy]` holds the two settings, and kinds
/// stand where the groups stood.
const POLICY_TABLE: &str = r#"dir = "state"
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

[classes.premium]
claude = { id = "claude-fable-5-2", name = "Fable", effort = "high" }
codex = { id = "gpt-6-astra", name = "Astra", effort = "high" }
[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
codex = { id = "gpt-6.1-sol", name = "Sol", effort = "high" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }
codex = { id = "gpt-6.1-terra", name = "Terra", effort = "high" }
[classes.lightweight]
claude = { id = "claude-haiku-5-5", name = "Haiku", effort = "high" }
codex = { id = "gpt-6-luna", name = "Luna", effort = "high" }

[policy]
speed = "standard"
second = "none"

[kinds.design]
tier = "premium"
provider = "claude"
why = "The premium model needs a strong reason, and design is it."

[kinds.orchestrate]
tier = "heavyweight"
provider = "claude"
why = "Coordination and logistics need a long context window."
roles = ["mayor", "weforge-method.liaison"]

[kinds.implement]
tier = "middleweight"
why = "After a detailed plan, a middleweight model is plenty."
roles = ["gc.run-operator", "gc.implementation-worker", "gc.publisher",
         "superpowers.implementer", "superpowers.finisher",
         "superpowers.review-fixer"]
formula = "superpowers-build-from-convoy"

[kinds.review]
tier = "middleweight"
why = "The reviewer should be no heavier than the implementer."
roles = ["gc.implementation-reviewer", "gc.design-implementation-reviewer",
         "gc.design-test-risk-reviewer", "gc.quality-judge",
         "gc.review-synthesizer", "superpowers.code-reviewer",
         "superpowers.code-quality-reviewer", "superpowers.plan-reviewer",
         "superpowers.spec-reviewer"]
formula = "superpowers-build-from-convoy"

[kinds.upkeep]
tier = "middleweight"
why = "As the janitor runs today."
roles = ["dog"]
formula = "the dog's orders"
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

// ---- The new shape (Decisions 1, 2, 4, 5 and 7) ----

/// The 1-based line of the one line of `text` holding `needle`.
fn line_of(text: &str, needle: &str) -> usize {
    let lines: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| line.contains(needle))
        .map(|(index, _)| index + 1)
        .collect();
    assert_eq!(lines.len(), 1, "{needle:?} is on lines {lines:?}");
    lines[0]
}

/// Load `text` and assert that it is refused with an error naming
/// `capacity.toml:<line>`, the line as a number and not the message's words.
#[track_caller]
fn refused_at(text: &str, line: usize) {
    let error = load_text(text).expect_err("the table should be refused");
    assert!(
        error.contains(&format!("capacity.toml:{line}:")),
        "wanted capacity.toml:{line}: in {error}"
    );
}

#[test]
fn a_table_of_today_s_shape_is_read_as_today() {
    let table = load_text(TABLE).unwrap();
    assert_eq!(table.shape(), Shape::Groups);
    assert_eq!(table.group_of_role("dog"), Some("janitor"));
    assert!(table.policy.is_none() && table.kinds.is_empty());

    // An effort on a class is ignored in today's shape, so that a city can
    // write its efforts before it writes its kinds.
    let text = TABLE.replace(
        "claude = { id = \"claude-opus-5-5\", name = \"Opus\" }",
        "claude = { id = \"claude-opus-5-5\", name = \"Opus\", effort = \"high\" }",
    );
    assert_ne!(text, TABLE);
    let table = load_text(&text).unwrap();
    assert_eq!(table.shape(), Shape::Groups);
    assert_eq!(table.group_of_role("dog"), Some("janitor"));
}

#[test]
fn a_table_with_policy_is_the_new_shape() {
    let table = load_text(POLICY_TABLE).unwrap();
    assert_eq!(table.shape(), Shape::Policy);
    assert!(table.groups.is_empty());

    let policy = table.policy.as_ref().unwrap();
    assert_eq!(policy.speed, "standard");
    assert_eq!(policy.second, "none");

    let opus = &table.classes[&Class::Heavyweight]["claude"];
    assert_eq!(opus.effort.as_deref(), Some("high"));

    let design = &table.kinds["design"];
    assert_eq!(design.provider.as_deref(), Some("claude"));
    let orchestrate = &table.kinds["orchestrate"];
    assert_eq!(orchestrate.roles, ["mayor", "weforge-method.liaison"]);
    let upkeep = &table.kinds["upkeep"];
    assert_eq!(upkeep.formula.as_deref(), Some("the dog's orders"));

    // The head, providers and meters read as they do in today's shape.
    assert_eq!(
        table.model("gpt-6.1-terra").unwrap().class,
        Class::Middleweight
    );
    assert_eq!(table.meters["claude:Fable"].within, "claude");
}

// Each refusal below names the line of the value at fault; the shape faults
// name the first offending table's header, and a table of neither shape
// names line 1.

#[test]
fn a_kind_outside_the_vocabulary_is_refused() {
    let text = format!("{POLICY_TABLE}\n[kinds.brainstorm]\ntier = \"middleweight\"\n");
    refused_at(&text, line_of(&text, "[kinds.brainstorm]"));
}

#[test]
fn a_kind_whose_tier_no_provider_holds_a_model_for_is_refused() {
    // The lightweight class has no entry for either provider.
    let text = POLICY_TABLE
        .replace(
            "claude = { id = \"claude-haiku-5-5\", name = \"Haiku\", effort = \"high\" }\n",
            "",
        )
        .replace(
            "codex = { id = \"gpt-6-luna\", name = \"Luna\", effort = \"high\" }\n",
            "",
        );
    let text = format!("{text}\n[kinds.research]\ntier = \"lightweight\"\n");
    refused_at(&text, line_of(&text, "tier = \"lightweight\""));
}

#[test]
fn an_effort_off_the_list_is_refused() {
    let text = POLICY_TABLE.replace(
        "name = \"Opus\", effort = \"high\"",
        "name = \"Opus\", effort = \"ultracode\"",
    );
    refused_at(&text, line_of(&text, "effort = \"ultracode\""));
    // Codex's own extra values are not on the city's list either.
    for effort in ["ultra", "none", "minimal"] {
        let text = POLICY_TABLE.replace(
            "name = \"Sol\", effort = \"high\"",
            &format!("name = \"Sol\", effort = \"{effort}\""),
        );
        refused_at(&text, line_of(&text, &format!("effort = \"{effort}\"")));
    }
}

#[test]
fn a_class_entry_with_no_effort_is_refused_in_the_new_shape() {
    let text = POLICY_TABLE.replace(
        "name = \"Terra\", effort = \"high\" }",
        "name = \"Terra\" }",
    );
    refused_at(&text, line_of(&text, "name = \"Terra\""));
}

#[test]
fn a_tie_to_a_provider_the_table_does_not_name_is_refused() {
    let text = POLICY_TABLE.replace(
        "tier = \"premium\"\nprovider = \"claude\"",
        "tier = \"premium\"\nprovider = \"gemini\"",
    );
    assert_ne!(text, POLICY_TABLE);
    refused_at(&text, line_of(&text, "provider = \"gemini\""));
}

#[test]
fn a_tie_to_a_provider_with_no_model_at_the_kind_s_tier_is_refused() {
    // Design is premium; Codex holds no premium model in this table.
    let text = POLICY_TABLE
        .replace(
            "codex = { id = \"gpt-6-astra\", name = \"Astra\", effort = \"high\" }\n",
            "",
        )
        .replace(
            "tier = \"premium\"\nprovider = \"claude\"",
            "tier = \"premium\"\nprovider = \"codex\"",
        );
    assert!(text.contains("provider = \"codex\""));
    refused_at(&text, line_of(&text, "provider = \"codex\""));
}

#[test]
fn a_role_listed_by_two_kinds_is_refused() {
    // The later listing in the file is the one at fault: the last line.
    let text = format!("{POLICY_TABLE}\n[kinds.deploy]\nroles = [\"dog\"]\n");
    refused_at(&text, text.lines().count());
}

#[test]
fn the_hand_s_agent_listed_by_a_kind_is_refused() {
    let text = format!("{POLICY_TABLE}\n[kinds.deploy]\nroles = [\"weforge-method.hand\"]\n");
    refused_at(&text, line_of(&text, "weforge-method.hand"));
}

#[test]
fn the_hand_s_agent_listed_by_its_bare_role_name_is_refused() {
    // `hand` matches `weforge-method.hand` once its binding is removed, as
    // `dog` matches `bd.dog`, so it is the hand's agent listed all the same.
    let text = format!("{POLICY_TABLE}\n[kinds.deploy]\nroles = [\"hand\"]\n");
    refused_at(&text, line_of(&text, "roles = [\"hand\"]"));
}

#[test]
fn a_speed_or_a_second_off_their_values_is_refused() {
    let text = POLICY_TABLE.replace("speed = \"standard\"", "speed = \"turbo\"");
    refused_at(&text, line_of(&text, "speed = \"turbo\""));
    let text = POLICY_TABLE.replace("second = \"none\"", "second = \"huge\"");
    refused_at(&text, line_of(&text, "second = \"huge\""));
    // `second` may also be a tier, and `speed` may be fast.
    let text = POLICY_TABLE
        .replace("speed = \"standard\"", "speed = \"fast\"")
        .replace("second = \"none\"", "second = \"heavyweight\"");
    assert!(load_text(&text).is_ok());
}

#[test]
fn groups_beside_policy_or_kinds_without_policy_or_neither_are_refused() {
    // Groups beside `[policy]`.
    let groups = TABLE.split_once("[groups.implement]").unwrap().1;
    let text = format!("{POLICY_TABLE}\n[groups.implement]{groups}");
    refused_at(&text, line_of(&text, "[groups.implement]"));

    // Kinds and no `[policy]`.
    let text = POLICY_TABLE.replace("[policy]\nspeed = \"standard\"\nsecond = \"none\"\n", "");
    assert_ne!(text, POLICY_TABLE);
    refused_at(&text, line_of(&text, "[kinds.design]"));

    // Neither groups nor `[policy]`.
    let (head, _) = TABLE.split_once("[groups.implement]").unwrap();
    refused_at(head, 1);

    // Groups beside kinds and no `[policy]` names the groups.
    let text = POLICY_TABLE.replace("[policy]\nspeed = \"standard\"\nsecond = \"none\"\n", "");
    let text = format!("{text}\n[groups.implement]{groups}");
    refused_at(&text, line_of(&text, "[groups.implement]"));
}

#[test]
fn an_empty_groups_beside_policy_is_named_by_its_own_line_not_a_comment() {
    // A comment that mentions groups comes first; the refusal names the key.
    let text = POLICY_TABLE.replace(
        "dir = \"state\"\n",
        "# the groups below are retired\ndir = \"state\"\ngroups = {}\n",
    );
    assert_ne!(text, POLICY_TABLE);
    refused_at(&text, line_of(&text, "groups = {}"));
}

#[test]
fn a_table_with_empty_groups_is_still_today_s_shape() {
    let head = TABLE.split_once("[groups.implement]").unwrap().0;
    let table = load_text(&format!("{head}\n[groups]\n")).unwrap();
    assert_eq!(table.shape(), Shape::Groups);
    assert!(table.groups.is_empty());
}

// ---- The credit reading and its reader (gemini-api-credits, Task 2.1) ----

fn credit(at: Utc) -> Reading {
    Reading::Credit {
        at,
        provider: "gemini-api".into(),
        meter: "gemini-api".into(),
        remaining_micros: 40_200_000,
        burn_24h_micros: 1_200_000,
        burn_7d_micros: 8_400_000,
        daily_rate_micros: Some(1_200_000),
        days_remaining_est: None,
        anchored_at: Some(Utc(at.0 - 86_400)),
        basis: "ledger-est".into(),
        assumed_grants: 0,
        burn_anomaly: false,
        model_drift: Vec::new(),
        gauge_at: Some(at),
    }
}

const GEMINI_API: &str = "[providers.gemini-api]\nreader = \"credit-ledger\"\nsocket = \"/run/weforge-gemini/gate.sock\"\nlabel = \"Gemini API\"\n";

/// `table` with the credit provider listed after its last provider.
fn with_credit_provider(table: &str) -> String {
    let text = table.replacen(
        "\n[classes.premium]",
        &format!("\n{GEMINI_API}\n[classes.premium]"),
        1,
    );
    assert_ne!(text, table);
    text
}

#[test]
fn a_credit_reading_appends_and_loads_equal() {
    let dir = tempfile::tempdir().unwrap();
    let now = at("2026-12-18T12:00:00Z");
    let reading = credit(now);
    readings::append(dir.path(), std::slice::from_ref(&reading), now).unwrap();
    assert_eq!(
        readings::load(dir.path()).unwrap(),
        std::slice::from_ref(&reading)
    );
    assert_eq!(reading.at(), now);
}

#[test]
fn a_credit_line_has_remaining_micros_and_basis() {
    let now = at("2026-12-18T12:00:00Z");
    let value = serde_json::to_value(credit(now)).unwrap();
    assert_eq!(value["remaining_micros"], 40_200_000);
    assert_eq!(value["basis"], "ledger-est");
    assert!(value.get("percent").is_none() && value.get("failure").is_none());
    assert_eq!(value["at"], "2026-12-18T12:00:00Z");
    assert_eq!(value["gauge_at"], "2026-12-18T12:00:00Z");
    assert_eq!(
        serde_json::from_value::<Reading>(value).unwrap(),
        credit(now)
    );
}

#[test]
fn credit_lines_do_not_disturb_meter_and_failure_lines() {
    let dir = tempfile::tempdir().unwrap();
    let now = at("2026-12-18T12:00:00Z");
    let only_old = [meter(now), failure(now.plus(1))];
    readings::append(dir.path(), &only_old, now.plus(1)).unwrap();
    assert_eq!(readings::load(dir.path()).unwrap(), only_old);

    let mixed = [meter(now), credit(now.plus(2)), failure(now.plus(3))];
    let other = tempfile::tempdir().unwrap();
    readings::append(other.path(), &mixed, now.plus(3)).unwrap();
    assert_eq!(readings::load(other.path()).unwrap(), mixed);
}

#[test]
fn a_credit_provider_loads_in_a_groups_table_and_in_a_policy_table() {
    for (text, shape) in [(TABLE, Shape::Groups), (POLICY_TABLE, Shape::Policy)] {
        let table = load_text(&with_credit_provider(text)).unwrap();
        assert_eq!(table.shape(), shape);
        let provider = &table.providers["gemini-api"];
        assert_eq!(provider.reader, "credit-ledger");
        assert_eq!(
            provider.socket.as_deref(),
            Some(Path::new("/run/weforge-gemini/gate.sock"))
        );
        assert_eq!(provider.label.as_deref(), Some("Gemini API"));
        assert!(table.providers["claude"].socket.is_none());
        assert!(table.providers["claude"].label.is_none());
    }
}

#[test]
fn the_label_of_a_credit_provider_is_optional() {
    let text = with_credit_provider(TABLE).replace("label = \"Gemini API\"\n", "");
    let table = load_text(&text).unwrap();
    assert!(table.providers["gemini-api"].label.is_none());
}

#[test]
fn a_credit_ledger_without_a_socket_is_refused() {
    let text =
        with_credit_provider(TABLE).replace("socket = \"/run/weforge-gemini/gate.sock\"\n", "");
    let error = load_text(&text).expect_err("a credit-ledger needs a socket");
    assert!(
        error.contains("provider gemini-api: the credit-ledger reader needs a socket"),
        "{error}"
    );
}
