//! `weforge-upgrade` moves the account's installed factory to the revision its
//! owner gives it. Each scenario runs the program with a temporary home, its
//! profile and state directory, three cities of which two are the factory's,
//! and the test double standing in for `flock`, `nix`, `nix-store` and `gc`
//! (answers mode), with real `git` on temporary repositories. The profile's
//! and the candidate's `bin` hold stand-ins that note the `PATH` they were
//! given and then run the double.

mod support;

use std::collections::HashMap;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use support::Harness;
use weforge_method::upgrade::{
    Case, Holder, audit_description, audit_title, build_failed_description,
    check_failed_description, mail_body, rolled_back_description, seam_description, title,
};

const INSTALLED: &str = "1111111111111111111111111111111111111111";
const TARGET: &str = "2222222222222222222222222222222222222222";
const OTHER: &str = "3333333333333333333333333333333333333333";
const NOW: &str = "2026-12-01T12:00:00Z";

/// The reference most runs give.
fn reference() -> String {
    format!("git+file:///srv/factory.git?ref=main&rev={TARGET}")
}

fn short(revision: &str) -> &str {
    &revision[..12]
}

/// Real git in `dir`, with an identity.
fn git(dir: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .args(["-c", "user.name=Upgrade Test", "-c", "user.email=up@test"])
        .args(args)
        .current_dir(dir)
        .env_remove("GIT_DIR")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// The real `git` the stand-in in the profile runs.
fn real_git() -> PathBuf {
    std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|dir| dir.join("git"))
        .find(|path| path.is_file())
        .expect("git on PATH")
}

struct Fixture {
    h: Harness,
    root: PathBuf,
    /// The doubles, under the names they answer as.
    doubles: PathBuf,
    /// The account's profile, a link to the installed factory's generation.
    profile: PathBuf,
    installed: PathBuf,
    /// The built factory of `TARGET`.
    candidate: PathBuf,
    /// Two cities of the factory's.
    alpha: PathBuf,
    beta: PathBuf,
    /// A registered city whose `factory` link names something else.
    gamma: PathBuf,
    answers: Map<String, Value>,
    /// The variables a test sets over the usual ones; `None` removes one.
    changed: HashMap<&'static str, Option<String>>,
}

impl Fixture {
    fn new() -> Fixture {
        let h = Harness::new();
        let root = h.root.path().canonicalize().unwrap();
        let doubles = root.join("doubles");
        fs::create_dir(&doubles).unwrap();
        for name in [
            "gc",
            "candidate-gc",
            "candidate-settings",
            "nix",
            "nix-store",
            "nix-env",
            "systemctl",
            "flock",
        ] {
            symlink(
                env!("CARGO_BIN_EXE_weforge-test-double"),
                doubles.join(name),
            )
            .unwrap();
        }
        fs::create_dir_all(root.join("seen")).unwrap();
        fs::create_dir_all(root.join("proc")).unwrap();

        let installed = root.join("store/installed-factory");
        let candidate = root.join("store/target-factory");
        let profiles = root.join("home/.local/state/nix/profiles");
        let profile = profiles.join("weforge-factory");
        let fixture = Fixture {
            alpha: root.join("cities/alpha"),
            beta: root.join("cities/beta"),
            gamma: root.join("cities/gamma"),
            h,
            root,
            doubles,
            profile,
            installed,
            candidate,
            answers: Map::new(),
            changed: HashMap::new(),
        };
        fixture.factory(&fixture.installed.clone(), INSTALLED);
        for name in ["gc", "nix", "nix-store", "nix-env", "systemctl", "flock"] {
            fixture.profile_tool(name, &fixture.doubles.join(name));
        }
        fixture.profile_tool("git", &real_git());
        fs::create_dir_all(&profiles).unwrap();
        symlink(&fixture.installed, profiles.join("weforge-factory-1-link")).unwrap();
        symlink("weforge-factory-1-link", &fixture.profile).unwrap();

        fixture.factory(&fixture.candidate.clone(), TARGET);
        fixture.candidate_tools(&fixture.candidate.clone());

        let elsewhere = fixture.root.join("store/other-factory");
        fs::create_dir_all(&elsewhere).unwrap();
        let profile = fixture.profile.clone();
        fixture.city(&fixture.alpha.clone(), &profile);
        fixture.city(&fixture.beta.clone(), &profile);
        fixture.city(&fixture.gamma.clone(), &elsewhere);
        // The city the factory does not count is registered first.
        fixture.register(
            &fixture.root.join("gc-home"),
            &[&fixture.gamma, &fixture.alpha, &fixture.beta],
        );
        fixture
    }

    /// A built factory at `dir` of `revision`.
    fn factory(&self, dir: &Path, revision: &str) {
        fs::create_dir_all(dir.join("bin")).unwrap();
        write(
            &dir.join("share/weforge-factory/release.toml"),
            &format!("version = \"0.1.0\"\nrevision = \"{revision}\"\n"),
        );
    }

    /// A stand-in in the installed factory's `bin` that notes its `PATH`.
    fn profile_tool(&self, name: &str, runs: &Path) {
        support::stand_in(
            &self.installed.join("bin").join(name),
            &format!(
                "printf '%s\\n' \"{name} $PATH\" >> '{}/paths'\nexec '{}' \"$@\"\n",
                self.root.display(),
                runs.display()
            ),
        );
    }

    /// The candidate's `gc`, which also notes what the copy it lints holds,
    /// and its `weforge-settings`.
    fn candidate_tools(&self, factory: &Path) {
        let root = self.root.display();
        support::stand_in(
            &factory.join("bin/gc"),
            &format!(
                "printf '%s\\n' \"candidate-gc $PATH\" >> '{root}/paths'\n\
                 if [ \"$3\" = lint ]; then\n\
                 city=$(basename \"$(dirname \"$(dirname \"$(dirname \"$PWD\")\")\")\")\n\
                 find . -mindepth 1 | LC_ALL=C sort > '{root}/seen/'\"$city\".files\n\
                 readlink factory > '{root}/seen/'\"$city\".factory\n\
                 cat .gc/site.toml > '{root}/seen/'\"$city\".site\n\
                 cat weforge.toml > '{root}/seen/'\"$city\".settings 2>/dev/null\n\
                 cat capacity.toml > '{root}/seen/'\"$city\".capacity 2>/dev/null\n\
                 fi\n\
                 exec '{}' \"$@\"\n",
                self.doubles.join("candidate-gc").display()
            ),
        );
        support::stand_in(
            &factory.join("bin/weforge-settings"),
            &format!(
                "printf '%s\\n' \"candidate-settings $PATH\" >> '{root}/paths'\nexec '{}' \"$@\"\n",
                self.doubles.join("candidate-settings").display()
            ),
        );
    }

    /// A city at `dir`, not a repository, with one rig and a `factory` link.
    fn city(&self, dir: &Path, factory: &Path) {
        write(&dir.join("city.toml"), "[[rigs]]\nname = \"a\"\n");
        write(&dir.join("pack.toml"), "[pack]\nname = \"city\"\n");
        write(&dir.join("capacity.toml"), "committed = true\n");
        write(&dir.join("weforge.toml"), "[autonomy]\n");
        write(
            &dir.join(".gc/site.toml"),
            "workspace_name = \"town\"\n[[rig]]\nname = \"a\"\npath = \"/rigs/a\"\n",
        );
        symlink(factory, dir.join("factory")).unwrap();
    }

    /// Make the city a repository that holds its files, as a city made from
    /// the template ignores them.
    fn repository(&self, city: &Path) {
        write(
            &city.join(".gitignore"),
            ".gc/\n/factory\n/weforge.toml\n/ignored\n",
        );
        git(city, &["init", "-q", "-b", "main"]);
        git(city, &["add", "."]);
        git(city, &["commit", "-q", "-m", "The city"]);
    }

    fn register(&self, gc_home: &Path, cities: &[&PathBuf]) {
        let entries: String = cities
            .iter()
            .map(|city| {
                format!(
                    "[[cities]]\npath = \"{}\"\nname = \"{}\"\n\n",
                    city.display(),
                    city.file_name().unwrap().to_string_lossy()
                )
            })
            .collect();
        write(&gc_home.join("cities.toml"), &entries);
    }

    fn state(&self) -> PathBuf {
        self.root.join("state/weforge-method/.upgrade")
    }

    fn copy(&self, city: &Path) -> PathBuf {
        city.join(format!(".gc/worktrees/weforge-upgrade.{}", short(TARGET)))
    }

    // Answers.

    fn expect(&mut self, tool: &str, args: &[&str], stdout: &str, code: i64) {
        let key = serde_json::to_string(&json!([tool, args])).unwrap();
        self.answers
            .entry(key)
            .or_insert_with(|| json!([]))
            .as_array_mut()
            .unwrap()
            .push(json!({"stdout": stdout, "code": code}));
    }

