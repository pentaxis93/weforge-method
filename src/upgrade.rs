//! Upgrade the account's installed factory to the revision its owner gives.
//!
//! The factory is a Nix profile of the account, and every city whose `factory`
//! link names that profile runs it, so an upgrade is the account's and takes no
//! city. Nothing runs it but its owner, and no file names a target.
//!
//! A run takes the account's lock, finds the factory's cities in Gas City's
//! registry, and compares the installed revision with the target's. A new
//! target is built, unless it is a built factory already, and checked in a
//! scratch copy of each city with the target's own programs. A build or a
//! check that fails is recorded in a task, with one mail to a Mayor, and
//! nothing is switched.
//!
//! Its lines, one each on standard output: `busy:`, `held:`, `level:`,
//! `waiting:`, `failed:` and `checked:`.
//!
//! Exit 0 done, level, busy or waiting recorded; 1 a command failed; 2
//! refused.

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::close::{Gc, argv, call, git, meta, say, short, text};
use crate::hand::Stop;
use crate::scratch_city::{
    add_worktree, copy_env, read_toml, remove_worktree, stop_processes, write_site,
};
use crate::{ORDER_MAIL_SENDER, clock, process, version};

pub type Env = crate::scratch_city::Env;

/// The label of every task the upgrade writes.
const LABEL: &str = "weforge-upgrade";

/// The account's profile, under its home.
const PROFILE: &str = ".local/state/nix/profiles/weforge-factory";

/// What a built factory says of itself, under its root.
const RELEASE: &str = "share/weforge-factory/release.toml";

/// The process table a run reads, `/proc` unless this variable names another
/// directory laid out the same way (the tests fill it).
const PROC_VAR: &str = "WEFORGE_UPGRADE_PROC";

/// Where a copy's rigs are bound, under its `.gc/`.
const RIGS: &str = "weforge-upgrade-rigs";

/// The exit status `flock` is told to give for a lock another holds.
const HELD_ELSEWHERE: i32 = 75;

/// The directories of a city that hold what runs made of it, not what it is:
/// a copy made from its files leaves them out, wherever they lie, and the
/// `factory` link at its root.
const NOT_COPIED: [&str; 4] = [".gc", ".beads", ".dolt", ".git"];

/// What the command was asked for.
pub enum Request {
    /// Move to this revision: a flake reference that names it, or the store
    /// path of a built factory.
    To(String),
    Rollback,
    Check,
}

pub struct Args {
    pub request: Request,
}

/// Run the command; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    let outcome = match args.request {
        Request::To(reference) => upgrade(&reference, env),
        Request::Rollback => Err(Stop::Refused("--rollback is not written yet".into())),
        Request::Check => Err(Stop::Refused("--check is not written yet".into())),
    };
    match outcome {
        Ok(status) => status,
        Err(Stop::Refused(message)) => {
            eprintln!("upgrade: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("upgrade: {message}");
            1
        }
    }
}

/// The account whose factory is upgraded.
struct Account {
    /// The environment of every child: the profile's `bin` ahead of `PATH`, so
    /// that a run is the same from a timer's bare environment as from a
    /// session.
    env: Env,
    profile: PathBuf,
    /// `<state>/weforge-method/.upgrade`: the lock and the candidate's link.
    state: PathBuf,
    /// Gas City's home, which holds the registry of the account's cities.
    gc_home: PathBuf,
}

/// A city of the factory's.
struct City {
    name: String,
    path: PathBuf,
}

/// Where a run is to move the factory.
struct Target {
    /// The whole reference the run was given.
    reference: String,
    revision: String,
    /// The built factory, where the reference is one and needs no build.
    built: Option<PathBuf>,
}

/// What an upgrade's task records.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Case {
    /// The target will not build.
    Build,
    /// The target passed every check and has not been switched to.
    Seam,
    /// The target failed a city's check, and is held.
    CheckFailed,
    /// The revision was rolled back from, and is held.
    RolledBack,
}

impl Case {
    const ALL: [Case; 4] = [Case::Build, Case::Seam, Case::CheckFailed, Case::RolledBack];

