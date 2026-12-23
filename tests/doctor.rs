//! The pack's doctor check: the WeForge pack's formulas win in every rig.
mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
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
fn the_policy_audit_check_warns_with_the_findings_and_is_level_without() {
    let finding =
        "finding: a/b-1 above its model let through as implement ran claude-opus-test@high";
    let person = "person: a/b-2 changed to claude-opus-test";
    let unread = "unread: a/b-3";
    // The audit exits 0 whatever it finds; the check reads its lines.
    for (code, stdout, want, first, rest) in [
        (
            0,
            "audit: 0 findings, 0 person, 0 unread\n".to_owned(),
            0,
            "audit: 0 findings, 0 person, 0 unread",
            "",
        ),
        // A city with no policy: the audit's one line is the first, and level.
        (
            0,
            "the city has no policy yet: capacity.toml is in today's shape\n".to_owned(),
            0,
            "the city has no policy yet: capacity.toml is in today's shape",
            "",
        ),
        // A person's change and an unread session are not findings.
        (
            0,
            format!("{person}\n{unread}\naudit: 0 findings, 1 person, 1 unread\n"),
            0,
            "audit: 0 findings, 1 person, 1 unread",
            "",
        ),
        (
            0,
            format!("{finding}\n{person}\naudit: 1 findings, 1 person, 0 unread\n"),
            1,
            "audit: 1 findings, 1 person, 0 unread",
            &format!("{finding}\n"),
        ),
        (
            1,
            "policy: no sessions\n".to_owned(),
            2,
            "weforge-policy audit failed for /city",
            "policy: no sessions\n",
        ),
    ] {
        let h = Harness::new();
        h.link("weforge-policy");
        let fixture = h.root.path().join("answers.json");
        let args = ["audit", "--since", "1d", "--city", CITY];
        let answers = json!({serde_json::to_string(&("weforge-policy", args)).unwrap(): [{"code": code, "stdout": stdout}]});
        fs::write(&fixture, answers.to_string()).unwrap();
        let output = Command::new(PathBuf::from(ROOT).join("doctor/policy-audit/run.sh"))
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
        let tail: String = printed
            .lines()
            .skip(1)
            .map(|line| format!("{line}\n"))
            .collect();
        assert_eq!(tail, rest, "{stdout:?}");
    }
    let directory = PathBuf::from(ROOT).join("doctor/policy-audit");
    for file in ["doctor.toml", "help.md", "run.sh"] {
        assert!(directory.join(file).is_file(), "doctor/policy-audit/{file}");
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

/// Synthetic packs and a strict process double; no live city is read.
struct MayorPrompt {
    h: Harness,
    city: PathBuf,
    factory: PathBuf,
    factory_pack: PathBuf,
    own_pack: PathBuf,
}

const PROMPT_MARKER: &str = "SYNTHETIC-RENDERED-PROMPT-MARKER";
const SOURCE_MARKER: &str = "SYNTHETIC-TEMPLATE-SOURCE-MARKER";

impl MayorPrompt {
    fn new() -> Self {
        let h = Harness::new();
        h.link("gc");
        let city = h.root.path().join("city");
        let factory = h.root.path().join("installed-factory");
        let factory_pack = factory.join("packs/method");
        let own_pack = city.join("own");
        for pack in [&factory_pack, &own_pack] {
            fs::create_dir_all(pack).unwrap();
            fs::write(
                pack.join("pack.toml"),
                "[pack]\nname = 'fixture'\nschema = 2\n",
            )
            .unwrap();
        }
        std::os::unix::fs::symlink(&factory, city.join("factory")).unwrap();
        let check = Self {
            h,
            city,
            factory,
            factory_pack,
            own_pack,
        };
        check.import_owner(true);
        check.write(
            &check.factory_pack,
            "template-fragments/method.template.md",
            "{{ define \"weforge-method-mayor\" }}factory-content{{ end }}\n",
        );
        check.write(
            &check.factory_pack,
            "agents/mayor/prompt.template.md",
            "{{ template \"weforge-method-mayor\" . }}\n",
        );
        check.write(
            &check.own_pack,
            "template-fragments/own.template.md",
            "{{ define \"mayor-charter\" }}owner-content{{ end }}\n\
             {{ define \"strategy-tool\" }}entry-content{{ end }}\n",
        );
        check
    }

    fn write(&self, root: &std::path::Path, file: &str, text: &str) {
        let path = root.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn import_owner(&self, owner: bool) {
        let imports = if owner {
            "[imports.zz-own]\nsource = 'own'\n"
        } else {
            ""
        };
        self.write(
            &self.city,
            "pack.toml",
            &format!(
                "[pack]\nname = 'fixture-city'\nschema = 2\n\
             [imports.method]\nsource = 'factory/packs/method'\n{imports}"
            ),
        );
    }

    fn fixture(&self, name: &str, file: &str) {
        let root = PathBuf::from(ROOT)
            .join("tests/fixtures/own-pack")
            .join(name);
        let text = fs::read_to_string(root.join("template-fragments").join(file)).unwrap();
        self.write(&self.own_pack, &format!("template-fragments/{file}"), &text);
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
    assert!(!printed(&out).contains("not compared"), "{}", printed(&out));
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
fn a_template_that_does_not_parse_fails_naming_its_pack_and_file() {
    let check = MayorPrompt::new();
    check.fixture("noparse", "charter.template.md");
    let out = check.run(
        "gc: shared template \"charter.template.md\": template: prompt:1: missing value for if\n",
        0,
    );
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(
        text.contains("zz-own") && text.contains("charter.template.md"),
        "{text}"
    );
}

#[test]
fn a_render_that_fails_fails_naming_the_templates() {
    let check = MayorPrompt::new();
    check.fixture("norender", "strategy.template.md");
    let error = format!(
        "gc: prompt template {:?}: template: prompt:169:13: executing \"weforge-method-mayor\" at <templateFirst . \"strategy-tool\">: error calling templateFirst: template: prompt:1:52: executing \"strategy-tool\" at <{{{{template \"no-such-template\" .}}}}>: template \"no-such-template\" not defined\n",
        check.factory_pack.join("agents/mayor/prompt.template.md")
    );
    let out = check.run(&error, 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    for name in [
        "executing weforge-method-mayor (method)",
        "executing strategy-tool (zz-own)",
    ] {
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
    ] {
        let check = MayorPrompt::new();
        check.fixture("noparse", "charter.template.md");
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
            "strategy-tool (zz-own)",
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
fn a_template_that_reads_a_value_only_a_start_sets_is_named_as_unchecked() {
    let check = MayorPrompt::new();
    check.write(
        &check.own_pack,
        "template-fragments/own.template.md",
        "{{ define \"strategy-tool\" }}{{ if .WorkDir }}{{ template \"missing\" . }}{{ end }}x{{ end }}\n\
         {{ define \"other\" }}{{ .DefaultBranch }}{{ end }}\n\
         A sentence that says .Branch outside an action.\n",
    );
    let out = check.run("", 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(1), "{text}");
    for name in ["zz-own", "own.template.md", ".WorkDir"] {
        assert!(text.contains(name), "missing {name}: {text}");
    }
    assert!(!text.contains(".Branch"), "{text}");
    // gc prime fills the default branch, so it is not among them.
    assert!(!text.contains(".DefaultBranch"), "{text}");
}

#[test]
fn a_shared_name_warns_naming_both_bindings() {
    let check = MayorPrompt::new();
    check.fixture("collide", "method.template.md");
    let out = check.run("", 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("zz-own defines weforge-method-mayor, which method defines"),
        "{text}"
    );
}

#[test]
fn a_factory_whose_packs_are_a_link_is_still_the_factory_s() {
    let check = MayorPrompt::new();
    let store = check.h.root.path().join("store-packs");
    fs::rename(check.factory.join("packs"), &store).unwrap();
    std::os::unix::fs::symlink(&store, check.factory.join("packs")).unwrap();
    check.fixture("collide", "method.template.md");
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(1), "{}", printed(&out));
    assert!(printed(&out).contains("zz-own"));
}

#[test]
fn a_block_is_a_definition() {
    let check = MayorPrompt::new();
    check.write(
        &check.own_pack,
        "template-fragments/block.template.md",
        "{{- block \"weforge-method-mayor\" . -}}fixture{{- end -}}",
    );
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(1), "{}", printed(&out));
    assert!(printed(&out).contains("weforge-method-mayor"));
}

#[test]
fn a_file_s_base_name_is_found_in_the_city_s_own_and_the_prompt_s_directories() {
    for (root, directory, binding) in [
        ("city", "template-fragments", "city"),
        ("city", "prompts/shared", "city"),
        ("factory", "agents/mayor/shared", "method"),
        ("factory", "agents/mayor/template-fragments", "method"),
    ] {
        let check = MayorPrompt::new();
        let root = if root == "city" {
            &check.city
        } else {
            &check.factory_pack
        };
        check.write(root, &format!("{directory}/broken.template.md"), "{{ if }}");
        let out = check.run("gc: shared template \"broken.template.md\": template: prompt:1: missing value for if\n", 0);
        let text = printed(&out);
        assert_eq!(out.status.code(), Some(2), "{text}");
        assert!(
            text.contains(binding) && text.contains("broken.template.md"),
            "{text}"
        );
    }
}

#[test]
fn a_failing_gc_prime_is_named_by_its_first_line() {
    let check = MayorPrompt::new();
    let path = check.city.join("absent/pack.toml");
    let error = format!(
        "gc: open {}: no such file\n{SOURCE_MARKER}\n",
        path.display()
    );
    let out = check.run(&error, 1);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(text.contains(error.lines().next().unwrap()), "{text}");
    assert!(
        !text.contains(SOURCE_MARKER) && !text.contains(PROMPT_MARKER),
        "{text}"
    );
}

#[test]
fn the_four_slots_never_warn() {
    let check = MayorPrompt::new();
    let definitions: String = [
        "mayor-charter",
        "strategy-tool",
        "city-facts",
        "weforge-methodology",
    ]
    .iter()
    .map(|name| format!("{{{{- define \"{name}\" -}}}}fixture{{{{- end -}}}}\n"))
    .collect();
    for pack in [&check.factory_pack, &check.own_pack] {
        check.write(pack, "template-fragments/slots.template.md", &definitions);
    }
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(0), "{}", printed(&out));
}

#[test]
fn the_city_s_own_fragments_are_the_owner_s() {
    let check = MayorPrompt::new();
    check.import_owner(false);
    check.write(
        &check.city,
        "template-fragments/root.template.md",
        "{{ define \"weforge-method-mayor\" }}city-content{{ end }}",
    );
    let out = check.run("", 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("city") && text.contains("method") && text.contains("weforge-method-mayor"),
        "{text}"
    );
}

#[test]
fn a_city_with_no_pack_of_its_owner_s_passes() {
    let check = MayorPrompt::new();
    check.import_owner(false);
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(0), "{}", printed(&out));
    assert!(!printed(&out).contains("zz-own"));
}

#[test]
fn nested_imports_resolve_against_their_importer() {
    let check = MayorPrompt::new();
    check.write(
        &check.own_pack,
        "pack.toml",
        "[pack]\nname = 'owner'\nschema = 2\n[imports.nested]\nsource = 'nested'\n",
    );
    check.write(
        &check.own_pack,
        "nested/pack.toml",
        "[pack]\nname = 'nested'\nschema = 2\n",
    );
    check.write(
        &check.own_pack,
        "nested/prompts/shared/collision.md.tmpl",
        "{{ define \"weforge-method-mayor\" }}fixture{{ end }}",
    );
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(1), "{}", printed(&out));
    assert!(printed(&out).contains("nested"));
}

#[test]
fn ordinary_markdown_is_not_a_shared_template() {
    let check = MayorPrompt::new();
    check.write(
        &check.own_pack,
        "template-fragments/notes.md",
        "{{ define \"weforge-method-mayor\" }}fixture{{ end }}",
    );
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(0), "{}", printed(&out));
}

#[test]
fn a_parse_failure_names_every_pack_with_the_same_file_base_name() {
    let check = MayorPrompt::new();
    for pack in [&check.factory_pack, &check.own_pack] {
        check.write(pack, "template-fragments/broken.template.md", "{{ if }}");
    }
    let out = check.run(
        "gc: shared template \"broken.template.md\": template: prompt:1: missing value for if\n",
        0,
    );
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(2), "{text}");
    assert!(text.contains("zz-own") && text.contains("method"), "{text}");
}

#[test]
fn remote_imports_are_not_opened_as_paths() {
    let check = MayorPrompt::new();
    let path = check.own_pack.join("pack.toml");
    fs::write(path, "[pack]\nname = 'owner'\nschema = 2\n[imports.remote]\nsource = 'https://example.invalid/pack'\n").unwrap();
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(0), "{}", printed(&out));
    assert!(
        printed(&out).contains("shared names not compared with remote imports: remote"),
        "{}",
        printed(&out)
    );
}

