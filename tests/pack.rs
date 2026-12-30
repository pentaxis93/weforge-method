//! The pack's hand provider and Claude overlay, the rule that nothing routes to
//! the hand agent, and the programs that qualify the pinned Gas City series.

mod support;

use std::fs;
use std::path::Path;

use toml::Table;
use weforge_method::policy::{AGENT_TYPES, KINDS};

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read_pack() -> Table {
    let path = Path::new(ROOT).join("pack.toml");
    assert!(path.is_file(), "pack.toml is missing");
    fs::read_to_string(path).unwrap().parse().unwrap()
}

#[test]
fn the_pack_declares_the_hand_s_provider() {
    let pack = read_pack();
    let provider = pack["providers"]["hand"].as_table().unwrap();
    let mut keys: Vec<&str> = provider.keys().map(String::as_str).collect();
    keys.sort();
    assert_eq!(keys, ["args", "base", "command"]);
    assert_eq!(provider["base"].as_str(), Some("claude"));
    assert_eq!(provider["command"].as_str(), Some("weforge-launch"));
    let args: Vec<&str> = provider["args"]
        .as_array()
        .unwrap()
        .iter()
        .map(|arg| arg.as_str().unwrap())
        .collect();
    assert_eq!(args, ["claude"]);
    let codex = pack["providers"]["hand-codex"].as_table().unwrap();
    assert_eq!(codex["base"].as_str(), Some("codex"));
    assert_eq!(codex["command"].as_str(), Some("weforge-launch"));
    assert!(
        !codex.contains_key("args"),
        "Codex inherits its base's arguments"
    );
    assert_eq!(
        fs::read_to_string(Path::new(ROOT).join("agents/hand-codex/prompt.template.md")).unwrap(),
        fs::read_to_string(Path::new(ROOT).join("agents/hand/prompt.template.md")).unwrap(),
    );
    // Gas City makes an implicit pool worker of every provider's name unless
    // an agent of that name exists, so the provider is named for the hand.
    assert!(
        Path::new(ROOT).join("agents").join("hand").is_dir(),
        "the provider's name must be an agent's directory under agents/"
    );
}

#[test]
fn the_claude_overlay_preserves_item_and_watch_hooks_with_native_denies() {
    let settings: serde_json::Value = serde_json::from_str(
        &fs::read_to_string(
            Path::new(ROOT).join("overlay/per-provider/claude/.claude/settings.json"),
        )
        .expect("Claude's settings must be staged by the pack"),
    )
    .unwrap();
    let hooks = settings["hooks"].as_object().unwrap();
    assert_eq!(hooks.len(), 2);
    for (event, commands) in [
        (
            "SessionStart",
            &["weforge-item session", "weforge-watch session"][..],
        ),
        ("UserPromptSubmit", &["weforge-item status"][..]),
    ] {
        let expected: Vec<_> = commands
            .iter()
            .map(|command| {
                serde_json::json!({
                    "type": "command", "command": command, "timeout": 10
                })
            })
            .collect();
        assert_eq!(
            hooks[event],
            serde_json::json!([{ "hooks": expected }]),
            "{event}"
        );
    }
    let denies = settings["permissions"]["deny"].as_array().unwrap();
    for rule in [
        "Agent(model:*)",
        "Agent(Explore)",
        "Agent(Plan)",
        "Bash(claude -p *)",
        "Bash(claude * -p)",
        "Bash(codex exec *)",
        "Bash(codex * exec)",
        "Bash(agy -p *)",
        "Bash(agy -p=*)",
    ] {
        assert!(denies.contains(&serde_json::json!(rule)), "missing {rule}");
    }
}

#[test]
fn the_claude_overlay_names_every_kind_without_a_model_or_effort() {
    let agents = Path::new(ROOT).join("overlay/per-provider/claude/.claude/agents");
    assert_eq!(fs::read_dir(&agents).unwrap().count(), KINDS.len());
    assert_eq!(AGENT_TYPES.len(), KINDS.len());
    for ((name, expected_description), kind) in AGENT_TYPES.into_iter().zip(KINDS) {
        assert_eq!(name, format!("weforge-method-{kind}"));
        let text = fs::read_to_string(agents.join(format!("{name}.md"))).unwrap();
        let (front, body) = text
            .strip_prefix("---\n")
            .unwrap()
            .split_once("\n---\n")
            .unwrap();
        let fields: std::collections::BTreeMap<_, _> = front
            .lines()
            .map(|line| line.split_once(':').unwrap())
            .map(|(key, value)| (key, value.trim()))
            .collect();
        assert_eq!(
            fields.keys().copied().collect::<Vec<_>>(),
            ["description", "name"]
        );
        assert_eq!(fields["name"], name);
        let description: String = serde_json::from_str(fields["description"]).unwrap();
        assert_eq!(description, expected_description);
        assert_eq!(body.trim(), description);
    }
    assert!(!Path::new(ROOT).join("overlay/per-provider/codex").exists());
}

