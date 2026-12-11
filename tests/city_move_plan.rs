//! Move planning uses observed facts; it must not execute the steps it returns.

use std::fs;
use std::os::unix::fs::symlink;

use tempfile::tempdir;
use weforge_method::city_move::plan::{CityFacts, build_plan};

#[test]
fn a_plain_city_plans_its_directory_moves_without_changing_the_fixture() {
    let fixture = tempdir().unwrap();
    let city = fixture.path().join("cities/alder");
    let worktrees = fixture.path().join("worktrees/alder");
    fs::create_dir_all(city.join(".gc")).unwrap();
    fs::create_dir_all(&worktrees).unwrap();
    symlink(&worktrees, city.join(".gc/worktrees")).unwrap();
    let site = "workspace_name = \"alder\"\n";
    fs::write(city.join(".gc/site.toml"), site).unwrap();
    fs::write(worktrees.join("kept.txt"), "fixture worktree contents\n").unwrap();

    // These are invented observations of a clean default-branch checkout.
    // No git, gc, harness or live process is consulted by the pure planner.
    let facts = CityFacts {
        city: city.clone(),
        worktrees: Some(worktrees.clone()),
        current_branch: "main".into(),
        default_branch: "main".into(),
        ..Default::default()
    };
    let plan = build_plan(&facts, "cedar", None);
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);

    let moves: Vec<String> = plan
        .steps
        .iter()
        .map(ToString::to_string)
        .filter(|line| line.starts_with("move: "))
        .collect();
    let destination = fixture.path().join("cities/cedar");
    let destination_worktrees = fixture.path().join("worktrees/cedar");
    assert_eq!(
        moves,
        vec![
            format!("move: {} -> {}", city.display(), destination.display()),
            format!(
                "move: {} -> {}",
                worktrees.display(),
                destination_worktrees.display()
            ),
        ]
    );

    assert_eq!(
        fs::read_to_string(city.join(".gc/site.toml")).unwrap(),
        site
    );
    assert_eq!(
        fs::read_link(city.join(".gc/worktrees")).unwrap(),
        worktrees
    );
    assert_eq!(
        fs::read_to_string(worktrees.join("kept.txt")).unwrap(),
        "fixture worktree contents\n"
    );
    assert!(!destination.exists());
    assert!(!destination_worktrees.exists());
}

#[test]
fn invalid_names_never_produce_move_steps() {
    let fixture = tempdir().unwrap();
    let facts = CityFacts {
        city: fixture.path().join("alder"),
        current_branch: "main".into(),
        default_branch: "main".into(),
        ..Default::default()
    };
    for name in [
        "", "alder", "../cedar", "a/b", "a\\b", ".hidden", "bad name", "💥",
    ] {
        let plan = build_plan(&facts, name, None);
        assert!(!plan.refusals.is_empty(), "accepted {name:?}");
        assert!(plan.steps.is_empty(), "planned invalid name {name:?}");
    }
    for name in ["cedar", "Cedar_2.1-a", "9"] {
        assert!(build_plan(&facts, name, None).refusals.is_empty());
    }
}

#[test]
fn checkout_refusals_are_reported_together() {
    let fixture = tempdir().unwrap();
    let facts = CityFacts {
        city: fixture.path().join("alder"),
        current_branch: "feature".into(),
        default_branch: "main".into(),
        ..Default::default()
    };
    let plan = build_plan(&facts, "cedar", Some("deadbeef"));
    assert!(plan.refusals.iter().any(|r| r.contains("default branch")));
    assert!(plan.refusals.iter().any(|r| r.contains("commit")));
}

#[test]
fn every_observed_refusal_survives_planning() {
    use weforge_method::city_move::plan::{ProcessFact, TargetState};
    let fixture = tempdir().unwrap();
    let facts = CityFacts {
        city: fixture.path().join("cities/alder"),
        worktrees: Some(fixture.path().join("worktrees/alder")),
        current_branch: "feature".into(),
        default_branch: "main".into(),
        city_target: TargetState::Occupied,
        worktrees_target: TargetState::Occupied,
        tracked_dirty: true,
        occupied_keys: vec![
            fixture.path().join("state/cedar"),
            fixture.path().join("harness/cedar"),
        ],
        ambiguous_siblings: vec![
            fixture.path().join("cities/alder-old"),
            fixture.path().join("worktrees/alder.test"),
        ],
        processes: vec![ProcessFact {
            pid: 123,
            owned: false,
        }],
        ..Default::default()
    };
    let plan = build_plan(&facts, "cedar", Some("bad"));
    assert_eq!(plan.refusals.len(), 10, "{:?}", plan.refusals);
    for reason in [
        "city target",
        "worktrees target",
        "tracked",
        "state/cedar",
        "harness/cedar",
        "alder-old",
        "alder.test",
        "123",
        "default branch",
        "commit",
    ] {
        assert!(
            plan.refusals.iter().any(|r| r.contains(reason)),
            "missing {reason}: {:?}",
            plan.refusals
        );
    }
}

