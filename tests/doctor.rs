//! The pack's doctor check: the WeForge pack's formulas win in every rig.
mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::{Command, Output};

use serde_json::{Map, Value, json};
use support::Harness;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");
const PACK: &str = "Propose the assembled feature";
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

#[test]
fn the_policy_check_runs_the_program_and_is_declared() {
    for (code, stdout) in [
        (0, "warnings: 0, failures: 0\nlevel\n"),
        (
            1,
            "warnings: 1, failures: 0\nunlisted: extra runs at the research tier\n",
        ),
        (
            2,
            "warnings: 0, failures: 1\nforce: CLAUDE_CODE_SUBAGENT_MODEL_FORCE is set at Providers.claude.env\n",
        ),
    ] {
        let h = Harness::new();
        h.link("weforge-policy");
        let fixture = h.root.path().join("answers.json");
        let answers = json!({serde_json::to_string(&("weforge-policy", ["check", "--city", CITY])).unwrap(): [{"code": code, "stdout": stdout}]});
        fs::write(&fixture, answers.to_string()).unwrap();
        let output = Command::new(PathBuf::from(ROOT).join("doctor/policy/run.sh"))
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
    let directory = PathBuf::from(ROOT).join("doctor/policy");
    for file in ["doctor.toml", "help.md", "run.sh"] {
        assert!(directory.join(file).is_file(), "doctor/policy/{file}");
    }
    let description: toml::Value =
        toml::from_str(&fs::read_to_string(directory.join("doctor.toml")).unwrap()).unwrap();
    assert!(
        description["description"]
            .as_str()
            .is_some_and(|text| !text.is_empty())
    );
}

#[test]
fn the_left_behind_check_errors_warns_and_passes() {
    let counts = |remove, close, record, moved, untracked, left| {
        format!(
            "{remove} would-remove, {close} would-close, {record} would-record, \
             {moved} would-move, {untracked} untracked, {left} left"
        )
    };
    let would = "would-remove: worktree /w/a\nwould-close: part p-1\nleft: branch b: its tip 0123456789ab is not on the default branch\n";
    let cases: [(&str, i64, i32, String, &str); 7] = [
        // Nothing to do: level.
        ("", 0, 0, counts(0, 0, 0, 0, 0, 0), ""),
        // The sweep would remove or close: an error naming each.
        (would, 0, 2, counts(1, 1, 0, 0, 0, 1), would),
        // Litter that shows in a checkout is an error.
        (
            "untracked: /r .gc/session.log\n",
            0,
            2,
            counts(0, 0, 0, 0, 1, 0),
            "untracked: /r .gc/session.log\n",
        ),
        // A merge to record, and a checkout to move, are errors.
        (
            "would-record: part p-2 weforge.close.merged_commit\nwould-move: /r 0123456789ab..ba9876543210\n",
            0,
            2,
            counts(0, 0, 1, 1, 0, 0),
            "would-record: part p-2 weforge.close.merged_commit\nwould-move: /r 0123456789ab..ba9876543210\n",
        ),
        // What the sweep only lists is a warning.
        (
            "left: checkout /r: behind 0123456789ab\nleft: worktree /w/b: an open session names it\n",
            0,
            1,
            counts(0, 0, 0, 0, 0, 2),
            "left: checkout /r: behind 0123456789ab\nleft: worktree /w/b: an open session names it\n",
        ),
        // Lines the check does not count are not details.
        (
            "gone: worktree /w/c\nremoved: branch x\n",
            0,
            0,
            counts(0, 0, 0, 0, 0, 0),
            "",
        ),
        // A sweep that fails is an error, with what it said.
        (
            "",
            1,
            2,
            "weforge-close sweep --dry-run failed for /city".to_string(),
            "",
        ),
    ];
    for (stdout, code, want, first, details) in cases {
        let h = Harness::new();
        h.link("weforge-close");
        let fixture = h.root.path().join("answers.json");
        let answers = json!({serde_json::to_string(&("weforge-close", ["sweep", "--dry-run", "--city", CITY])).unwrap(): [{"code": code, "stdout": stdout}]});
        fs::write(&fixture, answers.to_string()).unwrap();
        let output = Command::new(PathBuf::from(ROOT).join("doctor/left-behind/run.sh"))
            .env_clear()
            .envs(h.env())
            .env("GC_CITY_PATH", CITY)
            .env("STUB_FIXTURE", &fixture)
            .env("STUB_LOG", &h.log)
            .output()
            .unwrap();
        let printed = String::from_utf8_lossy(&output.stdout).into_owned();
        assert_eq!(output.status.code(), Some(want), "{stdout:?}: {printed}");
        assert_eq!(first_line(&output), first, "{stdout:?}: {printed}");
        let rest: String = printed
            .lines()
            .skip(1)
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(rest, details, "{stdout:?}");
    }
    let description: toml::Value = toml::from_str(
        &fs::read_to_string(PathBuf::from(ROOT).join("doctor/left-behind/doctor.toml")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        description["description"].as_str(),
        Some("Nothing merged is left behind in the city or a rig")
    );
}

#[test]
fn the_left_behind_check_says_where_a_slow_sweep_was_when_its_time_ran_out() {
    // The sweep traces what it reads and runs out in the second build: it
    // stops there itself, or stalls in a call it does not bound until the
    // check's backstop, five seconds after its time, ends it.
    let trace = "reading: the city, its rigs, sessions and open work\nreading: the builds\n\
                 reading: the build root-1 of rig\nreading: the build root-2 of rig\n";
    let stopped = json!({"code": 1, "stdout": "gone: worktree /w/a\n", "stderr": format!(
        "{trace}close sweep: out of time after 1s, reading the build root-2 of rig\n")});
    let stalled = json!({"code": 0, "stdout": "gone: worktree /w/a\n", "stderr": trace,
        "sleep_after_secs": 30});
    for answer in [stopped, stalled] {
        let h = Harness::new();
        h.link("weforge-close");
        let fixture = h.root.path().join("answers.json");
        let key = serde_json::to_string(&("weforge-close", ["sweep", "--dry-run", "--city", CITY]))
            .unwrap();
        fs::write(&fixture, json!({key: [answer]}).to_string()).unwrap();
        let started = std::time::Instant::now();
        let output = Command::new(PathBuf::from(ROOT).join("doctor/left-behind/run.sh"))
            .env_clear()
            .envs(h.env())
            .env("GC_CITY_PATH", CITY)
            .env("STUB_FIXTURE", &fixture)
            .env("STUB_LOG", &h.log)
            .env("WEFORGE_LEFT_BEHIND_WITHIN", "1")
            .output()
            .unwrap();
        assert!(started.elapsed() < std::time::Duration::from_secs(20));
        let printed = String::from_utf8_lossy(&output.stdout).into_owned();
        assert_eq!(output.status.code(), Some(2), "{printed}");
        assert_eq!(
            printed,
            "weforge-close sweep --dry-run did not finish within 1s for /city; \
             it was reading the build root-2 of rig \
             (give it longer with WEFORGE_LEFT_BEHIND_WITHIN and --check-timeout)\n"
        );
    }
}

/// A strict process double answers `gc prime`; no live city is read.
struct MayorPrompt {
    h: Harness,
    city: PathBuf,
}

const PROMPT_MARKER: &str = "SYNTHETIC-RENDERED-PROMPT-MARKER";
const SOURCE_MARKER: &str = "SYNTHETIC-TEMPLATE-SOURCE-MARKER";

impl MayorPrompt {
    fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        Self { h, city }
    }

    fn run(&self, stderr: &str, code: i32) -> Output {
        self.answered(PROMPT_MARKER, stderr, code)
    }

    fn answered(&self, stdout: &str, stderr: &str, code: i32) -> Output {
        let city = self.city.to_str().unwrap();
        let args = ["--city", city, "prime", "--strict", "mayor"];
        let answers = self.h.root.path().join("answers.json");
        let mut fixture = Map::new();
        fixture.insert(
            key("gc", &args),
            json!([{
                "stdout": stdout, "stderr": stderr, "code": code,
            }]),
        );
        fs::write(&answers, Value::Object(fixture).to_string()).unwrap();
        Command::new(env!("CARGO_BIN_EXE_weforge-own-pack"))
            .args(["check", "--city", city])
            .current_dir(&self.city)
            .env_clear()
            .envs(self.h.env())
            .env("STUB_FIXTURE", &answers)
            .env("STUB_LOG", &self.h.log)
            .output()
            .unwrap()
    }
}

fn printed(out: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

#[test]
fn a_whole_prompt_passes() {
    let check = MayorPrompt::new();
    let out = check.run("gc prime: prompt budget: raw_bytes=123\n", 0);
    assert_eq!(out.status.code(), Some(0), "{}", printed(&out));
    assert!(!out.stdout.is_empty());
    assert!(out.stderr.is_empty());
    assert!(!printed(&out).contains(PROMPT_MARKER));
    let calls = check.h.calls();
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0]["tool"], "gc");
    assert_eq!(
        calls[0]["argv"],
        json!([
            "--city",
            check.city.to_str().unwrap(),
            "prime",
            "--strict",
            "mayor"
        ])
    );
    assert_eq!(calls[0]["cwd"], check.city.to_str().unwrap());
}

