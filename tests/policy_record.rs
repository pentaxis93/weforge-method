//! The resolver's persistent records and the Mayor's one-agent moves.

mod support;

use std::fs;
use std::process::Command;

use serde_json::{Value, json};
use support::stand_in;
use weforge_method::capacity::table;
use weforge_method::clock::Utc;
use weforge_method::policy::record;
use weforge_method::policy::resolve::Move;

const POLICY_TABLE: &str = r#"dir = "state"
target = 95
ahead = 97
behind = 90
stale_hours = 2
mayor_provider = "claude"
brainstorm_cost = 2

[providers.claude]
reader = "claude-oauth-usage"

[classes.heavyweight]
claude = { id = "claude-opus-5-5", name = "Opus", effort = "high" }
[classes.middleweight]
claude = { id = "claude-sonnet-5-5", name = "Sonnet", effort = "high" }

[policy]
speed = "standard"
second = "none"
"#;

#[test]
fn mayor_move_records_the_next_agents_kind_direction_and_reason() {
    let city = tempfile::tempdir().unwrap();
    fs::write(
        city.path().join("city.toml"),
        "[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
    )
    .unwrap();
    fs::write(city.path().join("capacity.toml"), POLICY_TABLE).unwrap();
    let table = table::load(city.path()).expect("the fixture is a valid policy city");

    let reason = "this implementation needs the next tier";
    let output = Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
        .arg("--city")
        .arg(city.path())
        .args(["move", "implement", "up", "--reason", reason])
        .current_dir(city.path())
        .env_clear()
        .env("GC_ALIAS", "mayor")
        .env("WEFORGE_NOW", "2026-11-22T20:00:00Z")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "a Mayor's valid move must succeed: status={} stderr={}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );

    let text = fs::read_to_string(table.dir(city.path()).join("moves.jsonl"))
        .expect("a successful move persists its record");
    let lines: Vec<Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).expect("each move line is a JSON object"))
        .collect();
    assert_eq!(lines.len(), 1, "one requested move writes one made line");
    let made = lines[0].as_object().expect("the move is a JSON object");
    assert_eq!(made["kind"], "implement");
    assert_eq!(made["reason"], reason);
    // The task specifies these event values, without fixing their key names.
    assert!(made.values().any(|value| value == "made"), "{made:?}");
    assert!(made.values().any(|value| value == "up"), "{made:?}");
}

fn made(dir: &std::path::Path, kind: &str, now: Utc) -> record::PendingMove {
    record::make(dir, kind, Move::Up, "extra complexity", "claude", now).unwrap()
}

struct City(tempfile::TempDir);

impl City {
    fn new(table_text: &str) -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("city.toml"),
            "[workspace]\nprovider = \"claude\"\n",
        )
        .unwrap();
        fs::write(root.path().join("capacity.toml"), table_text).unwrap();
        table::load(root.path()).expect("valid policy fixture");
        Self(root)
    }

    fn run(
        &self,
        alias: Option<&std::ffi::OsStr>,
        provider: Option<&str>,
        args: &[&str],
    ) -> std::process::Output {
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-policy"));
        command
            .arg("--city")
            .arg(self.0.path())
            .args(args)
            .current_dir(self.0.path())
            .env_clear()
            .env("WEFORGE_NOW", "2026-11-22T20:00:00Z");
        if let Some(alias) = alias {
            command.env("GC_ALIAS", alias);
        }
        if let Some(provider) = provider {
            command.env("GC_PROVIDER", provider);
        }
        command.output().unwrap()
    }

    fn moves_path(&self) -> std::path::PathBuf {
        self.0.path().join("state/moves.jsonl")
    }
}

#[test]
fn a_person_with_no_alias_may_make_a_move() {
    let city = City::new(POLICY_TABLE);
    let output = city.run(
        None,
        None,
        &["move", "plan", "down", "--reason", "routine plan"],
    );
    assert!(output.status.success(), "{:?}", output);
    let events = record::read_moves(
        city.moves_path().parent().unwrap(),
        Utc::parse("2026-11-22T20:00:00Z").unwrap(),
    )
    .unwrap();
    assert!(matches!(&events[0], record::MoveEvent::Made { moved }
            if moved.kind == "plan" && moved.direction == Move::Down && moved.reason == "routine plan"));
}