    fn gc(&mut self, city: &Path, args: &[&str], stdout: &str, code: i64) {
        let city = city.display().to_string();
        let mut full = vec!["--city", city.as_str()];
        full.extend(args);
        self.expect("gc", &full, stdout, code);
    }

    fn flock(&mut self) {
        self.expect(
            "flock",
            &["--nonblock", "--conflict-exit-code", "75", "*"],
            "",
            0,
        );
    }

    /// The city's open `weforge-upgrade` tasks.
    fn tasks(&mut self, city: &Path, tasks: Value) {
        self.gc(
            city,
            &[
                "bd",
                "list",
                "--label",
                "weforge-upgrade",
                "--status",
                "open,in_progress,blocked,deferred",
                "-n",
                "0",
                "--json",
            ],
            &tasks.to_string(),
            0,
        );
    }

    fn no_tasks(&mut self) {
        let (alpha, beta) = (self.alpha.clone(), self.beta.clone());
        self.tasks(&alpha, json!([]));
        self.tasks(&beta, json!([]));
    }

    /// The lock taken and no city with an open task: how most runs begin.
    fn begins(&mut self) {
        self.flock();
        self.no_tasks();
    }

    fn nix_build(&mut self, reference: &str, stdout: &str, code: i64) {
        let link = self.state().join("candidate").display().to_string();
        let attribute = format!("{reference}#factory");
        self.expect(
            "nix",
            &[
                "build",
                "--extra-experimental-features",
                "nix-command flakes",
                "--out-link",
                &link,
                "--print-out-paths",
                &attribute,
            ],
            stdout,
            code,
        );
    }

    fn builds(&mut self, reference: &str) {
        let built = format!("{}\n", self.candidate.display());
        self.nix_build(reference, &built, 0);
    }

    /// The three checks in the city's copy, up to the one named, which fails
    /// with `output`.
    fn checks(&mut self, city: &Path, failing: Option<(&str, &str)>) {
        let copy = self.copy(city).display().to_string();
        let checks: [(&str, &str, Vec<&str>); 3] = [
            ("lint", "candidate-gc", vec!["--city", &copy, "lint", &copy]),
            (
                "doctor",
                "candidate-gc",
                vec![
                    "--city",
                    &copy,
                    "doctor",
                    "--check-timeout",
                    "5m",
                    "--check",
                    "weforge-method:formulas-win",
                    "--check",
                    "weforge-superpowers:formulas-win",
                ],
            ),
            (
                "settings",
                "candidate-settings",
                vec!["check", "--city", &copy],
            ),
        ];
        for (name, tool, args) in checks {
            match failing {
                Some((failed, output)) if failed == name => {
                    self.expect(tool, &args, output, 1);
                    return;
                }
                _ => self.expect(tool, &args, "", 0),
            }
        }
    }

    fn checks_pass(&mut self) {
        let (alpha, beta) = (self.alpha.clone(), self.beta.clone());
        self.checks(&alpha, None);
        self.checks(&beta, None);
    }

    /// The `bd create` of a task in `city`, and its mail.
    fn creates(&mut self, city: &Path, case: Case, target: &str, description: &str) {
        self.creates_for(city, case, target, TARGET, description);
    }

    /// The same, of a task that names `revision`.
    fn creates_for(
        &mut self,
        city: &Path,
        case: Case,
        target: &str,
        revision: &str,
        description: &str,
    ) {
        let name = match case {
            Case::Build => "build",
            Case::CheckFailed => "check-failed",
            Case::Seam => "seam",
            Case::RolledBack => "rolled-back",
        };
        let title = title(case, revision);
        let mut metadata = json!({
            "weforge.upgrade.case": name,
            "weforge.upgrade.target": target,
            "weforge.upgrade.revision": revision,
            "weforge.upgrade.since": NOW,
        });
        if case == Case::Seam {
            metadata["weforge.upgrade.checked"] = json!("true");
        }
        let metadata = metadata.to_string();
        self.gc(
            city,
            &[
                "bd",
                "create",
                "--title",
                &title,
                "--labels",
                "weforge-upgrade",
                "--description",
                description,
                "--metadata",
                &metadata,
                "--json",
            ],
            "{}",
            0,
        );
        self.mails(city, name, revision, &title);
    }

    fn mails(&mut self, city: &Path, case: &str, revision: &str, title: &str) {
        let body = mail_body(city, case);
        let key = format!("weforge.upgrade.{case}.{}", short(revision));
        self.gc(
            city,
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                "controller",
                "--dedup",
                &key,
                "-s",
                title,
                "-m",
                &body,
            ],
            "",
            0,
        );
    }

    /// The route audit opened in `city`, and its mail.
    fn audits(&mut self, city: &Path, changed: &[&str]) {
        let changed: Vec<String> = changed.iter().map(|path| path.to_string()).collect();
        let title = audit_title(TARGET);
        let description = audit_description(INSTALLED, TARGET, &changed);
        let metadata = json!({
            "weforge.upgrade.case": "route-audit",
            "weforge.upgrade.target": reference(),
            "weforge.upgrade.revision": TARGET,
        })
        .to_string();
        self.gc(
            city,
            &[
                "bd",
                "create",
                "--title",
                &title,
                "--labels",
                "weforge-upgrade,route-audit",
                "--description",
                &description,
                "--metadata",
                &metadata,
                "--json",
            ],
            "{}",
            0,
        );
        self.mails(city, "route-audit", TARGET, &title);
    }

    /// A generation before the installed one, of `OTHER`: listed in the
    /// profile, or held by the program's own root alone.
    fn previous(&self, listed: bool) -> PathBuf {
        let previous = self.root.join("store/previous-factory");
        self.factory(&previous, OTHER);
        self.candidate_tools(&previous);
        let profiles = self.profile.parent().unwrap();
        if listed {
            fs::remove_file(&self.profile).unwrap();
            fs::remove_file(profiles.join("weforge-factory-1-link")).unwrap();
            symlink(&previous, profiles.join("weforge-factory-1-link")).unwrap();
            symlink(&self.installed, profiles.join("weforge-factory-2-link")).unwrap();
            symlink("weforge-factory-2-link", &self.profile).unwrap();
        } else {
            fs::create_dir_all(self.state()).unwrap();
            symlink(&previous, self.state().join("previous")).unwrap();
        }
        previous
    }

    /// The previous factory's read of each city's settings.
    fn reads_settings(&mut self) {
        for city in [self.alpha.clone(), self.beta.clone()] {
            let copy = city
                .join(format!(".gc/worktrees/weforge-upgrade.{}", short(OTHER)))
                .display()
                .to_string();
            self.expect("candidate-settings", &["check", "--city", &copy], "", 0);
        }
    }

    /// The profile moved back to `previous`, up to the rolled-back task.
    fn switches_back(&mut self, previous: &Path) {
        self.nix_env(&["--set", &previous.display().to_string()], 0);
        self.roots_previous();
        self.nix_env(&["--delete-generations", "+2"], 0);
        let (alpha, beta) = (self.alpha.clone(), self.beta.clone());
        self.reloads(&alpha, 0);
        self.reloads(&beta, 0);
    }

    fn closes(&mut self, city: &Path, id: &str, reason: &str) {
        self.gc(city, &["bd", "close", id, "--reason", reason], "", 0);
    }

    /// The city's own scope, marked HQ, and its rig `a`.
    fn rigs(&mut self, city: &Path) {
        let listing = json!({"rigs": [{"name": "town", "hq": true}, {"name": "a", "hq": false}]});
        self.gc(city, &["rig", "list", "--json"], &listing.to_string(), 0);
    }

    /// The beads of the city's rig `a` that `field` and `statuses` select.
    fn beads(&mut self, city: &Path, field: &str, statuses: &str, beads: Value) {
        self.gc(
            city,
            &[
                "bd",
                "--rig",
                "a",
                "list",
                "--json",
                "-n",
                "0",
                "--include-ephemeral",
                "--metadata-field",
                field,
                "--status",
                statuses,
            ],
            &beads.to_string(),
            0,
        );
    }

    /// The city's rigs, with `roots` the workflows open in rig `a`.
    fn flights(&mut self, city: &Path, roots: Value) {
        self.rigs(city);
        self.beads(city, "gc.kind=workflow", "open,in_progress,blocked", roots);
    }

    /// No build in flight in either city.
    fn seam_clear(&mut self) {
        let (alpha, beta) = (self.alpha.clone(), self.beta.clone());
        self.flights(&alpha, json!([]));
        self.flights(&beta, json!([]));
    }

    fn nix_env(&mut self, rest: &[&str], code: i64) {
        let profile = self.profile.display().to_string();
        let mut args = vec!["--profile", profile.as_str()];
        args.extend(rest);
        self.expect("nix-env", &args, "", code);
    }

    fn roots_previous(&mut self) {
        let root = self.state().join("previous").display().to_string();
        let installed = self.installed.display().to_string();
        self.expect(
            "nix-store",
            &["--add-root", &root, "--indirect", "--realise", &installed],
            "",
            0,
        );
    }

    fn reloads(&mut self, city: &Path, code: i64) {
        self.gc(city, &["reload", "--soft"], "", code);
    }

    /// The profile moved to the candidate and both cities reloaded.
    fn switches(&mut self) {
        let candidate = self.candidate.display().to_string();
        self.nix_env(&["--set", &candidate], 0);
        self.roots_previous();
        self.nix_env(&["--delete-generations", "+2"], 0);
        let (alpha, beta) = (self.alpha.clone(), self.beta.clone());
        self.reloads(&alpha, 0);
        self.reloads(&beta, 0);
    }

    /// Every check passed, the seam clear and the switch made.
    fn passes(&mut self) {
        self.checks_pass();
        self.seam_clear();
        self.switches();
    }

    // Running.

    fn command(&self, args: &[&str]) -> Command {
        let fixture = self.root.join("fixture.json");
        fs::write(&fixture, Value::Object(self.answers.clone()).to_string()).unwrap();
        let mut env = self.h.env();
        let path = |name: &str| self.root.join(name).display().to_string();
        env.insert("HOME".into(), path("home"));
        env.insert("XDG_STATE_HOME".into(), path("state"));
        env.insert("GC_HOME".into(), path("gc-home"));
        // What a session's run holds, and no call may inherit.
        env.insert("GC_CITY".into(), self.gamma.display().to_string());
        env.insert("GC_RIG".into(), "a".into());
        env.insert("GC_SESSION_ID".into(), "s-1".into());
        env.insert("BEADS_DIR".into(), "/elsewhere/.beads".into());
        env.insert("WEFORGE_NOW".into(), NOW.into());
        env.insert("WEFORGE_UPGRADE_PROC".into(), path("proc"));
        env.insert("STUB_FIXTURE".into(), fixture.display().to_string());
        env.insert("STUB_LOG".into(), self.h.log.display().to_string());
        for (name, value) in &self.changed {
            match value {
                Some(value) => env.insert(name.to_string(), value.clone()),
                None => env.remove(*name),
            };
        }
        let mut command = Command::new(env!("CARGO_BIN_EXE_weforge-upgrade"));
        command
            .args(args)
            .current_dir(&self.root)
            .env_clear()
            .envs(env);
        command
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// Each call as a short name: `alpha bd list`, `candidate alpha lint`.
    fn names(&self) -> Vec<String> {
        self.h
            .calls()
            .iter()
            .map(|call| {
                let argv: Vec<&str> = call["argv"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|arg| arg.as_str().unwrap())
                    .collect();
                let city = |at: usize| {
                    let path = Path::new(argv[at]);
                    let copy = argv[at].contains("/.gc/worktrees/");
                    let path = if copy {
                        path.ancestors().nth(3).unwrap()
                    } else {
                        path
                    };
                    path.file_name().unwrap().to_string_lossy().into_owned()
                };
                match call["tool"].as_str().unwrap() {
                    "gc" if argv[0] != "--city" => format!("gc {}", argv.join(" ")),
                    "gc" if argv[2..4] == ["bd", "--rig"] => {
                        format!("{} bd {} {}", city(1), argv[5], argv[4])
                    }
                    "gc" => {
                        let words = if ["bd", "mail", "rig"].contains(&argv[2]) {
                            2
                        } else {
                            1
                        };
                        format!("{} {}", city(1), argv[2..2 + words].join(" "))
                    }
                    "nix-env" => format!("nix-env {}", argv[2]),
                    "systemctl" => format!("systemctl {}", argv[1]),
                    "candidate-gc" => format!("candidate {} {}", city(1), argv[2]),
                    "candidate-settings" => format!("candidate {} settings", city(2)),
                    "nix" => format!("nix {}", argv[0]),
                    other => other.to_string(),
                }
            })
            .collect()
    }

    /// The one logged call whose short name is `name`.
    fn call(&self, name: &str) -> Value {
        let at: Vec<usize> = self
            .names()
            .iter()
            .enumerate()
            .filter(|(_, found)| *found == name)
            .map(|(at, _)| at)
            .collect();
        assert_eq!(at.len(), 1, "{name} in {:?}", self.names());
        self.h.calls()[at[0]].clone()
    }

    fn seen(&self, city: &str, what: &str) -> String {
        fs::read_to_string(self.root.join(format!("seen/{city}.{what}")))
            .unwrap_or_else(|error| panic!("{city}.{what}: {error}"))
    }

    fn forget_calls(&mut self) {
        let _ = fs::remove_file(&self.h.log);
        self.answers.clear();
    }
}