#[test]
fn skeleton_empty_worktrees_and_owned_processes_are_accepted() {
    use weforge_method::city_move::plan::{ProcessFact, TargetState};
    let fixture = tempdir().unwrap();
    let facts = CityFacts {
        city: fixture.path().join("alder"),
        current_branch: "main".into(),
        default_branch: "main".into(),
        city_target: TargetState::Skeleton,
        worktrees_target: TargetState::Empty,
        processes: vec![ProcessFact {
            pid: 123,
            owned: true,
        }],
        commit_ancestry: Some(("abc".into(), true)),
        ..Default::default()
    };
    let plan = build_plan(&facts, "cedar", Some("abc"));
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    let lines: Vec<_> = plan.steps.iter().map(ToString::to_string).collect();
    assert!(lines[0].starts_with("run: gc stop "));
    assert!(lines.iter().any(|s| s.contains("remove tmpfiles skeleton")));
    assert!(
        lines
            .iter()
            .any(|s| s.contains("git") && s.contains("merge --ff-only") && s.contains("abc"))
    );
    assert!(
        lines
            .iter()
            .any(|s| s.contains("register") && s.contains("--name"))
    );
}

#[test]
fn absent_worktrees_link_plans_only_the_city_directory() {
    let fixture = tempdir().unwrap();
    let facts = CityFacts {
        city: fixture.path().join("alder"),
        current_branch: "main".into(),
        default_branch: "main".into(),
        ..Default::default()
    };
    let plan = build_plan(&facts, "cedar", None);
    assert!(plan.refusals.is_empty());
    assert_eq!(
        plan.steps
            .iter()
            .filter(|s| s.to_string().starts_with("move:"))
            .count(),
        1
    );
}

struct CityFixture {
    root: tempfile::TempDir,
    city: std::path::PathBuf,
    worktrees: std::path::PathBuf,
}

impl CityFixture {
    fn new() -> Self {
        let root = tempdir().unwrap();
        let city = root.path().join("cities/alder");
        let worktrees = root.path().join("trees/alder");
        fs::create_dir_all(city.join(".gc")).unwrap();
        fs::create_dir_all(&worktrees).unwrap();
        fs::create_dir_all(root.path().join("home")).unwrap();
        fs::create_dir_all(root.path().join("proc")).unwrap();
        fs::write(city.join("city.toml"), "name = \"pack\"\n").unwrap();
        fs::write(city.join(".gc/site.toml"), "workspace_name = \"alder\"\n").unwrap();
        fs::write(city.join(".gc/scope-ownership.json"), "{}").unwrap();
        write_store(&city, "fixture");
        symlink(&worktrees, city.join(".gc/worktrees")).unwrap();
        for args in [
            vec!["init", "-b", "main"],
            vec!["add", "city.toml"],
            vec![
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-m",
                "fixture",
            ],
            vec![
                "symbolic-ref",
                "refs/remotes/origin/HEAD",
                "refs/remotes/origin/main",
            ],
        ] {
            assert!(
                std::process::Command::new("git")
                    .args(args)
                    .current_dir(&city)
                    .output()
                    .unwrap()
                    .status
                    .success()
            );
        }
        Self {
            root,
            city,
            worktrees,
        }
    }

    fn inspection(&self) -> weforge_method::city_move::observe::Inspection {
        weforge_method::city_move::observe::Inspection {
            home: self.root.path().join("home"),
            state_home: self.root.path().join("state"),
            gc_home: self.root.path().join("registry"),
            proc: self.root.path().join("proc"),
        }
    }

    fn facts(&self, commit: Option<&str>) -> CityFacts {
        weforge_method::city_move::observe::collect_facts(
            &self.city,
            "cedar",
            commit,
            &self.inspection(),
        )
    }

    fn check(&self, args: &[&str]) -> std::process::Output {
        use std::os::unix::process::ExitStatusExt;
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let commit = args
            .windows(2)
            .find(|pair| pair[0] == "--commit")
            .map(|pair| pair[1]);
        let status = weforge_method::city_move::check(
            &self.city,
            "cedar",
            commit,
            &self.inspection(),
            &mut stdout,
            &mut stderr,
        );
        std::process::Output {
            status: std::process::ExitStatus::from_raw(i32::from(status) << 8),
            stdout,
            stderr,
        }
    }
}

fn write_store(scope: &std::path::Path, prefix: &str) {
    fs::create_dir_all(scope.join(".beads")).unwrap();
    fs::write(scope.join(".beads/config.yaml"), "# issue-prefix: \"\"\n").unwrap();
    fs::write(
        scope.join(".beads/metadata.json"),
        serde_json::json!({"dolt_database": prefix}).to_string(),
    )
    .unwrap();
    fs::write(
        scope.join(".beads/dolt-backup.json"),
        serde_json::json!({"backup_url": format!("file://{}/.dolt-backup/{prefix}", scope.display())}).to_string(),
    ).unwrap();
}

#[test]
fn an_unreadable_process_cwd_does_not_establish_a_process_beneath_a_root() {
    use std::os::unix::fs::PermissionsExt;
    let f = CityFixture::new();
    let proc = f.root.path().join("proc/4000021");
    fs::create_dir_all(&proc).unwrap();
    symlink(f.root.path().join("elsewhere"), proc.join("cwd")).unwrap();
    fs::set_permissions(&proc, fs::Permissions::from_mode(0o000)).unwrap();
    let denied = fs::read_link(proc.join("cwd")).unwrap_err();
    assert_eq!(denied.kind(), std::io::ErrorKind::PermissionDenied);
    let out = f.check(&[]);
    fs::set_permissions(&proc, fs::Permissions::from_mode(0o700)).unwrap();
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn missing_store_prefix_refuses_instead_of_omitting_backup_steps() {
    let f = CityFixture::new();
    fs::remove_file(f.city.join(".beads/metadata.json")).unwrap();
    fs::remove_file(f.city.join(".beads/dolt-backup.json")).unwrap();
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains("cannot read store prefix")
    );
}

