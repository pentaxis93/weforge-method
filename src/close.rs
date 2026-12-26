//! Remove what a change's merged work left.
//!
//! `weforge-close` has three entries: `hand` for a hand's worktree, session and
//! branches, `build` for a build's convoy and part, and `sweep` for what is
//! already on the machine.
//!
//! A close removes only what it can prove is merged or empty, prints what it
//! leaves and why, and removes work that will never merge only when `--discard`
//! says someone decided it. Its lines, one each on standard output: `removed:`,
//! `closed:`, `recorded:`, `moved:`, `gone:` for a thing already absent,
//! `left:` with a reason, `kept:` for history a ref keeps, `waiting:`,
//! `returned:` and `detached:`; in a dry run of the sweep `would-remove:`,
//! `would-close:`, `would-record:` and `would-move:` in place of the first
//! four, and `untracked:` for litter that shows in a checkout.
//!
//! Exit 0 done; 1 a command it ran failed, after every later step has run; 2 a
//! refusal or invalid arguments, before anything is changed.

pub mod build;
pub mod hand;
pub mod sweep;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::hand::Stop;
use crate::litter::LITTER;
use crate::{merged, process};

pub type Env = HashMap<OsString, OsString>;

macro_rules! argv {
    ($($arg:expr),* $(,)?) => { [$(::std::ffi::OsString::from($arg)),*] };
}
pub(crate) use argv;

/// What the steps of one run have already removed, or in a dry run would
/// remove, so that a later step does not list it again.
#[derive(Default)]
pub struct Handled {
    worktrees: RefCell<HashSet<PathBuf>>,
    branches: RefCell<HashSet<(PathBuf, String)>>,
    forge_branches: RefCell<HashSet<(PathBuf, String)>>,
    moved: RefCell<HashSet<PathBuf>>,
    parts: RefCell<HashSet<String>>,
    /// Untracked files, or directories of them, a build's close removed.
    reports: RefCell<HashSet<PathBuf>>,
    /// Worktrees a step has already said it leaves.
    left: RefCell<HashSet<PathBuf>>,
}

/// The real path of `path`, or `path` itself when it is not there.
pub fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

impl Handled {
    pub fn worktree(&self, path: &Path) {
        self.worktrees.borrow_mut().insert(real(path));
    }

    pub fn has_worktree(&self, path: &Path) -> bool {
        self.worktrees.borrow().contains(&real(path))
    }

    pub fn branch(&self, repo: &Path, name: &str) {
        self.branches
            .borrow_mut()
            .insert((real(repo), name.to_string()));
    }

    pub fn has_branch(&self, repo: &Path, name: &str) -> bool {
        self.branches
            .borrow()
            .contains(&(real(repo), name.to_string()))
    }

    /// A branch on the forge a build's close has dealt with.
    pub fn forge_branch(&self, repo: &Path, name: &str) {
        self.forge_branches
            .borrow_mut()
            .insert((real(repo), name.to_string()));
    }

    pub fn has_forge_branch(&self, repo: &Path, name: &str) -> bool {
        self.forge_branches
            .borrow()
            .contains(&(real(repo), name.to_string()))
    }

    pub fn part(&self, id: &str) {
        self.parts.borrow_mut().insert(id.to_string());
    }

    pub fn has_part(&self, id: &str) -> bool {
        self.parts.borrow().contains(id)
    }

    pub fn report(&self, path: &Path) {
        self.reports.borrow_mut().insert(real(path));
    }

    /// Whether a close removed `path`, or a directory that holds it.
    pub fn has_report(&self, path: &Path) -> bool {
        let path = real(path);
        self.reports
            .borrow()
            .iter()
            .any(|report| path.starts_with(report))
    }

    pub fn leave(&self, worktree: &Path) {
        self.left.borrow_mut().insert(real(worktree));
    }

    pub fn has_left(&self, worktree: &Path) -> bool {
        self.left.borrow().contains(&real(worktree))
    }

    pub fn moved(&self, checkout: &Path) {
        self.moved.borrow_mut().insert(real(checkout));
    }