/// A task of the upgrade as `bd list` shows it.
fn task(id: &str, case: &str, target: &str, revision: &str) -> Value {
    json!({"id": id, "metadata": {
        "weforge.upgrade.case": case,
        "weforge.upgrade.target": target,
        "weforge.upgrade.revision": revision,
        "weforge.upgrade.since": "2026-11-30T00:00:00Z",
    }})
}

fn switched() -> String {
    format!("switched: {}..{}", short(INSTALLED), short(TARGET))
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[track_caller]
fn exits(output: &Output, status: i32) {
    assert_eq!(
        output.status.code(),
        Some(status),
        "{}{}",
        stdout(output),
        stderr(output)
    );
}

#[test]
fn a_revision_is_required() {
    let f = Fixture::new();

    let output = f.run(&[]);
    exits(&output, 2);

    let unnamed = f.root.join("store/other-factory").display().to_string();
    for reference in [
        "main",
        "github:owner/factory",
        "git+file:///srv/factory.git?ref=main",
        "git+file:///srv/factory.git?rev=abc123",
        &format!("git+file:///srv/factory.git?rev={TARGET}#factory"),
        unnamed.as_str(),
    ] {
        let output = f.run(&[reference]);
        exits(&output, 2);
        assert!(
            stderr(&output).contains("names no revision"),
            "{reference}: {}",
            stderr(&output)
        );
    }
    assert_eq!(f.names(), Vec::<String>::new());
    assert!(!f.state().exists());
}

#[test]
fn a_full_commit_in_the_reference_names_the_revision() {
    let mut f = Fixture::new();
    f.begins();

    // A command shim's `--city` is taken and ignored.
    let output = f.run(&[
        &format!("github:owner/factory/{INSTALLED}"),
        "--city",
        "/nowhere",
    ]);

    exits(&output, 0);
    assert_eq!(
        stdout(&output).trim(),
        format!("level: {}", short(INSTALLED))
    );
}

#[test]
fn a_store_path_of_a_built_factory_is_taken_without_a_build() {
    let mut f = Fixture::new();
    f.begins();
    let path = f.candidate.display().to_string();
    let link = f.state().join("candidate").display().to_string();
    f.expect(
        "nix-store",
        &["--add-root", &link, "--indirect", "--realise", &path],
        &path,
        0,
    );
    f.passes();

    let output = f.run(&[&path]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), switched());
    assert!(
        !f.names().iter().any(|name| name.starts_with("nix ")),
        "{:?}",
        f.names()
    );
    assert_eq!(f.seen("alpha", "factory").trim(), path);
}

/// A link to a built factory, such as a build's `result`, is followed to it.
#[test]
fn a_link_to_a_built_factory_is_taken_as_the_factory_it_names() {
    let mut f = Fixture::new();
    f.begins();
    let link = f.root.join("result");
    symlink(&f.candidate, &link).unwrap();
    let root = f.state().join("candidate").display().to_string();
    let path = f.candidate.display().to_string();
    f.expect(
        "nix-store",
        &["--add-root", &root, "--indirect", "--realise", &path],
        &path,
        0,
    );
    f.passes();

    let output = f.run(&[&link.display().to_string()]);

    exits(&output, 0);
    assert_eq!(f.seen("alpha", "factory").trim(), path);
}

#[test]
fn no_factory_installed_is_refused() {
    let f = Fixture::new();
    fs::remove_file(&f.profile).unwrap();

    let output = f.run(&[&reference()]);

    exits(&output, 2);
    assert!(
        stderr(&output).contains("no factory installed"),
        "{}",
        stderr(&output)
    );
    assert_eq!(f.names(), Vec::<String>::new());
}

#[test]
fn a_target_equal_to_the_installed_revision_is_level_and_closes_a_waiting_task() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, json!([]));
    f.tasks(
        &beta,
        json!([
            task("t1", "build", "github:owner/factory/x", TARGET),
            task("t2", "check-failed", "github:owner/factory/y", OTHER),
        ]),
    );
    f.closes(&beta, "t1", &format!("Upgraded to {}", short(INSTALLED)));

    let output = f.run(&[&format!("github:owner/factory/{INSTALLED}")]);

    exits(&output, 0);
    assert_eq!(
        stdout(&output).trim(),
        format!("level: {}", short(INSTALLED))
    );
    assert_eq!(
        f.names(),
        ["flock", "alpha bd list", "beta bd list", "beta bd close"]
    );
}