#[test]
fn a_template_that_does_not_parse_fails_naming_its_file() {
    let out = MayorPrompt::new().run(
        "gc: shared template \"charter.template.md\": template: prompt:1: missing value for if\n",
        0,
    );
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(
        text.contains("template does not parse: charter.template.md"),
        "{text}"
    );
}

#[test]
fn a_render_that_fails_fails_naming_the_templates() {
    let error = "gc: prompt template \"/prompt.template.md\": template: prompt:169:13: executing \"weforge-method-mayor\" at <templateFirst . \"strategy-tool\">: error calling templateFirst: template: prompt:1:52: executing \"strategy-tool\" at <{{template \"no-such-template\" .}}>: template \"no-such-template\" not defined\n";
    let out = MayorPrompt::new().run(error, 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    for name in ["executing weforge-method-mayor", "executing strategy-tool"] {
        assert!(text.contains(name), "missing {name}: {text}");
    }
}

#[test]
fn no_template_text_is_printed() {
    for diagnostic in [
        format!(
            "gc: shared template \"charter.template.md\": template: prompt:1: {SOURCE_MARKER}\n"
        ),
        format!(
            "gc: prompt template \"/prompt.template.md\": template: prompt:1: executing \"strategy-tool\" at <{SOURCE_MARKER}>: error\n"
        ),
        format!(
            "gc: prompt template \"/prompt.template.md\": template: prompt:1: {SOURCE_MARKER}\n"
        ),
        format!(
            "gc: prompt template \"/prompt.template.md\": template: prompt:1:9: executing \"prompt\" at <print `executing \"{SOURCE_MARKER}\"`>: error\n"
        ),
    ] {
        let check = MayorPrompt::new();
        let out = check.run(&diagnostic, 0);
        let text = printed(&out);
        assert_eq!(out.status.code(), Some(2), "{text}");
        assert!(!text.contains(SOURCE_MARKER), "{text}");
        assert!(!text.contains(PROMPT_MARKER), "{text}");
    }
}

#[test]
fn an_appended_fragment_that_fails_is_named_without_its_source() {
    for (diagnostic, named) in [
        (
            "gc: inject_fragment \"owner-rules\": template not found\n".to_owned(),
            "owner-rules",
        ),
        // Go's %q escapes a quote, and a name may be empty.
        (
            "gc: inject_fragment \"a\\\"b\": template not found\n".to_owned(),
            "a\\\"b",
        ),
        (
            "gc: inject_fragment \"\": template not found\n".to_owned(),
            "not found",
        ),
        (
            format!("gc: inject_fragment \"strategy-tool\": template: prompt:1: {SOURCE_MARKER}\n"),
            "strategy-tool",
        ),
    ] {
        let check = MayorPrompt::new();
        let out = check.run(&diagnostic, 0);
        let text = printed(&out);
        assert_eq!(out.status.code(), Some(2), "{text}");
        assert!(text.contains(named), "{text}");
        assert!(!text.contains(SOURCE_MARKER), "{text}");
    }
}

#[test]
fn an_empty_prompt_is_an_incomplete_check() {
    let check = MayorPrompt::new();
    let out = check.answered("", "", 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
}

#[test]
fn a_failing_gc_prime_fails_without_printing_what_it_said() {
    let out = MayorPrompt::new().run(&format!("gc: {SOURCE_MARKER}\n"), 1);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(
        !text.contains(SOURCE_MARKER) && !text.contains(PROMPT_MARKER),
        "{text}"
    );
}

#[test]
fn the_mayor_prompt_wrapper_forwards_the_city_output_and_status() {
    for code in [0, 2] {
        let h = Harness::new();
        h.link("weforge-own-pack");
        let fixture = h.root.path().join("answers.json");
        let answers = json!({key("weforge-own-pack", &["check", "--city", CITY]): [
            {"stdout": "synthetic-check-result\n", "code": code}
        ]});
        fs::write(&fixture, answers.to_string()).unwrap();
        let out = Command::new(PathBuf::from(ROOT).join("doctor/mayor-prompt/run.sh"))
            .env_clear()
            .envs(h.env())
            .env("GC_CITY_PATH", CITY)
            .env("STUB_FIXTURE", fixture)
            .env("STUB_LOG", &h.log)
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(code));
        assert_eq!(out.stdout, b"synthetic-check-result\n");
        assert!(out.stderr.is_empty());
    }
    let declaration: toml::Value = toml::from_str(
        &fs::read_to_string(PathBuf::from(ROOT).join("doctor/mayor-prompt/doctor.toml")).unwrap(),
    )
    .unwrap();
    assert!(
        declaration["description"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty())
    );
}

#[test]
fn a_nonzero_template_failure_does_not_print_source_text() {
    let check = MayorPrompt::new();
    let error = format!(
        "gc: prompt template \"/prompt.template.md\": template: prompt:1: executing \"strategy-tool\" at <{SOURCE_MARKER}>: error\n"
    );
    let out = check.run(&error, 1);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(text.contains("/prompt.template.md"));
    assert!(
        !text.contains(SOURCE_MARKER) && !text.contains(PROMPT_MARKER),
        "{text}"
    );
}

#[test]
fn settings_valid_reports_an_invalid_file_as_an_error() {
    let built = PathBuf::from(env!("CARGO_BIN_EXE_weforge-settings"));
    let path = format!(
        "{}:{}",
        built.parent().unwrap().display(),
        std::env::var("PATH").unwrap_or_default()
    );
    let city = tempfile::tempdir().unwrap();
    let check = || {
        Command::new(PathBuf::from(ROOT).join("doctor/settings-valid/run.sh"))
            .env_clear()
            .env("PATH", &path)
            .env("GC_CITY_PATH", city.path())
            .output()
            .unwrap()
    };
    assert_eq!(check().status.code(), Some(0), "no file");
    let file = city.path().join("weforge.toml");
    fs::write(&file, "[autonomy]\nmerge = \"factory\"\n").unwrap();
    assert_eq!(check().status.code(), Some(0), "a valid file");
    fs::write(&file, "[autonomy]\nmrege = \"factory\"\n").unwrap();
    let out = check();
    assert_eq!(out.status.code(), Some(2));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        first_line(&out).contains("weforge.toml is invalid"),
        "{stdout}"
    );
    assert!(stdout.contains("[autonomy] mrege"), "{stdout}");
}

