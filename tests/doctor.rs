//! The pack's doctor check: the WeForge pack's formulas win in every rig.
mod support;

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PACK: &str = "Propose the assembled change";
const UPSTREAM: &str = "Push branch if authorized";
const CITY: &str = "/city";

fn key(tool: &str, args: &[&str]) -> String {
    serde_json::to_string(&(tool, args)).unwrap()
}

/// Runs the check against rigs of the given names and `publish.push` titles,
/// beside an HQ entry the check must never ask about.
fn run(rigs: &[(&str, &str)]) -> Output {
    let harness = Harness::new();
    harness.link("gc");
    let mut listed = vec![json!({"name": "hq", "path": CITY, "hq": true})];
    listed.extend(
        rigs.iter()
            .map(|(name, _)| json!({"name": name, "path": format!("/src/{name}"), "hq": false})),
    );
    let mut fixture = Map::new();
    let count = listed.len();
    let list = json!({
        "city_name": "scratch", "city_path": CITY, "ok": true, "rigs": listed,
        "schema_version": "1", "summary": {"total": count, "suspended": 0, "running": 1},
    });
    fixture.insert(
        key("gc", &["--city", CITY, "rig", "list", "--json"]),
        json!([{"stdout": list.to_string()}]),
    );
    for (name, title) in rigs {
        let shown = json!({"ok": true, "steps": [
            {"id": "publish", "title": "publish"},
            {"id": "publish.push", "title": title},
        ]});
        fixture.insert(
            key(
                "gc",
                &[
                    "--city", CITY, "formula", "--rig", name, "show", "publish", "--json",
                ],
            ),
            json!([{"stdout": shown.to_string()}]),
        );
    }
    let answers = harness.root.path().join("answers.json");
    fs::write(&answers, Value::Object(fixture).to_string()).unwrap();
    Command::new(PathBuf::from(ROOT).join("doctor/formulas-win/run.sh"))
        .current_dir(ROOT)
        .env_clear()
        .envs(harness.env())
        .env("GC_CITY_PATH", CITY)
        .env("STUB_FIXTURE", &answers)
        .env("STUB_LOG", &harness.log)
        .output()
        .unwrap()
}

/// Runs the check with a verbatim `rig list` answer and no formula answers.
fn run_with_rig_list(answer: Value) -> Output {
    let harness = Harness::new();
    harness.link("gc");
    let mut fixture = Map::new();
    fixture.insert(
        key("gc", &["--city", CITY, "rig", "list", "--json"]),
        json!([answer]),
    );
    let answers = harness.root.path().join("answers.json");
    fs::write(&answers, Value::Object(fixture).to_string()).unwrap();
    Command::new(PathBuf::from(ROOT).join("doctor/formulas-win/run.sh"))
        .current_dir(ROOT)
        .env_clear()
        .envs(harness.env())
        .env("GC_CITY_PATH", CITY)
        .env("STUB_FIXTURE", &answers)
        .env("STUB_LOG", &harness.log)
        .output()
        .unwrap()
}

fn first_line(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .to_string()
}

#[test]
fn unrecognized_rig_list_output_is_an_error() {
    // Pretty-printed, refused, or rig-less output must never read as success.
    let pretty = "{\n  \"ok\": true,\n  \"rigs\": [\n    {\n      \"name\": \"alpha\",\n      \"hq\": false\n    }\n  ]\n}\n";
    let shapeless = "{\"ok\":true,\"rigs\":[{\"total\":1}],\"summary\":{\"total\":1}}";
    for stdout in [
        pretty,
        "{\"ok\":false,\"error\":\"no city\"}",
        "",
        shapeless,
    ] {
        let out = run_with_rig_list(json!({"stdout": stdout}));
        assert_eq!(
            out.status.code(),
            Some(2),
            "{stdout:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        let first = first_line(&out);
        assert!(
            first.starts_with("unrecognized gc rig list output"),
            "{stdout:?}: {first}"
        );
    }
}

#[test]
fn a_failed_rig_list_is_an_error() {
    let out = run_with_rig_list(json!({"stdout": "", "stderr": "gc: no such city\n", "code": 1}));
    assert_eq!(out.status.code(), Some(2));
    assert!(
        first_line(&out).starts_with("gc rig list failed"),
        "{}",
        first_line(&out)
    );
}

#[test]
fn a_city_without_rigs_is_ok_and_says_so() {
    // gc 1.5.1 lists the city's own HQ entry even before the first rig is added.
    let hq_only = "{\"city_name\":\"scratch\",\"city_path\":\"/city\",\"ok\":true,\"rigs\":[{\"name\":\"scratch\",\"path\":\"/city\",\"prefix\":\"sc\",\"hq\":true,\"suspended\":false,\"running\":true,\"beads\":\"initialized\"}],\"schema_version\":\"1\",\"summary\":{\"total\":1,\"suspended\":0,\"running\":1}}";
    let out = run_with_rig_list(json!({"stdout": hq_only}));
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        first_line(&out),
        "the WeForge pack's formulas win in every rig (0 rigs)"
    );
}

#[test]
fn every_rig_resolving_the_packs_publish_is_ok() {
    let out = run(&[("alpha", PACK), ("beta", PACK)]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        first_line(&out),
        "the WeForge pack's formulas win in every rig (2 rigs)"
    );
}

#[test]
fn a_rig_resolving_upstreams_publish_is_an_error_naming_the_rig() {
    let out = run(&[("alpha", PACK), ("beta", UPSTREAM)]);
    assert_eq!(
        out.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let first = stdout.lines().next().unwrap_or_default();
    assert!(
        first.contains("beta") && !first.contains("alpha"),
        "{first}"
    );
    assert!(stdout.contains("[rigs.imports.weforge-method]"), "{stdout}");
}

#[test]
fn the_check_is_declared_with_a_description() {
    let text =
        fs::read_to_string(PathBuf::from(ROOT).join("doctor/formulas-win/doctor.toml")).unwrap();
    assert!(text.contains("description = \""));
}

#[test]
fn the_models_current_check_warns_and_passes() {
    for (code, stdout) in [
        (0, "0 newer, 0 unknown, 0 stale, 0 unreadable\nlevel\n"),
        (
            1,
            "1 newer, 0 unknown, 0 stale, 0 unreadable\nnewer: codex sol gpt-6.2-sol than gpt-6.1-sol\n",
        ),
        (2, "0 newer, 0 unknown, 0 stale, 3 unreadable\n"),
    ] {
        let h = Harness::new();
        h.link("weforge-capacity");
        let fixture = h.root.path().join("answers.json");
        let answers = json!({serde_json::to_string(&("weforge-capacity", ["models", "--city", CITY])).unwrap(): [{"code": code, "stdout": stdout}]});
        fs::write(&fixture, answers.to_string()).unwrap();
        let output = Command::new(PathBuf::from(ROOT).join("doctor/models-current/run.sh"))
            .env_clear()
            .envs(h.env())
            .env("GC_CITY_PATH", CITY)
            .env("STUB_FIXTURE", &fixture)
            .env("STUB_LOG", &h.log)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(code));
        assert_eq!(String::from_utf8_lossy(&output.stdout), stdout);
        assert!(output.stderr.is_empty());
    }
    let description: toml::Value = toml::from_str(
        &fs::read_to_string(PathBuf::from(ROOT).join("doctor/models-current/doctor.toml")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        description["description"].as_str(),
        Some(
            "The city's table names each family's newest model, and the city runs none it does not name"
        )
    );
}