#[test]
fn a_city_without_the_link_is_neither_checked_nor_counted() {
    let mut f = Fixture::new();
    // One more registered city, with no link at all.
    let delta = f.root.join("cities/delta");
    f.city(&delta, &f.profile.clone());
    fs::remove_file(delta.join("factory")).unwrap();
    f.register(
        &f.root.join("gc-home"),
        &[&delta, &f.gamma, &f.alpha, &f.beta],
    );
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    let names = f.names();
    assert!(
        !names
            .iter()
            .any(|name| name.contains("gamma") || name.contains("delta")),
        "{names:?}"
    );
    assert!(!f.gamma.join(".gc/worktrees").exists());
    assert!(!delta.join(".gc/worktrees").exists());
}

#[test]
fn each_city_is_checked_once_under_one_lock() {
    let mut f = Fixture::new();
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), switched());
    assert_eq!(
        f.names(),
        [
            "flock",
            "alpha bd list",
            "beta bd list",
            "nix build",
            "candidate alpha lint",
            "candidate alpha doctor",
            "candidate alpha settings",
            "candidate beta lint",
            "candidate beta doctor",
            "candidate beta settings",
            "alpha rig list",
            "alpha bd list a",
            "beta rig list",
            "beta bd list a",
            "nix-env --set",
            "nix-store",
            "nix-env --delete-generations",
            "alpha reload",
            "beta reload",
        ]
    );
}

#[test]
fn a_city_that_is_not_a_repository_is_checked_from_its_files() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    for file in [
        ".gc/events.jsonl",
        ".beads/metadata.json",
        ".dolt/config",
        "rigs/x/.beads/metadata.json",
        "rigs/x/code",
        "template-fragments/facts.template.md",
    ] {
        write(&alpha.join(file), "x");
    }
    symlink("capacity.toml", alpha.join("table")).unwrap();
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(
        f.seen("alpha", "files").lines().collect::<Vec<_>>(),
        [
            "./.gc",
            "./.gc/site.toml",
            "./.gc/weforge-upgrade-rigs",
            "./.gc/weforge-upgrade-rigs/a",
            "./capacity.toml",
            "./city.toml",
            "./factory",
            "./pack.toml",
            "./rigs",
            "./rigs/x",
            "./rigs/x/code",
            "./table",
            "./template-fragments",
            "./template-fragments/facts.template.md",
            "./weforge.toml",
        ]
    );
    assert_eq!(
        f.seen("alpha", "factory").trim(),
        f.candidate.display().to_string()
    );
    let site: toml::Table = f.seen("alpha", "site").parse().unwrap();
    assert_eq!(
        site["rig"][0]["path"].as_str().unwrap(),
        f.copy(&alpha)
            .join(".gc/weforge-upgrade-rigs/a")
            .display()
            .to_string()
    );
    // The copy is gone, and the running city is as it was.
    assert!(!f.copy(&alpha).exists());
    assert_eq!(fs::read_link(alpha.join("factory")).unwrap(), f.profile);
    assert!(alpha.join(".beads/metadata.json").exists());
    assert!(
        fs::read_to_string(alpha.join(".gc/site.toml"))
            .unwrap()
            .contains("/rigs/a")
    );
}

#[test]
fn a_clean_repository_is_checked_in_a_detached_worktree_with_its_settings_file() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    f.repository(&alpha);
    write(&alpha.join("ignored"), "not the city's definition");
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    let files = f.seen("alpha", "files");
    // A worktree's `.git` is a file; what git ignores is not in it.
    assert!(files.lines().any(|line| line == "./.git"), "{files}");
    assert!(!files.contains("ignored\n"), "{files}");
    assert_eq!(f.seen("alpha", "settings"), "[autonomy]\n");
    assert_eq!(
        f.seen("alpha", "factory").trim(),
        f.candidate.display().to_string()
    );
    assert!(!f.copy(&alpha).exists());
    assert_eq!(
        git(&alpha, &["worktree", "list", "--porcelain"])
            .matches("worktree ")
            .count(),
        1
    );
}

#[test]
fn a_repository_with_uncommitted_changes_is_checked_from_its_files() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    f.repository(&alpha);
    write(&alpha.join("capacity.toml"), "committed = false\n");
    write(&alpha.join("new.toml"), "");
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(f.seen("alpha", "capacity"), "committed = false\n");
    let files = f.seen("alpha", "files");
    assert!(files.lines().any(|line| line == "./new.toml"), "{files}");
    assert!(!files.lines().any(|line| line == "./.git"), "{files}");
}

/// A city that is only a directory of a larger repository is not a repository
/// of its own, so a worktree would not be a copy of it.
#[test]
fn a_city_inside_another_repository_is_checked_from_its_files() {
    let mut f = Fixture::new();
    git(&f.root.join("cities"), &["init", "-q", "-b", "main"]);
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert!(f.seen("alpha", "files").contains("./city.toml"));
}

#[test]
fn the_check_runs_the_candidate_s_gc_and_reads_the_city_s_settings_with_the_candidate_s_program() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    write(
        &alpha.join("weforge.toml"),
        "[autonomy]\nmerge = \"factory\"\n",
    );
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    let copy = f.copy(&alpha).display().to_string();
    let lint = f.call("candidate alpha lint");
    assert_eq!(lint["argv"], json!(["--city", copy, "lint", copy]));
    let settings = f.call("candidate alpha settings");
    assert_eq!(settings["argv"], json!(["check", "--city", copy]));
    assert_eq!(
        f.seen("alpha", "settings"),
        "[autonomy]\nmerge = \"factory\"\n"
    );
    // Nothing but `--city` names a city or a store, in the copy or out of it.
    for call in f.h.calls() {
        let tool = call["tool"].as_str().unwrap();
        if tool == "gc" || tool.starts_with("candidate-") {
            let env = call["gc_env"].as_object().unwrap();
            assert_eq!(env.keys().collect::<Vec<_>>(), ["GC_HOME"], "{call}");
        }
    }
}

#[test]
fn the_copy_s_store_processes_are_stopped() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    let config = format!(
        "--config={}/.gc/runtime/packs/dolt/dolt-config.yaml",
        f.copy(&alpha).display()
    );
    let mut child: Child = Command::new("sleep")
        .arg("60")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    write(
        &f.root.join(format!("proc/{}/cmdline", child.id())),
        &format!("dolt\0sql-server\0{config}\0"),
    );
    f.begins();
    f.builds(&reference());
    f.checks(&alpha, Some(("lint", "no")));
    f.creates(
        &alpha,
        Case::CheckFailed,
        &reference(),
        &check_failed_description("lint", &alpha, TARGET, "no"),
    );

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    let gone = Instant::now() + Duration::from_secs(5);
    while child.try_wait().unwrap().is_none() {
        assert!(Instant::now() < gone, "the copy's server was not stopped");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!f.copy(&alpha).exists());
}

#[test]
fn a_failed_build_waits_with_one_task_and_one_mail() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    f.begins();
    f.nix_build(&reference(), "error: a build failed", 1);
    let description = build_failed_description(INSTALLED, TARGET, "error: a build failed");
    f.creates(&alpha, Case::Build, &reference(), &description);

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(
        stdout(&output).trim(),
        format!("waiting: the build of {} failed", short(TARGET))
    );
    assert_eq!(
        f.names(),
        [
            "flock",
            "alpha bd list",
            "beta bd list",
            "nix build",
            "alpha bd create",
            "alpha mail send",
        ]
    );
    assert_eq!(
        title(Case::Build, TARGET),
        "weforge: an upgrade of the factory to 222222222222 waits for a build that works"
    );

    // Run again with the task open: nothing is written.
    f.forget_calls();
    f.flock();
    let mut waits = task("t1", "build", &reference(), TARGET);
    waits["description"] = json!(description);
    f.tasks(&alpha, json!([waits]));
    let beta = f.beta.clone();
    f.tasks(&beta, json!([]));
    f.nix_build(&reference(), "error: a build failed", 1);

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(
        f.names(),
        ["flock", "alpha bd list", "beta bd list", "nix build"]
    );
}

#[test]
fn a_build_that_fails_at_a_moved_target_rewrites_the_task_and_mails_nothing() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, json!([]));
    f.tasks(
        &beta,
        json!([task("t1", "build", "github:owner/factory/x", OTHER)]),
    );
    f.nix_build(&reference(), "broken", 1);
    let title = title(Case::Build, TARGET);
    let description = build_failed_description(INSTALLED, TARGET, "broken");
    let target = format!("weforge.upgrade.target={}", reference());
    let revision = format!("weforge.upgrade.revision={TARGET}");
    f.gc(
        &beta,
        &[
            "bd",
            "update",
            "t1",
            "--title",
            &title,
            "--description",
            &description,
            "--set-metadata",
            "weforge.upgrade.case=build",
            "--set-metadata",
            &target,
            "--set-metadata",
            &revision,
            "--unset-metadata",
            "weforge.upgrade.checked",
        ],
        "",
        0,
    );

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(f.names().last().unwrap(), "beta bd update");
}