#[test]
fn a_store_backup_address_can_supply_its_prefix() {
    let f = CityFixture::new();
    fs::remove_file(f.city.join(".beads/metadata.json")).unwrap();
    let facts = f.facts(None);
    assert_eq!(facts.backups, vec![(f.city.clone(), "fixture".into())]);
    assert!(
        facts.observation_errors.is_empty(),
        "{:?}",
        facts.observation_errors
    );
}

#[test]
fn check_reads_the_city_prints_ordered_steps_and_changes_nothing() {
    let f = CityFixture::new();
    let before = tree(f.root.path());
    let facts = f.facts(None);
    assert!(
        facts.observation_errors.is_empty(),
        "{:?}",
        facts.observation_errors
    );
    assert_eq!(facts.worktrees.as_ref(), Some(&f.worktrees));
    let plan = build_plan(&facts, "cedar", None);
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    let out = f.check(&[]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines = String::from_utf8(out.stdout).unwrap();
    assert!(lines.starts_with("run: gc stop "));
    assert!(lines.contains("rewrite: "));
    assert!(lines.contains("workspace_name alder -> cedar"));
    assert!(lines.find("move: ").unwrap() < lines.find("rewrite: ").unwrap());
    assert_eq!(tree(f.root.path()), before);
}

fn tree(root: &std::path::Path) -> Vec<(std::path::PathBuf, Vec<u8>)> {
    fn visit(
        root: &std::path::Path,
        at: &std::path::Path,
        out: &mut Vec<(std::path::PathBuf, Vec<u8>)>,
    ) {
        let mut entries: Vec<_> = fs::read_dir(at).unwrap().map(Result::unwrap).collect();
        entries.sort_by_key(|e| e.file_name());
        for e in entries {
            let p = e.path();
            let kind = e.file_type().unwrap();
            let content = if kind.is_symlink() {
                fs::read_link(&p)
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes()
                    .to_vec()
            } else if kind.is_file() {
                fs::read(&p).unwrap()
            } else {
                Vec::new()
            };
            out.push((p.strip_prefix(root).unwrap().to_owned(), content));
            if kind.is_dir() {
                visit(root, &p, out);
            }
        }
    }
    let mut result = Vec::new();
    visit(root, root, &mut result);
    result
}

#[test]
fn check_reports_branch_dirty_target_and_ancestry_refusals_together() {
    let f = CityFixture::new();
    fs::create_dir_all(f.city.with_file_name("cedar")).unwrap();
    fs::create_dir_all(f.worktrees.with_file_name("cedar")).unwrap();
    fs::write(f.worktrees.with_file_name("cedar").join("occupied"), "kept").unwrap();
    fs::create_dir_all(f.city.with_file_name("alder-old")).unwrap();
    fs::create_dir_all(f.worktrees.with_file_name("alder.test")).unwrap();
    fs::create_dir_all(f.root.path().join("state/weforge-method/cedar")).unwrap();
    fs::write(f.city.join("city.toml"), "changed\n").unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["checkout", "-b", "feature"])
            .current_dir(&f.city)
            .output()
            .unwrap()
            .status
            .success()
    );
    let before = tree(f.root.path());
    let out = f.check(&["--commit", "bad-ref"]);
    assert_eq!(out.status.code(), Some(2));
    let errors = String::from_utf8(out.stderr).unwrap();
    for reason in [
        "city target",
        "worktrees target",
        "default branch",
        "tracked",
        "commit",
        "state/weforge-method/cedar",
        "alder-old",
        "alder.test",
    ] {
        assert!(errors.contains(reason), "missing {reason}: {errors}");
    }
    assert_eq!(tree(f.root.path()), before);
}

#[test]
fn collector_accepts_exact_skeleton_and_absent_link_but_rejects_extras() {
    let f = CityFixture::new();
    let target = f.city.with_file_name("cedar");
    fs::create_dir_all(target.join(".gc")).unwrap();
    symlink(
        f.worktrees.with_file_name("cedar"),
        target.join(".gc/worktrees"),
    )
    .unwrap();
    fs::create_dir_all(f.worktrees.with_file_name("cedar")).unwrap();
    assert!(
        build_plan(&f.facts(None), "cedar", None)
            .refusals
            .is_empty()
    );
    fs::write(target.join(".gc/extra"), "keep").unwrap();
    assert!(
        build_plan(&f.facts(None), "cedar", None)
            .refusals
            .iter()
            .any(|r| r.contains("city target"))
    );
    fs::remove_dir_all(&target).unwrap();
    fs::remove_file(f.city.join(".gc/worktrees")).unwrap();
    let facts = f.facts(None);
    assert!(facts.worktrees.is_none());
    assert!(build_plan(&facts, "cedar", None).refusals.is_empty());
}