    pub fn has_moved(&self, checkout: &Path) -> bool {
        self.moved.borrow().contains(&real(checkout))
    }
}

/// Why a path must not be removed whatever else holds, if it must not: an open
/// session or an open task names it.
pub type Guard<'a> = dyn Fn(&Path) -> Option<&'static str> + 'a;

/// Where open sessions and open tasks work, by real path.
#[derive(Default)]
pub struct Busy {
    pub sessions: HashSet<PathBuf>,
    pub tasks: HashSet<PathBuf>,
}

impl Busy {
    /// The statuses of a bead that is an open task, deferred among them, as
    /// `bd list --status` takes them.
    pub const OPEN_TASKS: &'static str = "open,in_progress,blocked,deferred";

    /// Add where the open sessions of `list` (`gc session list --json`) work,
    /// except a closed session and one `skip` names. `work_dir` is stamped at
    /// creation and is often the agent's home; `worker_dir` is where its
    /// process works, in the nested worktree.
    pub fn add_sessions(&mut self, list: &Value, skip: impl Fn(&Value) -> bool) {
        for session in list["sessions"].as_array().into_iter().flatten() {
            if session["closed"].as_bool() == Some(true) || skip(session) {
                continue;
            }
            for key in ["work_dir", "worker_dir"] {
                if let Some(dir) = text(session, key) {
                    self.sessions.insert(real(Path::new(dir)));
                }
            }
        }
    }

    /// Add where the open tasks of `beads` (`bd list --json`, listed with
    /// [`Busy::OPEN_TASKS`]) work, except a bead `skip` names.
    pub fn add_tasks(&mut self, beads: &Value, skip: impl Fn(&Value) -> bool) {
        for bead in beads.as_array().into_iter().flatten() {
            if skip(bead) {
                continue;
            }
            if let Some(dir) = meta(bead, "work_dir") {
                self.tasks.insert(real(Path::new(dir)));
            }
        }
    }

    /// The sweep's rule: an open session or an open task works in `path` or
    /// below it.
    pub fn why(&self, path: &Path) -> Option<&'static str> {
        let path = real(path);
        let inside = |dirs: &HashSet<PathBuf>| dirs.iter().any(|dir| dir.starts_with(&path));
        if inside(&self.sessions) {
            Some("an open session names it")
        } else if inside(&self.tasks) {
            Some("an open task names it")
        } else {
            None
        }
    }
}

/// One line on standard output, flushed at once: a close that dies part-way
/// has said what it did.
pub fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
}

/// A path a close was given, the city or the repository, as an absolute path
/// that does not pass through a directory the close removes: one with a `..`
/// in it, such as `--city ../../..` from inside a worktree, is resolved to its
/// real path while it still exists; any other is kept as given, made absolute.
pub fn lasting_path(path: PathBuf) -> Result<PathBuf, Stop> {
    let failed = |error: std::io::Error| Stop::Failed(format!("{}: {error}", path.display()));
    let absolute = std::path::absolute(&path).map_err(failed)?;
    if absolute
        .components()
        .any(|part| part == std::path::Component::ParentDir)
    {
        fs::canonicalize(&absolute).map_err(failed)
    } else {
        Ok(absolute)
    }
}

/// The city: `--city`, else `GC_CITY`.
pub fn find_city(city: Option<PathBuf>, env: &Env) -> Result<PathBuf, Stop> {
    city.or_else(|| {
        env.get(OsStr::new("GC_CITY"))
            .filter(|city| !city.is_empty())
            .map(PathBuf::from)
    })
    .ok_or_else(|| Stop::Refused("the city is unknown: set GC_CITY or pass --city".into()))
}

/// Run `program`; a status outside `allowed` is a failure of the close.
pub fn call(
    env: &Env,
    cwd: &Path,
    program: &str,
    args: &[OsString],
    allowed: &[i32],
) -> Result<process::Output, Stop> {
    Ok(process::run(OsStr::new(program), args, cwd, env, allowed)?)
}

/// Run `program` and read its standard output as JSON.
pub fn call_json(env: &Env, cwd: &Path, program: &str, args: &[OsString]) -> Result<Value, Stop> {
    let output = call(env, cwd, program, args, &[])?;
    serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("{program}: {error}")))
}