/// A workflow root, open in a rig's store.
fn workflow(id: &str, metadata: Value) -> Value {
    let mut bead = json!({"id": id, "metadata": {"gc.kind": "workflow"}});
    for (key, value) in metadata.as_object().unwrap() {
        bead["metadata"][key] = value.clone();
    }
    bead
}

fn holder(city: &Path, root: &str) -> Holder {
    Holder {
        city: city.to_path_buf(),
        rig: "a".into(),
        root: root.into(),
    }
}

/// The rewrite of task `t1` of `city` to a checked target waiting for a seam.
fn rewrites_to_seam(f: &mut Fixture, city: &Path, description: &str) {
    let title = title(Case::Seam, TARGET);
    let target = format!("weforge.upgrade.target={}", reference());
    let revision = format!("weforge.upgrade.revision={TARGET}");
    f.gc(
        city,
        &[
            "bd",
            "update",
            "t1",
            "--title",
            &title,
            "--description",
            description,
            "--set-metadata",
            "weforge.upgrade.case=seam",
            "--set-metadata",
            &target,
            "--set-metadata",
            &revision,
            "--set-metadata",
            "weforge.upgrade.checked=true",
        ],
        "",
        0,
    );
}

fn waits_for_a_seam(output: &Output) {
    exits(output, 0);
    assert_eq!(
        stdout(output).trim(),
        format!("waiting: a seam for {}", short(TARGET))
    );
}

#[test]
fn a_passed_check_marks_the_waiting_task_checked() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, json!([task("t1", "build", &reference(), TARGET)]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.checks_pass();
    f.flights(&alpha, json!([]));
    f.flights(&beta, json!([workflow("w1", json!({}))]));
    let description = seam_description(INSTALLED, TARGET, &[holder(&beta, "w1")]);
    rewrites_to_seam(&mut f, &alpha, &description);

    let output = f.run(&[&reference()]);

    waits_for_a_seam(&output);
    assert_eq!(f.names().last().unwrap(), "alpha bd update");
}

/// bd reads `weforge.upgrade.checked=true` back as a boolean, not as text.
#[test]
fn a_task_that_already_says_the_target_is_checked_is_left_as_it_is() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    let mut waits = task("t1", "seam", &reference(), TARGET);
    waits["metadata"]["weforge.upgrade.checked"] = json!(true);
    waits["description"] = json!(seam_description(INSTALLED, TARGET, &[holder(&alpha, "w1")]));
    f.flock();
    f.tasks(&alpha, json!([waits]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.flights(&alpha, json!([workflow("w1", json!({}))]));
    f.flights(&beta, json!([]));

    let output = f.run(&[&reference()]);

    waits_for_a_seam(&output);
    assert_eq!(f.names().last().unwrap(), "beta bd list a");
}

#[test]
fn the_seam_names_the_workflow_roots_that_hold_it() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.begins();
    f.builds(&reference());
    f.checks_pass();
    f.flights(
        &alpha,
        json!([workflow("w1", json!({})), workflow("w2", json!({}))]),
    );
    f.flights(&beta, json!([workflow("w3", json!({}))]));
    let description = seam_description(
        INSTALLED,
        TARGET,
        &[
            holder(&alpha, "w1"),
            holder(&alpha, "w2"),
            holder(&beta, "w3"),
        ],
    );
    for named in ["w1", "w2", "w3", "in the rig a", "cities/beta"] {
        assert!(description.contains(named), "{description}");
    }
    f.creates(&alpha, Case::Seam, &reference(), &description);

    let output = f.run(&[&reference()]);

    waits_for_a_seam(&output);
    assert!(!f.names().iter().any(|name| name.starts_with("nix-env")));
    assert!(fs::symlink_metadata(f.profile.with_file_name("weforge-factory-1-link")).is_ok());
}

#[test]
fn a_build_stopped_at_its_proposal_for_the_operator_does_not_hold_the_seam() {
    let stopped = |refused: &str| {
        json!([
            workflow("b1", json!({})),
            workflow(
                "h1",
                json!({
                    "weforge.publish.caller_root": "b1",
                    "weforge.forge.merge.refused": refused,
                })
            ),
        ])
    };
    let step = |id: &str, step: &str, status: &str| json!({"id": id, "status": status, "metadata": {"gc.step_id": step}});
    let merge = step("s1", "open-pr", "blocked");
    let after = step("s9", "publish.workflow-finalize", "open");
    let parked = json!([merge, after]);

    // Both the helper root and the build root it names are excepted.
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.begins();
    f.builds(&reference());
    f.checks_pass();
    f.flights(&alpha, stopped("operator-merge"));
    f.beads(
        &alpha,
        "gc.root_bead_id=h1",
        "open,in_progress,blocked",
        parked.clone(),
    );
    f.flights(&beta, json!([]));
    f.switches();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), switched());

    // Refused for another reason, the step taken up again, or a resume for a
    // moved target that reopened `push` under a merge still blocked: all hold.
    for (refused, blocked) in [
        ("ci-failed", None),
        ("operator-merge", Some(json!([]))),
        (
            "operator-merge",
            Some(json!([step("s1", "publish.push", "blocked")])),
        ),
        (
            "operator-merge",
            Some(json!([merge, step("s2", "publish.push", "open")])),
        ),
        (
            "operator-merge",
            Some(json!([merge, step("s3", "write-evidence", "open")])),
        ),
        (
            "operator-merge",
            Some(json!([
                merge,
                step("s4", "publish.workflow-finalize", "in_progress")
            ])),
        ),
    ] {
        let mut f = Fixture::new();
        let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
        f.begins();
        f.builds(&reference());
        f.checks_pass();
        f.flights(&alpha, stopped(refused));
        if let Some(blocked) = blocked {
            f.beads(
                &alpha,
                "gc.root_bead_id=h1",
                "open,in_progress,blocked",
                blocked,
            );
        }
        f.flights(&beta, json!([]));
        let description = seam_description(
            INSTALLED,
            TARGET,
            &[holder(&alpha, "b1"), holder(&alpha, "h1")],
        );
        f.creates(&alpha, Case::Seam, &reference(), &description);

        waits_for_a_seam(&f.run(&[&reference()]));
    }
}

#[test]
fn a_build_in_flight_in_any_city_waits() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.begins();
    f.builds(&reference());
    f.checks_pass();
    f.flights(&alpha, json!([]));
    f.flights(&beta, json!([workflow("w1", json!({}))]));
    let description = seam_description(INSTALLED, TARGET, &[holder(&beta, "w1")]);
    f.creates(&alpha, Case::Seam, &reference(), &description);

    waits_for_a_seam(&f.run(&[&reference()]));
}

#[test]
fn a_hand_or_the_mayor_does_not_hold_the_upgrade() {
    // Neither is a workflow: the seam asks each rig for workflows alone, and
    // asks the city's own scope, where the Mayor's work is, for nothing.
    let mut f = Fixture::new();
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), switched());
    let queries: Vec<Vec<String>> =
        f.h.calls()
            .iter()
            .filter_map(|call| {
                let argv: Vec<String> = call["argv"]
                    .as_array()?
                    .iter()
                    .filter_map(|arg| arg.as_str().map(str::to_string))
                    .collect();
                argv.contains(&"--rig".to_string()).then_some(argv)
            })
            .collect();
    assert_eq!(queries.len(), 2, "{queries:?}");
    for query in queries {
        assert!(query.contains(&"gc.kind=workflow".to_string()), "{query:?}");
        assert!(!query.contains(&"town".to_string()), "{query:?}");
    }
}

#[test]
fn a_checked_target_goes_straight_to_the_seam() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    let mut waits = task("t1", "seam", &reference(), TARGET);
    waits["metadata"]["weforge.upgrade.checked"] = json!(true);
    f.flock();
    f.tasks(&alpha, json!([waits]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.seam_clear();
    f.switches();
    f.closes(&alpha, "t1", &format!("Upgraded to {}", short(TARGET)));

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), switched());
    assert!(!f.names().iter().any(|name| name.starts_with("candidate")));
}

