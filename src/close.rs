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
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

pub(crate) use crate::calls::argv;
pub use crate::calls::{
    Env, Gc, HAND_PREFIX, ListedWorktree, call, call_json, can_fast_forward, commit_at,
    default_branch, find_city, forge, forge_branches, git, lasting_path, list_worktrees,
    listed_worktrees, merge_ff_only, meta, parent_of, real, remove_worktree, say, short, text,
    text_or_number,
};
use crate::hand::Stop;
use crate::litter::LITTER;
use crate::merged;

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
