//! The Superpowers integration's doctor check: in every rig the compiled
//! Superpowers formulas carry the shadow's check paths and the continuation
//! resolves.
mod support;

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const CITY: &str = "/city";
const CONTINUATION: &str = "superpowers-build-from-convoy";
const SHADOWED: [&str; 4] = [
    "superpowers-development",
    "superpowers-development-item",
    "superpowers-code-review",
    "superpowers-task-review",
];
const ASSET: &str = "/cache/gascity/assets/scripts/checks/build-artifact-valid.sh";
const UPSTREAM: &str = ".gc/scripts/checks/build-artifact-valid.sh";
const PROSE: &str =
    "Gates its steps on .gc/scripts/checks/<script>, relative to the work directory.";

/// What `gc formula show <name> --json` answers for one formula in one rig.
#[derive(Clone, Copy)]
enum Shown {
    /// Resolves, with the check path through the gascity pack's assets.
    Shadowed,
    /// Resolves, with upstream's `.gc/scripts/checks/` path.
    Upstream,
    /// Resolves with the shadow's path, and the description names the
    /// upstream `.gc/scripts/checks/` directory, in prose.
    ShadowedWithProse,
    /// Resolves, with no check path at all.
    Unchecked,
    /// Does not resolve: `gc` exits 1.
    Missing,
}

fn key(tool: &str, args: &[&str]) -> String {
    serde_json::to_string(&(tool, args)).unwrap()
}

fn formula_answer(name: &str, shown: Shown) -> Value {
    let (description, path) = match shown {
        Shown::Shadowed => ("A formula.", Some(ASSET)),
        Shown::Upstream => ("A formula.", Some(UPSTREAM)),
        Shown::ShadowedWithProse => (PROSE, Some(ASSET)),
        Shown::Unchecked => ("A formula.", None),
        Shown::Missing => {
            return json!({"stdout": "", "stderr": format!("gc: formula {name} not found\n"), "code": 1});
        }
    };
    let mut step = Map::new();
    step.insert("id".into(), json!("implement"));
    if let Some(path) = path {
        step.insert("metadata".into(), json!({"gc.check_path": path}));
    }
    let shown = json!({"ok": true, "name": name, "description": description, "steps": [step]});
    json!({"stdout": shown.to_string()})
}

/// A rig of the city: its name, how each shadowed formula resolves and how the
/// continuation does.
struct Rig {
    name: &'static str,
    shadowed: [Shown; 4],
    continuation: Shown,
}

impl Rig {
    fn winning(name: &'static str) -> Rig {
        Rig {
            name,
            shadowed: [Shown::Shadowed; 4],
            continuation: Shown::Shadowed,
        }
    }
}

fn check() -> PathBuf {
    PathBuf::from(ROOT).join("methodologies/superpowers/doctor/formulas-win/run.sh")
}

fn run_fixture(fixture: Map<String, Value>) -> Output {
    let harness = Harness::new();
    harness.link("gc");
    let answers = harness.root.path().join("answers.json");
    fs::write(&answers, Value::Object(fixture).to_string()).unwrap();
    Command::new(check())
        .current_dir(ROOT)
        .env_clear()
        .envs(harness.env())
        .env("GC_CITY_PATH", CITY)
        .env("STUB_FIXTURE", &answers)
        .env("STUB_LOG", &harness.log)
        .output()
        .unwrap()
}