/// A city for the feature-type check.
struct City {
    h: Harness,
    city: PathBuf,
}

impl City {
    fn new() -> Self {
        let h = Harness::new();
        symlink(
            env!("CARGO_BIN_EXE_weforge-settings"),
            h.bin.join("weforge-settings"),
        )
        .unwrap();
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        Self { h, city }
    }

    /// The feature-type check against `gc`'s double: the city `mine` and the
    /// rig `alpha`, each listing the given beads.
    fn features(&self, city: Value, rig: Value) -> (i32, String) {
        if !self.h.bin.join("gc").exists() {
            self.h.link("gc");
        }
        let path = self.city.to_str().unwrap();
        let rigs = json!({"ok": true, "rigs": [
            {"name": "mine", "path": path, "hq": true},
            {"name": "alpha", "path": "/src/alpha", "hq": false},
        ]});
        let list = ["list", "--type", "feature", "--all", "--json", "-n", "0"];
        let mut in_city = vec!["--city", path, "bd"];
        in_city.extend(list);
        let mut in_rig = vec!["--city", path, "bd", "--rig", "alpha"];
        in_rig.extend(list);
        let mut fixture = Map::new();
        fixture.insert(
            key("gc", &["--city", path, "rig", "list", "--json"]),
            json!([{"stdout": rigs.to_string()}]),
        );
        fixture.insert(key("gc", &in_city), json!([city]));
        fixture.insert(key("gc", &in_rig), json!([rig]));
        let answers = self.h.root.path().join("answers.json");
        fs::write(&answers, Value::Object(fixture).to_string()).unwrap();
        let out = Command::new(PathBuf::from(ROOT).join("doctor/feature-type/run.sh"))
            .env_clear()
            .envs(self.h.env())
            .env("GC_CITY_PATH", &self.city)
            .env("STUB_FIXTURE", &answers)
            .env("STUB_LOG", &self.h.log)
            .output()
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
    }
}

