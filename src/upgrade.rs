//! Upgrade the account's installed factory to the revision its owner gives.
//!
//! The factory is a Nix profile of the account, and every city whose `factory`
//! link names that profile runs it, so an upgrade is the account's and takes no
//! city. Nothing runs it but its owner, and no file names a target.
//!
//! A run takes the account's lock, finds the factory's cities in Gas City's
//! registry, and compares the installed revision with the target's. A new
//! target is built, unless it is a built factory already, and checked in a
//! scratch copy of each city with the target's own programs. The profile
//! moves only at a seam, when no dispatched build is in flight in any city;
//! each city then reloads softly, and the supervisor's unit is restarted, as
//! the run's last act, where Gas City or the unit changed.
//!
//! A city of the policy's shape has the new factory's routes led in ahead of
//! the switch ([`crate::policy::lead`]) and applied after it. A build that
//! fails, a check that fails and a wait for a seam are each recorded in a
//! task, with one mail to a Mayor, and nothing is switched. A target that
//! changes a route opens a `route-audit` task in each city ahead of the
//! seam. A rollback returns to the previous generation under the same seam
//! and holds the revision it left, and `--check` says whether a task waits.
//!
//! Its lines on standard output begin `busy:`, `held:`, `level:`, `waiting:`,
//! `failed:`, `audit:`, `switched:`, `rolled-back:`, `restarted:` and
//! `restart:`.
//!
//! Exit 0 done, level, busy or waiting recorded; 1 a command failed; 2
//! refused.

use std::collections::{BTreeSet, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io;
use std::os::fd::AsRawFd;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::close::{Gc, argv, call, git, meta, say, short, text};
use crate::hand::Stop;
use crate::policy::lead;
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

/// The label of a route audit, beside the upgrade's own.
const AUDIT: &str = "route-audit";

/// What of a pack a step or a gate reads, so that a change in it is a change
/// of the route.
const ROUTE: [&str; 4] = ["formulas", "assets", "doctor", "agents"];

/// What a rollback's tasks name as their target, so that the command that
/// tries it again is the command they were given by.
const ROLLBACK: &str = "--rollback";

/// The process table a run reads, `/proc` unless this variable names another
/// directory laid out the same way (the tests fill it).
const PROC_VAR: &str = "WEFORGE_UPGRADE_PROC";

/// The unit that runs the account's supervisor.
const UNIT: &str = "weforge-factory.service";

/// What of two generations' `release.toml` the running supervisor holds: where
/// one differs, the supervisor runs the old one until the unit is restarted.
const SUPERVISED: [&str; 5] = ["gc", "unit", "starter", "python", "wrapper"];

/// How long a restarted supervisor is given to answer.
const ANSWERS_WITHIN: Duration = Duration::from_secs(120);

/// The statuses of a task that is still open: a session may have claimed it,
/// blocked it or put it off, and it holds and waits as before.
const OPEN: &str = "open,in_progress,blocked,deferred";

/// The steps of the publish helper that come before its merge.
const BEFORE_MERGE: [&str; 3] = ["preflight", "write-evidence", "push"];

/// How a scratch copy's directory begins, under the city's `.gc/worktrees/`.
const COPY: &str = "weforge-upgrade.";

/// The file, in the state directory, that says a switch has moved the profile
/// and not yet told everything that runs from it.
const UNFINISHED: &str = "unfinished";

/// Where a copy's rigs are bound, under its `.gc/`.
const RIGS: &str = "weforge-upgrade-rigs";

/// The name of the check that renders a city's new routes.
const ROUTES: &str = "routes";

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
        Request::Rollback => rollback(env),
        // What it cannot read it cannot answer, whatever stopped it.
        Request::Check => check_waits(env).map_err(|stop| match stop {
            Stop::Failed(message) | Stop::Refused(message) => Stop::Refused(message),
        }),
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
#[derive(Clone)]
struct Task {
    /// The city's place among the factory's.
    city: usize,
    id: String,
    case: Case,
    target: String,
    revision: String,
    /// Whether every city's check passed for the target.
    checked: bool,
    description: String,
    since: String,
}

/// A move of the profile.
struct Move<'a> {
    to: &'a Path,
    from: &'a str,
    revision: &'a str,
    /// The line's first word.
    line: &'static str,
    /// What a waiting task's close says before the revision.
    closes: &'static str,
    /// The task that keeps a revision from being tried.
    holds: Option<(Case, Target, String)>,
    /// The routes to lead into each city that takes some.
    routes: &'a Routes,
}