#[test]
fn binary_exposes_check_and_reports_missing_city_as_a_refusal() {
    let f = CityFixture::new();
    let binary = env!("CARGO_BIN_EXE_weforge-city-move");
    let help = std::process::Command::new(binary)
        .args(["check", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    for flag in ["--city", "--to", "--commit"] {
        assert!(help.contains(flag));
    }
    let before = tree(f.root.path());
    let out = std::process::Command::new(binary)
        .args(["check", "--city"])
        .arg(f.root.path().join("absent"))
        .args(["--to", "cedar"])
        .env("HOME", f.root.path().join("home"))
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(out.stdout.is_empty(), "{:?}", out.stdout);
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        "cannot resolve the city directory\n"
    );
    assert_eq!(tree(f.root.path()), before);
}

#[test]
fn a_city_missing_required_structure_reports_only_its_observation_failure() {
    for missing in ["city.toml", ".gc"] {
        let f = CityFixture::new();
        let path = f.city.join(missing);
        if path.is_dir() {
            fs::remove_dir_all(path).unwrap();
        } else {
            fs::remove_file(path).unwrap();
        }
        let before = tree(f.root.path());
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let status = weforge_method::city_move::check(
            &f.city,
            "cedar",
            Some("not-observed"),
            &f.inspection(),
            &mut stdout,
            &mut stderr,
        );
        assert_eq!(status, 2);
        assert!(stdout.is_empty(), "{:?}", stdout);
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            "city needs city.toml and a .gc directory\n"
        );
        assert_eq!(tree(f.root.path()), before);
    }
}