    fn name(self) -> &'static str {
        match self {
            Case::Build => "build",
            Case::Seam => "seam",
            Case::CheckFailed => "check-failed",
            Case::RolledBack => "rolled-back",
        }
    }

    /// What an upgrade in this case waits for, as its title says it.
    fn waits_for(self) -> &'static str {
        match self {
            Case::Build => "a build that works",
            Case::Seam => "a seam",
            Case::CheckFailed => "a check that passes",
            Case::RolledBack => "the rollback's cause",
        }
    }

    /// Whether the task keeps its revision from being tried.
    fn holds(self) -> bool {
        matches!(self, Case::CheckFailed | Case::RolledBack)
    }
}

/// An open task of the upgrade, in the scope of one city.
struct Task {
    /// The city's place among the factory's.
    city: usize,
    id: String,
    case: Case,
    target: String,
    revision: String,
    /// Whether every city's check passed for the target.
    checked: bool,
}

/// The one task that waits, rewritten as the target moves. A task that holds a
/// revision is not it.
fn waiting(tasks: &[Task]) -> Option<&Task> {
    tasks.iter().find(|task| !task.case.holds())
}

/// The title of a task for the factory at `revision`.
pub fn title(case: Case, revision: &str) -> String {
    format!(
        "weforge: an upgrade of the factory to {} waits for {}",
        short(revision),
        case.waits_for()
    )
}

/// The two lines of a Mayor's mail: the case, and where to read.
pub fn mail_body(city: &Path, case: Case) -> String {
    format!(
        "{}\nRead gc --city {} bd list --label {LABEL}",
        case.name(),
        city.display()
    )
}

fn tail(output: &str) -> String {
    let lines: Vec<&str> = output.lines().collect();
    lines[lines.len().saturating_sub(40)..].join("\n")
}

/// What the task of a failed build says.
pub fn build_failed_description(installed: &str, revision: &str, output: &str) -> String {
    format!(
        "The build of the factory at {} failed. The installed factory stays at {}. Running \
         `gc weforge-method upgrade` with this task's weforge.upgrade.target tries again. The \
         build's last lines:\n\n{}",
        short(revision),
        short(installed),
        tail(output)
    )
}

/// What the task of a failed check says.
pub fn check_failed_description(check: &str, city: &Path, revision: &str, output: &str) -> String {
    format!(
        "The check `{check}` failed for the factory at {} in a scratch copy of the city {}. \
         Nothing was switched, and this revision is not tried again while this task is open. \
         The check's last lines:\n\n{}",
        short(revision),
        city.display(),
        tail(output)
    )
}

/// What the waiting task says of a target that passed every check.
pub fn checked_description(installed: &str, revision: &str) -> String {
    format!(
        "The factory at {} is built and passed every city's check. It has not been switched to: \
         the installed factory stays at {}.",
        short(revision),
        short(installed)
    )
}

fn is_revision(word: &str) -> bool {
    version::commit_from(Some(word)) == word && word != "unknown"
}

/// The revision a built factory at `path` says it was made from.
fn built_revision(path: &Path) -> Option<String> {
    let release = read_toml(&path.join(RELEASE)).ok()?;
    let revision = release.get("revision")?.as_str()?;
    is_revision(revision).then(|| revision.to_string())
}

/// The target `reference` names. One that names no revision is refused, since
/// the command is given the revision to move to and looks for none.
fn read_target(reference: &str) -> Result<Target, Stop> {
    let target = |revision: String, built| Target {
        reference: reference.to_string(),
        revision,
        built,
    };
    // The build adds its own `#factory`.
    if !reference.contains('#') && !reference.contains(char::is_whitespace) {
        let (path, query) = reference.split_once('?').unwrap_or((reference, ""));
        let rev = query
            .split('&')
            .filter_map(|pair| pair.strip_prefix("rev="))
            .find(|rev| is_revision(rev));
        if let Some(rev) = rev {
            return Ok(target(rev.to_string(), None));
        }
        if path.starts_with('/') {
            // A link to it, such as a build's `result`, is followed.
            if let Ok(built) = fs::canonicalize(path)
                && let Some(revision) = built_revision(&built)
            {
                return Ok(target(revision, Some(built)));
            }
        } else if let Some((scheme, last)) = path.rsplit_once('/')
            && scheme.contains(':')
            && is_revision(last)
        {
            return Ok(target(last.to_string(), None));
        }
    }
    Err(Stop::Refused(format!(
        "{reference} names no revision: give a flake reference with rev= or a full commit, or \
         the store path of a built factory"
    )))
}

fn variable<'a>(env: &'a Env, name: &str) -> Option<&'a OsString> {
    env.get(OsStr::new(name)).filter(|value| !value.is_empty())
}