/// The new factory's routes for each city of the policy's shape, by the city's
/// directory.
type Routes = Vec<(PathBuf, String)>;

/// How a city's check of a candidate ended: the routes it will take, or the
/// check that failed and what it said.
type Checked = Result<Option<String>, (&'static str, String)>;

/// A build in flight, which holds the seam.
pub struct Holder {
    /// The city's directory.
    pub city: PathBuf,
    pub rig: String,
    /// The workflow's root bead.
    pub root: String,
}

/// What the upgrade finds open in the cities' scopes.
struct Open {
    tasks: Vec<Task>,
    /// Each open route audit: the city's place and the revision it names.
    audits: Vec<(usize, String)>,
}

/// The one task that waits, rewritten as the target moves. A task that holds a
/// revision is not it.
fn waiting(tasks: &[Task]) -> Option<&Task> {
    tasks.iter().find(|task| !task.case.holds())
}

/// The tasks an upgrade's own outcome may close or rewrite. A rollback that
/// waits for a seam was asked for by itself: only a switch, or a newer
/// revision that waits at the seam, takes its place.
fn upgrades_own(tasks: &[Task]) -> Vec<Task> {
    tasks
        .iter()
        .filter(|task| task.case.holds() || task.target != ROLLBACK)
        .cloned()
        .collect()
}

/// Whether the unclosed beads of a publish helper say it is parked at its
/// merge, with nothing before the merge taken up again: a resume for a moved
/// target reopens `push` while `open-pr` is still blocked.
fn parked_at_the_merge(beads: &[Value]) -> bool {
    // A plain step is `publish.push` and a checked one `open-pr`.
    let step = |bead| meta(bead, "gc.step_id").map(|id| id.rsplit('.').next().unwrap_or(id));
    let taken_up = |bead| {
        text(bead, "status") == Some("in_progress")
            || step(bead).is_some_and(|step| BEFORE_MERGE.contains(&step))
    };
    !beads.iter().any(taken_up)
        && beads
            .iter()
            .any(|bead| step(bead) == Some("open-pr") && text(bead, "status") == Some("blocked"))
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
pub fn mail_body(city: &Path, case: &str) -> String {
    format!(
        "{case}\nRead gc --city {} bd list --label {LABEL}",
        city.display()
    )
}

/// The title of the route audit of a move to `revision`.
pub fn audit_title(revision: &str) -> String {
    format!(
        "weforge: route audit for the factory's move to {}",
        short(revision)
    )
}

/// What the route audit says.
pub fn audit_description(installed: &str, revision: &str, changed: &[String]) -> String {
    format!(
        "The factory's move from {} to {} changes the route. A resumed build reads the new \
         text of a step's prompt that is read from a file, and its check, and keeps a prompt \
         that was inlined at its sling. This audit is information for the Mayor: it holds \
         nothing back.\n\nChanged paths:\n\n{}",
        short(installed),
        short(revision),
        changed.join("\n")
    )
}

/// The files beneath `dir`, followed through links, by their paths under `at`.
fn files(dir: &Path, at: &str, deep: usize, found: &mut BTreeSet<String>) -> io::Result<()> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };
    for entry in entries {
        let entry = entry?;
        let path = format!("{at}/{}", entry.file_name().to_string_lossy());
        if deep < 16 && fs::metadata(entry.path()).is_ok_and(|kind| kind.is_dir()) {
            files(&entry.path(), &path, deep + 1, found)?;
        } else {
            found.insert(path);
        }
    }
    Ok(())
}

