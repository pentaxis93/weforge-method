//! City moves refuse unsafe input before stopping or changing the city.

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::Command;

use support::Harness;

fn git(h: &Harness, city: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(args)
        .current_dir(city)
        .env_clear()
        .envs(h.env())
        .env("HOME", h.root.path().join("home"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().into()
}

/// Include directory entries, link targets, modes and file bytes without
/// following the worktrees link or interpreting any fixture content.
fn tree(root: &Path) -> Vec<(PathBuf, u32, Vec<u8>)> {
    use std::os::unix::fs::PermissionsExt;
    fn visit(root: &Path, path: &Path, result: &mut Vec<(PathBuf, u32, Vec<u8>)>) {
        let metadata = fs::symlink_metadata(path).unwrap();
        let bytes = if metadata.file_type().is_symlink() {
            fs::read_link(path)
                .unwrap()
                .as_os_str()
                .as_encoded_bytes()
                .to_vec()
        } else if metadata.is_file() {
            fs::read(path).unwrap()
        } else {
            Vec::new()
        };
        result.push((
            path.strip_prefix(root).unwrap().to_owned(),
            metadata.permissions().mode(),
            bytes,
        ));
        if metadata.is_dir() {
            let mut entries: Vec<_> = fs::read_dir(path)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .collect();
            entries.sort();
            for entry in entries {
                visit(root, &entry, result);
            }
        }
    }
    let mut result = Vec::new();
    visit(root, root, &mut result);
    result
}

#[test]
fn run_refuses_tracked_changes_before_stopping_or_mutating_the_city() {
    let h = Harness::new();
    h.link("gc");
    h.link("bd");
    let home = h.root.path().join("home");
    let city = home.join("cities/alder");
    let worktrees = home.join("worktrees/alder");
    let state = home.join("state");
    let registry = home.join("registry");
    for path in [
        city.join(".gc"),
        city.join(".beads"),
        worktrees.clone(),
        state.clone(),
        registry.clone(),
    ] {
        fs::create_dir_all(path).unwrap();
    }
    fs::write(city.join("city.toml"), "name = 'pack'\n").unwrap();
    fs::write(city.join(".gc/site.toml"), "workspace_name = 'alder'\n").unwrap();
    fs::write(city.join(".gc/scope-ownership.json"), "{}").unwrap();
    fs::write(
        city.join(".beads/metadata.json"),
        r#"{"dolt_database":"fixture"}"#,
    )
    .unwrap();
    fs::write(worktrees.join("kept.txt"), "fixture worktree contents\n").unwrap();
    symlink(&worktrees, city.join(".gc/worktrees")).unwrap();
    git(&h, &city, &["init", "-q", "-b", "main"]);
    git(&h, &city, &["add", "city.toml"]);
    git(
        &h,
        &city,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "fixture",
        ],
    );
    git(
        &h,
        &city,
        &[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ],
    );
    let commit = git(&h, &city, &["rev-parse", "HEAD"]);
    fs::write(
        city.join("city.toml"),
        "name = 'pack'\n# uncommitted edit\n",
    )
    .unwrap();
    let answers = h.root.path().join("answers.json");
    // Strict empty answers: any attempted gc/bd operation fails and is logged.
    fs::write(&answers, "{}").unwrap();
    let before = tree(&home);

    let output = Command::new(env!("CARGO_BIN_EXE_weforge-city-move"))
        .arg("run")
        .arg("--city")
        .arg(&city)
        .args(["--to", "cedar", "--commit", &commit])
        .current_dir(h.root.path())
        .env_clear()
        .envs(h.env())
        .env("HOME", &home)
        .env("XDG_STATE_HOME", &state)
        .env("GC_HOME", &registry)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("STUB_FIXTURE", &answers)
        .env("STUB_LOG", &h.log)
        .output()
        .unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(
        h.calls().is_empty(),
        "preflight ran gc or bd: {:?}",
        h.calls()
    );
    assert_eq!(tree(&home), before, "refusal changed the fixture");
    assert!(!state.join("weforge-method/city-move.json").exists());
    assert!(!city.with_file_name("cedar").exists());
    // An unsupported subcommand also exits 2, so the diagnostic is essential.
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("checkout holds changes to tracked files"),
        "expected the tracked-change refusal, got: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

struct MoveFixture {
    h: Harness,
    city: PathBuf,
    target: PathBuf,
    commit: String,
}

impl MoveFixture {
    fn new() -> Self {
        Self::with_name("cedar")
    }

    fn with_name(name: &str) -> Self {
        let h = Harness::new();
        h.link("gc");
        h.link("bd");
        let home = h.root.path().join("home");
        let city = home.join("cities/alder");
        let target = home.join("cities").join(name);
        for path in [
            city.join(".gc"),
            city.join(".beads"),
            home.join("state"),
            home.join("registry"),
        ] {
            fs::create_dir_all(path).unwrap();
        }
        fs::write(city.join("city.toml"), "name = 'pack'\n").unwrap();
        fs::write(city.join(".gc/site.toml"), "workspace_name = 'alder'\n").unwrap();
        fs::write(city.join(".gc/scope-ownership.json"), "{}").unwrap();
        fs::write(
            city.join(".beads/metadata.json"),
            r#"{"dolt_database":"fixture"}"#,
        )
        .unwrap();
        fs::write(
            city.join(".beads/dolt-backup.json"),
            serde_json::json!({"backup_url":city.join(".dolt-backup/fixture")} ).to_string(),
        )
        .unwrap();
        git(&h, &city, &["init", "-q", "-b", "main"]);
        git(&h, &city, &["add", "city.toml"]);
        git(
            &h,
            &city,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "fixture",
            ],
        );
        git(
            &h,
            &city,
            &[
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        );
        let commit = git(&h, &city, &["rev-parse", "HEAD"]);
        Self {
            h,
            city,
            target,
            commit,
        }
    }

    fn scoped(&self, moved: bool, words: &[&str]) -> Vec<String> {
        let city = if moved { &self.target } else { &self.city };
        [
            vec!["--city".into(), city.display().to_string()],
            words.iter().map(|s| s.to_string()).collect(),
        ]
        .concat()
    }

    fn answers(&self) -> serde_json::Map<String, serde_json::Value> {
        use serde_json::json;
        let mut a = serde_json::Map::new();
        let target_name = self.target.file_name().unwrap().to_str().unwrap();
        let mut add = |tool: &str, args: Vec<String>, values: Vec<serde_json::Value>| {
            a.insert(
                json!([tool, args]).to_string(),
                json!(
                    values
                        .into_iter()
                        .map(|value| json!({"stdout":value.to_string()}))
                        .collect::<Vec<_>>()
                ),
            );
        };
        add(
            "gc",
            vec!["cities".into(), "--json".into()],
            vec![
                json!({"cities":[{"name":"alder","path":self.city}]}),
                json!({"cities":[]}),
                json!({"cities":[{"name":target_name,"path":self.target}]}),
            ],
        );
        for moved in [false, true] {
            let path = if moved { &self.target } else { &self.city };
            let name = if moved { target_name } else { "alder" };
            add(
                "gc",
                self.scoped(moved, &["rig", "list", "--json"]),
                vec![
                    json!({"city_path":path,"city_name":name,"rigs":[{"name":name,"path":path,"prefix":"fixture","hq":true}]}),
                ],
            );
        }
        add(
            "gc",
            self.scoped(false, &["session", "list", "--json"]),
            vec![json!({"sessions":[]})],
        );
        add(
            "gc",
            self.scoped(
                false,
                &[
                    "bd",
                    "list",
                    "--all",
                    "--include-infra",
                    "--limit",
                    "0",
                    "--json",
                ],
            ),
            vec![json!([])],
        );
        add(
            "gc",
            vec!["stop".into(), self.city.display().to_string()],
            vec![json!({})],
        );
        add(
            "gc",
            self.scoped(true, &["config", "show", "--validate"]),
            vec![json!({})],
        );
        add(
            "gc",
            vec![
                "register".into(),
                self.target.display().to_string(),
                "--name".into(),
                target_name.into(),
            ],
            vec![json!({})],
        );
        add(
            "gc",
            vec!["start".into(), self.target.display().to_string()],
            vec![json!({})],
        );
        add(
            "gc",
            self.scoped(true, &["status", "--json"]),
            vec![
                json!({"city_path":self.target,"city_name":target_name,"controller":{"running":true,"mode":"supervisor"},"health":{"usable":true}}),
            ],
        );
        add(
            "bd",
            vec![
                "-C".into(),
                self.target.display().to_string(),
                "backup".into(),
                "init".into(),
                self.target
                    .join(".dolt-backup/fixture")
                    .display()
                    .to_string(),
            ],
            vec![json!({})],
        );
        add(
            "bd",
            vec![
                "-C".into(),
                self.target.display().to_string(),
                "backup".into(),
                "status".into(),
                "--json".into(),
            ],
            vec![
                json!({"dolt":{"configured":true,"backup_url":self.target.join(".dolt-backup/fixture")}}),
            ],
        );
        add(
            "gc",
            self.scoped(true, &["bd", "list", "-n", "1"]),
            vec![json!([])],
        );
        a
    }

    fn command(&self, verb: &str) -> Command {
        let home = self.h.root.path().join("home");
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-city-move"));
        command
            .arg(verb)
            .current_dir(self.h.root.path())
            .env_clear()
            .envs(self.h.env())
            .env("HOME", &home)
            .env("XDG_STATE_HOME", home.join("state"))
            .env("GC_HOME", home.join("registry"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("STUB_FIXTURE", self.h.root.path().join("answers.json"))
            .env("STUB_LOG", &self.h.log);
        if verb == "run" {
            command.arg("--city").arg(&self.city).args([
                "--to",
                self.target.file_name().unwrap().to_str().unwrap(),
                "--commit",
                &self.commit,
            ]);
        }
        command
    }

    fn set_answers(&self, answers: serde_json::Map<String, serde_json::Value>) {
        fs::write(
            self.h.root.path().join("answers.json"),
            serde_json::to_vec(&answers).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn a_whole_run_moves_the_city_in_order_and_marks_the_journal_finished() {
    use serde_json::json;
    let mut f = MoveFixture::new();
    f.add_harnesses_and_notebook();
    let base = f.commit.clone();
    fs::write(f.city.join("delivered.txt"), "real fast-forward\n").unwrap();
    git(&f.h, &f.city, &["add", "delivered.txt"]);
    git(
        &f.h,
        &f.city,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "delivery",
        ],
    );
    f.commit = git(&f.h, &f.city, &["rev-parse", "HEAD"]);
    git(&f.h, &f.city, &["reset", "--hard", &base]);
    fs::write(
        f.city.join(".gc/settings.json"),
        json!({"command":format!("gc --city {} prime", f.city.display())}).to_string(),
    )
    .unwrap();
    let mut answers = f.answers();
    let cities = json!(["gc", ["cities", "--json"]]).to_string();
    answers[&cities].as_array_mut().unwrap()[1] =
        json!({"stdout":json!({"cities":[{"name":"alder","path":f.city}]}).to_string()});
    answers.insert(
        json!(["gc", ["unregister", f.city]]).to_string(),
        json!([{"stdout":"{}"}]),
    );
    f.add_one_address(&mut answers, false);
    f.set_answers(answers);
    let real = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    let real = String::from_utf8(real.stdout).unwrap();
    let log = json!({"tool":"git", "argv":["merge","--ff-only",f.commit]}).to_string();
    support::stand_in(
        &f.h.bin.join("git"),
        &format!(
            "if [ \"$1\" = merge ]; then\n test -f delivered.txt && exit 97\n test -f .gc/site.toml || exit 98\n printf '%s\\n' '{}' >> \"$STUB_LOG\"\nfi\nexec '{}' \"$@\"\n",
            log,
            real.trim()
        ),
    );
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(!f.city.exists());
    assert!(f.target.join("city.toml").exists());
    assert!(
        fs::read_to_string(f.target.join(".gc/site.toml"))
            .unwrap()
            .contains("cedar")
    );
    let journal: serde_json::Value = serde_json::from_slice(
        &fs::read(
            f.h.root
                .path()
                .join("home/state/weforge-method/city-move.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(journal["run"]["status"], "finished");
    let calls = f.h.calls();
    let stop = calls.iter().position(|v| v["argv"][0] == "stop").unwrap();
    let register = calls
        .iter()
        .position(|v| v["argv"][0] == "register")
        .unwrap();
    let start = calls.iter().position(|v| v["argv"][0] == "start").unwrap();
    let backup = calls.iter().position(|v| v["tool"] == "bd").unwrap();
    let at = |tool: &str, args: serde_json::Value| {
        calls
            .iter()
            .position(|v| v["tool"] == tool && v["argv"] == args)
            .unwrap()
    };
    let unregister = at("gc", json!(["unregister", f.city]));
    let merge = at("git", json!(["merge", "--ff-only", f.commit]));
    let metadata = at(
        "gc",
        json!(f.scoped(
            true,
            &[
                "bd",
                "update",
                "fixture-work",
                "--set-metadata",
                &format!("work_dir={}", f.target.display())
            ]
        )),
    );
    let validate = at(
        "gc",
        json!(f.scoped(true, &["config", "show", "--validate"])),
    );
    let registry_readback = calls
        .iter()
        .rposition(|v| v["argv"] == json!(["cities", "--json"]))
        .unwrap();
    let rigs = at("gc", json!(f.scoped(true, &["rig", "list", "--json"])));
    let store = at("gc", json!(f.scoped(true, &["bd", "list", "-n", "1"])));
    assert!(
        stop < unregister
            && unregister < merge
            && merge < metadata
            && metadata < validate
            && validate < register
            && register < start
            && start < backup
            && backup < registry_readback
            && registry_readback < rigs
            && rigs < store
    );
    assert_eq!(git(&f.h, &f.target, &["rev-parse", "HEAD"]), f.commit);
    assert_eq!(
        fs::read_to_string(f.target.join("delivered.txt")).unwrap(),
        "real fast-forward\n"
    );
    let progress = String::from_utf8_lossy(&out.stdout);
    let mut previous = 0;
    for stage in [
        "preflight",
        "stop",
        "unregister",
        "apply",
        "merge",
        "metadata",
        "validate",
        "register",
        "start",
        "backups",
        "hooks",
        "readback",
    ] {
        let at = progress
            .lines()
            .position(|line| line == format!("{stage}: done"))
            .unwrap_or_else(|| panic!("missing {stage} progress: {progress}"));
        assert!(at >= previous, "{stage}: progress out of order");
        previous = at;
    }
    let hook = fs::read_to_string(f.target.join(".gc/settings.json")).unwrap();
    assert!(hook.contains(f.target.to_str().unwrap()));
    assert!(!hook.contains(f.city.to_str().unwrap()));
    f.assert_harness_discovery(true);
    assert_eq!(
        fs::read_to_string(
            f.h.root
                .path()
                .join("home/rigs/unrelated/.beads/metadata.json")
        )
        .unwrap(),
        r#"{"dolt_server_host":"external.invalid","dolt_server_port":3310}"#
    );
    assert_eq!(
        fs::read_to_string(f.target.join(".beads/config.yaml")).unwrap(),
        "dolt.host: external.invalid\ndolt.port: 3310\n"
    );
    let repeated = f.command("run").output().unwrap();
    assert!(
        repeated.status.success(),
        "{}",
        String::from_utf8_lossy(&repeated.stderr)
    );
    assert_eq!(
        f.h.calls().len(),
        calls.len(),
        "completed rerun made external calls"
    );
}

impl MoveFixture {
    fn add_return_answers(&self, a: &mut serde_json::Map<String, serde_json::Value>) {
        use serde_json::json;
        let mut add = |tool: &str, args: Vec<String>, value: serde_json::Value| {
            let key = json!([tool, args]).to_string();
            a.entry(key)
                .or_insert(json!([]))
                .as_array_mut()
                .unwrap()
                .push(json!({"stdout":value.to_string()}));
        };
        // Both rollback and back tolerate the new registration already removed by stop.
        for _ in 0..4 {
            add(
                "gc",
                vec!["cities".into(), "--json".into()],
                json!({"cities":[]}),
            );
        }
        add(
            "gc",
            vec!["stop".into(), self.target.display().to_string()],
            json!({}),
        );
        add(
            "gc",
            vec!["unregister".into(), self.target.display().to_string()],
            json!({}),
        );
        add(
            "gc",
            vec![
                "register".into(),
                self.city.display().to_string(),
                "--name".into(),
                "alder".into(),
            ],
            json!({}),
        );
        add(
            "gc",
            vec!["start".into(), self.city.display().to_string()],
            json!({}),
        );
        add(
            "gc",
            self.scoped(false, &["status", "--json"]),
            json!({"city_path":self.city,"city_name":"alder","controller":{"running":true,"mode":"supervisor"},"health":{"usable":true}}),
        );
        add(
            "bd",
            vec![
                "-C".into(),
                self.target.display().to_string(),
                "backup".into(),
                "init".into(),
                self.city.join(".dolt-backup/fixture").display().to_string(),
            ],
            json!({}),
        );
        add(
            "bd",
            vec![
                "-C".into(),
                self.target.display().to_string(),
                "backup".into(),
                "status".into(),
                "--json".into(),
            ],
            json!({"dolt":{"configured":true,"backup_url":self.city.join(".dolt-backup/fixture")}}),
        );
    }
}

#[test]
fn back_returns_a_finished_move_and_recover_leaves_a_finished_move_alone() {
    let f = MoveFixture::new();
    f.add_harnesses_and_notebook();
    let home_before = f.home_state();
    let before = checkout_tree(&f.city);
    let mut answers = f.answers();
    f.add_return_answers(&mut answers);
    f.set_answers(answers);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let calls = f.h.calls().len();
    let recover = f.command("recover").output().unwrap();
    assert!(
        recover.status.success(),
        "{}",
        String::from_utf8_lossy(&recover.stderr)
    );
    assert_eq!(f.h.calls().len(), calls);
    let back = f.command("back").output().unwrap();
    assert!(
        back.status.success(),
        "{}",
        String::from_utf8_lossy(&back.stderr)
    );
    assert_eq!(checkout_tree(&f.city), before);
    assert_eq!(f.home_state(), home_before);
    f.assert_harness_discovery(false);
    assert_eq!(git(&f.h, &f.city, &["rev-parse", "HEAD"]), f.commit);
    assert!(!f.target.exists());
}

#[test]
fn a_failed_configuration_check_returns_the_city_and_reports_the_failed_step() {
    let f = MoveFixture::new();
    let before = checkout_tree(&f.city);
    let mut answers = f.answers();
    // No forward readback of the new registry occurs on this failure.
    let cities = serde_json::json!(["gc", ["cities", "--json"]]).to_string();
    answers
        .get_mut(&cities)
        .unwrap()
        .as_array_mut()
        .unwrap()
        .pop();
    f.add_return_answers(&mut answers);
    let validate =
        serde_json::json!(["gc", f.scoped(true, &["config", "show", "--validate"])]).to_string();
    answers[&validate] =
        serde_json::json!([{"code":1,"stderr":"fixture: injected validation failure"}]);
    f.set_answers(answers);
    let out = f.command("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("validate"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(checkout_tree(&f.city), before);
    assert_eq!(git(&f.h, &f.city, &["rev-parse", "HEAD"]), f.commit);
    assert!(!f.target.exists());
    let calls = f.h.calls();
    assert!(
        calls
            .iter()
            .any(|v| v["argv"] == serde_json::json!(["start", f.city]))
    );
}

// merge and reset --keep intentionally append Git reflogs. Compare the
// checkout's files, links and modes and assert HEAD independently.
fn checkout_tree(city: &Path) -> Vec<(PathBuf, u32, Vec<u8>)> {
    tree(city)
        .into_iter()
        .filter(|(p, _, _)| !p.starts_with(".git"))
        .collect()
}

#[test]
fn live_addresses_and_hook_commands_move_before_reuse_and_return_without_historical_edits() {
    use serde_json::json;
    let f = MoveFixture::new();
    let hook = f.city.join(".agents/hooks.json");
    fs::create_dir_all(hook.parent().unwrap()).unwrap();
    let original=json!({"hooks":{"SessionStart":[{"hooks":[{"type":"command","command":format!("gc --city '{}' prime",f.city.display())}]}]},"description":format!("history at {}",f.city.display())}).to_string();
    fs::write(&hook, &original).unwrap();
    let mut answers = f.answers();
    let session = json!({"id":"fixture-session","status":"open","metadata":{"work_dir":f.city}});
    let work = json!({"id":"fixture-work","status":"in_progress","metadata":{"gc.work_dir":f.city,"command":format!("tool --directory '{}'",f.city.display())},"description":format!("historical {}",f.city.display())});
    answers[&json!(["gc", f.scoped(false, &["session", "list", "--json"])]).to_string()] = json!([{"stdout":json!({"sessions":[{"id":"fixture-session","closed":false}]}).to_string()}]);
    answers[&json!([
        "gc",
        f.scoped(
            false,
            &[
                "bd",
                "list",
                "--all",
                "--include-infra",
                "--limit",
                "0",
                "--json"
            ]
        )
    ])
    .to_string()] = json!([{"stdout":json!([work,{"id":"closed-record","status":"closed","metadata":{"work_dir":f.city}}]).to_string()}]);
    let session_show = json!([
        "gc",
        f.scoped(false, &["bd", "show", "fixture-session", "--json"])
    ])
    .to_string();
    answers.insert(
        session_show,
        json!([{"stdout":json!([session]).to_string()}]),
    );
    let changes = [
        (
            "fixture-session",
            "work_dir",
            f.city.display().to_string(),
            f.target.display().to_string(),
        ),
        (
            "fixture-work",
            "command",
            format!("tool --directory '{}'", f.city.display()),
            format!("tool --directory '{}'", f.target.display()),
        ),
        (
            "fixture-work",
            "gc.work_dir",
            f.city.display().to_string(),
            f.target.display().to_string(),
        ),
    ];
    for (id, key, before, after) in &changes {
        for value in [after, before] {
            let args = f.scoped(
                true,
                &[
                    "bd",
                    "update",
                    id,
                    "--set-metadata",
                    &format!("{key}={value}"),
                ],
            );
            answers.insert(json!(["gc", args]).to_string(), json!([{"stdout":"{}"}]));
        }
        let show = json!(["gc", f.scoped(true, &["bd", "show", id, "--json"])]).to_string();
        let queue = answers
            .entry(show)
            .or_insert(json!([]))
            .as_array_mut()
            .unwrap();
        queue.push(json!({"stdout":json!([{"id":id,"metadata":changes.iter().filter(|(other,_,_,_)|other==id).map(|(_,key,_,after)|(key.to_string(),json!(after))).collect::<serde_json::Map<_,_>>()}]).to_string()}));
    }
    for id in ["fixture-session", "fixture-work"] {
        let show = json!(["gc", f.scoped(true, &["bd", "show", id, "--json"])]).to_string();
        answers.get_mut(&show).unwrap().as_array_mut().unwrap().push(json!({"stdout":json!([{"id":id,"metadata":changes.iter().filter(|(other,_,_,_)|*other==id).map(|(_,key,_,after)|(key.to_string(),json!(after))).collect::<serde_json::Map<_,_>>()}]).to_string()}));
        if id == "fixture-work" {
            let last = answers[&show].as_array().unwrap().last().unwrap().clone();
            answers
                .get_mut(&show)
                .unwrap()
                .as_array_mut()
                .unwrap()
                .push(last);
        }
    }
    // Reverse order of the field-level inverses.
    for (id, _, _, _) in changes.iter().rev() {
        let show = json!(["gc", f.scoped(true, &["bd", "show", id, "--json"])]).to_string();
        answers.get_mut(&show).unwrap().as_array_mut().unwrap().push(json!({"stdout":json!([{"id":id,"metadata":changes.iter().filter(|(other,_,_,_)|other==id).map(|(_,key,before,_)|(key.to_string(),json!(before))).collect::<serde_json::Map<_,_>>()}]).to_string()}));
    }
    f.add_return_answers(&mut answers);
    answers
        .get_mut(&json!(["gc", ["stop", f.target]]).to_string())
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(json!({"stdout":"{}"}));
    f.set_answers(answers);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let changed: serde_json::Value =
        serde_json::from_slice(&fs::read(f.target.join(".agents/hooks.json")).unwrap()).unwrap();
    assert_eq!(
        changed["description"],
        json!(format!("history at {}", f.target.display()))
    );
    assert!(
        changed["hooks"]["SessionStart"][0]["hooks"][0]["command"]
            .as_str()
            .unwrap()
            .contains(f.target.to_str().unwrap())
    );
    let calls = f.h.calls();
    let registration = calls
        .iter()
        .position(|v| v["argv"][0] == "register")
        .unwrap();
    let updates: Vec<_> = calls
        .iter()
        .enumerate()
        .filter(|(_, v)| {
            v["argv"]
                .as_array()
                .unwrap()
                .iter()
                .any(|a| a == "--set-metadata")
        })
        .collect();
    assert_eq!(updates.len(), 3);
    assert!(updates.iter().all(|(i, _)| *i < registration));
    assert!(!calls.iter().any(|v| {
        v["argv"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a == "closed-record")
    }));
    let back = f.command("back").output().unwrap();
    assert!(
        back.status.success(),
        "{}",
        String::from_utf8_lossy(&back.stderr)
    );
    assert_eq!(fs::read_to_string(&hook).unwrap(), original);
}

#[test]
fn a_previously_unconfigured_backup_is_removed_when_the_move_is_returned() {
    use serde_json::json;
    let f = MoveFixture::new();
    fs::remove_file(f.city.join(".beads/dolt-backup.json")).unwrap();
    let mut answers = f.answers();
    f.add_return_answers(&mut answers);
    answers.insert(
        json!(["bd", ["-C", f.target, "backup", "remove"]]).to_string(),
        json!([{"stdout":"{}"}]),
    );
    let status = json!(["bd", ["-C", f.target, "backup", "status", "--json"]]).to_string();
    answers.get_mut(&status).unwrap().as_array_mut().unwrap()[1] =
        json!({"stdout":json!({"dolt":{"configured":false}}).to_string()});
    f.set_answers(answers);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let back = f.command("back").output().unwrap();
    assert!(
        back.status.success(),
        "{}",
        String::from_utf8_lossy(&back.stderr)
    );
    assert!(!f.city.join(".beads/dolt-backup.json").exists());
}

#[test]
fn failures_after_stop_return_each_completed_stage_in_reverse() {
    use serde_json::json;
    for stage in [
        "unregister",
        "apply",
        "merge",
        "validate",
        "register",
        "start",
        "backups",
        "hooks",
        "readback",
    ] {
        let mut f = MoveFixture::new();
        f.add_harnesses_and_notebook();
        let head_before = f.commit.clone();
        fs::write(f.city.join("delivery.txt"), "real delivery\n").unwrap();
        git(&f.h, &f.city, &["add", "delivery.txt"]);
        git(
            &f.h,
            &f.city,
            &[
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-qm",
                "delivery",
            ],
        );
        f.commit = git(&f.h, &f.city, &["rev-parse", "HEAD"]);
        git(&f.h, &f.city, &["reset", "--hard", &head_before]);
        if stage == "hooks" {
            fs::write(f.city.join(".gc/settings.json"), "invalid hook JSON").unwrap();
        }
        let before = checkout_tree(&f.city);
        let home_before = f.home_state();
        let mut a = f.answers();
        let cities = json!(["gc", ["cities", "--json"]]).to_string();
        if stage == "unregister" {
            a[&cities].as_array_mut().unwrap()[1] =
                json!({"stdout":json!({"cities":[{"name":"alder","path":f.city}]}).to_string()});
        }
        if stage != "readback" {
            a[&cities].as_array_mut().unwrap().pop();
        }
        f.add_return_answers(&mut a);
        let args = match stage {
            "unregister" => vec!["unregister".into(), f.city.display().to_string()],
            "validate" => f.scoped(true, &["config", "show", "--validate"]),
            "register" => vec![
                "register".into(),
                f.target.display().to_string(),
                "--name".into(),
                "cedar".into(),
            ],
            "start" => vec!["start".into(), f.target.display().to_string()],
            _ => Vec::new(),
        };
        if !args.is_empty() {
            a.insert(
                json!(["gc", args]).to_string(),
                json!([{"code":1,"stderr":"injected fixture failure"}]),
            );
        }
        if stage == "backups" {
            let init = json!([
                "bd",
                [
                    "-C",
                    f.target,
                    "backup",
                    "init",
                    f.target.join(".dolt-backup/fixture")
                ]
            ])
            .to_string();
            a[&init] = json!([{"code":1}]);
            let status = json!(["bd", ["-C", f.target, "backup", "status", "--json"]]).to_string();
            a[&status].as_array_mut().unwrap().remove(0);
        }
        if stage == "readback" {
            a[&cities].as_array_mut().unwrap()[2] =
                json!({"stdout":json!({"cities":[]}).to_string()});
        }
        if matches!(stage, "apply" | "merge") {
            let real = Command::new("sh")
                .args(["-c", "command -v git"])
                .output()
                .unwrap();
            let real = String::from_utf8(real.stdout).unwrap();
            let injection = if stage == "merge" {
                "if [ \"$1\" = merge ]; then exit 1; fi\n".to_string()
            } else {
                format!(
                    "if [ \"$1\" = commit ] && [ ! -e '{}' ]; then touch '{}'; exit 1; fi\n",
                    f.h.root.path().join("failed-notebook-commit").display(),
                    f.h.root.path().join("failed-notebook-commit").display()
                )
            };
            support::stand_in(
                &f.h.bin.join("git"),
                &format!("{injection}exec '{}' \"$@\"\n", real.trim()),
            );
        }
        f.set_answers(a);
        let out = f.command("run").output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(1),
            "{stage}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(stage),
            "{stage}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            f.city.exists(),
            "{stage}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(checkout_tree(&f.city), before, "{stage}: checkout differs");
        assert_eq!(
            git(&f.h, &f.city, &["rev-parse", "HEAD"]),
            head_before,
            "{stage}: HEAD differs"
        );
        assert!(!f.target.exists(), "{stage}: destination remains");
        assert_eq!(f.home_state(), home_before, "{stage}: fixture home differs");
        let journal: serde_json::Value = serde_json::from_slice(
            &fs::read(
                f.h.root
                    .path()
                    .join("home/state/weforge-method/city-move.json"),
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            journal["run"]["status"],
            "returned",
            "{stage}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            f.h.calls()
                .iter()
                .any(|v| v["argv"] == json!(["register", f.city, "--name", "alder"])),
            "{stage}: original city was not registered"
        );
        assert!(
            f.h.calls()
                .iter()
                .any(|v| v["argv"] == json!(["start", f.city])),
            "{stage}: original city was not restarted: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn recovery_observes_the_live_runner_lock_and_returns_a_killed_runner() {
    use serde_json::json;
    use std::time::{Duration, Instant};
    for boundary in [
        "stop",
        "unregister-command",
        "unregister",
        "validate",
        "register",
        "start",
        "backups",
        "backup-readback",
        "readback",
        "rig-readback",
        "store-readback",
    ] {
        let f = MoveFixture::new();
        let before = checkout_tree(&f.city);
        let mut a = f.answers();
        let cities = json!(["gc", ["cities", "--json"]]).to_string();
        let (tool, args, index) = match boundary {
            "stop" => ("gc", vec!["stop".into(), f.city.display().to_string()], 0),
            "unregister-command" => (
                "gc",
                vec!["unregister".into(), f.city.display().to_string()],
                0,
            ),
            "unregister" => ("gc", vec!["cities".into(), "--json".into()], 1),
            "validate" => ("gc", f.scoped(true, &["config", "show", "--validate"]), 0),
            "register" => (
                "gc",
                vec![
                    "register".into(),
                    f.target.display().to_string(),
                    "--name".into(),
                    "cedar".into(),
                ],
                0,
            ),
            "start" => (
                "gc",
                vec!["start".into(), f.target.display().to_string()],
                0,
            ),
            "backups" => (
                "bd",
                vec![
                    "-C".into(),
                    f.target.display().to_string(),
                    "backup".into(),
                    "init".into(),
                    f.target.join(".dolt-backup/fixture").display().to_string(),
                ],
                0,
            ),
            "backup-readback" => (
                "bd",
                vec![
                    "-C".into(),
                    f.target.display().to_string(),
                    "backup".into(),
                    "status".into(),
                    "--json".into(),
                ],
                0,
            ),
            "readback" => ("gc", vec!["cities".into(), "--json".into()], 2),
            "rig-readback" => ("gc", f.scoped(true, &["rig", "list", "--json"]), 0),
            "store-readback" => ("gc", f.scoped(true, &["bd", "list", "-n", "1"]), 0),
            _ => unreachable!(),
        };
        if boundary == "unregister-command" {
            a[&cities].as_array_mut().unwrap()[1] =
                json!({"stdout":json!({"cities":[{"name":"alder","path":f.city}]}).to_string()});
            a.insert(
                json!(["gc", ["unregister", f.city]]).to_string(),
                json!([{"stdout":"{}"}]),
            );
        }
        let key = json!([tool, args]).to_string();
        a[&key].as_array_mut().unwrap()[index]["sleep_secs"] = json!(2);
        // Forward registry responses not yet consumed must not be used by return.
        if matches!(
            boundary,
            "stop"
                | "unregister-command"
                | "validate"
                | "register"
                | "start"
                | "backups"
                | "backup-readback"
        ) {
            a[&cities].as_array_mut().unwrap().pop();
        }
        f.add_return_answers(&mut a);
        if boundary == "backups" {
            let status = json!(["bd", ["-C", f.target, "backup", "status", "--json"]]).to_string();
            a[&status].as_array_mut().unwrap().remove(0);
        }
        f.set_answers(a);
        let mut child = f
            .command("run")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if f.h
                .calls()
                .iter()
                .filter(|v| v["tool"] == tool && v["argv"] == json!(args))
                .count()
                > index
            {
                break;
            }
            assert!(
                Instant::now() < deadline,
                "{boundary}: runner never reached pause"
            );
            assert!(
                child.try_wait().unwrap().is_none(),
                "{boundary}: runner exited before pause"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        let calls = f.h.calls().len();
        let live = f.command("recover").output().unwrap();
        assert!(live.status.success());
        assert!(String::from_utf8_lossy(&live.stdout).contains("alive"));
        assert_eq!(f.h.calls().len(), calls);
        child.kill().unwrap();
        child.wait().unwrap();
        let prefix = format!("weforge-city-move-{}-", child.id());
        assert!(
            !fs::read_dir(std::env::temp_dir())
                .unwrap()
                .flatten()
                .any(|e| e.file_name().to_string_lossy().starts_with(&prefix)),
            "{boundary}: killed runner left command output files"
        );
        let recovered = f.command("recover").output().unwrap();
        assert!(
            recovered.status.success(),
            "{boundary}: {}",
            String::from_utf8_lossy(&recovered.stderr)
        );
        assert_eq!(
            checkout_tree(&f.city),
            before,
            "{boundary}: checkout differs"
        );
        assert!(!f.target.exists());
    }
}

#[test]
fn a_failed_return_stops_and_a_later_recover_resumes_it() {
    use serde_json::json;
    let f = MoveFixture::new();
    let mut a = f.answers();
    let cities = json!(["gc", ["cities", "--json"]]).to_string();
    a[&cities].as_array_mut().unwrap().pop();
    f.add_return_answers(&mut a);
    a[&json!(["gc", f.scoped(true, &["config", "show", "--validate"])]).to_string()] =
        json!([{"code":1}]);
    let registration = json!(["gc", ["register", f.city, "--name", "alder"]]).to_string();
    a[&registration] = json!([{"code":1},{"stdout":"{}"}]);
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("still to return: stop"));
    assert!(
        !f.h.calls()
            .iter()
            .any(|v| v["argv"] == json!(["start", f.city]))
    );
    let recover = f.command("recover").output().unwrap();
    assert!(
        recover.status.success(),
        "{}",
        String::from_utf8_lossy(&recover.stderr)
    );
    assert!(
        f.h.calls()
            .iter()
            .any(|v| v["argv"] == json!(["start", f.city]))
    );
}

#[test]
fn a_real_fast_forward_is_applied_and_back_restores_the_original_head_and_files() {
    let mut f = MoveFixture::new();
    let original = f.commit.clone();
    fs::write(f.city.join("renamed.txt"), "tracked rename commit\n").unwrap();
    git(&f.h, &f.city, &["add", "renamed.txt"]);
    git(
        &f.h,
        &f.city,
        &[
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "-qm",
            "rename",
        ],
    );
    f.commit = git(&f.h, &f.city, &["rev-parse", "HEAD"]);
    git(&f.h, &f.city, &["reset", "--hard", &original]);
    let before = checkout_tree(&f.city);
    let mut a = f.answers();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(git(&f.h, &f.target, &["rev-parse", "HEAD"]), f.commit);
    assert!(f.target.join("renamed.txt").exists());
    let back = f.command("back").output().unwrap();
    assert!(
        back.status.success(),
        "{}",
        String::from_utf8_lossy(&back.stderr)
    );
    assert_eq!(git(&f.h, &f.city, &["rev-parse", "HEAD"]), original);
    assert_eq!(checkout_tree(&f.city), before);
}

#[test]
fn a_failure_during_filesystem_application_returns_moved_roots_and_repairs() {
    use serde_json::json;
    let f = MoveFixture::new();
    let worktrees = f.h.root.path().join("home/worktrees/alder");
    fs::create_dir_all(&worktrees).unwrap();
    symlink(&worktrees, f.city.join(".gc/worktrees")).unwrap();
    git(
        &f.h,
        &f.city,
        &[
            "worktree",
            "add",
            "--detach",
            worktrees.join("hand").to_str().unwrap(),
        ],
    );
    let before = checkout_tree(&f.city);
    let worktree_before = checkout_tree(&worktrees);
    let real = Command::new("sh")
        .args(["-c", "command -v git"])
        .output()
        .unwrap();
    let real = String::from_utf8(real.stdout).unwrap();
    support::stand_in(
        &f.h.bin.join("git"),
        &format!(
            "if [ \"$1\" = worktree ] && [ \"$2\" = repair ]; then exit 1; fi\nexec '{}' \"$@\"\n",
            real.trim()
        ),
    );
    let mut a = f.answers();
    a[&json!(["gc", ["cities", "--json"]]).to_string()]
        .as_array_mut()
        .unwrap()
        .pop();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("apply failed"),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(checkout_tree(&f.city), before);
    assert_eq!(checkout_tree(&worktrees), worktree_before);
    assert!(
        f.h.calls()
            .iter()
            .any(|v| v["argv"] == json!(["start", f.city]))
    );
}

#[test]
fn an_identical_run_with_an_abbreviated_commit_is_a_no_op_after_completion() {
    let mut f = MoveFixture::new();
    f.commit.truncate(12);
    f.set_answers(f.answers());
    let first = f.command("run").output().unwrap();
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let count = f.h.calls().len();
    let again = f.command("run").output().unwrap();
    assert!(
        again.status.success(),
        "{}",
        String::from_utf8_lossy(&again.stderr)
    );
    assert_eq!(count, f.h.calls().len());
}

#[test]
fn readiness_retries_a_transient_failed_probe_instead_of_returning_the_move() {
    use serde_json::json;
    let f = MoveFixture::new();
    let mut a = f.answers();
    let status = json!(["gc", f.scoped(true, &["status", "--json"])]).to_string();
    a[&status]
        .as_array_mut()
        .unwrap()
        .insert(0, json!({"code":1}));
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn a_stale_registry_rig_default_city_fails_readback_and_returns_the_move() {
    use serde_json::json;
    let f = MoveFixture::new();
    let rig = f.h.root.path().join("home/rigs/project");
    fs::create_dir_all(rig.join(".beads")).unwrap();
    fs::write(
        rig.join(".beads/dolt-backup.json"),
        json!({"backup_url":f.city.join(".dolt-backup/pr")}).to_string(),
    )
    .unwrap();
    fs::write(
        f.h.root.path().join("home/registry/cities.toml"),
        format!(
            "[[rigs]]\nname = 'project'\npath = '{}'\ndefault_city = '{}'\n",
            rig.display(),
            f.city.display()
        ),
    )
    .unwrap();
    let mut a = f.answers();
    for moved in [false, true] {
        let city = if moved { &f.target } else { &f.city };
        let name = if moved { "cedar" } else { "alder" };
        a[&json!(["gc", f.scoped(moved, &["rig", "list", "--json"])]).to_string()] = json!([{"stdout":json!({"city_path":city,"city_name":name,"rigs":[{"name":name,"path":city,"prefix":"fixture","hq":true},{"name":"project","path":rig,"prefix":"pr","hq":false}]}).to_string()}]);
    }
    let mut query = vec![
        "--city".to_string(),
        f.city.display().to_string(),
        "--rig".into(),
        "project".into(),
    ];
    query.extend(
        [
            "bd",
            "list",
            "--all",
            "--include-infra",
            "--limit",
            "0",
            "--json",
        ]
        .into_iter()
        .map(str::to_string),
    );
    a.insert(json!(["gc", query]).to_string(), json!([{"stdout":"[]"}]));
    let mut query = vec![
        "--city".to_string(),
        f.target.display().to_string(),
        "--rig".into(),
        "project".into(),
    ];
    query.extend(["bd", "list", "-n", "1"].into_iter().map(str::to_string));
    a.insert(json!(["gc", query]).to_string(), json!([{"stdout":"[]"}]));
    for (moved, address) in [
        (true, f.target.join(".dolt-backup/pr")),
        (false, f.city.join(".dolt-backup/pr")),
    ] {
        a.insert(
            json!(["bd", ["-C", rig, "backup", "init", address]]).to_string(),
            json!([{"stdout":"{}"}]),
        );
        let _ = moved;
    }
    a.insert(json!(["bd",["-C",rig,"backup","status","--json"]]).to_string(),json!([
        {"stdout":json!({"dolt":{"configured":true,"backup_url":f.target.join(".dolt-backup/pr")}}).to_string()},
        {"stdout":json!({"dolt":{"configured":true,"backup_url":f.city.join(".dolt-backup/pr")}}).to_string()}
    ]));
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("default_city"));
    assert!(f.city.exists());
    assert!(!f.target.exists());
}

#[test]
fn a_relative_xdg_state_setting_uses_the_home_state_directory() {
    let f = MoveFixture::new();
    f.set_answers(f.answers());
    let out = f
        .command("run")
        .env("XDG_STATE_HOME", "relative")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        f.h.root
            .path()
            .join("home/.local/state/weforge-method/city-move.json")
            .exists()
    );
    assert!(!f.h.root.path().join("relative").exists());
}

#[test]
fn recovery_waits_for_interrupted_git_children_before_returning_moved_roots() {
    use serde_json::json;
    use std::time::{Duration, Instant};
    for phase in ["apply", "merge"] {
        let f = MoveFixture::new();
        if phase == "apply" {
            let worktrees = f.h.root.path().join("home/worktrees/alder");
            fs::create_dir_all(&worktrees).unwrap();
            symlink(&worktrees, f.city.join(".gc/worktrees")).unwrap();
            git(
                &f.h,
                &f.city,
                &[
                    "worktree",
                    "add",
                    "--detach",
                    worktrees.join("hand").to_str().unwrap(),
                ],
            );
        }
        let before = checkout_tree(&f.city);
        let real = Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap();
        let real = String::from_utf8(real.stdout).unwrap();
        let marker = f.h.root.path().join("git-started");
        let done = f.h.root.path().join("git-finished");
        let condition = if phase == "apply" {
            "[ \"$1\" = worktree ] && [ \"$2\" = repair ]"
        } else {
            "[ \"$1\" = merge ]"
        };
        support::stand_in(
            &f.h.bin.join("git"),
            &format!(
                "if {condition}; then (sleep 1; printf done > '{}') & printf started > '{}'; wait; exit 1; fi\nexec '{}' \"$@\"\n",
                done.display(),
                marker.display(),
                real.trim()
            ),
        );
        let mut a = f.answers();
        a[&json!(["gc", ["cities", "--json"]]).to_string()]
            .as_array_mut()
            .unwrap()
            .pop();
        f.add_return_answers(&mut a);
        f.set_answers(a);
        let mut child = f
            .command("run")
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !marker.exists() {
            assert!(Instant::now() < deadline, "{phase}: git was not reached");
            assert!(
                child.try_wait().unwrap().is_none(),
                "{phase}: runner exited before git"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        child.kill().unwrap();
        child.wait().unwrap();
        let out = f.command("recover").output().unwrap();
        assert!(
            out.status.success(),
            "{phase}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            done.exists(),
            "{phase}: returned roots while interrupted git still held them"
        );
        assert_eq!(checkout_tree(&f.city), before);
        assert!(!f.target.exists());
    }
}

#[test]
fn a_lifecycle_command_cannot_finish_late_after_its_runner_is_killed() {
    use serde_json::json;
    use std::time::{Duration, Instant};
    let f = MoveFixture::new();
    let tools = f.h.root.path().join("tools");
    fs::create_dir_all(&tools).unwrap();
    symlink(env!("CARGO_BIN_EXE_weforge-test-double"), tools.join("gc")).unwrap();
    fs::remove_file(f.h.bin.join("gc")).unwrap();
    let marker = f.h.root.path().join("stop-started");
    let late = f.h.root.path().join("late-stop");
    support::stand_in(
        &f.h.bin.join("gc"),
        &format!(
            "if [ \"$1\" = stop ]; then printf started > '{}'; sleep 1; printf late > '{}'; exit 0; fi\nexec '{}' \"$@\"\n",
            marker.display(),
            late.display(),
            tools.join("gc").display()
        ),
    );
    let mut a = f.answers();
    a[&json!(["gc", ["cities", "--json"]]).to_string()]
        .as_array_mut()
        .unwrap()
        .pop();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let mut child = f
        .command("run")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !marker.exists() {
        assert!(Instant::now() < deadline);
        assert!(child.try_wait().unwrap().is_none());
        std::thread::sleep(Duration::from_millis(5));
    }
    child.kill().unwrap();
    child.wait().unwrap();
    let out = f.command("recover").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    std::thread::sleep(Duration::from_millis(1100));
    assert!(
        !late.exists(),
        "orphan lifecycle command completed after recovery"
    );
}

impl MoveFixture {
    // Run an injected side effect at the final store readback, after all writes.
    fn before_readback(&self, script: &str) {
        let real_dir = self.h.bin.join("double");
        fs::create_dir_all(&real_dir).unwrap();
        fs::rename(self.h.bin.join("gc"), real_dir.join("gc")).unwrap();
        support::stand_in(
            &self.h.bin.join("gc"),
            &format!(
                "if [ \"$3 $4 $5\" = 'bd list -n' ]; then\n{script}\nfi\nexec '{}' \"$@\"\n",
                real_dir.join("gc").display()
            ),
        );
    }
}

#[test]
fn final_readback_rejects_an_earlier_root_reintroduced_into_a_rewritten_file() {
    for relative in [".gc/site.toml", ".gc/settings.json"] {
        let f = MoveFixture::new();
        fs::write(
            f.city.join(".gc/settings.json"),
            format!(r#"{{"command":"gc --city {} prime"}}"#, f.city.display()),
        )
        .unwrap();
        let mut a = f.answers();
        f.add_return_answers(&mut a);
        f.set_answers(a);
        f.before_readback(&format!(
            "printf '%s' '{}' >> '{}'",
            f.city.display(),
            f.target.join(relative).display()
        ));
        let out = f.command("run").output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(1),
            "{relative}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("earlier root"),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn final_readback_rejects_lost_harness_discovery() {
    for kind in ["claude-directory", "claude", "codex", "antigravity"] {
        let f = MoveFixture::new();
        let home = f.h.root.path().join("home");
        let (file, before, corrupt) = match kind {
            "claude-directory" => {
                let key = |p: &Path| p.to_str().unwrap().replace(['/', '.'], "-");
                let old = home.join(".claude/projects").join(key(&f.city));
                fs::create_dir_all(&old).unwrap();
                let moved = home.join(".claude/projects").join(key(&f.target));
                (
                    old,
                    String::new(),
                    format!("mv '{}' '{}.lost'", moved.display(), moved.display()),
                )
            }
            "claude" => (
                home.join(".claude.json"),
                serde_json::json!({"projects":{f.city.to_str().unwrap():true}}).to_string(),
                String::from("printf '%s' '{\"projects\":{}}'"),
            ),
            "codex" => (
                home.join(".codex/config.toml"),
                format!("[projects.'{}']\ntrust_level='trusted'\n", f.city.display()),
                String::from("printf '%s' '# discovery lost'"),
            ),
            _ => (
                home.join(".gemini/antigravity-cli/cache/last_conversations.json"),
                serde_json::json!({f.city.to_str().unwrap():"uuid"}).to_string(),
                String::from("printf '%s' '{}'"),
            ),
        };
        let script = if kind == "claude-directory" {
            corrupt
        } else {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, before).unwrap();
            format!("{corrupt} > '{}'", file.display())
        };
        let mut a = f.answers();
        f.add_return_answers(&mut a);
        f.set_answers(a);
        f.before_readback(&script);
        let out = f.command("run").output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(1),
            "{kind}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains("discovery"),
            "{kind}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

impl MoveFixture {
    fn add_harnesses_and_notebook(&self) {
        use serde_json::json;
        let home = self.h.root.path().join("home");
        let worktrees = home.join("worktrees/alder");
        fs::create_dir_all(&worktrees).unwrap();
        symlink(&worktrees, self.city.join(".gc/worktrees")).unwrap();
        git(
            &self.h,
            &self.city,
            &[
                "worktree",
                "add",
                "-qb",
                "hand",
                worktrees.join("hand").to_str().unwrap(),
            ],
        );
        let notebook = home.join("state/weforge-method/alder/liaison-notebook");
        fs::create_dir_all(&notebook).unwrap();
        fs::write(
            notebook.join("index.md"),
            format!(
                "---\ncity: {}\n---\n\nPRIVATE BODY: {}\n",
                self.city.display(),
                self.city.display()
            ),
        )
        .unwrap();
        for args in [
            vec!["init", "-q", "-b", "main"],
            vec!["config", "user.name", "Fixture"],
            vec!["config", "user.email", "fixture@example.invalid"],
            vec!["add", "index.md"],
            vec!["commit", "-qm", "fixture"],
        ] {
            git(&self.h, &notebook, &args);
        }
        fs::create_dir_all(self.city.join(".gc/agents/liaison")).unwrap();
        fs::write(
            self.city.join(".gc/agents/liaison/.liaison-notebook"),
            format!("{}\n", notebook.display()),
        )
        .unwrap();
        let roots = [&self.city, &worktrees.join("hand")];
        let mut projects = serde_json::Map::new();
        let mut cache = serde_json::Map::new();
        let mut history = String::new();
        let mut config = String::from("# preserved comment\n");
        for (i, root) in roots.iter().enumerate() {
            let key = root.to_str().unwrap().replace(['/', '.'], "-");
            let directory = home.join(".claude/projects").join(key);
            fs::create_dir_all(&directory).unwrap();
            fs::write(
                directory.join("session.jsonl"),
                format!("opaque conversation {}", self.city.display()),
            )
            .unwrap();
            projects.insert(
                root.to_str().unwrap().to_string(),
                json!({"trust":true,"opaque":self.city}),
            );
            cache.insert(
                root.to_str().unwrap().to_string(),
                json!(format!("uuid-{i}")),
            );
            history.push_str(&format!(
                "{}\n",
                json!({"workspace":root,"id":format!("uuid-{i}"),"text":self.city})
            ));
            config.push_str(&format!(
                "[projects.'{}']\ntrust_level='trusted'\n",
                root.display()
            ));
            let rollout = home.join(format!(".codex/sessions/rollout-{i}.jsonl"));
            fs::create_dir_all(rollout.parent().unwrap()).unwrap();
            fs::write(
                &rollout,
                format!(
                    "{}\n{}\n",
                    json!({"type":"session_meta","payload":{"id":format!("uuid-{i}"),"cwd":root}}),
                    json!({"text":self.city})
                ),
            )
            .unwrap();
        }
        let ag = home.join(".gemini/antigravity-cli");
        for (file, contents) in [
            (
                home.join(".claude.json"),
                json!({"projects":projects}).to_string(),
            ),
            (home.join(".codex/config.toml"), config),
            (
                ag.join("cache/last_conversations.json"),
                json!(cache).to_string(),
            ),
            (ag.join("history.jsonl"), history),
            (
                ag.join("settings.json"),
                json!({"trustedWorkspaces":projects}).to_string(),
            ),
        ] {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, contents).unwrap();
        }
        let script = r#"
import sqlite3,sys,json
home,city,work=sys.argv[1:]
for relative,table,column in [('.codex/state_5.sqlite','threads','cwd'),('.gemini/antigravity-cli/conversation_summaries.db','summaries','workspace_uris')]:
 c=sqlite3.connect(home+'/'+relative)
 c.execute('CREATE TABLE '+table+'(id TEXT PRIMARY KEY, '+column+' TEXT, body BLOB)')
 for i,path in enumerate([city,work]):
  value=path if column=='cwd' else json.dumps(['file://'+path])
  c.execute('INSERT INTO '+table+' VALUES(?,?,?)',('uuid-'+str(i),value,b'opaque\x00\xff'))
 c.commit();c.close()
"#;
        let out = Command::new("python3")
            .args(["-I", "-c", script])
            .arg(&home)
            .arg(&self.city)
            .arg(worktrees.join("hand"))
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        // Another city's rig must remain unmodified. The live city's store is
        // external; moving its backup address must not alter its endpoint.
        let unrelated = home.join("rigs/unrelated");
        fs::create_dir_all(unrelated.join(".beads")).unwrap();
        fs::write(
            unrelated.join(".beads/metadata.json"),
            r#"{"dolt_server_host":"external.invalid","dolt_server_port":3310}"#,
        )
        .unwrap();
        fs::write(
            home.join("registry/cities.toml"),
            format!(
                "[[rigs]]\nname='unrelated'\npath='{}'\ndefault_city='/unrelated/city'\n",
                unrelated.display()
            ),
        )
        .unwrap();
        fs::write(self.city.join(".beads/metadata.json"), r#"{"dolt_database":"fixture","dolt_server_host":"external.invalid","dolt_server_port":3310}"#).unwrap();
        fs::write(
            self.city.join(".beads/config.yaml"),
            "dolt.host: external.invalid\ndolt.port: 3310\n",
        )
        .unwrap();
    }

    fn home_state(&self) -> Vec<(PathBuf, u32, Vec<u8>)> {
        let home = self.h.root.path().join("home");
        tree(&home).into_iter().filter(|(p,_,_)| {
            !p.components().any(|c| c.as_os_str()==".git")
                && !["state/weforge-method/city-move.json", "state/weforge-method/city-move.lock"].iter().any(|f|p==Path::new(f))
        }).map(|(p, mode, bytes)| {
            if ["sqlite", "db"].iter().any(|e| p.extension().is_some_and(|ext| ext==*e)) {
                // SQLite transaction counters differ; compare schemas, selectors,
                // IDs and opaque values rather than physical page headers.
                let out=Command::new("python3").args(["-I","-c","import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); print('\\n'.join(c.iterdump())); c.close()"]).arg(home.join(&p)).output().unwrap();
                assert!(out.status.success()); (p, mode, out.stdout)
            } else { (p, mode, bytes) }
        }).collect()
    }
}

impl MoveFixture {
    fn add_one_address(&self, a: &mut serde_json::Map<String, serde_json::Value>, stale: bool) {
        use serde_json::json;
        let before = json!({"id":"fixture-work","status":"open","metadata":{"work_dir":self.city}});
        let after =
            json!({"id":"fixture-work","status":"open","metadata":{"work_dir":self.target}});
        a[&json!([
            "gc",
            self.scoped(
                false,
                &[
                    "bd",
                    "list",
                    "--all",
                    "--include-infra",
                    "--limit",
                    "0",
                    "--json"
                ]
            )
        ])
        .to_string()] = json!([{"stdout":json!([before.clone()]).to_string()}]);
        for path in [&self.target, &self.city] {
            a.insert(
                json!([
                    "gc",
                    self.scoped(
                        true,
                        &[
                            "bd",
                            "update",
                            "fixture-work",
                            "--set-metadata",
                            &format!("work_dir={}", path.display())
                        ]
                    )
                ])
                .to_string(),
                json!([{"stdout":"{}"}]),
            );
        }
        a.insert(
            json!([
                "gc",
                self.scoped(true, &["bd", "show", "fixture-work", "--json"])
            ])
            .to_string(),
            json!([
                {"stdout":json!([after.clone()]).to_string()},
                {"stdout":json!([if stale {before.clone()} else {after}]).to_string()},
                {"stdout":json!([before]).to_string()}
            ]),
        );
    }

    fn assert_harness_discovery(&self, moved: bool) {
        use serde_json::json;
        let home = self.h.root.path().join("home");
        let city = if moved { &self.target } else { &self.city };
        let worktrees = home
            .join("worktrees")
            .join(city.file_name().unwrap())
            .join("hand");
        for (i, root) in [city, &worktrees].into_iter().enumerate() {
            let directory = home
                .join(".claude/projects")
                .join(root.to_str().unwrap().replace(['/', '.'], "-"));
            assert_eq!(
                fs::read_to_string(directory.join("session.jsonl")).unwrap(),
                format!("opaque conversation {}", self.city.display())
            );
            let claude: serde_json::Value =
                serde_json::from_slice(&fs::read(home.join(".claude.json")).unwrap()).unwrap();
            assert_eq!(
                claude["projects"][root.to_str().unwrap()]["opaque"],
                json!(self.city)
            );
            let config: toml::Value = fs::read_to_string(home.join(".codex/config.toml"))
                .unwrap()
                .parse()
                .unwrap();
            assert_eq!(
                config["projects"][root.to_str().unwrap()]["trust_level"].as_str(),
                Some("trusted")
            );
            let cache: serde_json::Value = serde_json::from_slice(
                &fs::read(home.join(".gemini/antigravity-cli/cache/last_conversations.json"))
                    .unwrap(),
            )
            .unwrap();
            assert_eq!(cache[root.to_str().unwrap()], json!(format!("uuid-{i}")));
            let rollout =
                fs::read_to_string(home.join(format!(".codex/sessions/rollout-{i}.jsonl")))
                    .unwrap();
            let metadata: serde_json::Value =
                serde_json::from_str(rollout.lines().next().unwrap()).unwrap();
            assert_eq!(metadata["payload"]["cwd"], json!(root));
            assert!(
                rollout
                    .lines()
                    .nth(1)
                    .unwrap()
                    .contains(self.city.to_str().unwrap())
            );
        }
        let script = r#"
import sqlite3,sys,json
home,city,work=sys.argv[1:]
for relative,table,column in [('.codex/state_5.sqlite','threads','cwd'),('.gemini/antigravity-cli/conversation_summaries.db','summaries','workspace_uris')]:
 c=sqlite3.connect(home+'/'+relative)
 for i,path in enumerate([city,work]):
  value=path if column=='cwd' else json.dumps(['file://'+path])
  assert c.execute('SELECT id,body FROM '+table+' WHERE '+column+'=?',(value,)).fetchone()==('uuid-'+str(i),b'opaque\x00\xff')
 c.close()
"#;
        let out = Command::new("python3")
            .args(["-I", "-c", script])
            .arg(&home)
            .arg(city)
            .arg(worktrees)
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn final_readback_rejects_operational_metadata_that_drifted_back_to_an_earlier_root() {
    let f = MoveFixture::new();
    let mut a = f.answers();
    f.add_return_answers(&mut a);
    f.add_one_address(&mut a, true);
    a.get_mut(&serde_json::json!(["gc", ["stop", f.target]]).to_string())
        .unwrap()
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!({"stdout":"{}"}));
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("operational address"));
    assert!(f.city.exists());
    assert!(!f.target.exists());
}

#[test]
fn inverse_readback_rejects_lost_harness_discovery_before_marking_returned() {
    let f = MoveFixture::new();
    f.add_harnesses_and_notebook();
    let mut a = f.answers();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let moved = f.command("run").output().unwrap();
    assert!(
        moved.status.success(),
        "{}",
        String::from_utf8_lossy(&moved.stderr)
    );
    let double = f.h.bin.join("double");
    fs::create_dir_all(&double).unwrap();
    fs::rename(f.h.bin.join("gc"), double.join("gc")).unwrap();
    support::stand_in(
        &f.h.bin.join("gc"),
        &format!(
            "if [ \"$1\" = start ] && [ \"$2\" = '{}' ]; then printf '%s' '{{\"projects\":{{}}}}' > '{}'; fi\nexec '{}' \"$@\"\n",
            f.city.display(),
            f.h.root.path().join("home/.claude.json").display(),
            double.join("gc").display()
        ),
    );
    let returned = f.command("back").output().unwrap();
    assert_eq!(returned.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&returned.stderr).contains("discovery"),
        "{}",
        String::from_utf8_lossy(&returned.stderr)
    );
    let j: serde_json::Value = serde_json::from_slice(
        &fs::read(
            f.h.root
                .path()
                .join("home/state/weforge-method/city-move.json"),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(j["run"]["status"], "returning");
}

#[test]
fn rebasing_hook_keys_refuses_collisions_and_returns_the_original_file() {
    let f = MoveFixture::new();
    let hook = f.city.join(".gc/settings.json");
    let original =
        serde_json::json!({f.city.to_str().unwrap():"first",f.target.to_str().unwrap():"second"})
            .to_string();
    fs::write(&hook, &original).unwrap();
    let mut a = f.answers();
    a.get_mut(&serde_json::json!(["gc", ["cities", "--json"]]).to_string())
        .unwrap()
        .as_array_mut()
        .unwrap()
        .pop();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("hook key collision"));
    assert_eq!(fs::read_to_string(hook).unwrap(), original);
}

#[test]
fn final_readback_rejects_partial_loss_of_harness_discovery() {
    let f = MoveFixture::new();
    f.add_harnesses_and_notebook();
    let mut a = f.answers();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let file = f.h.root.path().join("home/.claude.json");
    let work = f.h.root.path().join("home/worktrees/cedar/hand");
    f.before_readback(&format!("python3 -c 'import json,sys; p,k=sys.argv[1:]; v=json.load(open(p)); del v[\"projects\"][k]; json.dump(v,open(p,\"w\"))' '{}' '{}'",file.display(),work.display()));
    let out = f.command("run").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("discovery"));
}

#[test]
fn harness_readback_leaves_opaque_path_values_without_discovery_selectors_unchanged() {
    let f = MoveFixture::new();
    let home = f.h.root.path().join("home");
    fs::create_dir_all(home.join(".codex")).unwrap();
    let before = format!("[other]\nopaque='{}'\n", f.city.display());
    fs::write(home.join(".codex/config.toml"), &before).unwrap();
    f.set_answers(f.answers());
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        fs::read_to_string(home.join(".codex/config.toml")).unwrap(),
        before
    );
}

#[test]
fn final_readback_checks_decoded_hook_paths_as_well_as_literal_bytes() {
    let f = MoveFixture::new();
    let file = f.city.join(".gc/settings.json");
    // The address is deliberately in an unsupported command context. It must
    // be rejected even when JSON escapes hide its literal byte sequence.
    let original = serde_json::json!({"command":format!("prefix{{{}",f.city.display())})
        .to_string()
        .replace('/', "\\/");
    fs::write(&file, &original).unwrap();
    let mut a = f.answers();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert_eq!(
        out.status.code(),
        Some(1),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stderr).contains("earlier root"));
    assert_eq!(fs::read_to_string(file).unwrap(), original);
}

#[test]
fn back_restores_a_tmpfiles_skeleton_and_empty_destination_worktrees() {
    let f = MoveFixture::new();
    f.add_harnesses_and_notebook();
    let later_worktrees = f.h.root.path().join("home/worktrees/cedar");
    fs::create_dir_all(&later_worktrees).unwrap();
    fs::create_dir_all(f.target.join(".gc")).unwrap();
    symlink(&later_worktrees, f.target.join(".gc/worktrees")).unwrap();
    let before = f.home_state();
    let mut a = f.answers();
    f.add_return_answers(&mut a);
    f.set_answers(a);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let returned = f.command("back").output().unwrap();
    assert!(
        returned.status.success(),
        "{}",
        String::from_utf8_lossy(&returned.stderr)
    );
    assert_eq!(f.home_state(), before);
}

#[test]
fn a_name_extending_the_earlier_name_completes_and_returns_the_move() {
    for name in ["alder-2", "alder.v2", "alder2"] {
        let f = MoveFixture::with_name(name);
        f.add_harnesses_and_notebook();
        let before = f.home_state();
        let mut answers = f.answers();
        f.add_return_answers(&mut answers);
        f.set_answers(answers);
        let out = f.command("run").output().unwrap();
        assert!(
            out.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        f.assert_harness_discovery(true);
        assert!(!f.city.exists());
        assert!(f.target.join("city.toml").exists());
        let out = f.command("back").output().unwrap();
        assert!(
            out.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        f.assert_harness_discovery(false);
        assert_eq!(f.home_state(), before, "{name}");
    }
}

#[test]
fn hook_roots_before_shell_delimiters_are_rebased_and_returned() {
    let f = MoveFixture::new();
    let delimiters = [";", "&&", "|", ">", "<", "`", "$", "\\"];
    let hooks = |root: &Path| {
        serde_json::json!({"commands": delimiters.map(|delimiter| {
            format!("cd {}{delimiter}gc prime", root.display())
        })})
    };
    let original = hooks(&f.city).to_string();
    fs::write(f.city.join(".gc/settings.json"), &original).unwrap();
    let mut answers = f.answers();
    f.add_return_answers(&mut answers);
    f.set_answers(answers);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let actual: serde_json::Value =
        serde_json::from_slice(&fs::read(f.target.join(".gc/settings.json")).unwrap()).unwrap();
    assert_eq!(actual, hooks(&f.target));
    let out = f.command("back").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        fs::read_to_string(f.city.join(".gc/settings.json")).unwrap(),
        original
    );
}

#[test]
fn hook_readback_rejects_reintroduced_roots_before_shell_delimiters() {
    for escape_paths in [false, true] {
        let f = MoveFixture::new();
        let original = serde_json::json!({"command":format!("cd {}",f.city.display())}).to_string();
        fs::write(f.city.join(".gc/settings.json"), &original).unwrap();
        let mut answers = f.answers();
        f.add_return_answers(&mut answers);
        f.set_answers(answers);
        let stale =
            serde_json::json!({"command":format!("cd {};gc prime",f.city.display())}).to_string();
        let encoded = if escape_paths {
            stale.replace('/', "\\/")
        } else {
            stale
        };
        f.before_readback(&format!(
            "printf '%s' '{}' > '{}'",
            encoded,
            f.target.join(".gc/settings.json").display()
        ));
        let out = f.command("run").output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(1),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(String::from_utf8_lossy(&out.stderr).contains("earlier root"));
        assert_eq!(
            fs::read_to_string(f.city.join(".gc/settings.json")).unwrap(),
            original
        );
    }
}

#[test]
fn hook_readback_preserves_sibling_paths_that_share_an_earlier_root_prefix() {
    use serde_json::json;
    for escape_paths in [false, true] {
        let f = MoveFixture::new();
        let sibling = f.city.with_file_name("alder-tools");
        let original = json!({
            "command": format!("gc --city {} prime", f.city.display()),
            "sibling": format!("gc --city {} prime", sibling.display()),
            sibling.to_str().unwrap(): sibling.join("hook.sh"),
        });
        fs::write(f.city.join(".gc/settings.json"), original.to_string()).unwrap();
        let mut answers = f.answers();
        f.add_return_answers(&mut answers);
        f.set_answers(answers);
        let expected = json!({
            "command": format!("gc --city {} prime", f.target.display()),
            "sibling": original["sibling"],
            sibling.to_str().unwrap(): sibling.join("hook.sh"),
        });
        // Exercise both raw bytes and decoded JSON with the sibling path retained.
        let expected_json = expected.to_string();
        let encoded = if escape_paths {
            expected_json.replace('/', "\\/")
        } else {
            expected_json
        };
        f.before_readback(&format!(
            "printf '%s' '{}' > '{}'",
            encoded,
            f.target.join(".gc/settings.json").display()
        ));
        let out = f.command("run").output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let actual: serde_json::Value =
            serde_json::from_slice(&fs::read(f.target.join(".gc/settings.json")).unwrap()).unwrap();
        assert_eq!(actual, expected);
        let out = f.command("back").output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let actual: serde_json::Value =
            serde_json::from_slice(&fs::read(f.city.join(".gc/settings.json")).unwrap()).unwrap();
        assert_eq!(actual, original);
    }
}

#[test]
fn back_refuses_record_or_head_drift_before_stopping_the_city() {
    for drift in [
        "file",
        "head",
        "missing-worktree-pointer",
        "changed-worktree-pointer",
        "hook",
        "missing-hook",
        "tracked",
    ] {
        let f = MoveFixture::new();
        f.add_harnesses_and_notebook();
        fs::write(
            f.city.join(".gc/settings.json"),
            serde_json::json!({"command":format!("gc --city {} prime", f.city.display())})
                .to_string(),
        )
        .unwrap();
        let mut answers = f.answers();
        f.add_return_answers(&mut answers);
        f.set_answers(answers);
        let out = f.command("run").output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let expected = match drift {
            "file" => {
                let file = f.target.join(".gc/scope-ownership.json");
                fs::write(&file, "{\"new\":true}").unwrap();
                file.display().to_string()
            }
            "head" => {
                git(
                    &f.h,
                    &f.target,
                    &[
                        "-c",
                        "user.name=Fixture",
                        "-c",
                        "user.email=fixture@example.invalid",
                        "commit",
                        "--allow-empty",
                        "-qm",
                        "later work",
                    ],
                );
                "HEAD".into()
            }
            "hook" => {
                let file = f.target.join(".gc/settings.json");
                fs::write(&file, "{\"new\":true}").unwrap();
                file.display().to_string()
            }
            "missing-hook" => {
                let file = f.target.join(".gc/settings.json");
                fs::remove_file(&file).unwrap();
                format!("rollback hook drift: {}", file.display())
            }
            "tracked" => {
                fs::write(f.target.join("city.toml"), "name='later change'\n").unwrap();
                "tracked".into()
            }
            "changed-worktree-pointer" => {
                let file = f.h.root.path().join("home/worktrees/cedar/hand/.git");
                fs::write(&file, "gitdir: /nonexistent\n").unwrap();
                file.display().to_string()
            }
            _ => {
                let file = f.h.root.path().join("home/worktrees/cedar/hand/.git");
                fs::remove_file(&file).unwrap();
                file.display().to_string()
            }
        };
        let before = tree(&f.h.root.path().join("home"));
        let calls = f.h.calls().len();
        let out = f.command("back").output().unwrap();
        assert_eq!(
            out.status.code(),
            Some(1),
            "{drift}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stderr).contains(&expected),
            "{drift}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(
            f.h.calls().len(),
            calls,
            "{drift}: rollback stopped the city"
        );
        assert_eq!(
            tree(&f.h.root.path().join("home")),
            before,
            "{drift}: refusal changed state"
        );
    }
}

#[test]
fn back_handles_removed_worktrees_and_refuses_new_ones_before_stopping() {
    for add_new in [false, true] {
        let f = MoveFixture::new();
        f.add_harnesses_and_notebook();
        let hook =
            f.h.root
                .path()
                .join("home/worktrees/alder/hand/.gc/settings.json");
        fs::create_dir_all(hook.parent().unwrap()).unwrap();
        fs::write(&hook, r#"{"hooks": {}}"#).unwrap();
        let mut answers = f.answers();
        f.add_return_answers(&mut answers);
        f.set_answers(answers);
        let out = f.command("run").output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let trees = f.h.root.path().join("home/worktrees/cedar");
        git(
            &f.h,
            &f.target,
            &[
                "worktree",
                "remove",
                "--force",
                trees.join("hand").to_str().unwrap(),
            ],
        );
        if add_new {
            git(
                &f.h,
                &f.target,
                &[
                    "worktree",
                    "add",
                    "--detach",
                    trees.join("fresh-hand").to_str().unwrap(),
                ],
            );
        }
        let calls = f.h.calls().len();
        let out = f.command("back").output().unwrap();
        if add_new {
            assert_eq!(out.status.code(), Some(1));
            assert!(String::from_utf8_lossy(&out.stderr).contains("fresh-hand"));
            assert_eq!(f.h.calls().len(), calls);
            assert!(f.target.exists());
            git(&f.h, &trees.join("fresh-hand"), &["status", "--porcelain"]);
        } else {
            assert!(
                out.status.success(),
                "{}",
                String::from_utf8_lossy(&out.stderr)
            );
            assert!(f.city.exists());
            assert!(
                !hook.exists(),
                "rollback resurrected the removed worktree hook"
            );
            assert!(!hook.parent().unwrap().exists());
            assert!(!git(&f.h, &f.city, &["worktree", "list", "--porcelain"]).contains("/cedar"));
        }
    }
}

#[test]
fn final_and_inverse_readback_allow_new_claude_selectors() {
    readback_allows_new_selectors("claude");
}

#[test]
fn final_and_inverse_readback_allow_new_codex_selectors() {
    readback_allows_new_selectors("codex");
}

fn readback_allows_new_selectors(kind: &str) {
    let f = MoveFixture::new();
    f.add_harnesses_and_notebook();
    let mut answers = f.answers();
    f.add_return_answers(&mut answers);
    f.set_answers(answers);
    let home = f.h.root.path().join("home");
    let fresh = home.join("worktrees/cedar/fresh-hand");
    let script = if kind == "claude" {
        format!(
            "python3 -I -c 'import json,sys; p,k=sys.argv[1:]; v=json.load(open(p)); v[\"projects\"][k]={{}}; json.dump(v,open(p,\"w\"))' '{}' '{}'",
            home.join(".claude.json").display(),
            fresh.display()
        )
    } else {
        format!(
            "python3 -I -c 'import sqlite3,sys; c=sqlite3.connect(sys.argv[1]); c.execute(\"INSERT OR REPLACE INTO threads VALUES(?,?,?)\",(\"fresh\",sys.argv[2],b\"opaque\")); c.commit()' '{}' '{}'",
            home.join(".codex/state_5.sqlite").display(),
            fresh.display()
        )
    };
    f.before_readback(&script);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{kind}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let journal = home.join("state/weforge-method/city-move.json");
    let state: serde_json::Value = serde_json::from_slice(&fs::read(&journal).unwrap()).unwrap();
    assert_eq!(state["run"]["status"], "finished");
    let out = f.command("back").output().unwrap();
    assert!(
        out.status.success(),
        "{kind}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    f.assert_harness_discovery(false);
    let state: serde_json::Value = serde_json::from_slice(&fs::read(&journal).unwrap()).unwrap();
    assert_eq!(state["run"]["status"], "returned");
}

#[test]
fn back_preserves_later_changes_to_hooks_the_move_left_unchanged() {
    let f = MoveFixture::new();
    f.add_harnesses_and_notebook();
    fs::write(f.city.join(".gc/settings.json"), r#"{"hooks": {}}"#).unwrap();
    let mut answers = f.answers();
    f.add_return_answers(&mut answers);
    f.set_answers(answers);
    let out = f.command("run").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let later = r#"{"hooks": {"later": true}}"#;
    fs::write(f.target.join(".gc/settings.json"), later).unwrap();
    let out = f.command("back").output().unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        fs::read_to_string(f.city.join(".gc/settings.json")).unwrap(),
        later
    );
}

#[test]
fn back_does_not_resurrect_rewritten_hooks_in_removed_directories() {
    for worktree in [true, false] {
        let f = MoveFixture::new();
        f.add_harnesses_and_notebook();
        let relative = if worktree {
            "home/worktrees/alder/hand"
        } else {
            "home/cities/alder/.gc/agents/reaped"
        };
        let earlier = f.h.root.path().join(relative);
        let later = PathBuf::from(earlier.to_str().unwrap().replace("alder", "cedar"));
        let hook = earlier.join(".gc/settings.json");
        fs::create_dir_all(hook.parent().unwrap()).unwrap();
        fs::write(
            &hook,
            serde_json::json!({"command":format!("gc --city {} prime", f.city.display())})
                .to_string(),
        )
        .unwrap();
        let mut answers = f.answers();
        f.add_return_answers(&mut answers);
        f.set_answers(answers);
        let out = f.command("run").output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let rewritten = fs::read_to_string(later.join(".gc/settings.json")).unwrap();
        assert!(rewritten.contains(f.target.to_str().unwrap()));
        if worktree {
            git(
                &f.h,
                &f.target,
                &["worktree", "remove", "--force", later.to_str().unwrap()],
            );
        } else {
            fs::remove_dir_all(&later).unwrap();
        }
        let out = f.command("back").output().unwrap();
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(f.city.exists());
        assert!(
            !earlier.exists(),
            "rollback resurrected {}",
            earlier.display()
        );
        assert!(!later.exists());
    }
}