fn beads(rows: &[(&str, &str)]) -> Value {
    let rows: Vec<Value> = rows
        .iter()
        .map(|(id, kind)| json!({"id": id, "issue_type": kind, "status": "open"}))
        .collect();
    json!({"stdout": Value::Array(rows).to_string()})
}

#[test]
fn a_feature_typed_bead_is_named_and_an_epic_is_not() {
    let directory = PathBuf::from(ROOT).join("doctor/feature-type");
    for file in ["doctor.toml", "help.md", "run.sh"] {
        assert!(directory.join(file).is_file(), "{file}");
    }
    let doctor: toml::Table =
        toml::from_str(&fs::read_to_string(directory.join("doctor.toml")).unwrap()).unwrap();
    assert_eq!(
        doctor["description"].as_str(),
        Some("No scope holds a bead of type feature")
    );

    let city = City::new();
    let (code, printed) = city.features(beads(&[]), beads(&[("al-2", "epic")]));
    assert_eq!(code, 0, "{printed}");
    assert_eq!(printed, "no scope holds a bead of type feature\n");

    let city = City::new();
    let (code, printed) = city.features(
        beads(&[("mi-1", "feature")]),
        beads(&[("al-1", "feature"), ("al-2", "epic")]),
    );
    assert_eq!(code, 1, "{printed}");
    assert_eq!(
        printed,
        "2 beads of type feature\n\
         feature: mine mi-1\n\
         feature: alpha al-1\n\
         A feature's record is an epic; a bead of type feature is work the ready list hands out.\n"
    );
}

#[test]
fn a_scope_that_cannot_be_read_hides_no_other() {
    let failed = json!({"stderr": "gc: no store\n", "code": 1});
    let city = City::new();
    let (code, printed) = city.features(failed.clone(), beads(&[("al-1", "feature")]));
    assert_eq!(code, 1, "{printed}");
    assert!(printed.starts_with("1 bead of type feature\n"), "{printed}");
    assert!(printed.contains("\nunread: mine: "), "{printed}");
    let city = City::new();
    let (code, printed) = city.features(beads(&[]), failed);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.starts_with("weforge-settings feature-type could not run\nunread: alpha: "),
        "{printed}"
    );
}