/// Where two generations' routes differ: each file that is in one and not the
/// other, or holds something else, and each of Gas City's pins that moved.
fn changed_route(installed: &Path, candidate: &Path) -> Result<Vec<String>, Stop> {
    let failed = |error: io::Error| Stop::Failed(format!("the route's trees: {error}"));
    let mut paths = BTreeSet::new();
    for root in [installed, candidate] {
        let mut trees = vec!["defaults".to_string()];
        if let Ok(packs) = fs::read_dir(root.join("packs")) {
            for pack in packs {
                let name = pack.map_err(failed)?.file_name();
                let name = name.to_string_lossy();
                trees.extend(ROUTE.map(|part| format!("packs/{name}/{part}")));
                if name == "weforge-superpowers" {
                    trees.push(format!("packs/{name}/template-fragments"));
                }
            }
        }
        for tree in trees {
            files(&root.join(&tree), &tree, 0, &mut paths).map_err(failed)?;
        }
    }
    let mut changed: Vec<String> = paths
        .into_iter()
        .filter(|path| {
            let (old, new) = (
                fs::read(installed.join(path)),
                fs::read(candidate.join(path)),
            );
            !matches!((old, new), (Ok(old), Ok(new)) if old == new)
        })
        .collect();
    let (old, new) = (release(installed)?, release(candidate)?);
    for pin in ["gascity", "gascity_packs"] {
        if old.get(pin) != new.get(pin) {
            changed.push(format!("release.toml: {pin}"));
        }
    }
    Ok(changed)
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

/// What the task of a rollback says.
pub fn rolled_back_description(left: &str, revision: &str) -> String {
    format!(
        "The factory was rolled back from {} to {}. The revision it left is not switched to again \
         while this task is open: close it once the cause is mended.",
        short(left),
        short(revision)
    )
}

/// What the waiting task says of a target that passed every check and waits
/// for a seam.
pub fn seam_description(installed: &str, revision: &str, holders: &[Holder]) -> String {
    let held: Vec<String> = holders
        .iter()
        .map(|holder| {
            format!(
                "- {} in the rig {} of the city {}",
                holder.root,
                holder.rig,
                holder.city.display()
            )
        })
        .collect();
    format!(
        "The factory at {} is built and passed every city's check. The switch waits for a seam, \
         when no dispatched build is in flight in any city, and the installed factory stays at \
         {}. Running `gc weforge-method upgrade` with this task's weforge.upgrade.target tries \
         again. The builds in flight:\n\n{}",
        short(revision),
        short(installed),
        held.join("\n")
    )
}

fn is_revision(word: &str) -> bool {
    version::commit_from(Some(word)) == word && word != "unknown"
}

/// The `release.toml` of the built factory at `factory`, which may be a link
/// to it: a profile, or a city's `factory`. Every reader of an installed
/// factory's pins reads it here.
pub fn release(factory: &Path) -> Result<toml::Table, Stop> {
    read_toml(&factory.join(RELEASE))
}

/// The revision of an installed generation, which a build from no commit
/// gives as `unknown`.
fn installed_revision(factory: &Path) -> Result<String, Stop> {
    release(factory)?
        .get("revision")
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            let file = factory.join(RELEASE);
            Stop::Refused(format!("{}: no revision", file.display()))
        })
}