/// `env` with `dir` ahead of its `PATH`.
fn ahead(env: &Env, dir: &Path) -> Env {
    let mut path = dir.as_os_str().to_os_string();
    if let Some(rest) = variable(env, "PATH") {
        path.push(":");
        path.push(rest);
    }
    let mut env = env.clone();
    env.insert("PATH".into(), path);
    env
}

impl Account {
    fn new(env: &Env) -> Result<Account, Stop> {
        let home = variable(env, "HOME")
            .map(PathBuf::from)
            .ok_or_else(|| Stop::Refused("HOME is not set".into()))?;
        let profile = home.join(PROFILE);
        let state = variable(env, "XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/state"))
            .join("weforge-method/.upgrade");
        let gc_home = variable(env, "GC_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".gc"));
        Ok(Account {
            env: ahead(env, &profile.join("bin")),
            profile,
            state,
            gc_home,
        })
    }

    /// The account's one lock, held while the file is open; `None` when another
    /// run holds it. `flock` takes it on the open file it is handed, which it
    /// is handed alone: a program started later does not keep the lock.
    fn lock(&self) -> Result<Option<File>, Stop> {
        let path = self.state.join("lock");
        let failed = |error: io::Error| Stop::Failed(format!("{}: {error}", path.display()));
        fs::create_dir_all(&self.state).map_err(failed)?;
        let file = File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(&path)
            .map_err(failed)?;
        inherited(&file, true).map_err(failed)?;
        let args = argv![
            "--nonblock",
            "--conflict-exit-code",
            HELD_ELSEWHERE.to_string(),
            file.as_raw_fd().to_string()
        ];
        let taken = call(&self.env, &self.state, "flock", &args, &[HELD_ELSEWHERE]);
        inherited(&file, false).map_err(failed)?;
        Ok((taken?.status != HELD_ELSEWHERE).then_some(file))
    }

    /// Whether the city's `factory` link names the account's profile.
    fn names_profile(&self, city: &Path) -> bool {
        let place = |path: &Path| {
            let parent = fs::canonicalize(path.parent()?).ok()?;
            Some(parent.join(path.file_name()?))
        };
        let profile = place(&self.profile);
        let mut at = city.join("factory");
        // Link by link, and no further than the profile: what the profile
        // names changes with every upgrade.
        for _ in 0..16 {
            let Ok(to) = fs::read_link(&at) else {
                return false;
            };
            at = at.parent().unwrap_or(Path::new("/")).join(to);
            if place(&at).is_some() && place(&at) == profile {
                return true;
            }
        }
        false
    }