/// `weforge-forge --repo <repo> <rest...>`.
pub fn forge<S: AsRef<OsStr>>(env: &Env, repo: &Path, rest: &[S]) -> Result<Value, Stop> {
    let mut args = argv!["--repo", repo].to_vec();
    args.extend(rest.iter().map(|arg| arg.as_ref().to_os_string()));
    call_json(env, repo, "weforge-forge", &args)
}

/// The default branch of `repo` on its forge, and its head, a full commit.
pub fn default_branch(env: &Env, repo: &Path) -> Result<(String, String), Stop> {
    let answer = forge(env, repo, &["default-branch"])?;
    let gave_no = |what: &str| Stop::Failed(format!("weforge-forge default-branch gave no {what}"));
    let head = text(&answer, "head")
        .filter(|head| head.len() == 40 && head.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .ok_or_else(|| gave_no("full head commit"))?;
    let branch = text(&answer, "branch").ok_or_else(|| gave_no("branch"))?;
    Ok((branch.to_string(), head.to_string()))
}

/// The branches of `repo` on its forge, each with its head.
pub fn forge_branches(env: &Env, repo: &Path) -> Result<Vec<(String, String)>, Stop> {
    let answer = forge(env, repo, &["branches"])?;
    Ok(answer["branches"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|branch| Some((text(branch, "name")?, text(branch, "head")?)))
        .map(|(name, head)| (name.to_string(), head.to_string()))
        .collect())
}

/// Git in `repo`; the output of a command that exited 0 or one of `allowed`.
pub fn git<S: AsRef<OsStr>>(
    env: &Env,
    repo: &Path,
    rest: &[S],
    allowed: &[i32],
) -> Result<process::Output, Stop> {
    let mut args = argv!["-C", repo].to_vec();
    args.extend(rest.iter().map(|arg| arg.as_ref().to_os_string()));
    call(env, repo, "git", &args, allowed)
}

/// The commit `name` resolves to in `repo`, `None` where it names none.
pub fn commit_at(env: &Env, repo: &Path, name: &str) -> Result<Option<String>, Stop> {
    let output = git(env, repo, &["rev-parse", "--verify", "--quiet", name], &[1])?;
    Ok(Some(output.stdout.trim().to_string()).filter(|commit| !commit.is_empty()))
}

/// Remove a worktree git lists, and what remains of its directory.
pub fn remove_worktree(env: &Env, repo: &Path, path: &Path) -> Result<(), Stop> {
    git(
        env,
        repo,
        &[
            OsStr::new("worktree"),
            OsStr::new("remove"),
            OsStr::new("--force"),
            path.as_os_str(),
        ],
        &[],
    )?;
    if fs::symlink_metadata(path).is_ok() {
        fs::remove_dir_all(path)
            .map_err(|error| Stop::Failed(format!("{}: {error}", path.display())))?;
    }
    Ok(())
}

/// A worktree as `git worktree list --porcelain` gives it.
#[derive(Clone)]
pub struct ListedWorktree {
    /// The path as git lists it.
    pub path: PathBuf,
    pub head: String,
    /// The branch it holds, without `refs/heads/`.
    pub branch: Option<String>,
    /// Whether git marks the registration prunable (its directory is gone and
    /// it is not locked).
    pub prunable: bool,
}

/// The worktrees git lists for `repo`, the main checkout first.
pub fn list_worktrees(env: &Env, repo: &Path) -> Result<Vec<ListedWorktree>, Stop> {
    let listing = git(env, repo, &["worktree", "list", "--porcelain"], &[])?;
    Ok(listing
        .stdout
        .split("\n\n")
        .filter_map(|block| {
            let mut path = None;
            let mut head = String::new();
            let mut branch = None;
            let mut prunable = false;
            for line in block.lines() {
                if let Some(value) = line.strip_prefix("worktree ") {
                    path = Some(PathBuf::from(value));
                } else if let Some(value) = line.strip_prefix("HEAD ") {
                    head = value.to_string();
                } else if let Some(value) = line.strip_prefix("branch ") {
                    branch = value.strip_prefix("refs/heads/").map(String::from);
                } else if line == "prunable" || line.starts_with("prunable ") {
                    prunable = true;
                }
            }
            Some(ListedWorktree {
                path: path?,
                head,
                branch,
                prunable,
            })
        })
        .collect())
}

/// The worktrees git lists for `repo`, by their real paths, the main checkout
/// among them.
pub fn listed_worktrees(env: &Env, repo: &Path) -> Result<Vec<PathBuf>, Stop> {
    Ok(list_worktrees(env, repo)?
        .iter()
        .map(|worktree| real(&worktree.path))
        .collect())
}

/// What the name of a hand's worktree starts with.
pub const HAND_PREFIX: &str = "weforge-method.";

/// The text of a string field, when it is there and not empty.
pub fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value[key].as_str().filter(|text| !text.is_empty())
}