#[test]
fn a_city_with_no_factory_directory_says_no_shared_name_was_compared() {
    let check = MayorPrompt::new();
    check.write(
        &check.city,
        "pack.toml",
        "[pack]\nname = 'fixture-city'\nschema = 2\n[imports.zz-own]\nsource = 'own'\n",
    );
    let out = check.run("", 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(0), "{text}");
    assert!(
        text.contains("no pack is imported from the city's factory directory"),
        "{text}"
    );
}

#[test]
fn import_cycles_do_not_recurse_forever() {
    let check = MayorPrompt::new();
    check.write(
        &check.own_pack,
        "pack.toml",
        "[pack]\nname = 'owner'\nschema = 2\n[imports.back]\nsource = '..'\n",
    );
    let out = check.run("", 0);
    assert_eq!(out.status.code(), Some(0), "{}", printed(&out));
}

#[test]
fn the_mayor_prompt_wrapper_forwards_the_city_output_and_status() {
    for code in [0, 1, 2] {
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
fn a_configured_prompt_s_sibling_directories_are_scanned() {
    for directory in ["shared", "template-fragments"] {
        let check = MayorPrompt::new();
        check.write(
            &check.factory_pack,
            "agents/mayor/agent.toml",
            "scope = 'city'\nprompt_template = 'custom/mayor.template.md'\n",
        );
        check.write(&check.factory_pack, "custom/mayor.template.md", "fixture");
        check.write(
            &check.factory_pack,
            &format!("custom/{directory}/custom.template.md"),
            "{{ if }}",
        );
        let out = check.run("gc: shared template \"custom.template.md\": template: prompt:1: missing value for if\n", 0);
        let text = printed(&out);
        assert_eq!(out.status.code(), Some(2), "{text}");
        assert!(
            text.contains("method") && text.contains("custom.template.md"),
            "{text}"
        );
    }
}

#[test]
fn a_city_anchored_prompt_s_fragments_are_the_owner_s() {
    let check = MayorPrompt::new();
    check.write(
        &check.factory_pack,
        "agents/mayor/agent.toml",
        "scope = 'city'\nprompt_template = '//custom/mayor.template.md'\n",
    );
    check.write(&check.city, "custom/mayor.template.md", "fixture");
    check.write(
        &check.city,
        "custom/shared/collision.template.md",
        "{{ define \"weforge-method-mayor\" }}fixture{{ end }}",
    );
    let out = check.run("", 0);
    let text = printed(&out);
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(
        text.contains("city defines weforge-method-mayor, which method defines"),
        "{text}"
    );
}

/// `doctor/upgrade-waits` run in `city`, with `weforge-upgrade` a stand-in
/// that says `said` and ends with `status`.
fn upgrade_waits(city: &Path, said: &str, status: i32) -> Output {
    let bin = city.join("bin");
    fs::create_dir_all(&bin).unwrap();
    support::stand_in(
        &bin.join("weforge-upgrade"),
        &format!(
            "echo \"$@\" >> '{}/ran'\necho '{said}'\nexit {status}\n",
            city.display()
        ),
    );
    Command::new(PathBuf::from(ROOT).join("doctor/upgrade-waits/run.sh"))
        .env_clear()
        .env(
            "PATH",
            format!(
                "{}:{}",
                bin.display(),
                std::env::var("PATH").unwrap_or_default()
            ),
        )
        .env("GC_CITY_PATH", city)
        .output()
        .unwrap()
}

#[test]
fn upgrade_waits_passes_in_a_city_with_no_factory_link() {
    let city = tempfile::tempdir().unwrap();
    let out = upgrade_waits(city.path(), "", 2);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(first_line(&out), "this city runs no installed factory");
    assert!(!city.path().join("ran").exists(), "it ran the program");
}

#[test]
fn upgrade_waits_names_the_case_target_and_since() {
    let city = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink("/nowhere", city.path().join("factory")).unwrap();
    let waits = "waiting: seam at 222222222222 since 2026-11-30T00:00:00Z: ref";
    let out = upgrade_waits(city.path(), waits, 1);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains(waits), "{stdout}");
    assert_eq!(
        fs::read_to_string(city.path().join("ran")).unwrap().trim(),
        "--check"
    );
    assert_eq!(upgrade_waits(city.path(), "", 0).status.code(), Some(0));
    assert_eq!(upgrade_waits(city.path(), "no", 101).status.code(), Some(2));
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

/// The factory's template as the plan's decisions describe it, the one place
/// these tests take it from, so that they can later be pointed at the built
/// template. A city made from it holds the same values written another way, as
/// `gc init --from` rewrites the files it copies.
mod template {
    use std::fs;
    use std::path::Path;

    pub const PROVIDERS: [&str; 2] = ["claude", "codex"];
    pub const RIG_IMPORTS: [(&str, &str); 4] = [
        ("gc", "./factory/packs/gascity/roles"),
        ("superpowers", "./factory/packs/superpowers"),
        ("weforge-method", "./factory/packs/weforge-method"),
        ("weforge-superpowers", "./factory/packs/weforge-superpowers"),
    ];
    pub const PACK_IMPORTS: [(&str, &str); 6] = [
        ("core", "./factory/packs/core"),
        ("bd", "./factory/packs/bd"),
        ("gc", "./factory/packs/gascity"),
        ("superpowers", "./factory/packs/superpowers"),
        ("weforge-method", "./factory/packs/weforge-method"),
        ("weforge-superpowers", "./factory/packs/weforge-superpowers"),
    ];

    /// The `include` list of `provider`'s copy; the first two entries are
    /// WeForge's.
    pub fn include(provider: &str) -> [String; 4] {
        [
            "factory/defaults/city.toml".into(),
            format!("factory/defaults/{provider}.toml"),
            "routes.toml".into(),
            "overrides.toml".into(),
        ]
    }

    pub fn city_toml(provider: &str) -> String {
        let include = include(provider)
            .map(|path| format!("\"{path}\""))
            .join(", ");
        let mut text = format!(
            "include = [{include}]\n\n[workspace]\nprovider = \"{provider}\"\n\n\
             [providers.{provider}]\nbase = \"builtin:{provider}\"\nready_delay_ms = 0\n\n\
             [defaults.rig.imports]\n"
        );
        for (name, source) in RIG_IMPORTS {
            text += &format!("{name} = {{ source = \"{source}\" }}\n");
        }
        text
    }

    pub fn pack_toml() -> String {
        let mut text = "[pack]\nname = \"city\"\nschema = 2\n\n\
                        # An owner's own pack is imported here beside these, by path.\n"
            .to_string();
        for (name, source) in PACK_IMPORTS {
            text += &format!("[imports.{name}]\nsource = \"{source}\"\n");
        }
        text
    }

    /// The installed factory at `factory`: both copies of the template, and
    /// its packs with the prompts that call the slots.
    pub fn install(factory: &Path) {
        for provider in PROVIDERS {
            let copy = factory.join("template").join(provider);
            fs::create_dir_all(&copy).unwrap();
            fs::write(copy.join("city.toml"), city_toml(provider)).unwrap();
            fs::write(copy.join("pack.toml"), pack_toml()).unwrap();
        }
        for (_, source) in PACK_IMPORTS.iter().chain(&RIG_IMPORTS) {
            let pack = factory.join(source.trim_start_matches("./factory/"));
            fs::create_dir_all(&pack).unwrap();
            fs::write(pack.join("pack.toml"), "[pack]\nschema = 2\n").unwrap();
        }
        let mayor = factory.join("packs/weforge-method/agents/mayor");
        fs::create_dir_all(&mayor).unwrap();
        fs::write(
            mayor.join("prompt.template.md"),
            "{{ templateFirst . \"mayor-charter\" }}\n\
             {{/* a comment calls nothing: {{ template \"only-in-a-comment\" . }} */}}\n\
             {{- with $facts := templateFirst . \"city-facts\" }}{{ $facts }}{{ end }}\n\
             {{ templateFirst . (printf \"note-%s\" .ProviderKey) \"weforge-methodology\" }}\n\
             {{ \"{{\" }} templateFirst is text here }}\n\
             {{ template \"weforge-method-mayor\" . }}\n",
        )
        .unwrap();
        let fragments = factory.join("packs/weforge-method/template-fragments");
        fs::create_dir_all(&fragments).unwrap();
        fs::write(
            fragments.join("weforge-method-mayor.template.md"),
            "{{ define \"weforge-method-mayor\" -}}\n\
             {{- $tool := templateFirst . \"strategy-tool\" }}\n\
             {{- end }}\n",
        )
        .unwrap();
    }
}

/// A city made from the template, its `factory` link naming a stand-in
/// installed factory.
struct FactoryCity {
    h: Harness,
    city: PathBuf,
}

impl FactoryCity {
    fn new(provider: &str) -> Self {
        let h = Harness::new();
        symlink(
            env!("CARGO_BIN_EXE_weforge-settings"),
            h.bin.join("weforge-settings"),
        )
        .unwrap();
        let factory = h.root.path().join("installed");
        template::install(&factory);
        let city = h.root.path().join("city");
        fs::create_dir(&city).unwrap();
        symlink(&factory, city.join("factory")).unwrap();
        // `gc init --from` writes the files again: comments are lost, inline
        // tables become tables of their own and the pack takes the city's name.
        let rewritten =
            |text: String| toml::to_string(&text.parse::<toml::Table>().unwrap()).unwrap();
        fs::write(
            city.join("city.toml"),
            rewritten(template::city_toml(provider)),
        )
        .unwrap();
        fs::write(
            city.join("pack.toml"),
            rewritten(template::pack_toml().replace("name = \"city\"", "name = \"mine\"")),
        )
        .unwrap();
        Self { h, city }
    }

    fn write(&self, path: &str, text: &str) {
        let path = self.city.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    /// Set the value at `keys` of one of the city's TOML files.
    fn set(&self, file: &str, keys: &[&str], value: impl Into<toml::Value>) {
        let mut table: toml::Table = fs::read_to_string(self.city.join(file))
            .unwrap()
            .parse()
            .unwrap();
        let (last, parents) = keys.split_last().unwrap();
        let mut at = &mut table;
        for key in parents {
            at = at
                .entry(key.to_string())
                .or_insert_with(|| toml::Value::Table(Default::default()))
                .as_table_mut()
                .unwrap();
        }
        at.insert(last.to_string(), value.into());
        self.write(file, &toml::to_string(&table).unwrap());
    }

    fn command(&self, check: &str) -> Command {
        let mut command = Command::new(
            PathBuf::from(ROOT)
                .join("doctor")
                .join(check)
                .join("run.sh"),
        );
        command
            .env_clear()
            .envs(self.h.env())
            .env("GC_CITY_PATH", &self.city);
        command
    }

    /// The check's exit status and what it printed.
    fn check(&self, check: &str) -> (i32, String) {
        let out = self.command(check).output().unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
        )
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
        let out = self
            .command("feature-type")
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
fn a_city_made_from_the_template_passes_the_remainder() {
    for provider in template::PROVIDERS {
        let (code, printed) = FactoryCity::new(provider).check("factory-remainder");
        assert_eq!(code, 0, "{provider}: {printed}");
        assert_eq!(
            printed,
            "the city's copied lines that are WeForge's match the installed template\n"
        );
    }
}

#[test]
fn a_changed_import_source_is_named() {
    let city = FactoryCity::new("claude");
    city.set(
        "city.toml",
        &["defaults", "rig", "imports", "weforge-method", "source"],
        "../weforge-method",
    );
    city.set("pack.toml", &["imports", "gc", "source"], "./packs/gascity");
    let (code, printed) = city.check("factory-remainder");
    assert_eq!(code, 1, "{printed}");
    assert_eq!(
        printed,
        "2 lines differ from the installed template\n\
         differs: city.toml defaults.rig.imports.weforge-method.source: \
         \"../weforge-method\" is not \"./factory/packs/weforge-method\"\n\
         differs: pack.toml imports.gc.source: \
         \"./packs/gascity\" is not \"./factory/packs/gascity\"\n"
    );

    // A line of WeForge's that the city no longer holds is named too.
    let city = FactoryCity::new("claude");
    city.set(
        "city.toml",
        &["include"],
        vec!["factory/defaults/city.toml"],
    );
    city.write("pack.toml", "[pack]\nname = \"mine\"\nschema = 2\n");
    let (code, printed) = city.check("factory-remainder");
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.starts_with("7 lines differ from the installed template\n"),
        "{printed}"
    );
    assert!(
        printed.contains(
            "\ndiffers: city.toml include[1]: (absent) is not \"factory/defaults/claude.toml\"\n"
        ),
        "{printed}"
    );
    assert!(
        printed.contains(
            "\ndiffers: pack.toml imports.core.source: (absent) is not \"./factory/packs/core\"\n"
        ),
        "{printed}"
    );
}

#[test]
fn a_rig_an_override_an_owner_s_import_and_a_second_provider_s_rows_are_never_named() {
    let city = FactoryCity::new("claude");
    let mut include = template::include("claude").to_vec();
    include.push("mine.toml".into());
    city.set("city.toml", &["include"], include);
    city.set(
        "city.toml",
        &["defaults", "rig", "imports", "mine", "source"],
        "./mine",
    );
    city.set(
        "city.toml",
        &["providers", "codex", "base"],
        "builtin:codex",
    );
    city.set("city.toml", &["providers", "claude", "ready_delay_ms"], 9);
    city.set("city.toml", &["session", "nudge_poll_interval"], "1m");
    let rigged = fs::read_to_string(city.city.join("city.toml")).unwrap()
        + "\n[[rigs]]\nname = \"alpha\"\n[rigs.imports.gc]\nsource = \"./elsewhere\"\n";
    city.write("city.toml", &rigged);
    city.set("pack.toml", &["imports", "mine", "source"], "./mine");
    city.write("overrides.toml", "[daemon]\npatrol_interval = \"5m\"\n");
    city.write("capacity.toml", "[providers.codex]\nweekly = 1\n");
    city.write("routes.toml", "[[patches.agent]]\nname = \"a\"\n");
    city.write("mine.toml", "[orders]\nskip = []\n");
    let (code, printed) = city.check("factory-remainder");
    assert_eq!(code, 0, "{printed}");
}

#[test]
fn an_owner_s_import_is_never_named_by_factory_remainder() {
    for provider in template::PROVIDERS {
        let city = FactoryCity::new(provider);
        let source = city.h.root.path().join("my-pack").display().to_string();
        city.set("pack.toml", &["imports", "own-pack", "source"], source);
        let (code, printed) = city.check("factory-remainder");
        assert_eq!(code, 0, "{provider}: {printed}");
    }
}

#[test]
fn the_codex_copy_is_read_for_a_codex_city() {
    let city = FactoryCity::new("codex");
    let (code, printed) = city.check("factory-remainder");
    assert_eq!(code, 0, "{printed}");
    city.set(
        "city.toml",
        &["include"],
        template::include("claude").to_vec(),
    );
    let (code, printed) = city.check("factory-remainder");
    assert_eq!(code, 1, "{printed}");
    assert_eq!(
        printed,
        "1 line differs from the installed template\n\
         differs: city.toml include[1]: \"factory/defaults/claude.toml\" \
         is not \"factory/defaults/codex.toml\"\n"
    );
    // A provider the template has no copy for.
    city.set("city.toml", &["workspace", "provider"], "gemini");
    let (code, printed) = city.check("factory-remainder");
    assert_eq!(code, 1, "{printed}");
    assert_eq!(
        printed,
        "1 line differs from the installed template\n\
         differs: city.toml workspace.provider: \"gemini\" is not \"claude\" or \"codex\"\n"
    );
}

#[test]
fn no_link_is_named() {
    let city = FactoryCity::new("claude");
    fs::remove_file(city.city.join("factory")).unwrap();
    assert_eq!(
        city.check("factory-remainder"),
        (1, "no factory link\n".to_string())
    );
    // A link to a factory that is gone is no factory either.
    symlink(city.h.root.path().join("gone"), city.city.join("factory")).unwrap();
    assert_eq!(
        city.check("factory-remainder"),
        (1, "no factory link\n".to_string())
    );
    // Nothing says what is called, so the remainder alone warns of the link.
    city.write(
        "template-fragments/facts.template.md",
        "{{ define \"city-facts\" }}x{{ end }}",
    );
    assert_eq!(
        city.check("template-names"),
        (
            0,
            "no factory link: there is no installed prompt to compare with\n".to_string()
        )
    );
}

#[test]
fn a_misspelt_city_facts_is_named_uncalled() {
    let city = FactoryCity::new("claude");
    city.write(
        "template-fragments/facts.template.md",
        "{{- define \"city-fact\" -}}\nOur city.\n{{ template \"city-hosts\" . }}\n{{- end }}\n\
         {{ define \"city-hosts\" }}{{ if .CityRoot }}x{{ end }}{{ end }}\n\
         {{ define \"only-in-a-comment\" }}x{{ end }}\n",
    );
    // A pack the city imports beside the factory's, and one that pack imports.
    city.set("pack.toml", &["imports", "mine", "source"], "../mine");
    city.write("../mine/pack.toml", "[imports.more]\nsource = \"./more\"\n");
    city.write(
        "../mine/more/template-fragments/more.template.md",
        "{{ define \"mayor-charte\" }}x{{ end }}",
    );
    let (code, printed) = city.check("template-names");
    assert_eq!(code, 1, "{printed}");
    let more = city
        .h
        .root
        .path()
        .canonicalize()
        .unwrap()
        .join("mine/more/template-fragments/more.template.md");
    assert_eq!(
        printed,
        format!(
            "4 templates nothing calls\n\
             uncalled: mayor-charte defined in {}\n\
             uncalled: city-fact defined in template-fragments/facts.template.md\n\
             uncalled: city-hosts defined in template-fragments/facts.template.md\n\
             uncalled: only-in-a-comment defined in template-fragments/facts.template.md\n",
            more.display()
        )
    );
}

#[test]
fn a_defined_slot_that_a_prompt_calls_passes() {
    let city = FactoryCity::new("claude");
    city.write(
        "template-fragments/facts.template.md",
        "{{ define \"city-facts\" }}{{ template \"city-hosts\" . }}{{ end }}\n\
         {{ define \"city-hosts\" }}{{ templateFirst . (printf \"hosts-%s\" .ProviderKey) }}{{ end }}\n\
         {{ define \"hosts-codex\" }}x{{ end }}\n\
         {{ define \"weforge-methodology\" }}x{{ end }}\n\
         {{ define \"appended\" }}x{{ end }}\n\
         {{ define \"own-helper\" }}x{{ end }}\n\
         {{ define \"note-claude\" }}x{{ end }}\n",
    );
    city.write(
        "overrides.toml",
        "[[patches.agent]]\nname = \"a\"\nappend_fragments = [\"appended\"]\n",
    );
    // The owner's own pack fills a slot and calls a helper from a prompt of
    // its own; a factory pack named again by path is still the factory's.
    city.set("pack.toml", &["imports", "mine", "source"], "./mine");
    city.write(
        "mine/pack.toml",
        "[imports.again]\nsource = \"../factory/packs/weforge-method\"\n",
    );
    city.write(
        "mine/template-fragments/mine.template.md",
        "{{ define \"mayor-charter\" }}x{{ end }}{{ define \"strategy-tool\" }}x{{ end }}",
    );
    city.write(
        "mine/agents/own/prompt.template.md",
        "{{ template \"own-helper\" . }}",
    );
    assert_eq!(
        city.check("template-names"),
        (
            0,
            "every template the city and its packs define is called\n".to_string()
        )
    );
    // A pack from a repository is not read, and the check says so.
    city.set(
        "pack.toml",
        &["imports", "away", "source"],
        "https://example.invalid/away.git",
    );
    assert_eq!(
        city.check("template-names"),
        (
            0,
            "not read: the import away is from https://example.invalid/away.git, not a path\n"
                .to_string()
        )
    );
}

#[test]
fn a_feature_typed_bead_is_named_and_an_epic_is_not() {
    let city = FactoryCity::new("claude");
    let (code, printed) = city.features(beads(&[]), beads(&[("al-2", "epic")]));
    assert_eq!(code, 0, "{printed}");
    assert_eq!(printed, "no scope holds a bead of type feature\n");

    let city = FactoryCity::new("claude");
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
fn each_difference_is_a_warning_and_never_an_error() {
    // A scope that cannot be read does not hide what another holds.
    let failed = json!({"stderr": "gc: no store\n", "code": 1});
    let city = FactoryCity::new("claude");
    let (code, printed) = city.features(failed.clone(), beads(&[("al-1", "feature")]));
    assert_eq!(code, 1, "{printed}");
    assert!(printed.starts_with("1 bead of type feature\n"), "{printed}");
    assert!(printed.contains("\nunread: mine: "), "{printed}");
    let city = FactoryCity::new("claude");
    let (code, printed) = city.features(beads(&[]), failed);
    assert_eq!(code, 1, "{printed}");
    assert!(
        printed.starts_with("weforge-settings feature-type could not run\nunread: alpha: "),
        "{printed}"
    );

    // Nor is a city file that cannot be read an error.
    let city = FactoryCity::new("claude");
    city.write("city.toml", "include = [\n");
    for check in ["factory-remainder", "template-names"] {
        let (code, printed) = city.check(check);
        assert_eq!(code, 1, "{check}: {printed}");
        assert!(
            printed.starts_with("weforge-settings ") && printed.contains("city.toml"),
            "{check}: {printed}"
        );
    }

    for (check, description) in [
        (
            "factory-remainder",
            "The city's copied lines that are WeForge's match the installed template",
        ),
        (
            "template-names",
            "Every template the city and its packs define is called by a prompt",
        ),
        ("feature-type", "No scope holds a bead of type feature"),
        ("upgrade-waits", "No upgrade of the installed factory waits"),
    ] {
        let directory = PathBuf::from(ROOT).join("doctor").join(check);
        for file in ["doctor.toml", "help.md", "run.sh"] {
            assert!(directory.join(file).is_file(), "doctor/{check}/{file}");
        }
        let declared: toml::Value =
            toml::from_str(&fs::read_to_string(directory.join("doctor.toml")).unwrap()).unwrap();
        assert_eq!(declared["description"].as_str(), Some(description));
    }
}

/// A city of one rig, `wm`, whose stores and forge are files that shell
/// stand-ins read, for the check `waits-watchable`.
struct Waits {
    harness: Harness,
    city: PathBuf,
    rig: PathBuf,
    d: PathBuf,
}

impl Waits {
    fn new() -> Self {
        let harness = Harness::new();
        let root = harness.root.path();
        let (city, rig, d) = (root.join("city"), root.join("rig"), root.join("fake"));
        for dir in [&city, &rig, &d] {
            fs::create_dir(dir).unwrap();
        }
        let listed = json!({"rigs": [
            {"name": "hq", "path": city, "prefix": "hq", "hq": true},
            {"name": "wm", "path": rig, "prefix": "wm", "hq": false},
        ]});
        fs::write(d.join("rigs"), listed.to_string()).unwrap();
        let dir = d.display().to_string();
        let gc = format!(
            r#"shift 2
case "$*" in
  "rig list --json") cat '{dir}/rigs' ;;
  "bd --rig wm list --all --has-metadata-key "*) cat '{dir}/list' ;;
  *" list --all --has-metadata-key "*) echo '[]' ;;
  *) exit 99 ;;
esac
"#
        );
        let forge = format!(
            r#"printf '%s\n' "$*" >>'{dir}/forge'
cat '{dir}/owner'
"#
        );
        support::stand_in(&harness.bin.join("gc"), &gc);
        support::stand_in(&harness.bin.join("weforge-forge"), &forge);
        let waits = Self {
            harness,
            city,
            rig,
            d,
        };
        waits.listed(&[]);
        waits.owner("ok", "ok");
        waits.named(&["did:key:z6MkOwner"]);
        waits
    }

    /// The waits of the rig's scope, one for each repository.
    fn listed(&self, repositories: &[&str]) {
        let beads: Vec<Value> = repositories
            .iter()
            .enumerate()
            .map(|(at, repository)| {
                json!({"id": format!("wm-{at}"), "metadata": {
                    "weforge.wait.proposal": "p",
                    "weforge.wait.repository": repository,
                }})
            })
            .collect();
        fs::write(self.d.join("list"), Value::Array(beads).to_string()).unwrap();
    }

    fn owner(&self, merge: &str, word: &str) {
        let answer = json!({"owner": {"merge": merge, "word": word}});
        fs::write(self.d.join("owner"), answer.to_string()).unwrap();
    }

    fn named(&self, dids: &[&str]) {
        let settings = format!("owner_dids = {}\n", json!(dids));
        fs::write(self.d.join("radicle.toml"), settings).unwrap();
    }

    fn merge_line(&self) {
        let line = "[autonomy]\nmerge = \"factory\"\n";
        fs::write(self.city.join("weforge.toml"), line).unwrap();
    }

    fn check(&self, exit: i32) -> String {
        let _ = fs::remove_file(self.d.join("forge"));
        let built = Path::new(env!("CARGO_BIN_EXE_weforge-wait"))
            .parent()
            .unwrap();
        let mut env = self.harness.env();
        let path = env["PATH"].clone();
        env.insert("PATH".into(), format!("{path}:{}", built.display()));
        let out = Command::new(PathBuf::from(ROOT).join("doctor/waits-watchable/run.sh"))
            .env_clear()
            .envs(env)
            .env("GC_CITY_PATH", &self.city)
            .env("WEFORGE_RADICLE_SETTINGS", self.d.join("radicle.toml"))
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// The calls of the forge at the last run.
    fn reads(&self) -> Vec<String> {
        fs::read_to_string(self.d.join("forge"))
            .unwrap_or_default()
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

/// The detail line that names `case`.
fn finding<'a>(printed: &'a str, case: &str) -> &'a str {
    printed
        .lines()
        .skip(1)
        .find(|line| line.contains(case))
        .unwrap_or_else(|| panic!("no {case} in {printed}"))
}

#[test]
fn waits_watchable_refuses_a_list_holding_the_factory() {
    let waits = Waits::new();
    waits.merge_line();
    waits.listed(&["/repo"]);
    waits.owner("ok", "owner-is-factory");

    let printed = waits.check(2);

    assert!(
        finding(&printed, "owner-is-factory").contains("/repo"),
        "{printed}"
    );
}

#[test]
fn waits_watchable_refuses_the_factory_in_a_list_where_nothing_waits() {
    let waits = Waits::new();
    waits.merge_line();
    // Only a repository's reading tells the factory from its owner, so one
    // rig's is made, and nothing else it says is reported.
    waits.owner("owner-not-delegate", "owner-is-factory");

    let printed = waits.check(2);

    finding(&printed, "owner-is-factory");
    assert!(!printed.contains("owner-not-delegate"), "{printed}");
    assert_eq!(waits.reads().len(), 1, "{:?}", waits.reads());
}

#[test]
fn waits_watchable_warns_of_an_empty_list_where_a_proposal_waits() {
    let waits = Waits::new();
    waits.merge_line();
    waits.listed(&["/repo"]);
    waits.named(&[]);
    waits.owner("ok", "owner-unnamed");

    let printed = waits.check(1);

    assert!(
        finding(&printed, "radicle: ").contains("owner_dids"),
        "{printed}"
    );
    assert!(
        finding(&printed, "owner-unnamed").contains("/repo"),
        "{printed}"
    );
}

#[test]
fn waits_watchable_names_a_repository_whose_owner_cannot_merge() {
    let waits = Waits::new();
    waits.merge_line();
    waits.listed(&["/repo", "/repo"]);
    waits.owner("owner-not-delegate", "ok");

    let printed = waits.check(1);

    assert!(
        finding(&printed, "owner-not-delegate").contains("/repo"),
        "{printed}"
    );
    assert_eq!(waits.reads(), ["--repo /repo default-branch --owner"]);
}

#[test]
fn waits_watchable_names_a_listed_device_the_node_would_not_hold() {
    let waits = Waits::new();
    waits.merge_line();
    waits.listed(&["/repo"]);
    waits.owner("ok", "device-not-held");

    let printed = waits.check(1);

    assert!(
        finding(&printed, "device-not-held").contains("/repo"),
        "{printed}"
    );
}

#[test]
fn waits_watchable_reads_every_rig_where_the_owner_merges() {
    let waits = Waits::new();
    waits.owner("owner-not-delegate", "ok");

    let printed = waits.check(1);

    let rig = waits.rig.display().to_string();
    assert!(
        finding(&printed, "owner-not-delegate").contains(&rig),
        "{printed}"
    );

    // Where the factory merges, a rig with no wait is not read for its merge.
    // With no owner listed, there is nothing else to read it for.
    waits.merge_line();
    waits.named(&[]);
    waits.check(0);
    assert!(waits.reads().is_empty(), "{:?}", waits.reads());
}

#[test]
fn waits_watchable_names_a_factory_node_no_longer_a_delegate() {
    let waits = Waits::new();
    waits.listed(&["/repo"]);
    waits.merge_line();
    waits.owner("ok", "factory-not-delegate");

    let printed = waits.check(1);

    assert!(
        finding(&printed, "factory-not-delegate").contains("/repo"),
        "{printed}"
    );
}

#[test]
fn waits_watchable_passes_a_city_with_no_wait() {
    let waits = Waits::new();

    waits.check(0);

    let declared =
        fs::read_to_string(Path::new(ROOT).join("doctor/waits-watchable/doctor.toml")).unwrap();
    assert!(declared.contains("description = "), "{declared}");
}