    /// The factory's cities, in the registry's order.
    fn cities(&self) -> Result<Vec<City>, Stop> {
        let file = self.gc_home.join("cities.toml");
        if let Err(error) = fs::metadata(&file)
            && error.kind() == io::ErrorKind::NotFound
        {
            return Ok(Vec::new());
        }
        let registry = read_toml(&file)?;
        Ok(registry
            .get("cities")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let path = PathBuf::from(entry.get("path")?.as_str()?);
                let name = entry
                    .get("name")
                    .and_then(toml::Value::as_str)
                    .map(str::to_string)
                    .or_else(|| Some(path.file_name()?.to_string_lossy().into_owned()))?;
                Some(City { name, path })
            })
            .filter(|city| self.names_profile(&city.path))
            .collect())
    }

    /// The revision of the installed factory.
    fn installed(&self) -> Result<String, Stop> {
        let file = self.profile.join(RELEASE);
        read_toml(&file)?
            .get("revision")
            .and_then(toml::Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| Stop::Refused(format!("{}: no revision", file.display())))
    }

    /// `gc --city <city> ...`, naming no other city or store.
    fn gc(&self, env: &Env, city: &City, rest: &[&str]) -> Result<process::Output, Stop> {
        Gc {
            env,
            city: &city.path,
            here: &city.path,
            rig: None,
        }
        .call(rest)
    }

    /// The open tasks of the upgrade in every city's scope.
    fn tasks(&self, cities: &[City]) -> Result<Vec<Task>, Stop> {
        let env = copy_env(&self.env);
        let mut tasks = Vec::new();
        for (at, city) in cities.iter().enumerate() {
            let listing = self.gc(
                &env,
                city,
                &["bd", "list", "--label", LABEL, "--status", "open", "--json"],
            )?;
            let listing: Value = serde_json::from_str(&listing.stdout)
                .map_err(|error| Stop::Failed(format!("gc bd list in {}: {error}", city.name)))?;
            for bead in listing.as_array().into_iter().flatten() {
                let field = |name: &str| meta(bead, name).unwrap_or_default().to_string();
                let case = Case::ALL
                    .into_iter()
                    .find(|case| meta(bead, "weforge.upgrade.case") == Some(case.name()));
                let (Some(case), Some(id)) = (case, text(bead, "id")) else {
                    continue;
                };
                tasks.push(Task {
                    city: at,
                    id: id.to_string(),
                    case,
                    target: field("weforge.upgrade.target"),
                    revision: field("weforge.upgrade.revision"),
                    // bd reads `checked=true` back as a boolean.
                    checked: matches!(
                        &bead["metadata"]["weforge.upgrade.checked"],
                        Value::Bool(true)
                    ) || meta(bead, "weforge.upgrade.checked") == Some("true"),
                });
            }
        }
        Ok(tasks)
    }

    /// Create a task in the city's scope and mail its Mayor, once.
    fn create(
        &self,
        city: &City,
        case: Case,
        target: &Target,
        description: &str,
    ) -> Result<(), Stop> {
        let env = copy_env(&self.env);
        let title = title(case, &target.revision);
        let since = clock::now(&self.env).map_err(|error| Stop::Failed(error.to_string()))?;
        let metadata = json!({
            "weforge.upgrade.case": case.name(),
            "weforge.upgrade.target": target.reference,
            "weforge.upgrade.revision": target.revision,
            "weforge.upgrade.since": since.to_string(),
        });
        self.gc(
            &env,
            city,
            &[
                "bd",
                "create",
                "--title",
                &title,
                "--labels",
                LABEL,
                "--description",
                description,
                "--metadata",
                &metadata.to_string(),
                "--json",
            ],
        )?;
        let body = mail_body(&city.path, case);
        let key = format!(
            "weforge.upgrade.{}.{}",
            case.name(),
            short(&target.revision)
        );
        self.gc(
            &env,
            city,
            &[
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                ORDER_MAIL_SENDER,
                "--dedup",
                &key,
                "-s",
                &title,
                "-m",
                &body,
            ],
        )?;
        Ok(())
    }

    /// Say in the waiting task what the upgrade now waits for. It is not
    /// mailed again, and a task that already says it is left as it is.
    fn rewrite(
        &self,
        cities: &[City],
        task: &Task,
        case: Case,
        target: &Target,
        description: &str,
    ) -> Result<(), Stop> {
        let checked = case == Case::Seam;
        if task.case == case && task.target == target.reference && task.checked == checked {
            return Ok(());
        }
        let title = title(case, &target.revision);
        let case = format!("weforge.upgrade.case={}", case.name());
        let reference = format!("weforge.upgrade.target={}", target.reference);
        let revision = format!("weforge.upgrade.revision={}", target.revision);
        let mark = if checked {
            ["--set-metadata", "weforge.upgrade.checked=true"]
        } else {
            ["--unset-metadata", "weforge.upgrade.checked"]
        };
        let mut args = vec![
            "bd",
            "update",
            &task.id,
            "--title",
            &title,
            "--description",
            description,
            "--set-metadata",
            &case,
            "--set-metadata",
            &reference,
            "--set-metadata",
            &revision,
        ];
        args.extend(mark);
        self.gc(&copy_env(&self.env), &cities[task.city], &args)?;
        Ok(())
    }

    /// Close every task that waits: its wait is over.
    fn close_waiting(&self, cities: &[City], tasks: &[Task], reason: &str) -> Result<(), Stop> {
        let env = copy_env(&self.env);
        for task in tasks.iter().filter(|task| !task.case.holds()) {
            self.gc(
                &env,
                &cities[task.city],
                &["bd", "close", &task.id, "--reason", reason],
            )?;
        }
        Ok(())
    }

    fn candidate_link(&self) -> PathBuf {
        self.state.join("candidate")
    }

    /// The target's built factory, rooted by the candidate's link so that no
    /// collection of the store takes it while it is checked. `Err` holds what
    /// a failed build said.
    fn candidate(&self, target: &Target) -> Result<Result<PathBuf, String>, Stop> {
        let link = self.candidate_link();
        if let Some(path) = &target.built {
            let args = argv!["--add-root", &link, "--indirect", "--realise", path];
            call(&self.env, &self.state, "nix-store", &args, &[])?;
            return Ok(Ok(path.clone()));
        }
        // A machine need not have turned flakes on for the program to build one.
        let args = argv![
            "build",
            "--extra-experimental-features",
            "nix-command flakes",
            "--out-link",
            &link,
            "--print-out-paths",
            format!("{}#factory", target.reference)
        ];
        // A reference the run was given may be relative to where it was run.
        let here = std::env::current_dir().unwrap_or_else(|_| self.state.clone());
        let output = match process::run(OsStr::new("nix"), &args, &here, &self.env, &[]) {
            Ok(output) => output,
            Err(error) => return Ok(Err(error.output)),
        };
        output
            .stdout
            .lines()
            .rev()
            .find(|line| !line.trim().is_empty())
            .map(|path| Ok(PathBuf::from(path.trim())))
            .ok_or_else(|| Stop::Failed("nix build printed no path".into()))
    }

    /// Check the candidate in a scratch copy of the city. `Some` is the check
    /// that failed and what it said. The copy and its processes are gone when
    /// this returns.
    fn check(
        &self,
        city: &City,
        candidate: &Path,
        revision: &str,
    ) -> Result<Option<(&'static str, String)>, Stop> {
        let copy = city
            .path
            .join(format!(".gc/worktrees/weforge-upgrade.{}", short(revision)));
        let env = copy_env(&self.env);
        remove_worktree(&env, &city.path, &copy);
        let result = make_copy(&env, &city.path, &copy, candidate)
            .map(|()| check_copy(&env, &copy, candidate));
        stop_processes(&self.env, PROC_VAR, &copy);
        remove_worktree(&env, &city.path, &copy);
        result
    }
}