#[test]
fn only_the_exact_mayor_alias_or_no_alias_is_allowed_a_move() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    for alias in [
        OsStr::new("liaison"),
        OsStr::new(""),
        OsStr::new("rig/mayor"),
        OsStr::from_bytes(b"mayo\xff"),
    ] {
        let city = City::new(POLICY_TABLE);
        let output = city.run(
            Some(alias),
            Some("claude"),
            &["move", "implement", "up", "--reason", "harder work"],
        );
        assert_eq!(output.status.code(), Some(1), "{alias:?}: {output:?}");
        assert!(!city.moves_path().exists());
    }
}

#[test]
fn invalid_kind_direction_reason_and_unreachable_tier_write_no_move() {
    for args in [
        vec!["move", "unknown", "up", "--reason", "why"],
        vec!["move", "implement", "sideways", "--reason", "why"],
        vec!["move", "implement", "up", "--reason", "  "],
        vec!["move", "implement", "up"],
        vec!["move", "plan", "up", "--reason", "why"],
        vec!["move", "implement", "down", "--reason", "why"],
    ] {
        let city = City::new(POLICY_TABLE);
        let output = city.run(Some(std::ffi::OsStr::new("mayor")), Some("claude"), &args);
        assert!(!output.status.success(), "{args:?}: {output:?}");
        assert!(!city.moves_path().exists(), "{args:?}");
    }
}

#[test]
fn a_move_checks_the_callers_provider_despite_the_kinds_tie() {
    let table_text = POLICY_TABLE.replace("[providers.claude]", "[providers.codex]\nreader = \"codex-session-files\"\n\n[providers.claude]")
        .replace("[classes.middleweight]", "[classes.middleweight]\ncodex = { id = \"gpt-6.1-terra\", name = \"Terra\", effort = \"high\" }")
        + "\n[kinds.implement]\ntier = \"middleweight\"\nprovider = \"claude\"\nwhy = \"The implementing tier.\"\n";
    let city = City::new(&table_text);
    let output = city.run(
        Some(std::ffi::OsStr::new("mayor")),
        Some("codex"),
        &["move", "implement", "up", "--reason", "why"],
    );
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8(output.stderr).unwrap().contains("codex"));
    assert!(!city.moves_path().exists());
    // Adding the next class on Codex makes the very same request valid.
    let table_text = table_text.replace("[classes.heavyweight]", "[classes.heavyweight]\ncodex = { id = \"gpt-6.1-sol\", name = \"Sol\", effort = \"high\" }");
    let city = City::new(&table_text);
    let output = city.run(
        Some(std::ffi::OsStr::new("mayor")),
        Some("codex"),
        &["move", "implement", "up", "--reason", "why"],
    );
    assert!(output.status.success(), "{output:?}");
    let event: Value =
        serde_json::from_str(fs::read_to_string(city.moves_path()).unwrap().trim()).unwrap();
    assert_eq!(event["provider"], "codex");
}

#[test]
fn a_move_is_taken_once_and_the_used_event_names_the_call() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc(1_000_000);
    let moved = made(dir.path(), "implement", now);
    assert_eq!(
        record::take(dir.path(), "implement", now, Some("call-1")).unwrap(),
        Some(moved.clone())
    );
    assert_eq!(
        record::take(dir.path(), "implement", now, None).unwrap(),
        None
    );
    let events = record::read_moves(dir.path(), now.plus(661)).unwrap();
    assert_eq!(events.len(), 2, "a used move never lapses later");
    assert!(events.iter().any(|event| matches!(event,
        record::MoveEvent::Used { id, call: Some(call), .. }
        if *id == moved.id && call == "call-1"
    )));
}

#[test]
fn take_selects_the_oldest_pending_move_of_the_requested_kind() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc(1_000_000);
    let first = made(dir.path(), "implement", now);
    let unrelated = made(dir.path(), "review", now.plus(1));
    let second = made(dir.path(), "implement", now.plus(2));
    assert_ne!(first.id, second.id);
    for expected in [first, second] {
        assert_eq!(
            record::take(dir.path(), "implement", now.plus(3), None).unwrap(),
            Some(expected)
        );
    }
    assert_eq!(
        record::take(dir.path(), "review", now.plus(3), None).unwrap(),
        Some(unrelated)
    );
}

