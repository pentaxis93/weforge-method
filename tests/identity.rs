//! The factory's commit identity, against real `git` repositories.
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

const NAME: &str = "a-weforge[bot]";
const EMAIL: &str = "990001+a-weforge[bot]@users.noreply.github.com";

struct Project {
    _tmp: TempDir,
    root: PathBuf,
    repo: PathBuf,
}

impl Project {
    fn new(forge: Option<&str>) -> Project {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let repo = root.join("repo");
        fs::create_dir(&repo).unwrap();
        let project = Project {
            _tmp: tmp,
            root,
            repo,
        };
        project.git(&project.repo, &["init", "-q", "-b", "main"]);
        if let Some(forge) = forge {
            fs::create_dir(project.repo.join(".weforge")).unwrap();
            fs::write(
                project.repo.join(".weforge/config.toml"),
                format!("[forge]\nname = \"{forge}\"\n"),
            )
            .unwrap();
        }
        project.settings(true);
        project
    }

    fn settings(&self, finished: bool) {
        let installed = if finished {
            "installation_id = 880001\n"
        } else {
            ""
        };
        fs::write(
            self.root.join("github.toml"),
            format!(
                "client_id = \"Iv23liSCRATCH\"\n{installed}slug = \"a-weforge\"\n\
                 bot_login = \"{NAME}\"\nbot_id = 990001\nowner_id = 770001\n\
                 owner_login = \"a\"\nkey_path = \"/k\"\ntoken_file = \"/t\"\n"
            ),
        )
        .unwrap();
    }

    fn command(&self, program: &str) -> Command {
        let mut command = Command::new(program);
        command
            .env("HOME", &self.root)
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env_remove("GIT_DIR")
            .env("WEFORGE_GITHUB_SETTINGS", self.root.join("github.toml"));
        command
    }

    fn git(&self, dir: &Path, args: &[&str]) -> String {
        let output = self
            .command("git")
            .args(args)
            .current_dir(dir)
            .output()
            .unwrap();
        assert!(output.status.success(), "git {args:?}: {output:?}");
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }

    fn identity(&self) -> Output {
        self.command(env!("CARGO_BIN_EXE_weforge-identity"))
            .arg("--repo")
            .arg(&self.repo)
            .output()
            .unwrap()
    }

    /// The repository's own value of `key`, or empty.
    fn configured(&self, dir: &Path, key: &str) -> String {
        let output = self
            .command("git")
            .args(["config", "--local", "--get", key])
            .current_dir(dir)
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    }
}

#[test]
fn a_project_on_github_takes_the_bots_name_and_address() {
    let p = Project::new(Some("github"));
    let output = p.identity();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(p.configured(&p.repo, "user.name"), NAME);
    assert_eq!(p.configured(&p.repo, "user.email"), EMAIL);
    // A worktree shares its repository's configuration.
    p.git(
        &p.repo,
        &[
            "-c",
            "user.name=x",
            "-c",
            "user.email=x@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "one",
        ],
    );
    let tree = p.root.join("tree");
    p.git(&p.repo, &["worktree", "add", "-q", tree.to_str().unwrap()]);
    p.git(&tree, &["commit", "-q", "--allow-empty", "-m", "two"]);
    assert_eq!(
        p.git(&tree, &["log", "-1", "--format=%an <%ae> %cn <%ce>"]),
        format!("{NAME} <{EMAIL}> {NAME} <{EMAIL}>")
    );
}

#[test]
fn a_project_on_radicle_is_left_as_it_is() {
    for forge in [None, Some("radicle")] {
        let p = Project::new(forge);
        let output = p.identity();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(p.configured(&p.repo, "user.name"), "");
        assert_eq!(p.configured(&p.repo, "user.email"), "");
    }
}

#[test]
fn unfinished_settings_are_an_error_that_writes_nothing() {
    let p = Project::new(Some("github"));
    p.settings(false);
    let output = p.identity();
    assert_eq!(output.status.code(), Some(1));
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("the registration is not finished"), "{said}");
    assert_eq!(p.configured(&p.repo, "user.name"), "");
}

/// Git's own variables, as a hook's environment holds them, name another
/// configuration than `--repo`'s.
#[test]
fn the_identity_goes_into_the_repository_named_whatever_git_s_variables_say() {
    for variable in ["GIT_DIR", "GIT_CONFIG"] {
        let p = Project::new(Some("github"));
        let other = p.root.join("other");
        p.git(&p.root, &["init", "-q", "other"]);
        let value = match variable {
            "GIT_DIR" => other.join(".git"),
            _ => other.join(".git/config"),
        };
        let before = fs::read_to_string(other.join(".git/config")).unwrap();
        let output = p
            .command(env!("CARGO_BIN_EXE_weforge-identity"))
            .arg("--repo")
            .arg(&p.repo)
            .env(variable, value)
            .output()
            .unwrap();
        assert!(output.status.success(), "{variable}: {output:?}");
        assert_eq!(p.configured(&p.repo, "user.name"), NAME, "{variable}");
        assert_eq!(p.configured(&p.repo, "user.email"), EMAIL, "{variable}");
        assert_eq!(
            fs::read_to_string(other.join(".git/config")).unwrap(),
            before,
            "{variable}"
        );
    }
}

#[test]
fn a_repository_that_is_not_there_is_an_error() {
    let p = Project::new(Some("github"));
    let missing = p.root.join("missing");
    let output = p
        .command(env!("CARGO_BIN_EXE_weforge-identity"))
        .arg("--repo")
        .arg(&missing)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains(missing.to_str().unwrap()), "{said}");
}