/// Let a program started from here inherit `file`, or no longer.
fn inherited(file: &File, on: bool) -> io::Result<()> {
    let flags = if on { 0 } else { libc::FD_CLOEXEC };
    // SAFETY: fcntl(2) on a descriptor `file` holds open, with integers alone.
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETFD, flags) } == -1 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

/// The commit a worktree of the city would hold the whole of, when the city is
/// a git repository of its own with nothing uncommitted.
fn committed_head(env: &Env, city: &Path) -> Result<Option<String>, Stop> {
    let read = |rest: &[&str], allowed: &[i32]| {
        let rest: Vec<&OsStr> = rest.iter().map(OsStr::new).collect();
        git(env, city, &rest, allowed)
    };
    let top = read(&["rev-parse", "--show-toplevel"], &[128])?;
    let own =
        top.status == 0 && fs::canonicalize(top.stdout.trim()).ok() == fs::canonicalize(city).ok();
    if !own || !read(&["status", "--porcelain"], &[])?.stdout.is_empty() {
        return Ok(None);
    }
    let head = read(&["rev-parse", "--verify", "--quiet", "HEAD"], &[1])?;
    Ok((head.status == 0).then(|| head.stdout.trim().to_string()))
}

/// Copy the files of `from` into `to`, leaving out what [`NOT_COPIED`] names
/// and, at the root, the `factory` link. A link is copied as a link.
fn copy_files(from: &Path, to: &Path, root: bool) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if NOT_COPIED.iter().any(|left| name == *left) || (root && name == "factory") {
            continue;
        }
        let (source, target) = (entry.path(), to.join(&name));
        let kind = entry.file_type()?;
        if kind.is_symlink() {
            symlink(fs::read_link(&source)?, &target)?;
        } else if kind.is_dir() {
            copy_files(&source, &target, false)?;
        } else if kind.is_file() {
            fs::copy(&source, &target)?;
        }
    }
    Ok(())
}

/// The scratch copy of the city at `copy`: a detached worktree where that holds
/// the whole city, and a copy of its files where not; its rigs bound to empty
/// directories and its `factory` link naming the candidate.
fn make_copy(env: &Env, city: &Path, copy: &Path, candidate: &Path) -> Result<(), Stop> {
    let failed = |error: io::Error| Stop::Failed(format!("{}: {error}", copy.display()));
    match committed_head(env, city)? {
        Some(head) => {
            add_worktree(env, city, copy, &head)?;
            // The settings file is read of the city as it runs, kept by git or
            // not.
            let settings = city.join(crate::settings::FILE);
            if settings.is_file() {
                fs::copy(&settings, copy.join(crate::settings::FILE)).map_err(failed)?;
            }
        }
        None => copy_files(city, copy, true).map_err(failed)?,
    }
    write_site(city, copy, RIGS)?;
    let link = copy.join("factory");
    if fs::symlink_metadata(&link).is_ok() {
        fs::remove_file(&link).map_err(failed)?;
    }
    symlink(candidate, &link).map_err(failed)
}

