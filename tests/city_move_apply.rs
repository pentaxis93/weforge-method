//! Reversible city moves keep their progress outside the directory being moved.

use std::fs;

use std::collections::BTreeMap;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use tempfile::tempdir;
use weforge_method::city_move::journal::{Journal, Operation, StepState};
use weforge_method::city_move::{apply, apply::StepOutcome, plan::CityFacts};

struct Fixture {
    root: tempfile::TempDir,
    facts: CityFacts,
    journal_path: PathBuf,
}

impl Fixture {
    fn new() -> Self {
        let root = tempdir().unwrap();
        let city = root.path().join("cities/alder");
        let worktrees = root.path().join("worktrees/alder");
        let state = root.path().join("state/weforge-method/alder");
        fs::create_dir_all(city.join(".gc")).unwrap();
        fs::create_dir_all(city.join(".beads")).unwrap();
        fs::create_dir_all(worktrees.join("plain")).unwrap();
        fs::create_dir_all(&state).unwrap();
        symlink(&worktrees, city.join(".gc/worktrees")).unwrap();
        fs::write(city.join(".gc/site.toml"), "# user configuration\nworkspace_name = 'alder'\nworkspace_prefix = 'wf'\n[extra]\nkeep = 7\n").unwrap();
        let ownership = serde_json::json!({"version":1,"scopes":{
            "city":{"scope_path":city,"owner":"kept"},
            format!("path:{}", worktrees.join("plain").display()):{"scope_path":worktrees.join("plain"),"keep":true},
            "rig:external":{"scope_path":root.path().join("external"),"owner":"external"}
        }});
        fs::write(
            city.join(".gc/scope-ownership.json"),
            serde_json::to_vec(&ownership).unwrap(),
        )
        .unwrap();
        let proxy = serde_json::json!({"root_path": city.join(".beads/data"),"config_path":".beads/custom.toml","log_path":worktrees.join("logs"),"idle_timeout":42,"endpoint":"external:3306"});
        fs::write(
            city.join(".beads/proxied_server_client_info.json"),
            serde_json::to_vec(&proxy).unwrap(),
        )
        .unwrap();
        let metadata = serde_json::json!({"dolt_database":"wf","project_id":"unchanged","dolt_data_dir":city.join("data"),"dolt_server_socket":city.join("socket"),"token":city.join("private-token")});
        fs::write(
            city.join(".beads/metadata.json"),
            serde_json::to_vec(&metadata).unwrap(),
        )
        .unwrap();
        fs::write(city.join(".beads/custom.toml"),format!("data_dir = '{}'\nrelative = 'relative/data'\nexternal = '/external/data'\npassword = '{}'\nlookalike = '{}-archive/data'\n",city.display(),city.display(),city.display())).unwrap();
        fs::write(state.join("kept"), "state contents").unwrap();
        fs::write(worktrees.join("plain/kept"), "worktree contents").unwrap();
        fs::set_permissions(
            city.join(".gc/site.toml"),
            fs::Permissions::from_mode(0o640),
        )
        .unwrap();
        fs::set_permissions(
            city.join(".gc/scope-ownership.json"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        let journal_path = root.path().join("journal/city-move.json");
        Self {
            root,
            facts: CityFacts {
                city,
                worktrees: Some(worktrees),
                state: Some(state),
                current_branch: "main".into(),
                default_branch: "main".into(),
                ..Default::default()
            },
            journal_path,
        }
    }

    fn with_git_worktrees() -> Self {
        let f = Self::new();
        let external = f.root.path().join("external");
        fs::create_dir_all(&external).unwrap();
        for (repository, leaf) in [(&f.facts.city, "city-hand"), (&external, "external-hand")] {
            git_command(repository, &["init", "-b", "main"]);
            git_command(
                repository,
                &[
                    "-c",
                    "commit.gpgsign=false",
                    "commit",
                    "--allow-empty",
                    "-m",
                    "fixture",
                ],
            );
            git_command(
                repository,
                &[
                    "worktree",
                    "add",
                    "--detach",
                    f.facts
                        .worktrees
                        .as_ref()
                        .unwrap()
                        .join(leaf)
                        .to_str()
                        .unwrap(),
                ],
            );
        }
        assert_eq!(
            f.journal()
                .steps
                .iter()
                .filter(|s| s.name == "repair-worktree")
                .count(),
            2
        );
        f
    }

    fn check_git_worktrees(&self, moved: bool) {
        let city = if moved {
            self.facts.city.with_file_name("cedar")
        } else {
            self.facts.city.clone()
        };
        let worktrees = self.facts.worktrees.as_ref().unwrap();
        let worktrees = if moved {
            worktrees.with_file_name("cedar")
        } else {
            worktrees.clone()
        };
        for (repository, leaf) in [
            (city, "city-hand"),
            (self.root.path().join("external"), "external-hand"),
        ] {
            let worktree = worktrees.join(leaf);
            let listed = git_command(&repository, &["worktree", "list", "--porcelain"]);
            assert!(
                listed.contains(&format!("worktree {}\n", worktree.display())),
                "{listed}"
            );
            assert!(!listed.contains("prunable"), "{listed}");
            git_command(&worktree, &["rev-parse", "--verify", "HEAD"]);
        }
    }

    fn journal(&self) -> Journal {
        apply::prepare(
            &self.facts,
            "cedar",
            "0123456789abcdef0123456789abcdef01234567",
        )
        .unwrap()
    }

    fn check_forward(&self) {
        let city = self.facts.city.with_file_name("cedar");
        let worktrees = self
            .facts
            .worktrees
            .as_ref()
            .unwrap()
            .with_file_name("cedar");
        assert!(!self.facts.city.exists());
        assert!(!self.facts.worktrees.as_ref().unwrap().exists());
        assert_eq!(
            fs::read_link(city.join(".gc/worktrees")).unwrap(),
            worktrees
        );
        assert_eq!(
            fs::read_to_string(worktrees.join("plain/kept")).unwrap(),
            "worktree contents"
        );
        let site: toml::Value = fs::read_to_string(city.join(".gc/site.toml"))
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(site["workspace_name"].as_str(), Some("cedar"));
        assert_eq!(site["workspace_prefix"].as_str(), Some("wf"));
        assert_eq!(site["extra"]["keep"].as_integer(), Some(7));
        assert_eq!(
            fs::metadata(city.join(".gc/site.toml")).unwrap().mode() & 0o777,
            0o640
        );
        let json = |p: &str| {
            serde_json::from_slice::<serde_json::Value>(&fs::read(city.join(p)).unwrap()).unwrap()
        };
        let scopes = json(".gc/scope-ownership.json");
        assert_eq!(
            scopes["scopes"]["city"]["scope_path"],
            city.to_str().unwrap()
        );
        assert_eq!(scopes["scopes"]["city"]["owner"], "kept");
        assert!(
            scopes["scopes"]
                .get(format!("path:{}", worktrees.join("plain").display()))
                .is_some()
        );
        assert_eq!(
            scopes["scopes"]["rig:external"]["scope_path"],
            self.root.path().join("external").to_str().unwrap()
        );
        let proxy = json(".beads/proxied_server_client_info.json");
        assert_eq!(
            proxy["root_path"],
            city.join(".beads/data").to_str().unwrap()
        );
        assert_eq!(proxy["log_path"], worktrees.join("logs").to_str().unwrap());
        assert_eq!(proxy["config_path"], ".beads/custom.toml");
        assert_eq!(proxy["idle_timeout"], 42);
        assert_eq!(proxy["endpoint"], "external:3306");
        let metadata = json(".beads/metadata.json");
        assert_eq!(
            metadata["dolt_data_dir"],
            city.join("data").to_str().unwrap()
        );
        assert_eq!(
            metadata["dolt_server_socket"],
            city.join("socket").to_str().unwrap()
        );
        assert_eq!(metadata["project_id"], "unchanged");
        assert_eq!(
            metadata["token"],
            self.facts.city.join("private-token").to_str().unwrap()
        );
        let custom: toml::Value = fs::read_to_string(city.join(".beads/custom.toml"))
            .unwrap()
            .parse()
            .unwrap();
        assert_eq!(custom["data_dir"].as_str(), city.to_str());
        assert_eq!(custom["relative"].as_str(), Some("relative/data"));
        assert_eq!(custom["external"].as_str(), Some("/external/data"));
        assert_eq!(custom["password"].as_str(), self.facts.city.to_str());
        assert_eq!(
            custom["lookalike"].as_str(),
            Some(format!("{}-archive/data", self.facts.city.display()).as_str())
        );
        assert_eq!(
            fs::read_to_string(
                self.facts
                    .state
                    .as_ref()
                    .unwrap()
                    .with_file_name("cedar")
                    .join("kept")
            )
            .unwrap(),
            "state contents"
        );
    }
}

// Bytes, modes and link targets must return exactly, including user formatting.
fn snapshot(root: &Path) -> BTreeMap<PathBuf, (u32, Vec<u8>)> {
    fn visit(root: &Path, path: &Path, out: &mut BTreeMap<PathBuf, (u32, Vec<u8>)>) {
        let meta = fs::symlink_metadata(path).unwrap();
        let bytes = if meta.file_type().is_symlink() {
            fs::read_link(path)
                .unwrap()
                .as_os_str()
                .as_encoded_bytes()
                .to_vec()
        } else if meta.is_file() {
            fs::read(path).unwrap()
        } else {
            Vec::new()
        };
        out.insert(
            path.strip_prefix(root).unwrap().to_owned(),
            (meta.mode(), bytes),
        );
        if meta.is_dir() {
            for entry in fs::read_dir(path).unwrap() {
                visit(root, &entry.unwrap().path(), out);
            }
        }
    }
    let mut out = BTreeMap::new();
    for leaf in ["cities", "worktrees", "state", "external"] {
        let path = root.join(leaf);
        if path.exists() {
            visit(root, &path, &mut out);
        }
    }
    out
}

#[test]
fn directory_and_record_moves_are_reversible_without_copying() {
    let f = Fixture::new();
    let before = snapshot(f.root.path());
    let inode = fs::metadata(&f.facts.city).unwrap().ino();
    let mut j = f.journal();
    assert_eq!(
        apply::forward(&mut j, &f.journal_path).unwrap(),
        vec![StepOutcome::Done; j.steps.len()]
    );
    f.check_forward();
    assert_eq!(
        fs::metadata(f.facts.city.with_file_name("cedar"))
            .unwrap()
            .ino(),
        inode
    );
    assert_eq!(
        apply::forward(&mut j, &f.journal_path).unwrap(),
        vec![StepOutcome::AlreadyDone; j.steps.len()]
    );
    assert_eq!(
        apply::backward(&mut j, &f.journal_path).unwrap(),
        vec![StepOutcome::Done; j.steps.len()]
    );
    assert_eq!(
        apply::backward(&mut j, &f.journal_path).unwrap(),
        vec![StepOutcome::AlreadyDone; j.steps.len()]
    );
    assert_eq!(snapshot(f.root.path()), before);
}

#[test]
fn interruption_after_each_mutation_resumes_from_the_external_journal() {
    let count = Fixture::with_git_worktrees().journal().steps.len();
    for stop in 0..count {
        let f = Fixture::with_git_worktrees();
        let before = snapshot(f.root.path());
        let mut j = f.journal();
        for i in 0..=stop {
            apply::forward_step(&mut j, &f.journal_path, i).unwrap();
        }
        // Lose only the completion checkpoint, after the mutation succeeded.
        j.steps[stop].state = StepState::Started;
        j.save(&f.journal_path).unwrap();
        let mut resumed = Journal::load(&f.journal_path).unwrap();
        assert_eq!(
            apply::forward_step(&mut resumed, &f.journal_path, stop).unwrap(),
            StepOutcome::AlreadyDone
        );
        apply::forward(&mut resumed, &f.journal_path).unwrap();
        f.check_forward();
        f.check_git_worktrees(true);
        apply::backward(&mut resumed, &f.journal_path).unwrap();
        f.check_git_worktrees(false);
        assert_eq!(snapshot(f.root.path()), before, "interrupted step {stop}");
    }
}

#[test]
fn tmpfiles_skeleton_and_empty_worktrees_are_restored_by_the_inverse() {
    let f = Fixture::new();
    let target = f.facts.city.with_file_name("cedar");
    let target_worktrees = f.facts.worktrees.as_ref().unwrap().with_file_name("cedar");
    fs::create_dir_all(target.join(".gc")).unwrap();
    fs::create_dir_all(&target_worktrees).unwrap();
    symlink(&target_worktrees, target.join(".gc/worktrees")).unwrap();
    let before = snapshot(f.root.path());
    let mut j = f.journal();
    for index in 0..j.steps.len() {
        assert_eq!(
            apply::forward_step(&mut j, &f.journal_path, index).unwrap(),
            StepOutcome::Done
        );
        j.steps[index].state = StepState::Started;
        j.save(&f.journal_path).unwrap();
        assert_eq!(
            apply::forward_step(&mut j, &f.journal_path, index).unwrap(),
            StepOutcome::AlreadyDone
        );
    }
    f.check_forward();
    for index in (0..j.steps.len()).rev() {
        assert_eq!(
            apply::backward_step(&mut j, &f.journal_path, index).unwrap(),
            StepOutcome::Done
        );
        j.steps[index].state = StepState::UndoStarted;
        j.save(&f.journal_path).unwrap();
        assert_eq!(
            apply::backward_step(&mut j, &f.journal_path, index).unwrap(),
            StepOutcome::AlreadyDone
        );
    }
    assert_eq!(snapshot(f.root.path()), before);
}

fn git_command(repository: &Path, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .current_dir(repository)
        // A commit starts Git's maintenance in the background, whose lock file
        // would come and go between two snapshots of the tree.
        .args(["-c", "maintenance.auto=false"])
        .args(args)
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn git_worktrees_of_the_city_and_an_external_repository_survive_both_directions() {
    let f = Fixture::with_git_worktrees();
    let before = snapshot(f.root.path());
    let mut j = f.journal();
    let first_provider = j
        .steps
        .iter()
        .position(|s| s.name == "rewrite-provider-record")
        .unwrap();
    let last_repair = j
        .steps
        .iter()
        .rposition(|s| s.name == "repair-worktree")
        .unwrap();
    assert!(
        first_provider > last_repair,
        "inventory additions follow Git repairs"
    );
    apply::forward(&mut j, &f.journal_path).unwrap();
    f.check_git_worktrees(true);
    apply::backward(&mut j, &f.journal_path).unwrap();
    f.check_git_worktrees(false);
    assert_eq!(snapshot(f.root.path()), before);
}

#[test]
fn absent_optional_records_and_worktrees_link_stay_absent() {
    let mut f = Fixture::new();
    fs::remove_file(f.facts.city.join(".gc/worktrees")).unwrap();
    fs::remove_file(f.facts.city.join(".gc/scope-ownership.json")).unwrap();
    fs::remove_file(f.facts.city.join(".beads/metadata.json")).unwrap();
    fs::remove_file(f.facts.city.join(".beads/proxied_server_client_info.json")).unwrap();
    fs::remove_dir_all(f.facts.state.as_ref().unwrap()).unwrap();
    f.facts.worktrees = None;
    let before = snapshot(f.root.path());
    let mut j = f.journal();
    apply::forward(&mut j, &f.journal_path).unwrap();
    assert!(
        fs::symlink_metadata(f.facts.city.with_file_name("cedar").join(".gc/worktrees")).is_err()
    );
    apply::backward(&mut j, &f.journal_path).unwrap();
    assert_eq!(snapshot(f.root.path()), before);
}

#[test]
fn occupied_destinations_and_ownership_key_collisions_refuse_without_mutations() {
    let f = Fixture::new();
    let target = f.facts.city.with_file_name("cedar");
    fs::create_dir_all(&target).unwrap();
    fs::write(target.join("keep"), "unrelated").unwrap();
    let before = snapshot(f.root.path());
    assert!(apply::prepare(&f.facts, "cedar", "head").is_err());
    assert_eq!(snapshot(f.root.path()), before);

    let f = Fixture::new();
    let path = f.facts.city.join(".gc/scope-ownership.json");
    let mut value: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    let new_key = format!(
        "path:{}",
        f.facts
            .worktrees
            .as_ref()
            .unwrap()
            .with_file_name("cedar")
            .join("plain")
            .display()
    );
    value["scopes"][&new_key] = serde_json::json!({"scope_path":"/unrelated","keep":true});
    fs::write(path, serde_json::to_vec(&value).unwrap()).unwrap();
    let before = snapshot(f.root.path());
    assert!(apply::prepare(&f.facts, "cedar", "head").is_err());
    assert_eq!(snapshot(f.root.path()), before);
}

#[test]
fn interrupted_inverse_resumes_and_preserves_every_original_byte() {
    let count = Fixture::with_git_worktrees().journal().steps.len();
    for stop in 0..count {
        let f = Fixture::with_git_worktrees();
        let before = snapshot(f.root.path());
        let mut j = f.journal();
        apply::forward(&mut j, &f.journal_path).unwrap();
        for i in (stop..j.steps.len()).rev() {
            apply::backward_step(&mut j, &f.journal_path, i).unwrap();
        }
        j.steps[stop].state = StepState::UndoStarted;
        j.save(&f.journal_path).unwrap();
        let mut resumed = Journal::load(&f.journal_path).unwrap();
        assert_eq!(
            apply::backward_step(&mut resumed, &f.journal_path, stop).unwrap(),
            StepOutcome::AlreadyDone
        );
        apply::backward(&mut resumed, &f.journal_path).unwrap();
        f.check_git_worktrees(false);
        assert_eq!(snapshot(f.root.path()), before, "inverse step {stop}");
    }
}

#[test]
fn provider_yaml_rewrites_only_absolute_address_scalars_and_retains_comments() {
    let f = Fixture::new();
    let path = f.facts.city.join(".beads/config.yaml");
    let original = format!(
        "# preserved\ndata_dir: '{}' # comment\nlistener:\n  socket: \"{}/socket\"\nlog_file: {}/log # log comment\nrelative: relative/data\nexternal: /external/data\ncredentials:\n  token: '{}'\n  nested:\n    data_dir: '{}'\nlookalike: '{}-archive/data'\n",
        f.facts.city.display(),
        f.facts.city.display(),
        f.facts.city.display(),
        f.facts.city.display(),
        f.facts.city.display(),
        f.facts.city.display()
    );
    fs::write(&path, &original).unwrap();
    let mut j = f.journal();
    apply::forward(&mut j, &f.journal_path).unwrap();
    let actual = fs::read_to_string(
        f.facts
            .city
            .with_file_name("cedar")
            .join(".beads/config.yaml"),
    )
    .unwrap();
    let expected = original
        .replacen(
            &format!("data_dir: '{}'", f.facts.city.display()),
            &format!(
                "data_dir: '{}'",
                f.facts.city.with_file_name("cedar").display()
            ),
            1,
        )
        .replacen(
            &format!("socket: \"{}/socket\"", f.facts.city.display()),
            &format!(
                "socket: \"{}/socket\"",
                f.facts.city.with_file_name("cedar").display()
            ),
            1,
        )
        .replacen(
            &format!("log_file: {}/log", f.facts.city.display()),
            &format!(
                "log_file: {}/log",
                f.facts.city.with_file_name("cedar").display()
            ),
            1,
        );
    assert_eq!(actual, expected);
    apply::backward(&mut j, &f.journal_path).unwrap();
    assert_eq!(fs::read_to_string(path).unwrap(), original);
}

#[test]
fn journal_cannot_be_written_under_any_moved_root() {
    for leaf in ["city", "worktrees", "state"] {
        let f = Fixture::new();
        let before = snapshot(f.root.path());
        let mut j = f.journal();
        let root = match leaf {
            "city" => &f.facts.city,
            "worktrees" => f.facts.worktrees.as_ref().unwrap(),
            _ => f.facts.state.as_ref().unwrap(),
        };
        assert!(apply::forward(&mut j, &root.join("city-move.json")).is_err());
        assert_eq!(snapshot(f.root.path()), before);
    }
}

#[test]
fn a_started_step_can_be_reversed_before_it_mutates_the_filesystem() {
    let count = Fixture::with_git_worktrees().journal().steps.len();
    for stop in 0..count {
        let f = Fixture::with_git_worktrees();
        let before = snapshot(f.root.path());
        let mut j = f.journal();
        for i in 0..stop {
            apply::forward_step(&mut j, &f.journal_path, i).unwrap();
        }
        j.steps[stop].state = StepState::Started;
        j.save(&f.journal_path).unwrap();
        let mut resumed = Journal::load(&f.journal_path).unwrap();
        assert_eq!(
            apply::backward_step(&mut resumed, &f.journal_path, stop).unwrap(),
            StepOutcome::AlreadyDone
        );
        apply::backward(&mut resumed, &f.journal_path).unwrap();
        f.check_git_worktrees(false);
        assert_eq!(snapshot(f.root.path()), before, "unstarted mutation {stop}");
    }
}

#[test]
fn default_journal_location_uses_xdg_state_then_home() {
    const CHILD: &str = "WEFORGE_CITY_MOVE_JOURNAL_TEST";
    if let Ok(expected) = std::env::var(CHILD) {
        assert_eq!(
            weforge_method::city_move::journal::default_path().unwrap(),
            PathBuf::from(expected)
        );
        return;
    }
    let fixture = tempdir().unwrap();
    for xdg in [
        Some(fixture.path().join("xdg")),
        None,
        Some(PathBuf::from("relative-ignored")),
    ] {
        let home = fixture.path().join("home");
        let expected = xdg
            .as_ref()
            .filter(|p| p.is_absolute())
            .cloned()
            .unwrap_or_else(|| home.join(".local/state"))
            .join("weforge-method/city-move.json");
        let mut child = std::process::Command::new(std::env::current_exe().unwrap());
        child
            .args([
                "--exact",
                "default_journal_location_uses_xdg_state_then_home",
            ])
            .env("HOME", &home)
            .env_remove("XDG_STATE_HOME")
            .env(CHILD, &expected);
        if let Some(xdg) = xdg {
            child.env("XDG_STATE_HOME", xdg);
        }
        let result = child.output().unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
    }
}

#[test]
fn a_link_replacement_interrupted_after_unlink_can_finish_or_return() {
    for inverse in [false, true] {
        let f = Fixture::new();
        let before = snapshot(f.root.path());
        let mut j = f.journal();
        let link_index = j
            .steps
            .iter()
            .position(|s| s.name == "point-worktrees-link")
            .unwrap();
        for i in 0..link_index {
            apply::forward_step(&mut j, &f.journal_path, i).unwrap();
        }
        j.steps[link_index].state = StepState::Started;
        j.save(&f.journal_path).unwrap();
        fs::remove_file(f.facts.city.with_file_name("cedar").join(".gc/worktrees")).unwrap();
        let mut resumed = Journal::load(&f.journal_path).unwrap();
        if !inverse {
            apply::forward(&mut resumed, &f.journal_path).unwrap();
            f.check_forward();
        }
        apply::backward(&mut resumed, &f.journal_path).unwrap();
        assert_eq!(snapshot(f.root.path()), before);
    }
}

#[test]
fn unsupported_yaml_address_forms_refuse_before_any_move() {
    for config in [
        "provider: {data_dir: 'ROOT/data'}\n",
        "data_dir: |\n  ROOT/data\n",
    ] {
        let f = Fixture::new();
        fs::write(
            f.facts.city.join(".beads/config.yaml"),
            config.replace("ROOT", f.facts.city.to_str().unwrap()),
        )
        .unwrap();
        let before = snapshot(f.root.path());
        assert!(apply::prepare(&f.facts, "cedar", "head").is_err());
        assert_eq!(snapshot(f.root.path()), before);
    }
}

#[test]
fn journal_preserves_move_identity_and_progress_outside_the_moved_city() {
    let fixture = tempdir().unwrap();
    let old_city = fixture.path().join("cities/alder");
    let new_city = fixture.path().join("cities/cedar");
    let state_root = fixture.path().join("state");
    let journal_path = state_root.join("weforge-method/city-move.json");
    let head_before = "0123456789abcdef0123456789abcdef01234567";
    fs::create_dir_all(old_city.join(".gc")).unwrap();

    let mut journal = Journal::new(&old_city, &new_city, head_before, &["rename-city"]).unwrap();
    journal.save(&journal_path).unwrap();

    let pending = Journal::load(&journal_path).unwrap();
    assert_eq!(pending.old_name, "alder");
    assert_eq!(pending.new_name, "cedar");
    assert_eq!(pending.old_path, old_city);
    assert_eq!(pending.new_path, new_city);
    assert_eq!(pending.head_before, head_before);
    assert_eq!(pending.steps.len(), 1);
    assert_eq!(pending.steps[0].name, "rename-city");
    assert_eq!(pending.steps[0].state, StepState::Pending);

    // A restart before the rename must see that this step has started.
    journal.steps[0].state = StepState::Started;
    journal.save(&journal_path).unwrap();
    assert_eq!(
        Journal::load(&journal_path).unwrap().steps[0].state,
        StepState::Started
    );

    fs::rename(&old_city, &new_city).unwrap();
    let mut resumed = Journal::load(&journal_path).unwrap();
    assert!(!journal_path.starts_with(&old_city));
    assert!(!journal_path.starts_with(&new_city));
    assert_eq!(resumed.old_path, old_city);
    assert_eq!(resumed.new_path, new_city);
    assert_eq!(resumed.head_before, head_before);
    assert_eq!(resumed.steps[0].state, StepState::Started);

    resumed.steps[0].state = StepState::Complete;
    resumed.save(&journal_path).unwrap();
    let complete = Journal::load(&journal_path).unwrap();
    assert_eq!(complete.steps[0].state, StepState::Complete);
    assert_eq!(complete.head_before, head_before);

    // The durable artifact is JSON rather than an in-memory-only checkpoint.
    let json: serde_json::Value =
        serde_json::from_slice(&fs::read(&journal_path).unwrap()).unwrap();
    assert!(json.is_object());
}

#[test]
fn toml_forward_edits_preserve_comments_spacing_and_key_order() {
    let f = Fixture::new();
    let site = "# user configuration\nworkspace_prefix  = 'wf' # keep first\nworkspace_name = \"alder\" # city binding\n\n[extra] # table\nkeep = 7\n";
    let custom = format!(
        "# provider configuration\nz_last = 4 # retain order\ndata_dir  = \"{}\" # address\npaths = [ \"{}/data\", 'relative/data' ] # array\ninline = {{ dir = \"{}/inline\", keep = 8 }} # inline\n\n[[listeners]] # array of tables\nsocket = \"{}/socket\" # nested\n\n[credentials] # untouched subtree\npath = '{}'\n",
        f.facts.city.display(),
        f.facts.city.display(),
        f.facts.city.display(),
        f.facts.city.display(),
        f.facts.city.display()
    );
    fs::write(f.facts.city.join(".gc/site.toml"), site).unwrap();
    fs::write(f.facts.city.join(".beads/custom.toml"), &custom).unwrap();
    let before = snapshot(f.root.path());
    let mut j = f.journal();
    apply::forward(&mut j, &f.journal_path).unwrap();
    let city = f.facts.city.with_file_name("cedar");
    assert_eq!(
        fs::read_to_string(city.join(".gc/site.toml")).unwrap(),
        site.replace("\"alder\"", "\"cedar\"")
    );
    let expected = custom.replacen(f.facts.city.to_str().unwrap(), city.to_str().unwrap(), 4);
    assert_eq!(
        fs::read_to_string(city.join(".beads/custom.toml")).unwrap(),
        expected
    );
    apply::backward(&mut j, &f.journal_path).unwrap();
    assert_eq!(snapshot(f.root.path()), before);
}

#[test]
fn execution_conflicts_preserve_intruders_and_durable_started_states() {
    for inverse in [false, true] {
        for case in [
            "file",
            "rename",
            "link-target",
            "link-occupied",
            "directory",
        ] {
            let f = Fixture::new();
            // Include the removal/restoration of an accepted empty destination.
            let destination = f.facts.worktrees.as_ref().unwrap().with_file_name("cedar");
            fs::create_dir(&destination).unwrap();
            let mut j = f.journal();
            let name = match case {
                "file" => "rewrite-site",
                "rename" => "rename-directory",
                "directory" => "remove-empty-directory",
                _ => "point-worktrees-link",
            };
            let index = j.steps.iter().position(|s| s.name == name).unwrap();
            if inverse {
                apply::forward(&mut j, &f.journal_path).unwrap();
                for i in ((index + 1)..j.steps.len()).rev() {
                    apply::backward_step(&mut j, &f.journal_path, i).unwrap();
                }
            } else {
                for i in 0..index {
                    apply::forward_step(&mut j, &f.journal_path, i).unwrap();
                }
            }
            let path = match j.steps[index].operation.as_ref().unwrap() {
                Operation::File { saved, .. } => saved.path.clone(),
                Operation::Rename { from, to, .. } => if inverse { from } else { to }.clone(),
                Operation::Link { path, .. } | Operation::Directory { path, .. } => path.clone(),
                _ => unreachable!(),
            };
            match case {
                "file" => fs::write(&path, "# operator edit\nkeep = true\n").unwrap(),
                "rename" => {
                    fs::create_dir(&path).unwrap();
                    fs::write(path.join("intruder"), "keep this").unwrap();
                }
                "link-target" => {
                    fs::remove_file(&path).unwrap();
                    symlink("/unrelated/operator-target", &path).unwrap();
                }
                "link-occupied" => {
                    fs::remove_file(&path).unwrap();
                    fs::write(&path, "operator file").unwrap();
                }
                "directory" => {
                    if !inverse {
                        fs::remove_dir(&path).unwrap();
                    }
                    fs::write(&path, "operator file").unwrap();
                }
                _ => unreachable!(),
            }
            let before = snapshot(f.root.path());
            let result = if inverse {
                apply::backward(&mut j, &f.journal_path)
            } else {
                apply::forward(&mut j, &f.journal_path)
            };
            let error = result.unwrap_err().to_string();
            let expected = match case {
                "file" => "file changed since preparation",
                "rename" => "rename state conflicts",
                "link-target" => "link target changed",
                "link-occupied" => "link is occupied",
                _ => "directory state conflicts",
            };
            assert!(
                error.contains(expected),
                "{case}, inverse={inverse}: {error}"
            );
            let state = if inverse {
                StepState::UndoStarted
            } else {
                StepState::Started
            };
            assert_eq!(j.steps[index].state, state);
            let mut resumed = Journal::load(&f.journal_path).unwrap();
            assert_eq!(resumed.steps[index].state, state);
            assert_eq!(snapshot(f.root.path()), before);
            let retry = if inverse {
                apply::backward(&mut resumed, &f.journal_path)
            } else {
                apply::forward(&mut resumed, &f.journal_path)
            };
            assert!(retry.is_err());
            assert_eq!(snapshot(f.root.path()), before);
        }
    }
}