// Nothing is routed to the hand agent: no hand's claim takes routed work, and a
// route to it starts sessions of the hand agent with no alias and no person.
// Work reaches a hand by assignment to its alias alone. These are the shapes in
// which a file of the pack could send work to it; a shape not listed is not
// read: among those not read are a formula variable whose default names the
// agent (`default = "hand"`, passed into `gc.run_target` by a `{{ var }}`), a
// `gc sling` flag that takes a value before the target (`--formula f hand`) and
// a quoted, prefixed name (`"$CITY/hand"`). The agent is named `hand`, `weforge-method.hand` or, qualified by a
// rig, `<rig>/hand`.
const HAND: &str = r#"(?:[\w<>-]+/)?(?:weforge-method\.)?hand"#;
const AFTER_HAND: &str = r#"(?:["'\s,;\]\)}]|$)"#;

/// The patterns the scan reads, each with the shape it names.
fn routing_patterns() -> Vec<(&'static str, regex::Regex)> {
    let shapes = [
        (
            "gc.routed_to",
            format!(r#"gc\.routed_to["']?\s*[=:]\s*["']?{HAND}{AFTER_HAND}"#),
        ),
        (
            "gc.run_target",
            format!(r#"gc\.run_target["']?\s*[=:]\s*["']?{HAND}{AFTER_HAND}"#),
        ),
        (
            "a target, pool or routes key",
            format!(r#"\b(?:target|pool|routes)["']?\s*[=:]\s*\[?\s*["']?{HAND}{AFTER_HAND}"#),
        ),
        (
            "the target of gc sling",
            format!(r#"\bsling\s+(?:-\S+\s+)*["']?{HAND}{AFTER_HAND}"#),
        ),
    ];
    shapes
        .into_iter()
        .map(|(name, pattern)| (name, regex::Regex::new(&pattern).unwrap()))
        .collect()
}

/// The lines of `text` that route work to the hand agent, each with its shape.
fn routes_to_the_hand_agent(text: &str) -> Vec<String> {
    let patterns = routing_patterns();
    let mut found = Vec::new();
    for (number, line) in text.lines().enumerate() {
        for (name, pattern) in &patterns {
            if pattern.is_match(line) {
                found.push(format!("line {}: {name}: {}", number + 1, line.trim()));
            }
        }
    }
    found
}

/// The files of the pack that could route work, read under `root`:
/// everything under `formulas/`, `orders/`, `methodologies/superpowers/formulas/`
/// and `methodologies/superpowers/orders/`, with the step instructions and
/// scripts the formulas load from `assets/workflows/` and `assets/scripts/`,
/// each `commands/*/run.sh`, and each `src/**/*.rs` up to its test module.
fn routing_sources(root: &Path) -> Vec<(String, String)> {
    fn walk(dir: &Path, found: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(&path, found);
            } else {
                found.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for dir in [
        "formulas",
        "orders",
        "methodologies/superpowers/formulas",
        "methodologies/superpowers/orders",
        "assets/workflows",
        "assets/scripts",
    ] {
        walk(&root.join(dir), &mut files);
    }
    if let Ok(commands) = fs::read_dir(root.join("commands")) {
        for command in commands {
            let run = command.unwrap().path().join("run.sh");
            if run.is_file() {
                files.push(run);
            }
        }
    }
    let mut sources = Vec::new();
    walk(&root.join("src"), &mut sources);
    files.extend(
        sources
            .into_iter()
            .filter(|path| path.extension().is_some_and(|ext| ext == "rs")),
    );
    files.sort();
    files
        .into_iter()
        .map(|path| {
            let mut text = fs::read_to_string(&path).unwrap();
            if path.extension().is_some_and(|ext| ext == "rs") {
                // What follows the test module is not the program's.
                if let Some(at) = text.find("#[cfg(test)]") {
                    text.truncate(at);
                }
            }
            let name = path.strip_prefix(root).unwrap().display().to_string();
            (name, text)
        })
        .collect()
}

fn routings_under(root: &Path) -> Vec<String> {
    routing_sources(root)
        .into_iter()
        .flat_map(|(name, text)| {
            routes_to_the_hand_agent(&text)
                .into_iter()
                .map(move |found| format!("{name}: {found}"))
        })
        .collect()
}

#[test]
fn the_scan_sees_each_shape_of_a_route_to_the_hand_agent() {
    for routed in [
        r#"gc.routed_to = "weforge-method.hand""#,
        r#"gc.routed_to = "weforge-method/hand""#,
        r#""gc.routed_to": "hand""#,
        r#"--set-metadata 'gc.routed_to=weforge-method.hand'"#,
        r#"metadata = { "gc.run_target" = "weforge-method.hand" }"#,
        r#"metadata = { "gc.run_target" = "hand", "x" = "y" }"#,
        r#"target = "weforge-method.hand""#,
        r#"pool = "hand""#,
        r#"routes = ["weforge-method.hand"]"#,
        r#"gc sling weforge-method.hand wm-1"#,
        r#"gc --city "$CITY" sling hand wm-1"#,
        r#"gc sling --nudge <rig>/hand wm-1"#,
        r#"`gc --city "$GC_CITY" sling hand publish --formula`."#,
    ] {
        assert_eq!(
            routes_to_the_hand_agent(routed).len(),
            1,
            "the scan must see {routed:?}"
        );
    }
    for harmless in [
        r#"provider = "hand""#,
        r#"gc.routed_to = "weforge-method/superpowers.implementer""#,
        r#"gc.routed_to = "weforge-method.handover""#,
        r#"metadata = { "gc.run_target" = "superpowers.implementer" }"#,
        r#"metadata = { "gc.run_target" = "weforge-method.handover" }"#,
        r#"target = 95"#,
        r#"gc sling weforge-method.claude wm-1"#,
        r#"a hand is charged by assignment to its alias"#,
        r#"let hand = hand::resolve_target(&args);"#,
    ] {
        assert!(
            routes_to_the_hand_agent(harmless).is_empty(),
            "the scan must not see {harmless:?}"
        );
    }
}

#[test]
fn nothing_of_the_pack_routes_work_to_the_hand_agent() {
    let found = routings_under(Path::new(ROOT));
    assert!(
        found.is_empty(),
        "the pack must route nothing to the hand agent; work reaches a hand by \
         assignment to its alias:\n{}",
        found.join("\n")
    );
}

fn series_names() -> Vec<String> {
    let path = Path::new(ROOT).join("nix/gascity-series.txt");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("nix/gascity-series.txt must list the patch series: {e}"))
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_series_names_each_patch_file_once() {
    let names = series_names();
    let mut seen = std::collections::BTreeSet::new();
    for name in &names {
        assert!(seen.insert(name.clone()), "{name} is listed twice");
        let file = Path::new(ROOT).join(format!("nix/gascity-{name}.patch"));
        assert!(
            file.is_file(),
            "{name} names nix/gascity-{name}.patch, which is missing"
        );
    }
    for entry in fs::read_dir(Path::new(ROOT).join("nix")).unwrap() {
        let file = entry.unwrap().file_name().to_string_lossy().into_owned();
        if let Some(name) = file
            .strip_prefix("gascity-")
            .and_then(|rest| rest.strip_suffix(".patch"))
        {
            assert!(
                seen.contains(name),
                "{file} is not listed in nix/gascity-series.txt"
            );
        }
    }
}

fn judge_fixture(log: &str, baseline: &str) -> std::process::Output {
    let fixtures = Path::new(ROOT).join("tests/fixtures/gascity-series");
    std::process::Command::new("bash")
        .arg(Path::new(ROOT).join("nix/gascity-series.sh"))
        .arg("judge")
        .arg("--baseline")
        .arg(fixtures.join(baseline))
        .arg(fixtures.join(log))
        .output()
        .unwrap()
}

#[test]
fn judge_passes_a_log_whose_failures_are_all_in_the_baseline() {
    let output = judge_fixture("known-failure.json", "baseline.txt");
    assert!(
        output.status.success(),
        "a recorded failure must pass judgment: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn judge_strips_a_reason_before_comparing() {
    let output = judge_fixture("known-failure.json", "baseline-reason.txt");
    assert!(output.status.success(), "{output:?}");
}

fn judge_rejects(log: &str, baseline: &str, failure: &str) {
    let output = judge_fixture(log, baseline);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains(failure),
        "judgment must identify {failure}: {output:?}"
    );
}

#[test]
fn judge_fails_a_failure_the_baseline_lacks() {
    judge_rejects(
        "known-failure.json",
        "empty.txt",
        "example.org/city/internal/fixture TestKnown",
    );
}

#[test]
fn judge_fails_a_package_that_did_not_build() {
    judge_rejects(
        "build-failure.json",
        "baseline.txt",
        "failing outside the baseline: example.org/city/internal/fixture",
    );
}

#[test]
fn judge_requires_a_test_result() {
    let output = judge_fixture("empty.txt", "empty.txt");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

struct SeriesRoutine {
    temp: tempfile::TempDir,
}

impl SeriesRoutine {
    fn new() -> Self {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        fs::create_dir(root.join("nix")).unwrap();
        fs::create_dir(root.join("bin")).unwrap();
        fs::copy(
            Path::new(ROOT).join("nix/gascity-series.sh"),
            root.join("nix/gascity-series.sh"),
        )
        .unwrap();
        for file in ["gascity-series.txt", "gascity-test-baseline.txt"] {
            fs::write(root.join("nix").join(file), "").unwrap();
        }
        fs::create_dir(root.join("source")).unwrap();
        fs::write(root.join("source/tree.txt"), "base\n").unwrap();
        fs::write(
            root.join("go.json"),
            fs::read(Path::new(ROOT).join("tests/fixtures/gascity-series/known-failure.json"))
                .unwrap(),
        )
        .unwrap();
        support::stand_in(
            &root.join("bin/nix"),
            r#"#!/bin/sh
set -eu
printf '%s\n' "$@" >> "$FIXTURE_ROOT/calls"
case "$1" in
  build) echo "$FIXTURE_ROOT/source" ;;
  shell)
    pwd >> "$FIXTURE_ROOT/calls"
    cat tree.txt >> "$FIXTURE_ROOT/calls"
    cat "$FIXTURE_ROOT/go.json"
    exit "${FIXTURE_GO_STATUS:-1}" ;;
  *) exit 2 ;;
esac
"#,
        );
        Self { temp }
    }

    fn path(&self) -> &Path {
        self.temp.path()
    }

    fn run(&self, args: &[&str]) -> std::process::Output {
        std::process::Command::new("bash")
            .arg(self.path().join("nix/gascity-series.sh"))
            .args(args)
            .env(
                "PATH",
                std::env::join_paths(
                    std::iter::once(self.path().join("bin"))
                        .chain(std::env::split_paths(&std::env::var_os("PATH").unwrap())),
                )
                .unwrap(),
            )
            .env("FIXTURE_ROOT", self.path())
            .env(
                "FIXTURE_GO_STATUS",
                fs::read_to_string(self.path().join("go.status"))
                    .unwrap_or_else(|_| "1".into())
                    .trim(),
            )
            .env("TMPDIR", self.path())
            .output()
            .unwrap()
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "user.name=Series fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_AUTHOR_DATE", "2026-11-20T23:30:00-02:00")
            .env("GIT_COMMITTER_DATE", "2026-11-20T23:30:00-02:00")
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap().trim().to_owned()
    }

    fn checkout(&self) -> std::path::PathBuf {
        let checkout = self.path().join("checkout");
        let output = self.run(&["checkout", checkout.to_str().unwrap()]);
        assert!(output.status.success(), "{output:?}");
        checkout
    }
}

#[test]
fn series_checkout_preserves_executables_and_makes_store_sources_writable() {
    use std::os::unix::fs::PermissionsExt;

    let routine = SeriesRoutine::new();
    let script = routine.path().join("source/generate.sh");
    fs::write(&script, "#!/bin/sh\nprintf 'generated\\n'\n").unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o555)).unwrap();
    fs::set_permissions(
        routine.path().join("source/tree.txt"),
        fs::Permissions::from_mode(0o444),
    )
    .unwrap();

    let checkout = routine.checkout();
    let output = std::process::Command::new(checkout.join("generate.sh")).output();
    assert!(
        output.is_ok(),
        "the source's executable script must run: {output:?}"
    );
    assert_eq!(output.unwrap().stdout, b"generated\n");
    for name in ["generate.sh", "tree.txt"] {
        let mode = fs::metadata(checkout.join(name))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o200, 0, "{name} must be editable after checkout");
    }
    let mode = fs::metadata(checkout.join("tree.txt"))
        .unwrap()
        .permissions()
        .mode();
    assert_eq!(mode & 0o111, 0, "ordinary source must stay non-executable");
}