/// Its routes would not be led in ahead of the switch.
#[test]
fn a_checked_target_is_not_switched_to_past_a_table_that_cannot_be_read() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    write(&beta.join("city.toml"), "include = [\"routes.toml\"]\n");
    write(&beta.join("capacity.toml"), "[policy\n");
    let mut waits = task("t1", "seam", &reference(), TARGET);
    waits["metadata"]["weforge.upgrade.checked"] = json!(true);
    f.flock();
    f.tasks(&alpha, json!([waits]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.seam_clear();

    let output = f.run(&[&reference()]);

    exits(&output, 1);
    assert!(
        stderr(&output).contains("capacity.toml"),
        "{}",
        stderr(&output)
    );
    assert!(!f.names().iter().any(|name| name.contains("--set")));
    assert_eq!(fs::canonicalize(&f.profile).unwrap(), f.installed);
}

#[test]
fn a_new_target_is_built_checked_in_each_city_and_switched_once() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, json!([task("t1", "build", "x", OTHER)]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.passes();
    f.closes(&alpha, "t1", &format!("Upgraded to {}", short(TARGET)));

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), switched());
    let names = f.names();
    let at = |name: &str| {
        let found: Vec<usize> = (0..names.len()).filter(|at| names[*at] == name).collect();
        assert_eq!(found.len(), 1, "{name} in {names:?}");
        found[0]
    };
    let order = [
        "flock",
        "nix build",
        "candidate alpha lint",
        "candidate beta settings",
        "alpha bd list a",
        "beta bd list a",
        "nix-env --set",
        "nix-store",
        "nix-env --delete-generations",
        "alpha reload",
        "beta reload",
        "alpha bd close",
    ]
    .map(at);
    assert!(order.is_sorted(), "{names:?}");
    assert!(!names.iter().any(|name| name.contains("gamma")));
}

/// A release of the candidate that differs from the installed one in `key`.
fn differs(f: &Fixture, key: &str) {
    for (factory, revision, value) in [(&f.installed, INSTALLED, "a"), (&f.candidate, TARGET, "b")]
    {
        write(
            &factory.join("share/weforge-factory/release.toml"),
            &format!("revision = \"{revision}\"\n{key} = \"{value}\"\n"),
        );
    }
}

#[test]
fn a_changed_gc_or_unit_restarts_the_unit_last_and_an_unchanged_one_does_not() {
    for key in ["gc", "unit", "starter", "python", "wrapper"] {
        let mut f = Fixture::new();
        differs(&f, key);
        let alpha = f.alpha.clone();
        let beta = f.beta.clone();
        f.flock();
        f.tasks(&alpha, json!([task("t1", "build", "x", OTHER)]));
        f.tasks(&beta, json!([]));
        f.builds(&reference());
        f.passes();
        f.closes(&alpha, "t1", &format!("Upgraded to {}", short(TARGET)));
        f.expect("systemctl", &["--user", "daemon-reload"], "", 0);
        f.expect(
            "systemctl",
            &["--user", "restart", "weforge-factory.service"],
            "",
            0,
        );
        // Not answering at once, and then answering.
        f.expect("gc", &["supervisor", "status"], "", 1);
        f.expect("gc", &["supervisor", "status"], "", 0);

        let output = f.run(&[&reference()]);

        exits(&output, 0);
        assert_eq!(
            stdout(&output),
            format!("{}\nrestarted: weforge-factory.service\n", switched()),
            "{key}"
        );
        let names = f.names();
        assert_eq!(
            names[names.len() - 7..],
            [
                "alpha reload",
                "beta reload",
                "alpha bd close",
                "systemctl daemon-reload",
                "systemctl restart",
                "gc supervisor status",
                "gc supervisor status",
            ],
            "{key}: {names:?}"
        );
    }

    let mut f = Fixture::new();
    for (factory, revision) in [(&f.installed, INSTALLED), (&f.candidate, TARGET)] {
        write(
            &factory.join("share/weforge-factory/release.toml"),
            &format!("revision = \"{revision}\"\ngc = \"a\"\nunit = \"a\"\nstarter = \"a\"\n"),
        );
    }
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), switched());
    assert!(!f.names().iter().any(|name| name.starts_with("systemctl")));
}

#[test]
fn a_restart_that_fails_is_said_after_the_switch() {
    let mut f = Fixture::new();
    differs(&f, "gc");
    f.begins();
    f.builds(&reference());
    f.passes();
    f.expect("systemctl", &["--user", "daemon-reload"], "", 0);
    f.expect(
        "systemctl",
        &["--user", "restart", "weforge-factory.service"],
        "",
        1,
    );

    let output = f.run(&[&reference()]);

    exits(&output, 1);
    let out = stdout(&output);
    assert!(out.starts_with(&switched()), "{out}");
    assert!(out.contains("\nrestart: "), "{out}");
}