#[test]
fn moves_are_valid_at_nine_and_ten_minutes_and_lapse_at_eleven_once() {
    let now = Utc(1_000_000);
    for minutes in [9, 10, 11] {
        let dir = tempfile::tempdir().unwrap();
        let moved = made(dir.path(), "implement", now);
        let later = now.plus(minutes * 60);
        let taken = record::take(dir.path(), "implement", later, None).unwrap();
        assert_eq!(taken, (minutes <= 10).then_some(moved));
        for _ in 0..2 {
            let events = record::read_moves(dir.path(), later).unwrap();
            let lapsed = events
                .iter()
                .filter(|event| matches!(event, record::MoveEvent::Lapsed { .. }))
                .count();
            assert_eq!(lapsed, usize::from(minutes == 11));
        }
    }
}

#[test]
fn reading_lapses_unused_moves_without_taking_them() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc(1_000_000);
    let moved = made(dir.path(), "review", now);
    for _ in 0..2 {
        let events = record::read_moves(dir.path(), now.plus(661)).unwrap();
        assert_eq!(events.len(), 2);
        assert!(matches!(&events[1], record::MoveEvent::Lapsed { id, .. } if *id == moved.id));
    }
    assert_eq!(
        record::take(dir.path(), "review", now.plus(661), None).unwrap(),
        None
    );
}

#[test]
fn concurrent_takes_cannot_use_one_move_twice() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc(1_000_000);
    made(dir.path(), "implement", now);
    let barrier = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        let results: Vec<_> = (0..8)
            .map(|_| {
                scope.spawn(|| {
                    barrier.wait();
                    record::take(dir.path(), "implement", now, None).unwrap()
                })
            })
            .collect();
        assert_eq!(
            results
                .into_iter()
                .map(|result| result.join().unwrap())
                .filter(Option::is_some)
                .count(),
            1
        );
    });
}

#[test]
fn policy_records_keep_the_readings_retention_boundary_but_moves_are_never_pruned() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc(10_000_000);
    let boundary = Utc(now.0 - 56 * 86_400);
    let event =
        |at: Utc| serde_json::json!({"at": at.to_string(), "door": "agent", "kind": "implement"});
    record::append(
        dir.path(),
        &[event(Utc(boundary.0 - 1)), event(boundary), event(now)],
        now,
    )
    .unwrap();
    let kept = record::read(dir.path()).unwrap();
    assert_eq!(kept, [event(boundary), event(now)]);
    let old_move = made(dir.path(), "implement", Utc(boundary.0 - 1));
    let events = record::read_moves(dir.path(), now).unwrap();
    assert!(events.iter().any(|event| matches!(event,
        record::MoveEvent::Made { moved } if moved.id == old_move.id
    )));
    assert!(events.iter().any(|event| matches!(event,
        record::MoveEvent::Lapsed { id, .. } if *id == old_move.id
    )));
}

#[test]
fn malformed_unfinished_lines_do_not_swallow_the_next_record() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc(1_000_000);
    fs::write(dir.path().join("moves.jsonl"), "broken").unwrap();
    let moved = made(dir.path(), "implement", now);
    assert_eq!(
        record::take(dir.path(), "implement", now, None).unwrap(),
        Some(moved)
    );
    fs::write(dir.path().join("policy.jsonl"), "broken").unwrap();
    let event = serde_json::json!({"at": now.to_string(), "door": "agent", "call": "one"});
    record::append(dir.path(), std::slice::from_ref(&event), now).unwrap();
    assert_eq!(record::read(dir.path()).unwrap(), [event]);
}

#[test]
fn concurrent_policy_appends_survive_pruning_renames() {
    let dir = tempfile::tempdir().unwrap();
    let now = Utc(1_000_000);
    std::thread::scope(|scope| {
        for call in 0..8 {
            let path = dir.path();
            scope.spawn(move || {
                let event =
                    serde_json::json!({"at": now.to_string(), "door": "agent", "call": call});
                record::append(path, &[event], now).unwrap();
            });
        }
    });
    let calls: std::collections::BTreeSet<_> = record::read(dir.path())
        .unwrap()
        .into_iter()
        .map(|event| event["call"].as_u64().unwrap())
        .collect();
    assert_eq!(calls, (0..8).collect());
}