#[test]
fn series_checkout_records_ignored_files_present_in_the_fetched_source() {
    let routine = SeriesRoutine::new();
    fs::write(routine.path().join("source/.gitignore"), "generated/\n").unwrap();
    fs::create_dir(routine.path().join("source/generated")).unwrap();
    fs::write(routine.path().join("source/generated/asset.txt"), "asset\n").unwrap();

    let checkout = routine.checkout();
    let files = routine.git(&checkout, &["ls-tree", "-r", "--name-only", "series-base"]);
    assert!(
        files.lines().any(|file| file == "generated/asset.txt"),
        "the base must include the fetched source's generated assets: {files}"
    );
}

#[test]
fn series_checkout_reapplies_the_exported_patch() {
    let routine = SeriesRoutine::new();
    let checkout = routine.path().join("checkout");
    let output = routine.run(&["checkout", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    let calls = fs::read_to_string(routine.path().join("calls")).unwrap();
    assert!(calls.contains("#gc-unwrapped.src"), "{calls}");
    fs::write(checkout.join("tree.txt"), "patched\n").unwrap();
    routine.git(&checkout, &["commit", "-am", "Change the tree"]);
    fs::write(routine.path().join("nix/gascity-series.txt"), "fixture\n").unwrap();
    let output = routine.run(&["export", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    assert!(routine.path().join("nix/gascity-fixture.patch").is_file());
    let reapplied = routine.path().join("reapplied");
    let output = routine.run(&["checkout", reapplied.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        fs::read_to_string(reapplied.join("tree.txt")).unwrap(),
        "patched\n"
    );
}

#[test]
fn series_base_test_checks_only_the_base_and_cleans_its_worktree() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::write(checkout.join("tree.txt"), "patched\n").unwrap();
    routine.git(&checkout, &["commit", "-am", "Change the tree"]);
    let head = routine.git(&checkout, &["rev-parse", "HEAD"]);
    fs::write(checkout.join("tree.txt"), "dirty\n").unwrap();
    let baseline = Path::new(ROOT).join("tests/fixtures/gascity-series/baseline.txt");
    fs::copy(
        &baseline,
        routine.path().join("nix/gascity-test-baseline.txt"),
    )
    .unwrap();
    let output = routine.run(&["base-test", checkout.to_str().unwrap()]);
    assert!(output.status.success(), "{output:?}");
    let calls = fs::read_to_string(routine.path().join("calls")).unwrap();
    assert!(calls.contains("#gascity-go"), "{calls}");
    assert!(calls.contains("\nbase\n"), "{calls}");
    assert_eq!(routine.git(&checkout, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        fs::read_to_string(checkout.join("tree.txt")).unwrap(),
        "dirty\n"
    );
    assert_eq!(
        routine
            .git(&checkout, &["worktree", "list", "--porcelain"])
            .matches("worktree ")
            .count(),
        1
    );
}

#[test]
fn series_base_test_reports_new_failures_and_cleans_up_after_failure() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    let output = routine.run(&["base-test", checkout.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("example.org/city/internal/fixture TestKnown"),
        "{output:?}"
    );
    assert_eq!(
        routine
            .git(&checkout, &["worktree", "list", "--porcelain"])
            .matches("worktree ")
            .count(),
        1
    );
}

#[test]
fn series_rejects_an_aborted_suite_even_after_a_passing_result() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::write(
        routine.path().join("go.json"),
        fs::read(Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json")).unwrap(),
    )
    .unwrap();
    fs::write(routine.path().join("go.status"), "2").unwrap();
    let output = routine.run(&["test", checkout.to_str().unwrap()]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
}

#[test]
fn series_suites_keep_the_shell_when_bd_is_removed_from_path() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let routine = SeriesRoutine::new();
    let bin = routine.path().join("bin");
    // Model the supervisor's merged tool directory, with both bd and sh.
    let shell = std::process::Command::new("sh")
        .args(["-c", "command -v sh"])
        .output()
        .unwrap();
    let shell = String::from_utf8(shell.stdout).unwrap();
    symlink(shell.trim(), bin.join("sh")).unwrap();
    fs::write(bin.join("bd"), "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(bin.join("bd"), fs::Permissions::from_mode(0o755)).unwrap();
    let checkout = routine.checkout();
    // Inspect the actual suite environment at the Nix boundary. A suite test
    // removes every bd directory, so no such directory may also contain sh.
    support::stand_in(
        &bin.join("nix"),
        r#"#!/bin/sh
set -eu
[ "$1" = shell ]
original_ifs=$IFS
IFS=:
for dir in $PATH; do
  if [ -x "$dir/bd" ] && [ -x "$dir/sh" ]; then
    echo 'bd and sh still share a PATH directory' >&2
    exit 2
  fi
done
IFS=$original_ifs
command -v bd >/dev/null
sh -c ':'
cat "$FIXTURE_ROOT/go.json"
"#,
    );
    fs::copy(
        Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json"),
        routine.path().join("go.json"),
    )
    .unwrap();
    for verb in ["base-test", "test"] {
        let output = routine.run(&[verb, checkout.to_str().unwrap()]);
        assert!(output.status.success(), "{verb}: {output:?}");
    }
}

#[test]
fn series_suites_bound_whole_packages_at_sixty_minutes() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::copy(
        Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json"),
        routine.path().join("go.json"),
    )
    .unwrap();
    support::stand_in(
        &routine.path().join("bin/nix"),
        r#"#!/bin/sh
set -eu
previous=
bounded=false
for arg do
  if [ "$previous" = -timeout ] && [ "$arg" = 60m ]; then bounded=true; fi
  previous=$arg
done
if [ "$bounded" != true ]; then
  echo 'whole-package suite command omits -timeout 60m' >&2
  exit 2
fi
cat "$FIXTURE_ROOT/go.json"
"#,
    );
    for verb in ["base-test", "test"] {
        let output = routine.run(&[verb, checkout.to_str().unwrap()]);
        assert!(output.status.success(), "{verb}: {output:?}");
    }
}

#[test]
fn series_suites_split_build_and_test_temporaries_and_clean_up() {
    let routine = SeriesRoutine::new();
    let checkout = routine.checkout();
    fs::write(
        routine.path().join("runtime-test"),
        r#"set -eu
test "${GOTMPDIR+set}" != set
test "$(dirname "$TMPDIR")" = /tmp
touch "$TMPDIR/runtime-leftover"
printf 'runtime\n' >> "$FIXTURE_ROOT/runtime-calls"
"#,
    )
    .unwrap();
    support::stand_in(
        &routine.path().join("bin/nix"),
        r#"#!/bin/sh
set -eu
[ "$1" = shell ]
test -n "${GOTMPDIR:-}" && test -n "${TMPDIR:-}"
test -d "$GOTMPDIR" && test -d "$TMPDIR"
test "$(dirname "$GOTMPDIR")" = "$FIXTURE_ROOT"
test "$(dirname "$TMPDIR")" = /tmp
test "$GOTMPDIR" != "$TMPDIR"
printf '%s\n%s\n' "$GOTMPDIR" "$TMPDIR" > "$FIXTURE_ROOT/temporary-paths"
touch "$GOTMPDIR/go-build-leftover" "$TMPDIR/test-leftover"
test_exec=
previous=
for arg do
  if [ "$previous" = -exec ]; then test_exec=$arg; fi
  previous=$arg
done
# Go splits -exec into words before prepending it to each test binary.
$test_exec sh "$FIXTURE_ROOT/runtime-test"
cat "$FIXTURE_ROOT/go.json"
exit "$(cat "$FIXTURE_ROOT/go.status")"
"#,
    );
    fs::copy(
        Path::new(ROOT).join("tests/fixtures/gascity-series/pass.json"),
        routine.path().join("go.json"),
    )
    .unwrap();
    for verb in ["base-test", "test"] {
        for status in ["0", "2"] {
            fs::write(routine.path().join("go.status"), status).unwrap();
            let output = routine.run(&[verb, checkout.to_str().unwrap()]);
            assert_eq!(
                output.status.success(),
                status == "0",
                "{verb} status {status}: {output:?}"
            );
            let paths = fs::read_to_string(routine.path().join("temporary-paths"))
                .expect("suite must reach Go with build files on disk and test files in /tmp");
            for path in paths.lines() {
                assert!(
                    !Path::new(path).exists(),
                    "temporary files remain at {path}"
                );
            }
        }
    }
    assert_eq!(
        fs::read_to_string(routine.path().join("runtime-calls"))
            .unwrap()
            .lines()
            .count(),
        4,
        "each suite must launch its test binary with local runtime temporaries"
    );
}