/// The bead's parent, from its `parent` field or its parent-child dependency.
pub fn parent_of(bead: &Value) -> Option<String> {
    text(bead, "parent")
        .or_else(|| {
            bead["dependencies"]
                .as_array()?
                .iter()
                .find(|dependency| dependency["dependency_type"].as_str() == Some("parent-child"))?
                ["id"]
                .as_str()
                .filter(|id| !id.is_empty())
        })
        .map(String::from)
}

/// A recorded id or count as text. `bd`'s `--set-metadata` stores a value that
/// reads as a number as one, as it does a GitHub proposal's id and a park's
/// count.
pub fn text_or_number(value: &Value) -> Option<String> {
    match value {
        Value::String(text) if !text.trim().is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// The text of a bead's metadata field.
pub fn meta<'a>(bead: &'a Value, key: &str) -> Option<&'a str> {
    text(&bead["metadata"], key)
}

/// `gc --city <city> ...`, run from the city, which no close removes, for the
/// store of one rig or, with no rig, of the city. `city` is absolute.
pub struct Gc<'a> {
    pub env: &'a Env,
    pub city: &'a Path,
    pub rig: Option<&'a str>,
}

impl Gc<'_> {
    pub fn call(&self, rest: &[&str]) -> Result<process::Output, Stop> {
        let mut args = argv!["--city", self.city].to_vec();
        args.extend(rest.iter().map(OsString::from));
        call(self.env, self.city, "gc", &args, &[])
    }

    pub fn json(&self, rest: &[&str]) -> Result<Value, Stop> {
        let output = self.call(rest)?;
        serde_json::from_str(&output.stdout)
            .map_err(|error| Stop::Failed(format!("gc {}: {error}", rest.join(" "))))
    }

    /// `gc bd [--rig <rig>] <rest...>`, standard output as JSON. Where the
    /// city's files name the store, `bd` itself is run in it, since `gc` adds
    /// seconds to every call and a sweep makes thousands of reads.
    pub fn bd_json(&self, rest: &[&str]) -> Result<Value, Stop> {
        let mut args = vec!["bd"];
        if let Some(rig) = self.rig {
            args.extend(["--rig", rig]);
        }
        args.extend(rest);
        // A cold store may start its proxy first, and close has never bounded a read.
        let bound = std::time::Duration::from_secs(300);
        match crate::rigs::bd_direct(self.city, self.env, &args, bound) {
            Some(Ok(value)) => Ok(value),
            Some(Err(error)) => Err(Stop::Failed(error)),
            None => self.json(&args),
        }
    }

    /// `bd show <id> --json`, the bead itself.
    pub fn show(&self, id: &str) -> Result<Value, Stop> {
        match self.bd_json(&["show", id, "--json"])? {
            Value::Array(mut beads) if !beads.is_empty() => Ok(beads.remove(0)),
            bead @ Value::Object(_) => Ok(bead),
            _ => Err(Stop::Refused(format!("no bead {id}"))),
        }
    }

    /// Whether a bead beneath `part` is not closed.
    pub fn has_open_child(&self, part: &str) -> Result<bool, Stop> {
        let children = self.bd_json(&["list", "--parent", part, "--all", "--json", "-n", "0"])?;
        Ok(children
            .as_array()
            .into_iter()
            .flatten()
            .any(|child| child["status"].as_str() != Some("closed")))
    }
}