/// A city whose Gas City is a stand-in `gc`, which answers the store's
/// listings from files: `rig list` from `rigs.json`, the bead listing of the
/// city's scope from `city-beads.json` and of the rig's from `rig-beads.json`,
/// and `bd comments <id> --json` from `comments-<id>.json`. Any other call
/// fails, so `moves` can make no other.
struct Store {
    root: tempfile::TempDir,
}

impl Store {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        fs::write(
            root.path().join("city.toml"),
            "[workspace]\nname = \"test\"\nprovider = \"claude\"\n",
        )
        .unwrap();
        fs::write(root.path().join("capacity.toml"), POLICY_TABLE).unwrap();
        fs::create_dir_all(root.path().join("state")).unwrap();
        fs::create_dir_all(root.path().join("bin")).unwrap();
        fs::create_dir_all(root.path().join("store")).unwrap();
        stand_in(
            &root.path().join("bin/gc"),
            r#"#!/bin/sh
store="${0%/*}/../store"
id=""; prev=""
for arg in "$@"; do
  [ "$prev" = comments ] && id="$arg"
  prev="$arg"
done
case "$*" in
  *"rig list"*) cat "$store/rigs.json" ;;
  *"comments $id"*) cat "$store/comments-$id.json" ;;
  *"--rig weforge-method list --all --json -n 0"*) cat "$store/rig-beads.json" ;;
  *"bd list --all --json -n 0"*) cat "$store/city-beads.json" ;;
  *) echo "unexpected gc call: $*" >&2; exit 1 ;;