/// The checks in the copy, run with the candidate's own `gc` and settings
/// program, its `bin` ahead of `PATH` so that a doctor check finds the
/// target's programs. The first that fails, and its output.
fn check_copy(env: &Env, copy: &Path, candidate: &Path) -> Option<(&'static str, String)> {
    let env = ahead(env, &candidate.join("bin"));
    let gc = candidate.join("bin/gc");
    let settings = candidate.join("bin/weforge-settings");
    let checks: [(&str, &Path, Vec<OsString>); 3] = [
        ("lint", &gc, argv!["--city", copy, "lint", copy].to_vec()),
        (
            "doctor",
            &gc,
            argv![
                "--city",
                copy,
                "doctor",
                "--check-timeout",
                "5m",
                "--check",
                "weforge-method:formulas-win",
                "--check",
                "weforge-superpowers:formulas-win"
            ]
            .to_vec(),
        ),
        (
            "settings",
            &settings,
            argv!["check", "--city", copy].to_vec(),
        ),
    ];
    checks.into_iter().find_map(|(name, program, args)| {
        process::run(program.as_os_str(), &args, copy, &env, &[])
            .err()
            .map(|error| (name, error.output))
    })
}

/// A run towards `reference`, to the end of its checks.
fn upgrade(reference: &str, env: &Env) -> Result<i32, Stop> {
    // Refused before anything changes: a reference that names no revision, and
    // an account with no factory.
    let target = read_target(reference)?;
    let account = Account::new(env)?;
    if fs::metadata(&account.profile).is_err() {
        return Err(Stop::Refused("no factory installed".into()));
    }
    let Some(_lock) = account.lock()? else {
        say("busy: another upgrade holds the lock");
        return Ok(0);
    };
    let cities = account.cities()?;
    let installed = account.installed()?;
    let tasks = account.tasks(&cities)?;
    let to = short(&target.revision);

    let held = tasks.iter().find(|task| {
        task.case.holds() && (task.revision == target.revision || task.target == target.reference)
    });
    if let Some(task) = held {
        say(&format!("held: {} at {to}", task.case.name()));
        return Ok(0);
    }
    if installed == target.revision {
        say(&format!("level: {to}"));
        account.close_waiting(&cities, &tasks, &format!("Upgraded to {to}"))?;
        return Ok(0);
    }

    let candidate = match account.candidate(&target)? {
        Ok(candidate) => candidate,
        Err(output) => {
            let description = build_failed_description(&installed, &target.revision, &output);
            if let Some(task) = waiting(&tasks) {
                account.rewrite(&cities, task, Case::Build, &target, &description)?;
            } else if let Some(city) = cities.first() {
                account.create(city, Case::Build, &target, &description)?;
            } else {
                // No city of the factory's holds a task.
                return Err(Stop::Failed(format!(
                    "the build of {to} failed:\n{}",
                    tail(&output)
                )));
            }
            say(&format!("waiting: the build of {to} failed"));
            return Ok(0);
        }
    };

    for city in &cities {
        if let Some((check, output)) = account.check(city, &candidate, &target.revision)? {
            let description =
                check_failed_description(check, &city.path, &target.revision, &output);
            account.create(city, Case::CheckFailed, &target, &description)?;
            // The task that waited for this upgrade, or for one it replaces,
            // gives way to the one that holds it.
            account.close_waiting(&cities, &tasks, &format!("The check failed at {to}"))?;
            // A target that is not to be tried needs no root.
            let _ = fs::remove_file(account.candidate_link());
            say(&format!("failed: {check} in {} at {to}", city.name));
            return Ok(0);
        }
    }

    // Every check passed, and the run ends here: it does not switch.
    if let Some(task) = waiting(&tasks) {
        let description = checked_description(&installed, &target.revision);
        account.rewrite(&cities, task, Case::Seam, &target, &description)?;
    }
    say(&format!("checked: {to}"));
    Ok(0)
}