/// The revision a built factory at `path` says it was made from.
fn built_revision(path: &Path) -> Option<String> {
    let release = release(path).ok()?;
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
    fn tasks(&self, cities: &[City]) -> Result<Open, Stop> {
        let env = copy_env(&self.env);
        let mut tasks = Vec::new();
        let mut audits = Vec::new();
        for (at, city) in cities.iter().enumerate() {
            let listing = self.gc(
                &env,
                city,
                &[
                    "bd", "list", "--label", LABEL, "--status", OPEN, "-n", "0", "--json",
                ],
            )?;
            let listing: Value = serde_json::from_str(&listing.stdout)
                .map_err(|error| Stop::Failed(format!("gc bd list in {}: {error}", city.name)))?;
            for bead in listing.as_array().into_iter().flatten() {
                let field = |name: &str| meta(bead, name).unwrap_or_default().to_string();
                if meta(bead, "weforge.upgrade.case") == Some(AUDIT) {
                    audits.push((at, field("weforge.upgrade.revision")));
                    continue;
                }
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
                    description: text(bead, "description").unwrap_or_default().to_string(),
                    since: field("weforge.upgrade.since"),
                });
            }
        }
        Ok(Open { tasks, audits })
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
        let mut metadata = json!({
            "weforge.upgrade.case": case.name(),
            "weforge.upgrade.target": target.reference,
            "weforge.upgrade.revision": target.revision,
            "weforge.upgrade.since": since.to_string(),
        });
        if case == Case::Seam {
            metadata["weforge.upgrade.checked"] = "true".into();
        }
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
        self.mail(city, case.name(), &target.revision, &title)
    }

    /// Mail a city's Mayor of a task, once for its case and revision.
    fn mail(&self, city: &City, case: &str, revision: &str, title: &str) -> Result<(), Stop> {
        let body = mail_body(&city.path, case);
        let key = format!("weforge.upgrade.{case}.{}", short(revision));
        self.gc(
            &copy_env(&self.env),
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
                title,
                "-m",
                &body,
            ],
        )?;
        Ok(())
    }

    /// Step 6: where the candidate changes a route, one task in each city's
    /// scope, ahead of the switch, unless an open one names the revision.
    fn audit(
        &self,
        cities: &[City],
        open: &Open,
        installed: &str,
        target: &Target,
        candidate: &Path,
    ) -> Result<(), Stop> {
        let changed = changed_route(&self.profile, candidate)?;
        if changed.is_empty() {
            return Ok(());
        }
        let title = audit_title(&target.revision);
        let description = audit_description(installed, &target.revision, &changed);
        let metadata = json!({
            "weforge.upgrade.case": AUDIT,
            "weforge.upgrade.target": target.reference,
            "weforge.upgrade.revision": target.revision,
        })
        .to_string();
        for (at, city) in cities.iter().enumerate() {
            if open.audits.contains(&(at, target.revision.clone())) {
                continue;
            }
            self.gc(
                &copy_env(&self.env),
                city,
                &[
                    "bd",
                    "create",
                    "--title",
                    &title,
                    "--labels",
                    &format!("{LABEL},{AUDIT}"),
                    "--description",
                    &description,
                    "--metadata",
                    &metadata,
                    "--json",
                ],
            )?;
            self.mail(city, AUDIT, &target.revision, &title)?;
            say(&format!(
                "audit: {} at {}",
                city.name,
                short(&target.revision)
            ));
        }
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
        if task.case == case
            && task.target == target.reference
            && task.revision == target.revision
            && task.checked == checked
            && task.description == description
        {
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

    /// Check the candidate in a scratch copy of the city, by every check or by
    /// those `only` names. The copy and its processes are gone when this
    /// returns.
    fn check(
        &self,
        city: &City,
        candidate: &Path,
        revision: &str,
        only: Option<&[&str]>,
    ) -> Result<Checked, Stop> {
        // As `gc` and the store's server name it, so that the copy's
        // processes are found where the city's path runs through a link.
        let path = fs::canonicalize(&city.path).unwrap_or_else(|_| city.path.clone());
        let worktrees = path.join(".gc/worktrees");
        let copy = worktrees.join(format!("{COPY}{}", short(revision)));
        let env = copy_env(&self.env);
        // A run that was killed left its copy and the copy's processes. No
        // other run has one now: the account's lock is held.
        for left in fs::read_dir(&worktrees).into_iter().flatten().flatten() {
            if left.file_name().to_string_lossy().starts_with(COPY) {
                stop_processes(&self.env, PROC_VAR, &left.path());
                remove_worktree(&env, &city.path, &left.path());
            }
        }
        let result = make_copy(&env, &city.path, &copy, candidate).map(|()| {
            if let Some(failed) = check_copy(&env, &copy, candidate, only) {
                return Err(failed);
            }
            if only.is_some_and(|only| !only.contains(&ROUTES)) {
                return Ok(None);
            }
            // The last check: the routes `apply` would write once the city
            // runs the candidate, which the candidate's `gc` must load.
            let env = ahead(&env, &candidate.join("bin"));
            lead::ahead(&city.path, &copy, &env).map_err(|error| (ROUTES, error))
        });
        stop_processes(&self.env, PROC_VAR, &copy);
        remove_worktree(&env, &city.path, &copy);
        result
    }

    /// Every dispatched build in flight in any city: the workflow roots still
    /// open in a rig's store. A hand's session and the Mayor's are not
    /// workflows, and a build stopped at its proposal for its operator's merge
    /// has one step left, which reads the installed pack when it resumes.
    fn holders(&self, cities: &[City]) -> Result<Vec<Holder>, Stop> {
        let env = copy_env(&self.env);
        let mut holders = Vec::new();
        for city in cities {
            let gc = Gc {
                env: &env,
                city: &city.path,
                here: &city.path,
                rig: None,
            };
            let listing = gc.json(&["rig", "list", "--json"])?;
            let rigs = listing["rigs"]
                .as_array()
                .ok_or_else(|| Stop::Failed(format!("gc rig list in {}: no rigs", city.name)))?;
            for rig in rigs.iter().filter(|rig| rig["hq"] != Value::Bool(true)) {
                let Some(rig) = text(rig, "name") else {
                    continue;
                };
                let beads = |field: &str, statuses: &str| {
                    gc.json(&[
                        "bd",
                        "--rig",
                        rig,
                        "list",
                        "--json",
                        "-n",
                        "0",
                        "--include-ephemeral",
                        "--metadata-field",
                        field,
                        "--status",
                        statuses,
                    ])
                };
                let listing = beads("gc.kind=workflow", "open,in_progress,blocked")?;
                let roots: &[Value] = listing.as_array().map_or(&[], Vec::as_slice);
                let mut stopped = HashSet::new();
                for root in roots {
                    let (Some(id), Some(caller)) =
                        (text(root, "id"), meta(root, "weforge.publish.caller_root"))
                    else {
                        continue;
                    };
                    if meta(root, "weforge.forge.merge.refused") != Some("operator-merge") {
                        continue;
                    }
                    // A resume that is merging it has taken a step up again.
                    let steps =
                        beads(&format!("gc.root_bead_id={id}"), "open,in_progress,blocked")?;
                    if parked_at_the_merge(steps.as_array().map_or(&[], Vec::as_slice)) {
                        stopped.extend([id, caller]);
                    }
                }
                holders.extend(
                    roots
                        .iter()
                        .filter_map(|root| text(root, "id"))
                        .filter(|id| !stopped.contains(id))
                        .map(|id| Holder {
                            city: city.path.clone(),
                            rig: rig.to_string(),
                            root: id.to_string(),
                        }),
                );
            }
        }
        Ok(holders)
    }

    /// Run `program` for the account, in its state directory.
    fn call(&self, program: &str, args: &[OsString]) -> Result<process::Output, Stop> {
        call(&self.env, &self.state, program, args, &[])
    }

    /// Move the profile to `made.to`. Once it has moved, a step that fails is
    /// said and the rest still run, so that no city is left half told and the
    /// unit is not left on the old Gas City.
    fn switch(&self, cities: &[City], tasks: &[Task], made: Move) -> Result<i32, Stop> {
        let left = fs::canonicalize(&self.profile)
            .map_err(|error| Stop::Failed(format!("{}: {error}", self.profile.display())))?;
        let before = release(&self.profile)?;
        let after = release(made.to)?;
        // What an earlier switch still owes is owed by this one too.
        let restart = self.owed() == Some(true)
            || SUPERVISED
                .iter()
                .any(|key| before.get(*key) != after.get(*key));
        let led = self.lead(made.routes)?;
        let marker = self.state.join(UNFINISHED);
        let moved = fs::write(&marker, if restart { "restart\n" } else { "reload\n" })
            .map_err(|error| Stop::Failed(format!("{}: {error}", marker.display())))
            .and_then(|()| {
                self.call(
                    "nix-env",
                    &argv!["--profile", &self.profile, "--set", made.to],
                )
            });
        let mut failures = Vec::new();
        if let Err(error) = moved {
            back(led, &mut failures);
            return Err(match (error, failures.is_empty()) {
                (error, true) => error,
                (Stop::Failed(message) | Stop::Refused(message), false) => {
                    Stop::Failed(format!("{message}\n{}", failures.join("\n")))
                }
            });
        }
        for led in led {
            noted(&mut failures, led.settle().map_err(Stop::Failed));
        }
        // The revision a rollback left is held before anything can try it.
        if let Some((case, target, description)) = &made.holds
            && let Some(city) = cities.first()
        {
            noted(&mut failures, self.create(city, *case, target, description));
        }
        // A rollback needs the generation the switch left, whatever a
        // collection of the store takes from the profile.
        let root = self.state.join("previous");
        let rooted = noted(
            &mut failures,
            self.call(
                "nix-store",
                &argv!["--add-root", &root, "--indirect", "--realise", &left],
            )
            .map(drop),
        );
        if rooted {
            noted(
                &mut failures,
                self.call(
                    "nix-env",
                    &argv!["--profile", &self.profile, "--delete-generations", "+2"],
                )
                .map(drop),
            );
        }
        let reloaded = self.reload(cities, &mut failures);
        let to = short(made.revision);
        noted(
            &mut failures,
            self.close_waiting(cities, tasks, &format!("{} {to}", made.closes)),
        );
        say(&format!("{}: {}..{to}", made.line, short(made.from)));
        let _ = fs::remove_file(self.candidate_link());

        // The last act: a session that runs this may end with the unit.
        self.finish(restart, reloaded, &mut failures);
        if failures.is_empty() {
            return Ok(0);
        }
        Err(Stop::Failed(format!(
            "the factory is switched to {to}, and not every step after it passed:\n{}",
            failures.join("\n")
        )))
    }

    /// Whether the last switch left a restart or a reload undone: `Some(true)`
    /// where a restart is among what it owes.
    fn owed(&self) -> Option<bool> {
        let marker = fs::read_to_string(self.state.join(UNFINISHED)).ok()?;
        Some(marker.trim() == "restart")
    }

    /// Lead each city's new routes in ahead of the switch. One that cannot be
    /// led in puts back those that were, and nothing is switched.
    fn lead(&self, routes: &Routes) -> Result<Vec<lead::Led>, Stop> {
        let env = copy_env(&self.env);
        let mut led = Vec::new();
        for (city, routes) in routes {
            match lead::lead(city, routes, &env) {
                Ok(one) => led.push(one),
                Err(error) => {
                    let mut failures = vec![format!(
                        "nothing is switched: the routes of the city {}: {error}",
                        city.display()
                    )];
                    back(led, &mut failures);
                    return Err(Stop::Failed(failures.join("\n")));
                }
            }
        }
        Ok(led)
    }

    /// Write again the routes of each city that a run stopped short left led
    /// in: until then that city may not load, nor its store be read.
    fn mend(&self, cities: &[City]) -> Result<(), Stop> {
        let env = copy_env(&self.env);
        for city in cities.iter().filter(|city| lead::left(&city.path)) {
            say(&format!("mending: the routes of {}", city.name));
            let args = argv!["apply", "--city", &city.path];
            call(&env, &city.path, "weforge-policy", &args, &[])?;
        }
        Ok(())
    }

    /// Tell every city of the profile's new generation: softly, so that no
    /// session restarts for the new configuration. A city of the policy's
    /// shape is told by `policy apply`, which writes its fragment from the
    /// city as it now is and reloads it softly.
    fn reload(&self, cities: &[City], failures: &mut Vec<String>) -> bool {
        let env = copy_env(&self.env);
        let mut all = true;
        for city in cities {
            let told = if lead::has_policy(&city.path) {
                let args = argv!["apply", "--city", &city.path];
                call(&env, &city.path, "weforge-policy", &args, &[]).map(drop)
            } else {
                self.gc(&env, city, &["reload", "--soft"]).map(drop)
            };
            all &= noted(failures, told);
        }
        all
    }

    /// The candidate failed a city's check: hold the revision in a task, which
    /// takes the place of the one that waited.
    fn fails(
        &self,
        cities: &[City],
        own: &[Task],
        city: &City,
        target: &Target,
        (check, output): (&str, String),
    ) -> Result<i32, Stop> {
        let to = short(&target.revision);
        let description = check_failed_description(check, &city.path, &target.revision, &output);
        self.create(city, Case::CheckFailed, target, &description)?;
        // The task that waited for this upgrade, or for one it replaces, gives
        // way to the one that holds it.
        self.close_waiting(cities, own, &format!("The check failed at {to}"))?;
        // A target that is not to be tried needs no root.
        let _ = fs::remove_file(self.candidate_link());
        say(&format!("failed: {check} in {} at {to}", city.name));
        Ok(0)
    }

    /// Restart the unit where the switch owes it, and mark the switch finished
    /// when the cities and the unit have all been told.
    fn finish(&self, restart: bool, reloaded: bool, failures: &mut Vec<String>) {
        let mut restarted = true;
        if restart {
            match self.restart() {
                Ok(()) => say(&format!("restarted: {UNIT}")),
                Err(Stop::Failed(message) | Stop::Refused(message)) => {
                    say(&format!("restart: {message}"));
                    failures.push(message);
                    restarted = false;
                }
            }
        }
        if reloaded && restarted {
            let _ = fs::remove_file(self.state.join(UNFINISHED));
        }
    }

    /// Record that the move to `target` waits for a seam.
    fn wait(
        &self,
        cities: &[City],
        tasks: &[Task],
        installed: &str,
        target: &Target,
        holders: &[Holder],
    ) -> Result<i32, Stop> {
        let description = seam_description(installed, &target.revision, holders);
        if let Some(task) = waiting(tasks) {
            self.rewrite(cities, task, Case::Seam, target, &description)?;
        } else {
            // A build holds the seam, so there is a city to record it in.
            self.create(&cities[0], Case::Seam, target, &description)?;
        }
        say(&format!("waiting: a seam for {}", short(&target.revision)));
        Ok(0)
    }

    /// The generation a rollback returns to: the profile's newest one before
    /// the installed one, and where the profile no longer lists it, the one
    /// the program's own root holds.
    fn previous(&self) -> Result<PathBuf, Stop> {
        let failed =
            |error: io::Error| Stop::Failed(format!("{}: {error}", self.profile.display()));
        let installed = fs::canonicalize(&self.profile).map_err(failed)?;
        let name = self
            .profile
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        let number = |link: &OsStr| -> Option<u64> {
            let link = link.to_str()?;
            link.strip_prefix(&format!("{name}-"))?
                .strip_suffix("-link")?
                .parse()
                .ok()
        };
        let current = fs::read_link(&self.profile).map_err(failed)?;
        let current = current.file_name().and_then(number);
        let beside = self.profile.parent().unwrap_or(Path::new("/"));
        let mut older: Vec<(u64, PathBuf)> = fs::read_dir(beside)
            .map_err(failed)?
            .filter_map(Result::ok)
            .filter_map(|entry| Some((number(&entry.file_name())?, entry.path())))
            .filter(|(at, _)| current.is_some_and(|current| *at < current))
            .collect();
        older.sort();
        older
            .into_iter()
            .rev()
            .map(|(_, link)| link)
            .chain([self.state.join("previous")])
            .filter_map(|link| fs::canonicalize(link).ok())
            .find(|path| *path != installed)
            .ok_or_else(|| Stop::Refused("no previous generation to roll back to".into()))
    }

    /// Restart the supervisor's unit, which keeps its sessions, and wait for
    /// the supervisor to answer.
    fn restart(&self) -> Result<(), Stop> {
        self.call("systemctl", &argv!["--user", "daemon-reload"])?;
        self.call("systemctl", &argv!["--user", "restart", UNIT])?;
        let deadline = Instant::now() + ANSWERS_WITHIN;
        let env = copy_env(&self.env);
        loop {
            match call(&env, &self.state, "gc", &argv!["supervisor", "status"], &[]) {
                Ok(_) => return Ok(()),
                Err(error) if Instant::now() >= deadline => return Err(error),
                Err(_) => std::thread::sleep(Duration::from_secs(2)),
            }
        }
    }
}

/// Put back the routes led into each city whose switch did not happen.
fn back(led: Vec<lead::Led>, failures: &mut Vec<String>) {
    for led in led {
        noted(failures, led.back().map_err(Stop::Failed));
    }
}

/// Whether a step after a switch passed, keeping what one that failed said.
fn noted(failures: &mut Vec<String>, outcome: Result<(), Stop>) -> bool {
    let done = outcome.is_ok();
    if let Err(Stop::Failed(message) | Stop::Refused(message)) = outcome {
        failures.push(message);
    }
    done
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
fn check_copy(
    env: &Env,
    copy: &Path,
    candidate: &Path,
    only: Option<&[&str]>,
) -> Option<(&'static str, String)> {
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
    checks
        .into_iter()
        .filter(|(name, ..)| only.is_none_or(|only| only.contains(name)))
        .find_map(|(name, program, args)| {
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
    let installed = installed_revision(&account.profile)?;
    // Before the first read of a store, which loads the city.
    account.mend(&cities)?;
    let open = account.tasks(&cities)?;
    let tasks = &open.tasks;
    let to = short(&target.revision);

    let held = tasks.iter().find(|task| {
        task.case.holds() && (task.revision == target.revision || task.target == target.reference)
    });
    if let Some(task) = held {
        say(&format!("held: {} at {to}", task.case.name()));
        return Ok(0);
    }
    let own = upgrades_own(tasks);
    if installed == target.revision {
        say(&format!("level: {to}"));
        account.close_waiting(&cities, &own, &format!("Upgraded to {to}"))?;
        // A switch here that was stopped short, or whose reload or restart
        // failed, is finished by the next run that finds the profile moved.
        let mut failures = Vec::new();
        if let Some(restart) = account.owed() {
            let reloaded = account.reload(&cities, &mut failures);
            account.finish(restart, reloaded, &mut failures);
        }
        if failures.is_empty() {
            return Ok(0);
        }
        return Err(Stop::Failed(format!(
            "the factory is at {to}, and not every step after its switch passed:\n{}",
            failures.join("\n")
        )));
    }

    // The task says so once every city's check has passed for its target.
    let checked = waiting(tasks).is_some_and(|task| {
        task.checked && task.target == target.reference && task.revision == target.revision
    });
    let candidate = match account.candidate(&target)? {
        Ok(candidate) => candidate,
        Err(output) => {
            let description = build_failed_description(&installed, &target.revision, &output);
            if let Some(task) = waiting(&own) {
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

    let mut routes = Routes::new();
    let unchecked: &[City] = if checked { &[] } else { &cities };
    for city in unchecked {
        match account.check(city, &candidate, &target.revision, None)? {
            Ok(found) => routes.extend(found.map(|found| (city.path.clone(), found))),
            Err(failed) => return account.fails(&cities, &own, city, &target, failed),
        }
    }

    account.audit(&cities, &open, &installed, &target, &candidate)?;
    let holders = account.holders(&cities)?;
    if !holders.is_empty() {
        return account.wait(&cities, tasks, &installed, &target, &holders);
    }
    // A target checked by an earlier run has no routes from this one.
    let unrouted: &[City] = if checked { &cities } else { &[] };
    for city in unrouted {
        // A table that cannot be read stops the switch, as it stops a check.
        if !lead::leads(&city.path).map_err(Stop::Failed)? {
            continue;
        }
        match account.check(city, &candidate, &target.revision, Some(&[ROUTES]))? {
            Ok(found) => routes.extend(found.map(|found| (city.path.clone(), found))),
            Err(failed) => return account.fails(&cities, &own, city, &target, failed),
        }
    }
    account.switch(
        &cities,
        tasks,
        Move {
            to: &candidate,
            from: &installed,
            revision: &target.revision,
            line: "switched",
            closes: "Upgraded to",
            holds: None,
            routes: &routes,
        },
    )
}

/// A run back to the generation before the installed one. It is checked only
/// for reading each city's settings and for the routes each city of the
/// policy's shape would take: a factory that ran the city is not held back
/// from it by what broke since.
fn rollback(env: &Env) -> Result<i32, Stop> {
    let account = Account::new(env)?;
    if fs::metadata(&account.profile).is_err() {
        return Err(Stop::Refused("no factory installed".into()));
    }
    let Some(_lock) = account.lock()? else {
        say("busy: another upgrade holds the lock");
        return Ok(0);
    };
    let cities = account.cities()?;
    let installed = installed_revision(&account.profile)?;
    // Before the first read of a store, which loads the city.
    account.mend(&cities)?;
    let open = account.tasks(&cities)?;
    let tasks = &open.tasks;
    let previous = account.previous()?;
    let revision = installed_revision(&previous)?;
    let to = short(&revision);
    if let Some(task) = tasks
        .iter()
        .find(|task| task.case.holds() && task.revision == revision)
    {
        say(&format!("held: {} at {to}", task.case.name()));
        return Ok(0);
    }
    let mut routes = Routes::new();
    for city in &cities {
        match account.check(city, &previous, &revision, Some(&["settings", ROUTES]))? {
            Ok(found) => routes.extend(found.map(|found| (city.path.clone(), found))),
            Err((check, output)) => {
                return Err(Stop::Refused(format!(
                    "the factory at {to} fails the check `{check}` in the city {}, and nothing \
                     is switched:\n{}",
                    city.name,
                    tail(&output)
                )));
            }
        }
    }
    let target = Target {
        reference: ROLLBACK.to_string(),
        revision: revision.clone(),
        built: None,
    };
    let holders = account.holders(&cities)?;
    if !holders.is_empty() {
        return account.wait(&cities, tasks, &installed, &target, &holders);
    }
    let held = Target {
        reference: ROLLBACK.to_string(),
        revision: installed.clone(),
        built: None,
    };
    let description = rolled_back_description(&installed, &revision);
    account.switch(
        &cities,
        tasks,
        Move {
            to: &previous,
            from: &installed,
            revision: &revision,
            line: "rolled-back",
            closes: "Rolled back to",
            holds: Some((Case::RolledBack, held, description)),
            routes: &routes,
        },
    )
}

/// What the run that changes nothing says: each open task, and since when.
fn check_waits(env: &Env) -> Result<i32, Stop> {
    let account = Account::new(env)?;
    if fs::metadata(&account.profile).is_err() {
        return Err(Stop::Refused("no factory installed".into()));
    }
    let open = account.tasks(&account.cities()?)?;
    for task in &open.tasks {
        say(&format!(
            "waiting: {} at {} since {}: {}",
            task.case.name(),
            short(&task.revision),
            task.since,
            task.target
        ));
    }
    Ok(if open.tasks.is_empty() { 0 } else { 1 })
}