esac
"#,
        );
        let store = Self { root };
        store.answers("rigs.json", &json!({"rigs": []}));
        store.answers("city-beads.json", &json!([]));
        store.answers("rig-beads.json", &json!([]));
        store
    }

    fn answers(&self, file: &str, value: &Value) {
        fs::write(self.root.path().join("store").join(file), value.to_string()).unwrap();
    }

    fn state(&self) -> std::path::PathBuf {
        self.root.path().join("state")
    }

    fn moves(&self) -> std::process::Output {
        let path = format!(
            "{}:{}",
            self.root.path().join("bin").display(),
            std::env::var("PATH").unwrap_or_default()
        );
        Command::new(env!("CARGO_BIN_EXE_weforge-policy"))
            .arg("--city")
            .arg(self.root.path())
            .arg("moves")
            .current_dir(self.root.path())
            .env_clear()
            .env("PATH", path)
            .env("WEFORGE_NOW", "2026-11-22T20:00:00Z")
            .output()
            .unwrap()
    }

    fn lines(&self) -> Vec<String> {
        let output = self.moves();
        assert!(
            output.status.success(),
            "moves must succeed: status={} stderr={}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

fn comment(bead: &str, at: &str, text: &str) -> Value {
    json!({
        "id": format!("c-{bead}-{at}"), "issue_id": bead, "author": "mayor",
        "text": text, "created_at": at,
    })
}

fn at(text: &str) -> Utc {
    Utc::parse(text).unwrap()
}

#[test]
fn moves_lists_the_files_moves_and_a_lapsed_one_as_lapsed() {
    let store = Store::new();
    // Made at 19:00 and never used: it lapses once the next is made.
    record::make(
        &store.state(),
        "implement",
        Move::Up,
        "extra complexity",
        "claude",
        at("2026-11-22T19:00:00Z"),
    )
    .unwrap();
    record::make(
        &store.state(),
        "review",
        Move::Down,
        "a rename only",
        "claude",
        at("2026-11-22T19:58:00Z"),
    )
    .unwrap();
    record::take(
        &store.state(),
        "review",
        at("2026-11-22T19:59:00Z"),
        Some("agent"),
    )
    .unwrap();
    record::make(
        &store.state(),
        "design",
        Move::Down,
        "a small design",
        "claude",
        at("2026-11-22T19:57:00Z"),
    )
    .unwrap();

    assert_eq!(
        store.lines(),
        [
            "move: implement up 2026-11-22T19:00:00Z file lapsed: extra complexity",
            "move: review down 2026-11-22T19:58:00Z file used: a rename only",
            "move: design down 2026-11-22T19:57:00Z file pending: a small design",
            "moves: 3: design down 1, implement up 1, review down 1",
        ]
    );
}

#[test]
fn moves_lists_marked_beads_of_the_city_and_a_rig_and_how_their_work_ended() {
    let store = Store::new();
    store.answers(
        "rigs.json",
        &json!({"rigs": [
            {"name": "hq", "prefix": "hq", "hq": true},
            {"name": "weforge-method", "prefix": "wm", "hq": false},
        ]}),
    );
    store.answers(
        "city-beads.json",
        &json!([
            {"id": "gc-1", "status": "closed", "updated_at": "2026-11-22T18:30:00Z",
             "metadata": {
                "weforge.policy.moved": "implement:up",
                "weforge.close.merged_commit": "abc123",
                "gc.build.review_fix_attempts": "2",
                "weforge.park.count": "1",
             }},
            {"id": "gc-2", "status": "open", "metadata": {"gc.outcome": "pass"}},
        ]),
    );
    store.answers(
        "comments-gc-1.json",
        &json!([
            comment(
                "gc-1",
                "2026-11-22T17:00:00Z",
                "Assigned: implement on claude"
            ),
            comment(
                "gc-1",
                "2026-11-22T18:00:00Z",
                "Policy move: implement one tier up: the plan touches three crates",
            ),
        ]),
    );
    // Two kinds on one mark are two moves.
    store.answers(
        "rig-beads.json",
        &json!([
            {"id": "wm-1", "status": "open", "updated_at": "2026-11-22T18:40:00Z",
             "metadata": {"weforge.policy.moved": "implement:down,review:up"}},
        ]),
    );
    store.answers(
        "comments-wm-1.json",
        &json!([
            comment(
                "wm-1",
                "2026-11-22T18:20:00Z",
                "Moved: implement down: a rename only"
            ),
            comment(
                "wm-1",
                "2026-11-22T18:20:00Z",
                "Moved: review up: security-sensitive"
            ),
        ]),
    );

    assert_eq!(
        store.lines(),
        [
            "move: implement up 2026-11-22T18:00:00Z gc-1 closed: the plan touches three crates",
            "ended: gc-1 closed merged abc123 rounds 2 parks 1",
            "move: implement down 2026-11-22T18:20:00Z wm-1 open: a rename only",
            "move: review up 2026-11-22T18:20:00Z wm-1 open: security-sensitive",
            "ended: wm-1 open merged none rounds none parks 0",
            "moves: 3: implement down 1, implement up 1, review up 1",
        ]
    );
}

#[test]
fn moves_ends_with_a_count_of_the_files_and_the_beads_moves_by_kind_and_direction() {
    let store = Store::new();
    record::make(
        &store.state(),
        "implement",
        Move::Up,
        "extra complexity",
        "claude",
        at("2026-11-22T19:00:00Z"),
    )
    .unwrap();
    store.answers(
        "city-beads.json",
        &json!([
            {"id": "gc-1", "status": "open",
             "metadata": {"weforge.policy.moved": "implement:up"}},
            {"id": "gc-2", "status": "open",
             "metadata": {"weforge.policy.moved": "implement:down"}},
        ]),
    );
    store.answers(
        "comments-gc-1.json",
        &json!([comment(
            "gc-1",
            "2026-11-22T18:00:00Z",
            "Policy move: implement one tier up: one"
        )]),
    );
    store.answers(
        "comments-gc-2.json",
        &json!([comment(
            "gc-2",
            "2026-11-22T18:10:00Z",
            "Policy move: implement one tier down: two"
        )]),
    );

    let lines = store.lines();
    assert_eq!(
        lines.last().map(String::as_str),
        Some("moves: 3: implement down 1, implement up 2")
    );
}

#[test]
fn moves_with_none_made_says_so() {
    assert_eq!(Store::new().lines(), ["moves: 0"]);
}