#[test]
fn inventory_plans_state_harnesses_overrides_export_and_notebook_without_private_text() {
    let f = CityFixture::new();
    let home = f.root.path().join("home");
    let state = f.root.path().join("state/weforge-method/alder");
    fs::create_dir_all(state.join("notebook")).unwrap();
    fs::write(
        state.join("notebook/index.md"),
        b"city: fixture\n---\nPRIVATE NOTE MUST NEVER APPEAR\xff",
    )
    .unwrap();
    fs::create_dir_all(f.city.join(".gc/agents/liaison")).unwrap();
    fs::write(
        f.city.join(".gc/agents/liaison/.liaison-notebook"),
        state.join("notebook").to_str().unwrap(),
    )
    .unwrap();
    fs::create_dir_all(home.join(".claude/projects")).unwrap();
    let slug = |p: &std::path::Path| p.to_string_lossy().replace(['/', '.'], "-");
    fs::create_dir_all(
        home.join(".claude/projects")
            .join(format!("{}-rig", slug(&f.city))),
    )
    .unwrap();
    fs::write(home.join(".claude.json"), serde_json::json!({"projects":{f.city.to_str().unwrap():{"hasTrustDialogAccepted":true,"token":"SECRET MUST NEVER APPEAR"}}}).to_string()).unwrap();
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(
        home.join(".codex/config.toml"),
        format!(
            "[projects.\"{}\"]\ntrust_level = \"trusted\"\n",
            f.city.display()
        ),
    )
    .unwrap();
    fs::create_dir_all(home.join(".gemini/antigravity-cli/cache")).unwrap();
    fs::write(
        home.join(".gemini/antigravity-cli/cache/last_conversations.json"),
        serde_json::json!({f.worktrees.to_str().unwrap():"opaque-conversation-id"}).to_string(),
    )
    .unwrap();
    fs::write(
        home.join(".gemini/antigravity-cli/settings.json"),
        serde_json::json!({"trustedWorkspaces":{f.city.to_str().unwrap():true}}).to_string(),
    )
    .unwrap();
    fs::create_dir_all(f.root.path().join("registry")).unwrap();
    fs::write(
        f.root.path().join("registry/supervisor.toml"),
        "[events.export]\nendpoint = \"https://export.example.invalid\"\ncities = [\"alder\"]\n",
    )
    .unwrap();
    fs::write(
        f.root.path().join("registry/events-export-cursor.json"),
        "{\"alder\":42}",
    )
    .unwrap();
    fs::create_dir_all(f.city.join(".beads")).unwrap();
    fs::write(f.city.join(".beads/proxied_server_client_info.json"), serde_json::json!({"root_path":f.city.join(".beads/db"),"log_path":f.worktrees.join("proxy.log"),"token":"SECRET MUST NEVER APPEAR"}).to_string()).unwrap();
    let before = tree(f.root.path());
    let out = f.check(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines = String::from_utf8(out.stdout).unwrap();
    for surface in [
        "weforge-method/alder ->",
        ".claude/projects",
        ".claude.json",
        ".codex/config.toml",
        "last_conversations.json",
        "settings.json",
        "events-export-cursor.json",
        "supervisor.toml",
        "proxied_server_client_info.json",
        ".liaison-notebook",
        "notebook/index.md",
    ] {
        assert!(lines.contains(surface), "missing {surface}: {lines}");
    }
    for secret in [
        "SECRET",
        "PRIVATE NOTE",
        "opaque-conversation-id",
        "sequence 42",
    ] {
        assert!(!lines.contains(secret));
    }
    assert_eq!(tree(f.root.path()), before);
}

#[test]
fn replacement_keys_collide_in_each_harness_and_export_index() {
    let f = CityFixture::new();
    let home = f.root.path().join("home");
    let old = f.city.to_str().unwrap();
    let new = f.city.with_file_name("cedar");
    let new = new.to_str().unwrap();
    fs::create_dir_all(home.join(".claude/projects")).unwrap();
    for path in [old, new] {
        fs::create_dir_all(
            home.join(".claude/projects")
                .join(path.replace(['/', '.'], "-")),
        )
        .unwrap();
    }
    fs::write(
        home.join(".claude.json"),
        serde_json::json!({"projects":{(old):{},(new):{}}}).to_string(),
    )
    .unwrap();
    fs::create_dir_all(home.join(".codex")).unwrap();
    fs::write(home.join(".codex/config.toml"), format!("[projects.\"{old}\"]\ntrust_level = \"trusted\"\n[projects.\"{new}\"]\ntrust_level = \"untrusted\"\n")).unwrap();
    fs::create_dir_all(home.join(".gemini/antigravity-cli/cache")).unwrap();
    fs::write(
        home.join(".gemini/antigravity-cli/cache/last_conversations.json"),
        serde_json::json!({(old):"a",(new):"b"}).to_string(),
    )
    .unwrap();
    fs::create_dir_all(f.root.path().join("registry")).unwrap();
    fs::write(
        f.root.path().join("registry/supervisor.toml"),
        "[events.export]\nendpoint = \"https://export.example.invalid\"\n",
    )
    .unwrap();
    fs::write(
        f.root.path().join("registry/events-export-cursor.json"),
        "{\"alder\":42,\"cedar\":1}",
    )
    .unwrap();
    let plan = build_plan(&f.facts(None), "cedar", None);
    for surface in [
        ".claude/projects",
        ".claude.json",
        ".codex/config.toml",
        "last_conversations.json",
        "events-export-cursor.json",
    ] {
        assert!(
            plan.refusals.iter().any(|r| r.contains(surface)),
            "missing {surface}: {:?}",
            plan.refusals
        );
    }
}

#[test]
fn processes_under_both_roots_require_city_ownership() {
    let f = CityFixture::new();
    for (pid, cwd, owned) in [(4000001, &f.city, true), (4000002, &f.worktrees, false)] {
        let proc = f.root.path().join(format!("proc/{pid}"));
        fs::create_dir_all(&proc).unwrap();
        symlink(cwd, proc.join("cwd")).unwrap();
        let env = if owned {
            format!("GC_CITY_PATH={}\0GC_SESSION_ID=fixture\0", f.city.display())
        } else {
            String::new()
        };
        fs::write(proc.join("environ"), env).unwrap();
        fs::write(proc.join("cmdline"), b"fixture-process\0").unwrap();
    }
    let plan = build_plan(&f.facts(None), "cedar", None);
    assert!(plan.refusals.iter().any(|r| r.contains("4000002")));
    assert!(!plan.refusals.iter().any(|r| r.contains("4000001")));
}

#[test]
fn directory_indices_are_planned_read_only_and_refuse_replacement_collisions() {
    let f = CityFixture::new();
    let home = f.root.path().join("home");
    fs::create_dir_all(home.join(".codex/sessions/2026/01/01")).unwrap();
    fs::create_dir_all(home.join(".gemini/antigravity-cli")).unwrap();
    let rollout = home.join(".codex/sessions/2026/01/01/rollout-fixture.jsonl");
    let old = f.city.to_str().unwrap();
    let new = f.city.with_file_name("cedar");
    let new = new.to_str().unwrap();
    fs::write(
        &rollout,
        format!(
            "{}\n{}\n",
            serde_json::json!({"type":"session_meta","payload":{"cwd":old,"id":"kept-id"}}),
            "PRIVATE CONVERSATION BODY IS NOT JSON"
        ),
    )
    .unwrap();
    fs::write(
        home.join(".gemini/antigravity-cli/history.jsonl"),
        format!(
            "{}\n",
            serde_json::json!({"workspace":old,"text":"PRIVATE CONVERSATION"})
        ),
    )
    .unwrap();
    let script = r#"
import sqlite3,sys
from pathlib import Path
home,old,new=sys.argv[1:]
for relative,sql,insert in [('.codex/state_5.sqlite','CREATE TABLE threads(id TEXT, cwd TEXT)','INSERT INTO threads VALUES(?,?)'),('.gemini/antigravity-cli/conversation_summaries.db','CREATE TABLE summaries(id TEXT, workspace_uris TEXT, raw_summary BLOB)','INSERT INTO summaries(id,workspace_uris) VALUES(?,?)')]:
    c=sqlite3.connect(str(Path(home)/relative))
    c.execute(sql)
    import json
    c.execute(insert,('old',json.dumps([old]) if 'summaries' in relative else old))
    c.commit()
    c.close()
"#;
    assert!(
        std::process::Command::new("python3")
            .args(["-c", script])
            .arg(&home)
            .args([old, new])
            .output()
            .unwrap()
            .status
            .success()
    );
    let before = tree(f.root.path());
    let out = f.check(&[]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let lines = String::from_utf8(out.stdout).unwrap();
    for file in [
        "state_5.sqlite",
        "rollout-fixture.jsonl",
        "history.jsonl",
        "conversation_summaries.db",
    ] {
        assert!(lines.contains(file), "{lines}");
    }
    assert!(!lines.contains("PRIVATE"));
    assert!(!lines.contains("kept-id"));
    assert_eq!(tree(f.root.path()), before);
    let script = r#"
import sqlite3,sys,json
from pathlib import Path
home,new=sys.argv[1:]
for relative,sql,value in [('.codex/state_5.sqlite','INSERT INTO threads VALUES(?,?)',new),('.gemini/antigravity-cli/conversation_summaries.db','INSERT INTO summaries(id,workspace_uris) VALUES(?,?)',json.dumps([new]))]:
    c=sqlite3.connect(str(Path(home)/relative)); c.execute(sql,('new',value)); c.commit(); c.close()
"#;
    assert!(
        std::process::Command::new("python3")
            .args(["-c", script])
            .arg(&home)
            .arg(new)
            .output()
            .unwrap()
            .status
            .success()
    );
    let plan = build_plan(&f.facts(None), "cedar", None);
    for file in ["state_5.sqlite", "conversation_summaries.db"] {
        assert!(
            plan.refusals.iter().any(|r| r.contains(file)),
            "{:?}",
            plan.refusals
        );
    }
}

#[test]
fn wal_directory_indices_are_observed_without_touching_original_sidecars() {
    use std::io::{BufRead, Write};
    use std::process::{Command, Stdio};
    let f = CityFixture::new();
    let home = f.root.path().join("home");
    fs::create_dir_all(home.join(".codex")).unwrap();
    let script = r#"
import sqlite3,sys
c=sqlite3.connect(sys.argv[1]); c.execute('PRAGMA journal_mode=WAL')
c.execute('CREATE TABLE threads(cwd TEXT)');c.execute('INSERT INTO threads VALUES(?)',(sys.argv[2],));c.commit()
print('ready',flush=True)
sys.stdin.readline()
c.close()
"#;
    let mut child = Command::new("python3")
        .args(["-c", script])
        .arg(home.join(".codex/state_5.sqlite"))
        .arg(&f.city)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut ready = String::new();
    std::io::BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut ready)
        .unwrap();
    assert_eq!(ready.trim(), "ready");
    let before = tree(f.root.path());
    let out = f.check(&[]);
    // Always release the child, including when an assertion below fails.
    let during = tree(f.root.path());
    child.stdin.take().unwrap().write_all(b"done\n").unwrap();
    assert!(child.wait().unwrap().success());
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains("state_5.sqlite")
    );
    assert_eq!(during, before);
}

