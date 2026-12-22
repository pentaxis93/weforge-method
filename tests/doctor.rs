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
        let city = self.city.to_str().unwrap();
        let args = ["--city", city, "prime", "--strict", "mayor"];
        let answers = self.h.root.path().join("answers.json");
        let mut fixture = Map::new();
        fixture.insert(
            key("gc", &args),
            json!([{
                "stdout": PROMPT_MARKER, "stderr": stderr, "code": code,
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