#[test]
fn a_city_that_will_not_reload_is_said_and_the_rest_still_runs() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, json!([task("t1", "build", "x", OTHER)]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.checks_pass();
    f.seam_clear();
    let candidate = f.candidate.display().to_string();
    f.nix_env(&["--set", &candidate], 0);
    f.roots_previous();
    f.nix_env(&["--delete-generations", "+2"], 0);
    f.reloads(&alpha, 1);
    f.reloads(&beta, 0);
    f.closes(&alpha, "t1", &format!("Upgraded to {}", short(TARGET)));

    let output = f.run(&[&reference()]);

    exits(&output, 1);
    assert_eq!(stdout(&output).trim(), switched());
    assert!(
        stderr(&output).contains("not every step"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn older_generations_are_deleted_and_two_kept() {
    let mut f = Fixture::new();
    f.begins();
    f.builds(&reference());
    f.passes();

    exits(&f.run(&[&reference()]), 0);

    let argv = f.call("nix-env --delete-generations")["argv"].clone();
    assert_eq!(
        argv,
        json!(["--profile", f.profile, "--delete-generations", "+2"])
    );
}

#[test]
fn the_previous_generation_is_held_by_the_program_s_root() {
    let mut f = Fixture::new();
    f.begins();
    f.builds(&reference());
    f.passes();

    exits(&f.run(&[&reference()]), 0);

    // The installed generation's own path, not the profile that moves.
    let argv = f.call("nix-store")["argv"].clone();
    assert_eq!(
        argv,
        json!([
            "--add-root",
            f.state().join("previous"),
            "--indirect",
            "--realise",
            f.installed
        ])
    );
}

#[test]
fn a_moved_target_rewrites_the_waiting_task_and_mails_nothing() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    let mut waits = task("t1", "seam", "x", OTHER);
    waits["metadata"]["weforge.upgrade.checked"] = json!(true);
    f.flock();
    f.tasks(&alpha, json!([waits]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.checks_pass();
    f.flights(&alpha, json!([workflow("w1", json!({}))]));
    f.flights(&beta, json!([]));
    let description = seam_description(INSTALLED, TARGET, &[holder(&alpha, "w1")]);
    rewrites_to_seam(&mut f, &alpha, &description);

    let output = f.run(&[&reference()]);

    waits_for_a_seam(&output);
    assert!(!f.names().iter().any(|name| name.contains("mail")));
}

#[test]
fn a_failed_check_in_either_city_holds_the_revision_and_mails_its_mayor() {
    for (failing, check) in [("alpha", "lint"), ("beta", "doctor"), ("beta", "settings")] {
        let mut f = Fixture::new();
        let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
        f.repository(&beta);
        let city = if failing == "alpha" { &alpha } else { &beta };
        fs::create_dir_all(f.state()).unwrap();
        symlink(&f.candidate, f.state().join("candidate")).unwrap();
        f.begins();
        f.builds(&reference());
        if failing == "beta" {
            f.checks(&alpha, None);
        }
        f.checks(city, Some((check, "it does not load")));
        let description = check_failed_description(check, city, TARGET, "it does not load");
        f.creates(city, Case::CheckFailed, &reference(), &description);

        let output = f.run(&[&reference()]);

        exits(&output, 0);
        assert_eq!(
            stdout(&output).trim(),
            format!("failed: {check} in {failing} at {}", short(TARGET))
        );
        let names = f.names();
        assert_eq!(
            names[names.len() - 2..],
            [
                format!("{failing} bd create"),
                format!("{failing} mail send")
            ],
            "{names:?}"
        );
        if failing == "alpha" {
            assert!(!names.iter().any(|name| name.starts_with("candidate beta")));
        }
        assert!(!f.copy(&alpha).exists());
        assert!(!f.copy(&beta).exists());
        assert!(fs::symlink_metadata(f.state().join("candidate")).is_err());
        assert_eq!(
            fs::read_link(&f.profile).unwrap().to_str(),
            Some("weforge-factory-1-link")
        );
    }
}

#[test]
fn a_failed_check_closes_the_task_that_waited() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, json!([task("t1", "build", &reference(), TARGET)]));
    f.tasks(&beta, json!([]));
    f.builds(&reference());
    f.checks(&alpha, None);
    f.checks(&beta, Some(("lint", "no")));
    f.creates(
        &beta,
        Case::CheckFailed,
        &reference(),
        &check_failed_description("lint", &beta, TARGET, "no"),
    );
    f.closes(
        &alpha,
        "t1",
        &format!("The check failed at {}", short(TARGET)),
    );

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(f.names().last().unwrap(), "alpha bd close");
}

#[test]
fn a_held_target_is_not_tried_again_while_its_task_is_open() {
    for case in ["check-failed", "rolled-back"] {
        // Held by its revision, however the reference names it, or by the
        // reference itself.
        for (recorded, revision) in [
            (format!("github:owner/factory/{TARGET}"), TARGET),
            (reference(), OTHER),
        ] {
            let mut f = Fixture::new();
            let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
            f.flock();
            f.tasks(&alpha, json!([]));
            f.tasks(&beta, json!([task("t1", case, &recorded, revision)]));

            let output = f.run(&[&reference()]);

            exits(&output, 0);
            assert_eq!(
                stdout(&output).trim(),
                format!("held: {case} at {}", short(TARGET))
            );
            assert_eq!(f.names(), ["flock", "alpha bd list", "beta bd list"]);
        }
    }
}

#[test]
fn with_no_city_of_the_factory_s_a_failed_build_has_nowhere_to_wait() {
    let mut f = Fixture::new();
    f.register(&f.root.join("gc-home"), &[&f.gamma]);
    f.flock();
    f.nix_build(&reference(), "broken", 1);

    let output = f.run(&[&reference()]);

    exits(&output, 1);
    assert!(stderr(&output).contains("broken"), "{}", stderr(&output));
}

#[test]
fn the_lock_is_the_account_s() {
    // Another holds the lock: nothing is read or written.
    let mut f = Fixture::new();
    fs::create_dir_all(f.state()).unwrap();
    let held = File::create(f.state().join("lock")).unwrap();
    held.try_lock().unwrap();
    f.flock();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert!(stdout(&output).starts_with("busy:"), "{}", stdout(&output));
    assert_eq!(f.names(), ["flock"]);
    drop(held);

    // The run holds it to its end, and no program it starts keeps it: the
    // stand-in's `sleep` outlives the run.
    f.forget_calls();
    f.begins();
    let pid = f.root.join("sleeping");
    support::stand_in(
        &f.installed.join("bin/nix"),
        &format!(
            "sleep 30 > /dev/null 2>&1 &\necho $! > '{}'\nsleep 2\nexec '{}' \"$@\"\n",
            pid.display(),
            f.doubles.join("nix").display()
        ),
    );
    f.builds(&reference());
    f.passes();

    let mut running = f
        .command(&[&reference()])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let started = Instant::now() + Duration::from_secs(20);
    while !pid.exists() {
        assert!(Instant::now() < started, "the build did not start");
        std::thread::sleep(Duration::from_millis(10));
    }
    let lock = File::open(f.state().join("lock")).unwrap();
    assert!(lock.try_lock().is_err(), "the run does not hold the lock");
    let status = running.wait().unwrap();
    let free = lock.try_lock();
    let sleeping = fs::read_to_string(&pid).unwrap();
    let _ = Command::new("kill").arg(sleeping.trim()).status();
    assert!(status.success(), "{status:?}");
    assert!(free.is_ok(), "a program the run started keeps the lock");
}

#[test]
fn the_state_and_the_registry_are_the_home_s_without_the_variables() {
    let mut f = Fixture::new();
    f.changed.insert("XDG_STATE_HOME", None);
    f.changed.insert("GC_HOME", None);
    f.register(&f.root.join("home/.gc"), &[&f.alpha]);
    f.flock();
    let alpha = f.alpha.clone();
    f.tasks(&alpha, json!([]));

    let output = f.run(&[&format!("github:owner/factory/{INSTALLED}")]);

    exits(&output, 0);
    assert!(
        f.root
            .join("home/.local/state/weforge-method/.upgrade/lock")
            .exists()
    );
    assert_eq!(f.names(), ["flock", "alpha bd list"]);
}

#[test]
fn the_waiting_task_holds_the_whole_reference() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    let whole = format!("git+file:///srv/a%20factory.git?ref=main&rev={TARGET}&shallow=1");
    f.begins();
    f.nix_build(&whole, "broken", 1);
    let description = build_failed_description(INSTALLED, TARGET, "broken");
    f.creates(&alpha, Case::Build, &whole, &description);

    let output = f.run(&[&whole]);

    exits(&output, 0);
    let created = f.call("alpha bd create");
    let argv = created["argv"].as_array().unwrap();
    let at = argv.iter().position(|arg| arg == "--metadata").unwrap();
    let metadata: Value = serde_json::from_str(argv[at + 1].as_str().unwrap()).unwrap();
    assert_eq!(metadata["weforge.upgrade.target"], json!(whole));
}

#[test]
fn children_run_with_the_profile_s_bin_first() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    f.repository(&alpha);
    // Ahead of the profile on the inherited `PATH`, and never to be run.
    for name in ["flock", "gc", "git", "nix", "nix-store", "nix-env"] {
        support::stand_in(&f.h.bin.join(name), "echo decoy >&2\nexit 99\n");
    }
    f.begins();
    f.builds(&reference());
    f.passes();

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    let paths = fs::read_to_string(f.root.join("paths")).unwrap();
    let profile = f.profile.join("bin").display().to_string();
    let candidate = f.candidate.join("bin").display().to_string();
    for tool in [
        "flock",
        "gc",
        "git",
        "nix",
        "nix-env",
        "candidate-gc",
        "candidate-settings",
    ] {
        // A check in the copy finds the target's own programs first.
        let first = if tool.starts_with("candidate-") {
            format!("{tool} {candidate}:{profile}:")
        } else {
            format!("{tool} {profile}:")
        };
        let lines: Vec<&str> = paths
            .lines()
            .filter(|line| line.split(' ').next() == Some(tool))
            .collect();
        assert!(!lines.is_empty(), "{tool} was not run: {paths}");
        for line in lines {
            assert!(line.starts_with(&first), "{line}");
        }
    }
}

/// The rollback's own words.
fn rolled_back() -> String {
    format!("rolled-back: {}..{}", short(INSTALLED), short(OTHER))
}

#[test]
fn rollback_waits_for_the_seam_then_rolls_back_and_reloads() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    let previous = f.previous(true);
    f.begins();
    f.reads_settings();
    f.flights(&alpha, json!([workflow("w1", json!({}))]));
    f.flights(&beta, json!([]));
    let description = seam_description(INSTALLED, OTHER, &[holder(&alpha, "w1")]);
    f.creates_for(&alpha, Case::Seam, "--rollback", OTHER, &description);

    let output = f.run(&["--rollback"]);

    exits(&output, 0);
    assert_eq!(
        stdout(&output).trim(),
        format!("waiting: a seam for {}", short(OTHER))
    );
    assert!(!f.names().iter().any(|name| name.starts_with("nix-env")));

    f.forget_calls();
    f.flock();
    f.tasks(&alpha, json!([task("t1", "seam", "--rollback", OTHER)]));
    f.tasks(&beta, json!([]));
    f.reads_settings();
    f.seam_clear();
    f.switches_back(&previous);
    f.closes(&alpha, "t1", &format!("Rolled back to {}", short(OTHER)));
    let description = rolled_back_description(INSTALLED, OTHER);
    f.creates_for(
        &alpha,
        Case::RolledBack,
        "--rollback",
        INSTALLED,
        &description,
    );

    let output = f.run(&["--rollback"]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), rolled_back());
    let names = f.names();
    assert_eq!(
        names[names.len() - 8..],
        [
            "nix-env --set",
            "alpha bd create",
            "alpha mail send",
            "nix-store",
            "nix-env --delete-generations",
            "alpha reload",
            "beta reload",
            "alpha bd close",
        ],
        "{names:?}"
    );
}