/// Delete the parked refs of a task, `refs/weforge/parked/<task>/...`; in a
/// dry run say so and change nothing.
pub fn remove_parked_refs(env: &Env, repo: &Path, task: &str, dry: bool) -> Result<(), Stop> {
    let prefix = format!("refs/weforge/parked/{task}/");
    let listing = git(
        env,
        repo,
        &["for-each-ref", "--format=%(refname)", &prefix],
        &[],
    )?;
    for name in listing.stdout.lines().filter(|name| !name.is_empty()) {
        if dry {
            say(&format!("would-remove: parked-ref {name}"));
            continue;
        }
        git(env, repo, &["update-ref", "-d", name], &[])?;
        say(&format!("removed: parked-ref {name}"));
    }
    Ok(())
}

/// Delete a local branch the caller has judged merged or decided on, and
/// record it as handled; in a dry run say so and change nothing.
pub fn delete_branch(
    env: &Env,
    repo: &Path,
    branch: &str,
    dry: bool,
    handled: Option<&Handled>,
) -> Result<(), Stop> {
    if let Some(handled) = handled {
        handled.branch(repo, branch);
    }
    if dry {
        say(&format!("would-remove: branch {branch}"));
        return Ok(());
    }
    git(env, repo, &["branch", "-D", branch], &[])?;
    say(&format!("removed: branch {branch}"));
    Ok(())
}

/// What a worktree holds beyond a session's litter.
pub enum Change {
    /// A change to a tracked file: the status entry.
    Tracked(String),
    /// An untracked file that is not a session's: its path.
    Untracked(String),
}

/// The first thing `worktree` holds beyond a session's litter: a change to a
/// tracked file before any other. The rule of `close hand` and of the sweep's
/// steps that follow it, read from `status -z` with `--untracked-files=normal`
/// so git does not walk every file inside untracked litter or build trees.
pub fn change_beyond_litter(env: &Env, worktree: &Path) -> Result<Option<Change>, Stop> {
    let status = git(
        env,
        worktree,
        &["status", "--porcelain", "-z", "--untracked-files=normal"],
        &[],
    )?;
    let mut untracked = None;
    for entry in status.stdout.split('\0').filter(|entry| !entry.is_empty()) {
        match entry.strip_prefix("?? ") {
            None => return Ok(Some(Change::Tracked(entry.to_string()))),
            Some(path) => {
                let litter = LITTER
                    .iter()
                    .any(|name| path.starts_with(&format!("{name}/")));
                if !litter && untracked.is_none() {
                    untracked = Some(path.to_string());
                }
            }
        }
    }
    Ok(untracked.map(Change::Untracked))
}

/// Remove a worktree whatever its tree holds, when it is there and git lists it
/// for `repo` as one of its linked worktrees; in a dry run say so and change
/// nothing.
pub fn remove_linked_worktree(
    env: &Env,
    repo: &Path,
    path: &Path,
    dry: bool,
    handled: Option<&Handled>,
) -> Result<(), Stop> {
    if fs::symlink_metadata(path).is_err() {
        say(&format!("gone: worktree {}", path.display()));
        return Ok(());
    }
    let wanted = real(path);
    let linked = wanted != real(repo) && listed_worktrees(env, repo)?.contains(&wanted);
    if !linked {
        say(&format!(
            "left: worktree {}: it is not a worktree of {}",
            path.display(),
            repo.display()
        ));
        return Ok(());
    }
    if let Some(handled) = handled {
        handled.worktree(path);
    }
    if dry {
        say(&format!("would-remove: worktree {}", path.display()));
        return Ok(());
    }
    remove_worktree(env, repo, path)?;
    say(&format!("removed: worktree {}", path.display()));
    Ok(())
}

/// The first twelve hex digits of a commit.
pub fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