#[test]
fn worktree_repairs_and_backups_name_every_affected_scope() {
    let f = CityFixture::new();
    let other = f.root.path().join("other");
    fs::create_dir_all(&other).unwrap();
    for args in [
        vec!["init", "-b", "main"],
        vec![
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.invalid",
            "commit",
            "--allow-empty",
            "-m",
            "fixture",
        ],
    ] {
        assert!(
            std::process::Command::new("git")
                .args(args)
                .current_dir(&other)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    for (repo, leaf) in [(&f.city, "city-task"), (&other, "other-task")] {
        assert!(
            std::process::Command::new("git")
                .args(["worktree", "add", "--detach"])
                .arg(f.worktrees.join(leaf))
                .current_dir(repo)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
    let plan = build_plan(&f.facts(None), "cedar", None);
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    let lines = plan
        .steps
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    for leaf in ["city-task", "other-task"] {
        assert!(
            lines.lines().any(|line| line.contains("worktree repair")
                && line.contains(&format!("trees/cedar/{leaf}"))),
            "{lines}"
        );
    }
    assert!(lines.contains(other.to_str().unwrap()));
    assert!(lines.contains(".dolt-backup/fixture"));
    assert!(lines.contains("backup status"));
    let included = f.city.join("rigs/included");
    write_store(&included, "included");
    let scratch = f.city.join("scratch");
    write_store(&scratch, "scratch");
    let configured = f.city.join("rigs/configured");
    write_store(&configured, "configured");
    fs::write(
        f.city.join("city.toml"),
        "name = \"pack\"\n[[rigs]]\nname = \"configured\"\npath = \"rigs/configured\"\n",
    )
    .unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["add", "city.toml"])
            .current_dir(&f.city)
            .status()
            .unwrap()
            .success()
    );
    assert!(
        std::process::Command::new("git")
            .args([
                "-c",
                "user.name=Fixture",
                "-c",
                "user.email=fixture@example.invalid",
                "commit",
                "-m",
                "rig fixture"
            ])
            .current_dir(&f.city)
            .output()
            .unwrap()
            .status
            .success()
    );
    fs::write(
        included.join(".beads/proxied_server_client_info.json"),
        serde_json::json!({"root_path":f.city.join(".provider-data")}).to_string(),
    )
    .unwrap();
    fs::write(
        f.city.join(".gc/scope-ownership.json"),
        serde_json::json!({"scopes":{
            "rig:included":{"scope_path":included},
            "rig:configured":{"scope_path":configured},
            "path:scratch":{"scope_path":scratch}
        }})
        .to_string(),
    )
    .unwrap();
    let before = tree(f.root.path());
    let facts = f.facts(None);
    let plan = build_plan(&facts, "cedar", None);
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    let lines = plan
        .steps
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        lines.contains("rigs/included/.beads/proxied_server_client_info.json"),
        "{lines}"
    );
    assert!(lines.contains(".dolt-backup/included"), "{lines}");
    assert!(lines.contains(".dolt-backup/configured"), "{lines}");
    assert!(!lines.contains(".dolt-backup/scratch"), "{lines}");
    assert_eq!(facts.backups.len(), 3);
    assert_eq!(
        lines.lines().filter(|l| l.contains("backup init")).count(),
        3
    );
    assert_eq!(
        lines
            .lines()
            .filter(|l| l.contains("backup status"))
            .count(),
        3
    );
    assert_eq!(
        lines
            .lines()
            .filter(|l| l.contains("--rig") && l.contains("bd list -n 1"))
            .count(),
        2
    );
    for leaf in ["included", "configured"] {
        assert!(
            lines.lines().any(|l| l.contains("--rig")
                && l.contains(&format!("rigs/{leaf}"))
                && l.contains("bd list -n 1")),
            "{lines}"
        );
    }
    assert_eq!(tree(f.root.path()), before);
}

#[test]
fn a_city_controller_and_its_store_are_allowed_but_a_city_environment_alone_is_not() {
    let f = CityFixture::new();
    for (pid, command, env, controller) in [
        (4000011, "gc\0start\0", String::new(), true),
        (
            4000012,
            "bd\0db-proxy-child\0",
            format!("GC_CITY_PATH={}\0", f.city.display()),
            false,
        ),
        (
            4000013,
            "dolt\0sql-server\0",
            format!("GC_CITY_PATH={}\0", f.city.display()),
            false,
        ),
        (
            4000014,
            "unrelated\0",
            format!("GC_CITY_PATH={}\0", f.city.display()),
            false,
        ),
    ] {
        let proc = f.root.path().join(format!("proc/{pid}"));
        fs::create_dir_all(proc.join("fd")).unwrap();
        symlink(&f.city, proc.join("cwd")).unwrap();
        fs::write(proc.join("environ"), env).unwrap();
        fs::write(proc.join("cmdline"), command).unwrap();
        if controller {
            symlink(f.city.join(".gc/controller.lock"), proc.join("fd/4")).unwrap();
        }
    }
    let plan = build_plan(&f.facts(None), "cedar", None);
    for pid in [4000011, 4000012, 4000013] {
        assert!(
            !plan.refusals.iter().any(|r| r.contains(&pid.to_string())),
            "{:?}",
            plan.refusals
        );
    }
    assert!(plan.refusals.iter().any(|r| r.contains("4000014")));
}

#[test]
fn city_bound_orders_descended_from_a_controller_outside_the_roots_are_allowed() {
    let f = CityFixture::new();
    let outside = f.root.path().join("outside");
    for (pid, parent, cwd, city_bound) in [
        (4000030, 1, &outside, false),
        (4000031, 4000030, &f.city, true),
        (4000032, 4000030, &outside, false),
        (4000033, 4000032, &f.worktrees, true),
        (4000034, 1, &f.city, true),
        (4000035, 4000030, &f.city, false),
    ] {
        let proc = f.root.path().join(format!("proc/{pid}"));
        fs::create_dir_all(proc.join("fd")).unwrap();
        symlink(cwd, proc.join("cwd")).unwrap();
        fs::write(
            proc.join("environ"),
            if city_bound {
                format!("GC_CITY={}\0", f.city.display())
            } else {
                String::new()
            },
        )
        .unwrap();
        fs::write(
            proc.join("cmdline"),
            if pid == 4000030 {
                "gc\0supervisor\0run\0"
            } else {
                "order\0"
            },
        )
        .unwrap();
        // A command name may contain spaces and parentheses; PPID follows its last ')'.
        fs::write(
            proc.join("stat"),
            format!("{pid} (order (worker)) S {parent} 0 0\n"),
        )
        .unwrap();
        if pid == 4000030 {
            symlink(f.city.join(".gc/controller.lock"), proc.join("fd/4")).unwrap();
        }
    }
    let before = tree(f.root.path());
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(tree(f.root.path()), before);
    let refusals = String::from_utf8(out.stderr).unwrap();
    for pid in [4000031, 4000033] {
        assert!(!refusals.contains(&pid.to_string()), "{refusals}");
    }
    for pid in [4000034, 4000035] {
        assert!(refusals.contains(&pid.to_string()), "{refusals}");
        fs::remove_dir_all(f.root.path().join(format!("proc/{pid}"))).unwrap();
    }
    // Removing only the unrelated processes makes the same city acceptable.
    assert_eq!(f.check(&[]).status.code(), Some(0));
}

#[test]
fn missing_malformed_or_cyclic_process_ancestry_does_not_establish_ownership() {
    let f = CityFixture::new();
    for (pid, stat) in [
        (4000040, None),
        (4000041, Some("malformed")),
        (4000042, Some("4000042 (cycle) S 4000043")),
        (4000043, Some("4000043 (cycle) S 4000042")),
        (4000044, Some("4000044 (gone parent) S 4000099")),
    ] {
        let proc = f.root.path().join(format!("proc/{pid}"));
        fs::create_dir_all(&proc).unwrap();
        symlink(&f.city, proc.join("cwd")).unwrap();
        fs::write(
            proc.join("environ"),
            format!("GC_CITY={}\0", f.city.display()),
        )
        .unwrap();
        fs::write(proc.join("cmdline"), "order\0").unwrap();
        if let Some(stat) = stat {
            fs::write(proc.join("stat"), stat).unwrap();
        }
    }
    let out = f.check(&[]);
    assert_eq!(out.status.code(), Some(2));
    let refusals = String::from_utf8(out.stderr).unwrap();
    for pid in 4000040..=4000044 {
        assert!(refusals.contains(&pid.to_string()), "{refusals}");
    }
}

#[test]
fn commit_ancestry_is_checked_without_moving_head() {
    let f = CityFixture::new();
    let git = |args: &[&str]| {
        let out = std::process::Command::new("git")
            .args(args)
            .current_dir(&f.city)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let first = git(&["rev-parse", "HEAD"]);
    git(&[
        "-c",
        "user.name=Fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "--allow-empty",
        "-m",
        "descendant",
    ]);
    let descendant = git(&["rev-parse", "HEAD"]);
    assert!(
        build_plan(&f.facts(Some(&first)), "cedar", Some(&first))
            .refusals
            .iter()
            .any(|r| r.contains("commit"))
    );
    git(&["reset", "--hard", &first]);
    let before = tree(f.root.path());
    let out = f.check(&["--commit", &descendant]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(
        String::from_utf8(out.stdout)
            .unwrap()
            .contains(&format!("merge --ff-only '{descendant}'"))
    );
    assert_eq!(git(&["rev-parse", "HEAD"]), first);
    assert_eq!(tree(f.root.path()), before);
}

#[test]
fn run_lines_name_commands_and_keep_checks_and_registration_in_execution_order() {
    let f = CityFixture::new();
    let facts = f.facts(None);
    let plan = build_plan(&facts, "cedar", None);
    let lines: Vec<_> = plan.steps.iter().map(ToString::to_string).collect();
    for line in lines.iter().filter_map(|line| line.strip_prefix("run: ")) {
        let program = line.split_whitespace().next().unwrap();
        assert!(
            ["gc", "git", "bd", "rm", "rmdir"].contains(&program),
            "{line}"
        );
    }
    let validate = lines
        .iter()
        .position(|line| line.contains("config show --validate"))
        .unwrap();
    let register = lines
        .iter()
        .position(|line| line.starts_with("run: gc register"))
        .unwrap();
    let start = lines
        .iter()
        .position(|line| line.starts_with("run: gc start"))
        .unwrap();
    assert!(validate < register && register < start);
}

#[test]
fn a_city_named_through_a_parent_symlink_keeps_that_parent_for_its_destination() {
    use weforge_method::city_move::observe::collect_facts;
    let f = CityFixture::new();
    let alias = f.root.path().join("city-alias");
    symlink(f.city.parent().unwrap(), &alias).unwrap();
    let source = alias.join("alder");
    let facts = collect_facts(&source, "cedar", None, &f.inspection());
    let plan = build_plan(&facts, "cedar", None);
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    assert!(plan.steps.iter().any(|step| step.to_string()
        == format!(
            "move: {} -> {}",
            source.display(),
            alias.join("cedar").display()
        )));
}

#[test]
fn a_harness_directory_at_the_new_key_refuses_even_without_an_old_directory() {
    let f = CityFixture::new();
    let projects = f.root.path().join("home/.claude/projects");
    let key = f
        .city
        .with_file_name("cedar")
        .to_string_lossy()
        .replace(['/', '.'], "-");
    fs::create_dir_all(projects.join(&key)).unwrap();
    let plan = build_plan(&f.facts(None), "cedar", None);
    assert!(
        plan.refusals.iter().any(|r| r.contains(".claude/projects")),
        "{:?}",
        plan.refusals
    );
}

#[test]
fn check_lists_hook_rewrites_after_backups_and_live_records_after_merge() {
    let f = CityFixture::new();
    let worktree = f.worktrees.join("hand");
    let agent = f.city.join(".gc/agents/liaison");
    for dir in [&f.city, &worktree, &agent] {
        fs::create_dir_all(dir.join(".codex")).unwrap();
        fs::write(
            dir.join(".codex/hooks.json"),
            serde_json::json!({"command":format!("gc --city {} prime", f.city.display())})
                .to_string(),
        )
        .unwrap();
    }
    let commit = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(&f.city)
        .output()
        .unwrap();
    let commit = String::from_utf8(commit.stdout).unwrap();
    let facts = f.facts(Some(commit.trim()));
    let plan = build_plan(&facts, "cedar", Some(commit.trim()));
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    let lines: Vec<_> = plan.steps.iter().map(ToString::to_string).collect();
    let at = |needle: &str| {
        lines
            .iter()
            .position(|line| line.contains(needle))
            .unwrap_or_else(|| panic!("missing {needle}: {lines:#?}"))
    };
    let merge = at("merge --ff-only");
    let metadata = at("routed live session/work");
    let validate = at("config show --validate");
    let register = at("run: gc register");
    let start = at("run: gc start");
    let backup = at("backup status");
    for hook in [
        f.city.with_file_name("cedar").join(".codex/hooks.json"),
        f.worktrees
            .with_file_name("cedar")
            .join("hand/.codex/hooks.json"),
        f.city
            .with_file_name("cedar")
            .join(".gc/agents/liaison/.codex/hooks.json"),
    ] {
        let hook = at(hook.to_str().unwrap());
        assert!(
            merge < metadata
                && metadata < validate
                && validate < register
                && register < start
                && start < backup
                && backup < hook,
            "{lines:#?}"
        );
    }
}

#[test]
fn check_names_existing_hooks_even_when_json_escapes_hide_the_earlier_root() {
    let f = CityFixture::new();
    let session = f.city.join("scratch/session");
    fs::create_dir_all(session.join(".agents")).unwrap();
    let hook = session.join(".agents/hooks.json");
    let bytes = serde_json::json!({"command":format!("gc --city {} prime", f.city.display())})
        .to_string()
        .replace('/', "\\/");
    fs::write(&hook, &bytes).unwrap();
    let facts = f.facts(None);
    let plan = build_plan(&facts, "cedar", None);
    assert!(plan.refusals.is_empty(), "{:?}", plan.refusals);
    let expected = f
        .city
        .with_file_name("cedar")
        .join("scratch/session/.agents/hooks.json");
    assert!(plan.steps.iter().any(|step| matches!(step, weforge_method::city_move::plan::Step::Rewrite { file, .. } if file == &expected)));
    assert_eq!(fs::read_to_string(hook).unwrap(), bytes);
}