#[test]
fn rollback_uses_the_program_s_root_when_the_profile_lost_the_generation() {
    let mut f = Fixture::new();
    let alpha = f.alpha.clone();
    let previous = f.previous(false);
    f.begins();
    f.reads_settings();
    f.seam_clear();
    f.switches_back(&previous);
    let description = rolled_back_description(INSTALLED, OTHER);
    f.creates_for(
        &alpha,
        Case::RolledBack,
        "--rollback",
        INSTALLED,
        &description,
    );

    let output = f.run(&["--rollback"]);

    exits(&output, 0);
    assert_eq!(stdout(&output).trim(), rolled_back());
    assert_eq!(
        f.call("nix-env --set")["argv"].as_array().unwrap().last(),
        Some(&json!(previous))
    );

    // With neither, there is nothing to go back to.
    let mut f = Fixture::new();
    f.begins();
    let output = f.run(&["--rollback"]);
    exits(&output, 2);
    assert!(
        stderr(&output).contains("no previous generation"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_previous_factory_that_cannot_read_a_city_s_settings_is_not_rolled_back_to() {
    let mut f = Fixture::new();
    f.previous(true);
    f.begins();
    let copy = f
        .alpha
        .join(format!(".gc/worktrees/weforge-upgrade.{}", short(OTHER)))
        .display()
        .to_string();
    f.expect(
        "candidate-settings",
        &["check", "--city", &copy],
        "a key it does not know",
        1,
    );

    let output = f.run(&["--rollback"]);

    exits(&output, 2);
    assert!(
        stderr(&output).contains("a key it does not know"),
        "{}",
        stderr(&output)
    );
    assert!(!f.names().iter().any(|name| name.starts_with("nix-env")));
}

#[test]
fn a_rolled_back_revision_is_not_switched_to_again() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(
        &alpha,
        json!([task("t1", "rolled-back", "--rollback", TARGET)]),
    );
    f.tasks(&beta, json!([]));

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(
        stdout(&output).trim(),
        format!("held: rolled-back at {}", short(TARGET))
    );
    assert_eq!(f.names(), ["flock", "alpha bd list", "beta bd list"]);
}

/// A file of the installed factory and the candidate's, as each holds it.
fn generations(f: &Fixture, path: &str, installed: &str, candidate: &str) {
    write(&f.installed.join(path), installed);
    write(&f.candidate.join(path), candidate);
}

/// A run that switches, with an audit of `changed` in each city where any.
fn switches_with_audit(mut f: Fixture, changed: &[&str]) -> Fixture {
    f.begins();
    f.builds(&reference());
    f.passes();
    if !changed.is_empty() {
        let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
        f.audits(&alpha, changed);
        f.audits(&beta, changed);
    }
    let output = f.run(&[&reference()]);
    exits(&output, 0);
    assert!(
        stdout(&output).trim().ends_with(&switched()),
        "{}",
        stdout(&output)
    );
    f
}

#[test]
fn a_change_to_the_defaults_is_a_route_change() {
    let f = Fixture::new();
    generations(&f, "defaults/routes.toml", "a", "b");
    generations(&f, "packs/gascity/formulas/same.toml", "a", "a");
    write(
        &f.candidate
            .join("packs/weforge-method/agents/new/agent.toml"),
        "b",
    );
    write(
        &f.installed
            .join("packs/weforge-superpowers/template-fragments/gone.md"),
        "a",
    );

    let f = switches_with_audit(
        f,
        &[
            "defaults/routes.toml",
            "packs/weforge-method/agents/new/agent.toml",
            "packs/weforge-superpowers/template-fragments/gone.md",
        ],
    );

    // Each city's audit is open before the seam is looked for.
    let names = f.names();
    let at = |name: &str| names.iter().position(|found| found == name).unwrap();
    assert!(at("beta mail send") < at("alpha rig list"), "{names:?}");
}

#[test]
fn a_documents_only_change_opens_none() {
    let f = Fixture::new();
    generations(&f, "packs/gascity/README.md", "a", "b");
    generations(&f, "packs/gascity/template-fragments/x.md", "a", "b");
    generations(&f, "share/doc/x.md", "a", "b");

    let f = switches_with_audit(f, &[]);

    assert!(!f.names().iter().any(|name| name.contains("create")));
}

#[test]
fn a_moved_gascity_packs_or_gas_city_is_a_route_change() {
    for pin in ["gascity", "gascity_packs"] {
        let f = Fixture::new();
        differs(&f, pin);
        switches_with_audit(f, &[&format!("release.toml: {pin}")]);
    }
}

#[test]
fn a_waiting_run_does_not_open_the_audit_again() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    generations(&f, "defaults/routes.toml", "a", "b");
    let audit = |id: &str| task(id, "route-audit", &reference(), TARGET);
    f.flock();
    f.tasks(&alpha, json!([audit("a1")]));
    f.tasks(&beta, json!([audit("a2")]));
    f.builds(&reference());
    f.checks_pass();
    f.flights(&alpha, json!([workflow("w1", json!({}))]));
    f.flights(&beta, json!([]));
    let description = seam_description(INSTALLED, TARGET, &[holder(&alpha, "w1")]);
    f.creates(&alpha, Case::Seam, &reference(), &description);

    waits_for_a_seam(&f.run(&[&reference()]));
}

#[test]
fn the_audit_says_what_a_resumed_build_reads() {
    let text = audit_description(INSTALLED, TARGET, &["defaults/routes.toml".into()]);
    for said in [
        short(INSTALLED),
        short(TARGET),
        "defaults/routes.toml",
        "read from a file, and its check",
        "keeps a prompt that was inlined at its sling",
    ] {
        assert!(text.contains(said), "{said}: {text}");
    }
}

#[test]
fn check_names_each_waiting_task_and_changes_nothing() {
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.tasks(&alpha, json!([task("t1", "seam", &reference(), TARGET)]));
    f.tasks(
        &beta,
        json!([task("a1", "route-audit", &reference(), TARGET)]),
    );

    let output = f.run(&["--check"]);

    exits(&output, 1);
    assert_eq!(
        stdout(&output).trim(),
        format!(
            "waiting: seam at {} since 2026-11-30T00:00:00Z: {}",
            short(TARGET),
            reference()
        )
    );
    assert_eq!(f.names(), ["alpha bd list", "beta bd list"]);

    f.forget_calls();
    f.no_tasks();
    exits(&f.run(&["--check"]), 0);

    // What it cannot read it cannot answer.
    f.forget_calls();
    f.gc(
        &alpha,
        &[
            "bd",
            "list",
            "--label",
            "weforge-upgrade",
            "--status",
            "open",
            "--json",
        ],
        "",
        1,
    );
    exits(&f.run(&["--check"]), 2);
}

#[test]
fn a_rollback_that_waits_is_not_closed_by_an_upgrade_that_moves_nothing() {
    let asked = || json!([task("t1", "seam", "--rollback", OTHER)]);

    // Level: the owner's timer still names the installed revision.
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, asked());
    f.tasks(&beta, json!([]));

    let output = f.run(&[&format!("github:owner/factory/{INSTALLED}")]);

    exits(&output, 0);
    assert_eq!(f.names(), ["flock", "alpha bd list", "beta bd list"]);

    // A failed build is recorded beside it, not over it.
    let mut f = Fixture::new();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.flock();
    f.tasks(&alpha, asked());
    f.tasks(&beta, json!([]));
    f.nix_build(&reference(), "it broke", 1);
    let description = build_failed_description(INSTALLED, TARGET, "it broke");
    f.creates(&alpha, Case::Build, &reference(), &description);

    exits(&f.run(&[&reference()]), 0);

    assert_eq!(
        f.names(),
        [
            "flock",
            "alpha bd list",
            "beta bd list",
            "nix build",
            "alpha bd create",
            "alpha mail send",
        ]
    );
}

#[test]
fn a_restart_that_failed_is_tried_again_by_the_next_run() {
    let mut f = Fixture::new();
    differs(&f, "gc");
    f.begins();
    f.builds(&reference());
    f.passes();
    f.expect("systemctl", &["--user", "daemon-reload"], "", 0);
    f.expect(
        "systemctl",
        &["--user", "restart", "weforge-factory.service"],
        "",
        1,
    );
    exits(&f.run(&[&reference()]), 1);

    // The profile has moved, as the double does not move it.
    write(
        &f.installed.join("share/weforge-factory/release.toml"),
        &format!("revision = \"{TARGET}\"\ngc = \"b\"\n"),
    );
    f.forget_calls();
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.begins();
    f.reloads(&alpha, 0);
    f.reloads(&beta, 0);
    f.expect("systemctl", &["--user", "daemon-reload"], "", 0);
    f.expect(
        "systemctl",
        &["--user", "restart", "weforge-factory.service"],
        "",
        0,
    );
    f.expect("gc", &["supervisor", "status"], "", 0);

    let output = f.run(&[&reference()]);

    exits(&output, 0);
    assert_eq!(
        stdout(&output),
        format!(
            "level: {}\nrestarted: weforge-factory.service\n",
            short(TARGET)
        )
    );

    // Finished: the run after says level and does no more.
    f.forget_calls();
    f.begins();
    let output = f.run(&[&reference()]);
    exits(&output, 0);
    assert_eq!(
        f.names(),
        ["flock", "alpha bd list", "beta bd list"],
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_copy_a_killed_run_left_is_removed_before_the_next_check() {
    let mut f = Fixture::new();
    let left = f.alpha.join(".gc/worktrees/weforge-upgrade.deadbeef0000");
    write(&left.join("city.toml"), "");
    f.begins();
    f.builds(&reference());
    f.passes();

    exits(&f.run(&[&reference()]), 0);

    assert!(!left.exists());
}

#[test]
fn a_generation_built_from_no_commit_can_be_rolled_back_to() {
    let mut f = Fixture::new();
    let previous = f.previous(true);
    write(
        &previous.join("share/weforge-factory/release.toml"),
        "revision = \"unknown\"\n",
    );
    let (alpha, beta) = (f.alpha.clone(), f.beta.clone());
    f.begins();
    for city in [&alpha, &beta] {
        let copy = city
            .join(".gc/worktrees/weforge-upgrade.unknown")
            .display()
            .to_string();
        f.expect("candidate-settings", &["check", "--city", &copy], "", 0);
    }
    f.seam_clear();
    f.switches_back(&previous);
    f.creates_for(
        &alpha,
        Case::RolledBack,
        "--rollback",
        INSTALLED,
        &rolled_back_description(INSTALLED, "unknown"),
    );

    let output = f.run(&["--rollback"]);

    exits(&output, 0);
    assert_eq!(
        stdout(&output).trim(),
        format!("rolled-back: {}..unknown", short(INSTALLED))
    );
}