/// What `commit` is, to a checkout that is already past it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Level {
    /// The forge's default branch's head. A checkout past it holds a local
    /// commit the forge lacks, and is left with that reason.
    Head,
    /// A commit the forge merged some time ago. A checkout past it holds it
    /// already, so it is level and nothing is said.
    Merged,
}

/// Bring `checkout` level with `commit`, the forge's default branch's head, by
/// a fast-forward, when it is on that branch with no change to a tracked file
/// and no commit past the head. Any other case, or a refused merge, is left
/// with its reason.
pub fn bring_level(env: &Env, checkout: &Path, branch: &str, commit: &str) {
    bring_level_mode(env, checkout, branch, commit, Level::Head, false, None);
}

/// `bring_level`, or in a dry run what it would do: `would-move:` where the
/// fast-forward is allowed, and the same `left:` lines where it is not.
pub fn bring_level_mode(
    env: &Env,
    checkout: &Path,
    branch: &str,
    commit: &str,
    level: Level,
    dry: bool,
    handled: Option<&Handled>,
) {
    let reason = |why: String| {
        say(&format!("left: checkout {}: {why}", checkout.display()));
    };
    let current = match level_check(env, checkout, branch, commit, level) {
        Ok(Some(current)) => current,
        Ok(None) => return,
        Err(why) => return reason(why),
    };
    if dry {
        if let Some(handled) = handled {
            handled.moved(checkout);
        }
        return say(&format!(
            "would-move: {} {}..{}",
            checkout.display(),
            short(&current),
            short(commit)
        ));
    }
    match merge_ff_only(env, checkout, commit) {
        Ok(()) => say(&format!(
            "moved: {} {}..{}",
            checkout.display(),
            short(&current),
            short(commit)
        )),
        Err(why) => reason(why),
    }
}

/// `can_fast_forward`, with the case of a checkout past `commit` settled by
/// `level`: `Ok(None)` for `Merged`, which the checkout already holds, and
/// the reason for `Head`, whose checkout holds a commit the forge lacks.
pub fn level_check(
    env: &Env,
    checkout: &Path,
    branch: &str,
    commit: &str,
    level: Level,
) -> Result<Option<String>, String> {
    let Some(current) = can_fast_forward(env, checkout, branch, commit)? else {
        return Ok(None);
    };
    if merged::holds(env, checkout, &current, commit) {
        return match level {
            Level::Merged => Ok(None),
            Level::Head => Err(format!("it has commits past {}", short(commit))),
        };
    }
    Ok(Some(current))
}

/// Whether `checkout` may be fast-forwarded to `commit`: it is on `branch`
/// with no change to a tracked file. `Ok(None)` when it is already at
/// `commit`, `Ok(Some(head))` with its present head when the move is allowed,
/// and the reason when it is not.
pub fn can_fast_forward(
    env: &Env,
    checkout: &Path,
    branch: &str,
    commit: &str,
) -> Result<Option<String>, String> {
    let run = |rest: &[&str], allowed: &[i32]| {
        git(env, checkout, rest, allowed).map_err(|error| error.to_string())
    };
    let current = run(&["rev-parse", "HEAD"], &[])?.stdout.trim().to_string();
    if current == commit {
        return Ok(None);
    }
    let on = run(&["symbolic-ref", "--short", "--quiet", "HEAD"], &[1])
        .map(|output| output.stdout.trim().to_string())
        .unwrap_or_default();
    if on != branch {
        return Err(if on.is_empty() {
            format!("it is on no branch, not {branch}")
        } else {
            format!("it is on {on}, not {branch}")
        });
    }
    let status = run(&["status", "--porcelain", "--untracked-files=no"], &[])?;
    if !status.stdout.trim().is_empty() {
        return Err("it has changes to tracked files".into());
    }
    Ok(Some(current))
}

/// `git merge --ff-only` to `commit`; the reason is the first line of git's
/// refusal.
pub fn merge_ff_only(env: &Env, checkout: &Path, commit: &str) -> Result<(), String> {
    git(env, checkout, &["merge", "--ff-only", commit], &[])
        .map(|_| ())
        .map_err(|error| {
            error
                .to_string()
                .lines()
                .next()
                .unwrap_or("the merge was refused")
                .to_string()
        })
}