/// Runs the check against the given rigs, beside an HQ entry the check must
/// never ask about.
fn run(rigs: &[Rig]) -> Output {
    let mut listed = vec![json!({"name": "hq", "path": CITY, "hq": true})];
    listed.extend(
        rigs.iter().map(
            |rig| json!({"name": rig.name, "path": format!("/src/{}", rig.name), "hq": false}),
        ),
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
    for rig in rigs {
        let formulas = SHADOWED
            .iter()
            .copied()
            .zip(rig.shadowed)
            .chain([(CONTINUATION, rig.continuation)]);
        for (formula, shown) in formulas {
            fixture.insert(
                key(
                    "gc",
                    &[
                        "--city", CITY, "formula", "--rig", rig.name, "show", formula, "--json",
                    ],
                ),
                json!([formula_answer(formula, shown)]),
            );
        }
    }
    run_fixture(fixture)
}

/// Runs the check with a verbatim `rig list` answer and no formula answers.
fn run_with_rig_list(answer: Value) -> Output {
    let mut fixture = Map::new();
    fixture.insert(
        key("gc", &["--city", CITY, "rig", "list", "--json"]),
        json!([answer]),
    );
    run_fixture(fixture)
}

fn first_line(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .unwrap_or_default()
        .to_string()
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn assert_exit(out: &Output, code: i32) {
    assert_eq!(
        out.status.code(),
        Some(code),
        "{}{}",
        stdout(out),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn unrecognized_rig_list_output_is_an_error() {
    // Pretty-printed, refused, or rig-less output must never read as success.
    let pretty = "{\n  \"ok\": true,\n  \"rigs\": [\n    {\n      \"name\": \"alpha\",\n      \"hq\": false\n    }\n  ]\n}\n";
    let shapeless = "{\"ok\":true,\"rigs\":[{\"total\":1}],\"summary\":{\"total\":1}}";
    for output in [
        pretty,
        "{\"ok\":false,\"error\":\"no city\"}",
        "",
        shapeless,
    ] {
        let out = run_with_rig_list(json!({"stdout": output}));
        assert_exit(&out, 2);
        let first = first_line(&out);
        assert!(
            first.starts_with("unrecognized gc rig list output"),
            "{output:?}: {first}"
        );
    }
}

#[test]
fn a_failed_rig_list_is_an_error() {
    let out = run_with_rig_list(json!({"stdout": "", "stderr": "gc: no such city\n", "code": 1}));
    assert_exit(&out, 2);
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
    assert_exit(&out, 0);
    assert_eq!(
        first_line(&out),
        "the Superpowers integration's formulas win in every rig (0 rigs)"
    );
}

#[test]
fn every_rig_compiling_the_shadow_and_the_continuation_is_ok() {
    let out = run(&[Rig::winning("alpha"), Rig::winning("beta")]);
    assert_exit(&out, 0);
    assert_eq!(
        first_line(&out),
        "the Superpowers integration's formulas win in every rig (2 rigs)"
    );
}

#[test]
fn a_description_naming_the_directory_only_in_prose_passes() {
    let rig = Rig {
        name: "alpha",
        shadowed: [Shown::ShadowedWithProse; 4],
        continuation: Shown::Shadowed,
    };
    let out = run(&[rig]);
    assert_exit(&out, 0);
    assert_eq!(
        first_line(&out),
        "the Superpowers integration's formulas win in every rig (1 rigs)"
    );
}

#[test]
fn a_rig_resolving_upstreams_check_path_is_an_error_naming_the_rig_and_formula() {
    let beta = Rig {
        name: "beta",
        shadowed: [
            Shown::Shadowed,
            Shown::Shadowed,
            Shown::Upstream,
            Shown::Shadowed,
        ],
        continuation: Shown::Shadowed,
    };
    let out = run(&[Rig::winning("alpha"), beta]);
    assert_exit(&out, 2);
    let text = stdout(&out);
    let mut lines = text.lines();
    let first = lines.next().unwrap_or_default();
    let second = lines.next().unwrap_or_default();
    assert!(first.contains("beta") && !first.contains("alpha"), "{text}");
    assert!(
        second.contains("beta")
            && second.contains("superpowers-code-review")
            && !second.contains("alpha"),
        "{text}"
    );
    assert!(
        text.contains("[rigs.imports.weforge-superpowers]"),
        "{text}"
    );
    assert!(
        text.contains("[defaults.rig.imports.weforge-superpowers]"),
        "{text}"
    );
    assert!(text.contains("docs/delivery.md"), "{text}");
}

#[test]
fn a_formula_without_a_check_path_through_the_assets_is_an_error() {
    let rig = Rig {
        name: "alpha",
        shadowed: [
            Shown::Unchecked,
            Shown::Shadowed,
            Shown::Shadowed,
            Shown::Shadowed,
        ],
        continuation: Shown::Shadowed,
    };
    let out = run(&[rig]);
    assert_exit(&out, 2);
    let text = stdout(&out);
    assert!(
        text.contains("alpha") && text.contains("superpowers-development"),
        "{text}"
    );
}

#[test]
fn a_formula_that_does_not_resolve_is_an_error() {
    let rig = Rig {
        name: "alpha",
        shadowed: [
            Shown::Shadowed,
            Shown::Missing,
            Shown::Shadowed,
            Shown::Shadowed,
        ],
        continuation: Shown::Shadowed,
    };
    let out = run(&[rig]);
    assert_exit(&out, 2);
    let text = stdout(&out);
    assert!(
        text.contains("alpha") && text.contains("superpowers-development-item"),
        "{text}"
    );
}

#[test]
fn a_rig_without_the_continuation_is_an_error_naming_it() {
    let beta = Rig {
        continuation: Shown::Missing,
        ..Rig::winning("beta")
    };
    let out = run(&[Rig::winning("alpha"), beta]);
    assert_exit(&out, 2);
    let text = stdout(&out);
    let first = text.lines().next().unwrap_or_default();
    assert!(
        first.contains("beta") && first.contains(CONTINUATION) && !first.contains("alpha"),
        "{text}"
    );
}

#[test]
fn the_check_is_declared_with_a_description() {
    let text = fs::read_to_string(
        PathBuf::from(ROOT).join("methodologies/superpowers/doctor/formulas-win/doctor.toml"),
    )
    .unwrap();
    assert!(
        text.contains("description = \"The Superpowers integration's formulas win in every rig\"")
    );
}
