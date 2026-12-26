//! `close sweep`: remove and close what merged work already left in the city
//! and its rigs.
//!
//! It reads the city once: its rigs, open sessions, open beads, and each
//! repository's default branch and branches on the forge. It then takes its
//! steps in order, each by the rule `close build` or `close hand` uses, and
//! each skipping what an earlier step handled:
//!
//! 1. the builds whose helper root records a confirmed merge, by `close build`'s
//!    steps;
//! 2. an item worktree whose task is closed and whose part records a merge;
//! 3. Gas City's own check of the convoys, and a part that records a merge and
//!    has no open bead beneath it;
//! 4. a closed hand's worktree and branch;
//! 5. any other clean worktree under a worktrees root whose head the default
//!    branch holds;
//! 6. a local branch no worktree holds whose tip the default branch holds;
//! 7. a forge branch whose head the default branch holds;
//! 8. a directory under a worktrees root that holds nothing but litter;
//! 9. the store processes of a scope that is no longer the city's or a rig's;
//! 10. the pack cache's unreferenced clones;
//! 11. each rig's checkout, brought level, and the litter's exclusion;
//! 12. what a closed change keeps under the environment's scratch directory and
//!     in the city's publish evidence.
//!
//! It never removes a worktree or a change's scratch that an open session or
//! an open bead names or that a process works in, or anything holding a commit
//! the default branch does not hold, and says what it left. A sweep runs for
//! minutes, so just before each removal of a worktree or directory it reads
//! the sessions, the open beads and the processes again, and asks again what
//! it judged of the tree; it leaves what was made since it began.
//! No step deletes a ref under `refs/weforge/replaced/`: such a ref keeps
//! history an owner's merge replaced, and is the Mayor's to delete.
//!
//! With `--dry-run` it prints `would-remove:`, `would-close:`,
//! `would-record:` and `would-move:` in place of the acting lines, and
//! `untracked:` for a session's litter that shows in a checkout, and changes
//! nothing.
//!
//! Exit 0 done; 1 a command it ran failed, after every later step has run, or
//! a read it needs failed before any change; 2 invalid arguments.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use serde_json::Value;

use super::build::{self, Confirmed};
use super::{
    Busy, Change, Env, Gc, HAND_PREFIX, Handled, Level, ListedWorktree, bring_level_mode,
    change_beyond_litter, commit_at, default_branch, delete_branch, find_city, forge,
    forge_branches, git, lasting_path, level_check, list_worktrees, meta, parent_of, real,
    remove_parked_refs, remove_worktree, say, short, text, text_or_number,
};
use crate::capacity::routes;
use crate::capacity::table;
use crate::forge::project::{self, Forge};
use crate::hand::Stop;
use crate::litter::{LITTER, only_litter};
use crate::merged;
use crate::policy::hands;
use crate::state;
use crate::wait::MERGED_COMMIT;
use crate::workspace;

/// The process table a sweep reads, `/proc` unless `WEFORGE_CLOSE_PROC` names
/// another directory laid out the same way (the tests fill it).
const PROC: &str = "WEFORGE_CLOSE_PROC";

/// The line that marks the litter's exclusion in a repository's own ignore file.
const MARKER: &str = "# weforge-close: a session's files";

/// Run the command; the status is its exit code.
pub fn run(dry: bool, city: Option<PathBuf>, env: &Env) -> i32 {
    match sweep(dry, city, env) {
        Ok(false) => 0,
        Ok(true) => 1,
        Err(Stop::Refused(message)) => {
            eprintln!("close sweep: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("close sweep: {message}");
            1
        }
    }
}

/// A repository the sweep reads: a rig's, the city's, or one that only holds
/// worktrees under the city's worktrees directory.
struct Repo {
    /// The rig, or `None` for the city and for a repository that is no rig.
    rig: Option<String>,
    path: PathBuf,
    /// Whether the sweep also removes its local and forge branches, and brings
    /// it level: a rig's or the city's.
    owned: bool,
    /// The forge's default branch and its head, or why the forge would not say.
    forge: Result<(String, String), String>,
    /// The forge's branches (name, head), or why the forge would not list them.
    branches: Result<Vec<(String, String)>, String>,
}

/// The listing of a scope's open beads.
const OPEN_BEADS: [&str; 6] = ["list", "--json", "-n", "0", "--status", Busy::OPEN_TASKS];

/// Why a path another removed while the sweep looked stays out of its acts.
const GONE: &str = "it is gone";

/// An open bead that records a merge: a part left open by `close build`.
struct OpenPart {
    rig: String,
    id: String,
    commit: String,
}

/// Beads in one rig's store that record `work_dir`, indexed once per rig by
/// exact `work_dir` string and by bead ID.
struct WorkDirTasks {
    by_dir: HashMap<String, Vec<Value>>,
    parent_by_id: HashMap<String, Option<String>>,
}

struct Sweep<'a> {
    env: &'a Env,
    city: PathBuf,
    dry: bool,
    handled: Handled,
    failed: Cell<bool>,
    repos: Vec<Repo>,
    /// The worktrees directories, by real path, each with its rig.
    roots: Vec<(PathBuf, Option<String>)>,
    /// The city's path and the paths `rig list` gives, by real path: the scopes
    /// whose store processes are rightly running.
    scopes: Vec<PathBuf>,
    /// Where open sessions and open beads work.
    busy: Busy,
    /// Open (open, in_progress, blocked, deferred) bead IDs and parents in each
    /// rig, read once in `read()` and reused to pass over builds whose convoy
    /// and part are no longer open and to attribute parked refs of open tasks.
    open_beads: HashMap<String, HashMap<String, Option<String>>>,
    /// `(rig, part)` of every confirmed merged build seen in step 1, so step 2
    /// still removes any leftover item worktree whose build was passed over.
    merged_parts: RefCell<HashSet<(String, String)>>,
    /// Cached `git worktree list --porcelain` per repository real path.
    listed_worktrees: RefCell<HashMap<PathBuf, Vec<ListedWorktree>>>,
    /// Cached `bd list --all --json -n 0 --has-metadata-key work_dir` per rig,
    /// read once on first need.
    work_dir_tasks: RefCell<HashMap<String, Result<WorkDirTasks, String>>>,
    /// Cached `paths_in_use()` for a dry run only; an acting run rereads `/proc`
    /// just before every removal.
    dry_used: RefCell<Option<Vec<PathBuf>>>,
    /// When the sweep began: a worktree made since is not its to remove.
    began: SystemTime,
    /// The directory of the hand command's start locks, where the city has a
    /// table that names one.
    records: Option<PathBuf>,
    open_parts: Vec<OpenPart>,
    /// The working directories the builds' helper roots record, by real path.
    artifact_roots: RefCell<Vec<PathBuf>>,
    /// The environment's scratch directory, where its configuration names one.
    scratch: Option<PathBuf>,
    /// Each slug a change's epic carries, and whether every epic carrying it is
    /// closed: an epic with no parent, in the city's scope or a rig's.
    changes: HashMap<String, bool>,
    /// The time the sweep is given (`WEFORGE_CLOSE_WITHIN`, in seconds) and
    /// the moment it runs out, for a caller that bounds it.
    within: Option<(u64, Instant)>,
    /// What the sweep began reading last, where it is bounded.
    last: RefCell<String>,
}

fn sweep(dry: bool, city: Option<PathBuf>, env: &Env) -> Result<bool, Stop> {
    let city = lasting_path(find_city(city, env)?)?;
    // Only under a policy does the hand command take the lock.
    let records = table::load(&city).ok().map(|table| table.dir(&city));
    let mut s = Sweep {
        env,
        city,
        dry,
        handled: Handled::default(),
        failed: Cell::new(false),
        repos: Vec::new(),
        roots: Vec::new(),
        scopes: Vec::new(),
        busy: Busy::default(),
        open_beads: HashMap::new(),
        merged_parts: RefCell::new(HashSet::new()),
        listed_worktrees: RefCell::new(HashMap::new()),
        work_dir_tasks: RefCell::new(HashMap::new()),
        dry_used: RefCell::new(None),
        began: SystemTime::now(),
        records,
        open_parts: Vec::new(),
        artifact_roots: RefCell::new(Vec::new()),
        scratch: None,
        changes: HashMap::new(),
        within: None,
        last: RefCell::new("nothing yet".into()),
    };
    if let Some(within) = env.get(OsStr::new("WEFORGE_CLOSE_WITHIN")) {
        let seconds = within
            .to_str()
            .and_then(|seconds| seconds.parse::<u64>().ok())
            .ok_or_else(|| Stop::Refused("WEFORGE_CLOSE_WITHIN is not whole seconds".into()))?;
        let at = Instant::now() + Duration::from_secs(seconds);
        crate::process::end_by(at);
        s.within = Some((seconds, at));
    }
    s.reading("the city, its rigs, sessions and open work")?;
    // A read that failed for the time is the time's to report.
    if let Err(error) = s.read() {
        s.in_time()?;
        return Err(error);
    }
    s.reading("the builds")?;
    s.builds();
    s.reading("the item worktrees")?;
    s.item_worktrees();
    s.reading("the convoys and parts")?;
    s.convoys_and_parts();
    s.reading("the hands")?;
    s.hands();
    s.reading("the other worktrees")?;
    s.other_worktrees();
    s.reading("the local branches")?;
    s.local_branches();
    s.reading("the forge branches")?;
    s.forge_branches();
    s.reading("the directories")?;
    s.directories();
    s.reading("the store processes")?;
    s.store_processes();
    s.reading("the pack cache")?;
    s.pack_cache();
    s.reading("the checkouts")?;
    s.checkouts();
    s.reading("the scratch")?;
    s.scratch();
    // A read cut short by the time leaves the outcome unknown.
    s.in_time()?;
    Ok(s.failed.get())
}

impl Sweep<'_> {
    /// Where the sweep is bounded, say on standard error what it reads next,
    /// so that a caller that kills it at its time knows where it was; and
    /// once its time has run out, stop with what it was reading then.
    fn reading(&self, what: &str) -> Result<(), Stop> {
        if self.within.is_none() {
            return Ok(());
        }
        self.in_time()?;
        eprintln!("reading: {what}");
        *self.last.borrow_mut() = what.to_string();
        Ok(())
    }

    /// Whether the sweep is within its time, where it is bounded; once out of
    /// it, the reason, with what it was reading then.
    fn in_time(&self) -> Result<(), Stop> {
        match self.within {
            Some((seconds, at)) if Instant::now() >= at => Err(Stop::Failed(format!(
                "out of time after {seconds}s, reading {}",
                self.last.borrow()
            ))),
            _ => Ok(()),
        }
    }

    fn fail(&self, step: &str, error: impl Display) {
        eprintln!("close sweep: {step}: {error}");
        self.failed.set(true);
    }

    /// `gc --city <city> ...` for the store of `rig`, or of the city.
    fn store<'b>(&'b self, rig: Option<&'b str>) -> Gc<'b> {
        Gc {
            env: self.env,
            city: &self.city,
            rig,
        }
    }

    // Reads.

    /// Everything the steps need, before any of them changes anything.
    fn read(&mut self) -> Result<(), Stop> {
        let listing = crate::rigs::listing_or(&self.city, || {
            self.store(None).json(&["rig", "list", "--json"])
        })?;
        for rig in listing["rigs"].as_array().into_iter().flatten() {
            if let Some(path) = text(rig, "path") {
                self.scopes.push(real(Path::new(path)));
            }
            if rig["hq"].as_bool() == Some(true) {
                continue;
            }
            let (Some(name), Some(path)) = (text(rig, "name"), text(rig, "path")) else {
                continue;
            };
            self.repos
                .push(Repo::new(Some(name.to_string()), path, true));
            self.add_root(&Path::new(path).join("worktrees"), Some(name));
        }
        let city = self.city.clone();
        self.scopes.push(real(&city));
        self.repos
            .push(Repo::new(None, &city.to_string_lossy(), true));
        self.add_root(&city.join(".gc/worktrees"), None);
        self.find_foreign_repositories();

        match workspace::scratch(self.env) {
            Ok(scratch) => self.scratch = scratch,
            Err(error) => self.fail("scratch", error),
        }

        let sessions = self.store(None).json(&["session", "list", "--json"])?;
        self.busy.add_sessions(&sessions, |_| false);
        self.add_hands(&sessions);

        let scopes: Vec<Option<String>> = self.repos.iter().map(|repo| repo.rig.clone()).collect();
        let mut seen = HashSet::new();
        for rig in scopes {
            if !seen.insert(rig.clone()) {
                continue;
            }
            let beads = self.store(rig.as_deref()).bd_json(&OPEN_BEADS)?;
            self.busy.add_tasks(&beads, |_| false);
            add_claims(&mut self.busy, &beads);
            self.add_live(&beads);
            if self.scratch.is_some() {
                let epics = self.store(rig.as_deref()).bd_json(&[
                    "list",
                    "--json",
                    "-n",
                    "0",
                    "--type",
                    "epic",
                    "--no-parent",
                    "--all",
                ])?;
                self.add_changes(&epics);
            }
            for bead in beads.as_array().into_iter().flatten() {
                if let (Some(rig), Some(id)) = (rig.as_deref(), text(bead, "id")) {
                    self.open_beads
                        .entry(rig.to_string())
                        .or_default()
                        .insert(id.to_string(), parent_of(bead));
                    if let Some(commit) = meta(bead, MERGED_COMMIT) {
                        self.open_parts.push(OpenPart {
                            rig: rig.to_string(),
                            id: id.to_string(),
                            commit: commit.to_string(),
                        });
                    }
                }
            }
        }

        for index in 0..self.repos.len() {
            let path = self.repos[index].path.clone();
            let read = default_branch(self.env, &path).map_err(|error| error.to_string());
            let branches = if self.repos[index].owned {
                forge_branches(self.env, &path).map_err(|error| error.to_string())
            } else {
                Ok(Vec::new())
            };
            if let Err(error) = &read {
                self.fail("forge", format!("{}: {error}", path.display()));
            }
            if let Err(error) = &branches {
                self.fail("forge", format!("{}: {error}", path.display()));
            }
            self.repos[index].forge = read;
            self.repos[index].branches = branches;
        }
        Ok(())
    }

    /// Record the slugs that the epics of `list` (`bd list --json`) carry, and
    /// whether each epic is closed. Only a label of a slug's shape is a slug
    /// ([`is_slug`]), so neither `member:<repo>` nor a one-word label is.
    fn add_changes(&mut self, list: &Value) {
        for epic in list.as_array().into_iter().flatten() {
            let closed = text(epic, "status") == Some("closed");
            for slug in slugs(epic) {
                let all = self.changes.entry(slug.to_string()).or_insert(true);
                *all &= closed;
            }
        }
    }

    /// Mark live each slug that an open bead of `list` carries, of any type: a
    /// part or a task still open keeps its change's scratch, whatever its
    /// epic says, and a publish under way, which records its slug before it
    /// writes its evidence, keeps that.
    fn add_live(&mut self, list: &Value) {
        for bead in list.as_array().into_iter().flatten() {
            for slug in slugs(bead).chain(meta(bead, "weforge.publish.slug")) {
                self.changes.insert(slug.to_string(), false);
            }
        }
    }

    /// Mark live the slug of each open hand session in `list` (`gc session
    /// list --json`), its alias less any rig and `weforge-method.`: a hand's
    /// scratch under its own slug is its own while it is open.
    fn add_hands(&mut self, list: &Value) {
        for session in list["sessions"].as_array().into_iter().flatten() {
            if session["closed"].as_bool() == Some(true) {
                continue;
            }
            let Some(alias) = text(session, "alias") else {
                continue;
            };
            let name = alias.rsplit('/').next().unwrap_or(alias);
            if let Some(slug) = name.strip_prefix(HAND_PREFIX).filter(|slug| is_slug(slug)) {
                self.changes.insert(slug.to_string(), false);
            }
        }
    }

    fn add_root(&mut self, root: &Path, rig: Option<&str>) {
        if let Ok(root) = fs::canonicalize(root)
            && root.is_dir()
            && !self.roots.iter().any(|(known, _)| *known == root)
        {
            self.roots.push((root, rig.map(String::from)));
        }
    }

    /// A worktree under the city's worktrees directory belongs to the
    /// repository its `.git` file names, which need not be a rig.
    fn find_foreign_repositories(&mut self) {
        let Ok(top) = fs::canonicalize(self.city.join(".gc/worktrees")) else {
            return;
        };
        let mut dirs: Vec<PathBuf> = children(&top);
        let nested: Vec<PathBuf> = dirs.iter().flat_map(|dir| children(dir)).collect();
        dirs.extend(nested);
        for dir in dirs {
            let Ok(file) = fs::read_to_string(dir.join(".git")) else {
                continue;
            };
            let Some(gitdir) = file.trim().strip_prefix("gitdir:").map(str::trim) else {
                continue;
            };
            // `<repo>/.git/worktrees/<name>`.
            let mut layout = Path::new(gitdir).ancestors().skip(1);
            let (Some(worktrees), Some(dot_git), Some(repo)) =
                (layout.next(), layout.next(), layout.next())
            else {
                continue;
            };
            if worktrees.file_name() != Some(OsStr::new("worktrees"))
                || dot_git.file_name() != Some(OsStr::new(".git"))
            {
                continue;
            }
            let repo = real(repo);
            if !self.repos.iter().any(|known| real(&known.path) == repo) {
                self.repos
                    .push(Repo::new(None, &repo.to_string_lossy(), false));
            }
        }
    }

    /// Every worktree git lists for `repo`, the main checkout first, read once
    /// per repository and reused across steps.
    fn repo_worktrees(&self, repo: &Path) -> Result<Vec<ListedWorktree>, Stop> {
        let key = real(repo);
        if let Some(cached) = self.listed_worktrees.borrow().get(&key) {
            return Ok(cached.clone());
        }
        let listed = list_worktrees(self.env, repo)?;
        self.listed_worktrees
            .borrow_mut()
            .insert(key, listed.clone());
        Ok(listed)
    }

    /// The linked worktrees git lists for `repo` that lie under a worktrees
    /// directory.
    fn worktrees(&self, repo: &Path) -> Result<Vec<ListedWorktree>, Stop> {
        Ok(self
            .repo_worktrees(repo)?
            .into_iter()
            .skip(1)
            .filter(|worktree| self.under_a_root(&worktree.path))
            .collect())
    }

    /// Remove a worktree already listed by git for `repo`, skipping a second
    /// `git worktree list` call; in a dry run say so and change nothing.
    fn remove_listed_worktree(&self, repo: &Path, path: &Path) -> Result<(), Stop> {
        if is_missing(path) {
            say(&format!("gone: worktree {}", path.display()));
            return Ok(());
        }
        self.handled.worktree(path);
        if self.dry {
            say(&format!("would-remove: worktree {}", path.display()));
            return Ok(());
        }
        remove_worktree(self.env, repo, path)?;
        say(&format!("removed: worktree {}", path.display()));
        Ok(())
    }

    /// Whether `id` is among the open beads of `rig` read at the start.
    fn is_open(&self, rig: &str, id: &str) -> bool {
        self.open_beads
            .get(rig)
            .is_some_and(|beads| beads.contains_key(id))
    }

    /// Whether any running process works in, holds open or names `path`. An
    /// acting run rereads `/proc` just before every removal; a dry run caches
    /// the first scan for the rest of the run.
    fn process_holds(&self, path: &Path) -> bool {
        if !self.dry {
            return held(&self.paths_in_use(), path);
        }
        let mut cached = self.dry_used.borrow_mut();
        let used = cached.get_or_insert_with(|| self.paths_in_use());
        held(used, path)
    }

    fn under_a_root(&self, path: &Path) -> bool {
        let path = real(path);
        self.roots
            .iter()
            .any(|(root, _)| path != *root && path.starts_with(root))
    }

    /// Why a worktree or directory must not be removed whatever else holds, if
    /// it must not: an open session or an open task works in it or below it.
    fn guard(&self, path: &Path) -> Option<&'static str> {
        self.busy.why(path)
    }

    /// Why `path`, which a rule would remove, must stay for what is true of
    /// it now: a session or an open bead names it, `still` finds that what
    /// the rule judged no longer holds, a process works in it, or it was made
    /// or changed since the sweep began. Asked just before each removal, since
    /// a sweep runs for minutes and a hand may start meanwhile.
    fn lately(
        &self,
        path: &Path,
        rig: Option<&str>,
        still: &dyn Fn() -> Result<bool, Stop>,
    ) -> Option<&'static str> {
        // The slow looks come first, so that what enters the path during them
        // is seen by the fast ones. A dry run removes nothing, so its
        // sessions, its beads and its judgement are its first.
        if !self.dry {
            if let Some(why) = self.named_now(path, rig) {
                return Some(why);
            }
            if fs::symlink_metadata(path)
                .is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
            {
                return Some(GONE);
            }
            match still() {
                Ok(true) => {}
                Ok(false) => return Some("it changed during this sweep"),
                Err(error) => {
                    self.fail(&format!("{}", path.display()), error);
                    return Some("it could not be read again");
                }
            }
        }
        if self.process_holds(path) {
            return Some("a process works in it");
        }
        // Git writes a worktree's `.git` file once, as it makes the worktree.
        // A directory with none has only its own time.
        let git = path.join(".git");
        if self.changed_since(&git) {
            return Some("it was made during this sweep");
        }
        if fs::symlink_metadata(&git).is_err() && self.changed_since(path) {
            return Some("it changed during this sweep");
        }
        None
    }

    /// Whether `path` itself was made or changed since the sweep began.
    fn changed_since(&self, path: &Path) -> bool {
        fs::symlink_metadata(path)
            .and_then(|metadata| metadata.modified())
            .is_ok_and(|changed| changed > self.began)
    }

    /// Why `path` is named now, reading the sessions, the city's open beads
    /// and `rig`'s again; a read that fails keeps it.
    fn named_now(&self, path: &Path, rig: Option<&str>) -> Option<&'static str> {
        let mut now = Busy::default();
        match self.store(None).json(&["session", "list", "--json"]) {
            Ok(sessions) => now.add_sessions(&sessions, |_| false),
            Err(error) => {
                self.fail("sessions", error);
                return Some("the open sessions could not be read again");
            }
        }
        for scope in std::iter::once(None).chain(rig.map(Some)) {
            match self.store(scope).bd_json(&OPEN_BEADS) {
                Ok(beads) => {
                    now.add_tasks(&beads, |_| false);
                    add_claims(&mut now, &beads);
                }
                Err(error) => {
                    self.fail("beads", error);
                    return Some("the open beads could not be read again");
                }
            }
        }
        now.why(path)
    }

    /// The locks `gc weforge-method hand` holds from before it makes a hand's
    /// worktree until its session is made, where `path` is a hand's: the
    /// city's hand of that name, and `rig`'s.
    fn start_locks(&self, rig: Option<&str>, path: &Path) -> Result<Vec<fs::File>, String> {
        let name = path.file_name().and_then(OsStr::to_str);
        let (false, Some(records), Some(name)) = (self.dry, &self.records, name) else {
            return Ok(Vec::new());
        };
        if !name.starts_with(HAND_PREFIX) {
            return Ok(Vec::new());
        }
        std::iter::once(name.to_string())
            .chain(rig.map(|rig| format!("{rig}/{name}")))
            .map(|alias| hands::session_lock(records, &alias))
            .collect()
    }

    /// Clear `path` for removal: the locks to hold while it is removed, or
    /// `None` when it stays, which is said here unless it was said already.
    /// `still` asks again what the rule judged of it.
    fn clear(
        &self,
        kind: &str,
        rig: Option<&str>,
        path: &Path,
        still: &dyn Fn() -> Result<bool, Stop>,
    ) -> Option<Vec<fs::File>> {
        if self.handled.has_left(path) {
            return None;
        }
        // The locks come first, so that a hand whose start they waited for is
        // among the sessions read after.
        let why = match self.start_locks(rig, path) {
            Ok(locks) => match self.lately(path, rig, still) {
                None => return Some(locks),
                Some(why) => why,
            },
            // A start or a close under way is no fault of the sweep's.
            Err(error) if error.ends_with(routes::HELD) => "its hand is starting or closing",
            Err(error) => {
                self.fail("start lock", error);
                "its start lock could not be taken"
            }
        };
        if why == GONE {
            say(&format!("gone: {kind} {}", path.display()));
        } else {
            say(&format!("left: {kind} {}: {why}", path.display()));
        }
        self.handled.leave(path);
        None
    }

    /// Clear a prunable worktree registration whose directory is gone: take its
    /// start locks and re-check sessions, beads, processes, and that the
    /// directory is still absent and the registration is still prunable.
    fn clear_prunable(&self, repo: &Repo, worktree: &ListedWorktree) -> Option<Vec<fs::File>> {
        let path = &worktree.path;
        if self.handled.has_left(path) {
            return None;
        }
        let rig = repo.rig.as_deref();
        let why = match self.start_locks(rig, path) {
            Ok(locks) => {
                let late = if !self.dry {
                    if let Some(why) = self.named_now(path, rig) {
                        Some(why)
                    } else if fs::symlink_metadata(path).is_ok() {
                        Some("it changed during this sweep")
                    } else {
                        match list_worktrees(self.env, &repo.path) {
                            Ok(listed) => match listed
                                .iter()
                                .skip(1)
                                .find(|entry| real(&entry.path) == real(path))
                            {
                                None => Some(GONE),
                                Some(entry) if entry.prunable && entry.head == worktree.head => {
                                    None
                                }
                                Some(_) => Some("it changed during this sweep"),
                            },
                            Err(error) => {
                                self.fail(&format!("{}", path.display()), error);
                                Some("it could not be read again")
                            }
                        }
                    }
                } else {
                    None
                };
                match late.or_else(|| self.process_holds(path).then_some("a process works in it")) {
                    None => return Some(locks),
                    Some(why) => why,
                }
            }
            Err(error) if error.ends_with(routes::HELD) => "its hand is starting or closing",
            Err(error) => {
                self.fail("start lock", error);
                "its start lock could not be taken"
            }
        };
        if why == GONE {
            say(&format!("gone: worktree {}", path.display()));
        } else {
            say(&format!("left: worktree {}: {why}", path.display()));
        }
        self.handled.leave(path);
        None
    }

    /// Whether a build's records tie the untracked `file` of a checkout to it:
    /// it lies under a working directory a helper root records, or a close of
    /// this run removes it.
    fn tied_to_a_build(&self, file: &Path) -> bool {
        let file = real(file);
        self.handled.has_report(&file)
            || self
                .artifact_roots
                .borrow()
                .iter()
                .any(|root| file.starts_with(root))
    }

    /// The rig repositories, each with its rig.
    fn rigs(&self) -> impl Iterator<Item = (&Repo, &str)> {
        self.repos
            .iter()
            .filter_map(|repo| Some((repo, repo.rig.as_deref()?)))
    }

    // 1. The builds.

    fn builds(&self) {
        for (repo, rig) in self.rigs() {
            let listing = self.store(Some(rig)).bd_json(&[
                "list",
                "--all",
                "--json",
                "-n",
                "0",
                "--metadata-field",
                "gc.kind=workflow",
            ]);
            let listing = match listing {
                Ok(listing) => listing,
                Err(error) => {
                    self.fail(&format!("builds of {rig}"), error);
                    continue;
                }
            };
            let roots: &[Value] = listing.as_array().map_or(&[], Vec::as_slice);
            let by_id: HashMap<&str, &Value> = roots
                .iter()
                .filter_map(|bead| Some((bead["id"].as_str()?, bead)))
                .collect();
            let real_repo = real(&repo.path);
            let mut confirmed = Vec::new();
            for root in roots {
                let Some(helper_id) = meta(root, "weforge.publish.helper_root") else {
                    continue;
                };
                // A helper root is a workflow root too, so the listing holds
                // it, records and all, and a read of its own is spent only on
                // one it lacks.
                let helper = match by_id.get(helper_id) {
                    Some(helper) => (*helper).clone(),
                    None => match self.store(Some(rig)).show(helper_id) {
                        Ok(helper) => helper,
                        Err(error) => {
                            self.fail(&format!("helper of {rig}"), error);
                            continue;
                        }
                    },
                };
                let merged = meta(&helper, "weforge.forge.merge.merged_commit").map(String::from);
                let published = meta(&helper, "gc.build.publish_status") == Some("published");
                let path = meta(&helper, "weforge.publish.repository")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| repo.path.clone());
                // A build under way names its reports too. A working directory
                // that is the checkout itself would name every file in it.
                if let Some(artifact) = meta(&helper, "weforge.publish.artifact_root") {
                    let artifact = real(Path::new(artifact));
                    if artifact != real(&path) {
                        self.artifact_roots.borrow_mut().push(artifact);
                    }
                }
                let Some(merged) = merged.filter(|_| published) else {
                    continue;
                };
                if let Some(part) = meta(&helper, "weforge.publish.part") {
                    self.merged_parts
                        .borrow_mut()
                        .insert((rig.to_string(), part.to_string()));
                }
                let label = text(root, "id").unwrap_or(helper_id).to_string();
                confirmed.push((label, helper, merged, path));
            }
            if confirmed.is_empty() {
                continue;
            }

            // Read once for the rig's repository what lets the sweep pass over
            // every confirmed build that has nothing left, without per-build
            // store or git calls: which merged commits HEAD already holds,
            // which tasks own any parked refs, whether any in-checkout artifact
            // directory still holds untracked files, whether any GitHub forge
            // branches remain, and which linked worktrees lie outside the
            // worktrees roots where step 2 looks.
            let same_repo = |path: &Path| real(path) == real_repo;
            let commits: Vec<&str> = confirmed
                .iter()
                .filter(|(_, _, _, path)| same_repo(path))
                .map(|(_, _, merged, _)| merged.as_str())
                .collect();
            let held_commits = batch_held_commits(self.env, &repo.path, &commits);
            let parked_tasks = parked_ref_tasks(self.env, &repo.path);
            let mut in_checkout_roots = Vec::new();
            let mut delivery_paths = HashSet::new();
            for (_, helper, _, path) in &confirmed {
                if !same_repo(path) {
                    continue;
                }
                if let Some(wt) = meta(helper, "weforge.publish.worktree") {
                    delivery_paths.insert(real(Path::new(wt)));
                }
                if let Some(artifact) = meta(helper, "weforge.publish.artifact_root")
                    && let Ok(metadata) = fs::symlink_metadata(artifact)
                    && !metadata.file_type().is_symlink()
                    && metadata.is_dir()
                {
                    let resolved = real(Path::new(artifact));
                    if resolved != real_repo && resolved.starts_with(&real_repo) {
                        in_checkout_roots.push(resolved);
                    }
                }
            }
            let dirty_reports = batch_dirty_reports(self.env, &repo.path, &in_checkout_roots);
            let has_forge_branches =
                matches!(project::resolve(&repo.path, None), Ok(Forge::GitHub))
                    && !matches!(&repo.branches, Ok(branches) if branches.is_empty());
            let outside_worktrees: Result<Vec<PathBuf>, ()> = match self.repo_worktrees(&repo.path)
            {
                Ok(listed) => Ok(listed
                    .iter()
                    .skip(1)
                    .filter(|wt| {
                        !self.under_a_root(&wt.path)
                            && !is_missing(&wt.path)
                            && !delivery_paths.contains(&real(&wt.path))
                    })
                    .map(|wt| wt.path.clone())
                    .collect()),
                Err(_) => Err(()),
            };
            let mut parked_scope: Option<(HashSet<String>, bool)> = None;
            let mut outside_scope: Option<(HashSet<String>, bool)> = None;

            for (label, helper, merged, path) in &confirmed {
                let on_rig_repo = same_repo(path);
                let part = meta(helper, "weforge.publish.part");
                let mut nothing_left = on_rig_repo
                    && repo.forge.is_ok()
                    && held_commits
                        .as_ref()
                        .is_some_and(|held| held.contains(merged))
                    && meta(helper, "weforge.publish.worktree")
                        .is_none_or(|wt| is_missing(Path::new(wt)))
                    && !(has_forge_branches
                        && text_or_number(&helper["metadata"]["weforge.forge.propose.id"])
                            .is_some())
                    && meta(helper, "weforge.publish.convoy")
                        .is_none_or(|convoy| !self.is_open(rig, convoy))
                    && part.is_none_or(|part| !self.is_open(rig, part))
                    && artifact_is_clean(
                        meta(helper, "weforge.publish.artifact_root"),
                        &real_repo,
                        dirty_reports.as_deref(),
                    );
                if nothing_left {
                    let (parts, unknown) = parked_scope
                        .get_or_insert_with(|| self.parked_ref_parts(rig, parked_tasks.as_deref()));
                    nothing_left = part_clear(parts, *unknown, part);
                }
                if nothing_left {
                    let (parts, unknown) = outside_scope.get_or_insert_with(|| {
                        self.outside_worktree_parts(rig, outside_worktrees.as_deref())
                    });
                    nothing_left = part_clear(parts, *unknown, part);
                }
                if nothing_left {
                    continue;
                }
                // Out of time, the builds stop here, and the next step says so.
                if self
                    .reading(&format!("the build {label} of {rig}"))
                    .is_err()
                {
                    return;
                }
                // The forge's default branch, read once for the repository at
                // the start, serves each of its builds.
                let default_branch = repo
                    .forge
                    .as_ref()
                    .ok()
                    .filter(|_| on_rig_repo)
                    .map(|(branch, _)| branch.as_str());
                let failed = build::close_confirmed(&Confirmed {
                    env: self.env,
                    city: &self.city,
                    rig,
                    repo: path,
                    helper,
                    merged,
                    default_branch,
                    dry: self.dry,
                    handled: &self.handled,
                    // A build asks just before each removal.
                    guard: &|path| {
                        self.guard(path)
                            .or_else(|| self.lately(path, Some(rig), &|| Ok(true)))
                    },
                });
                if failed {
                    self.failed.set(true);
                }
            }
        }
    }

    // 2. An item worktree of a closed task of a merged part.

    fn item_worktrees(&self) {
        for (repo, rig) in self.rigs() {
            let worktrees = match self.worktrees(&repo.path) {
                Ok(worktrees) => worktrees,
                Err(error) => {
                    self.fail(&format!("worktrees of {}", repo.path.display()), error);
                    continue;
                }
            };
            for worktree in worktrees {
                if worktree.prunable
                    || is_missing(&worktree.path)
                    || self.handled.has_worktree(&worktree.path)
                    || self.handled.has_left(&worktree.path)
                    || self.guard(&worktree.path).is_some()
                {
                    continue;
                }
                match self.merged_task_of(rig, &worktree.path) {
                    Ok(Some(task)) => {
                        // It goes whatever its tree holds, so nothing of
                        // the tree is asked again.
                        let Some(_held) =
                            self.clear("worktree", Some(rig), &worktree.path, &|| Ok(true))
                        else {
                            continue;
                        };
                        if let Err(error) = self.remove_item(repo, &worktree, &task) {
                            self.fail(&format!("worktree {}", worktree.path.display()), error);
                        }
                    }
                    Ok(None) => {}
                    Err(error) => {
                        self.fail(&format!("task of {}", worktree.path.display()), error);
                        self.handled.leave(&worktree.path);
                    }
                }
            }
        }
    }

    /// Read and cache every bead in `rig`'s store that records `work_dir`,
    /// once per rig on first need.
    fn load_work_dir_tasks(&self, rig: &str) {
        if self.work_dir_tasks.borrow().contains_key(rig) {
            return;
        }
        let read = self
            .store(Some(rig))
            .bd_json(&[
                "list",
                "--all",
                "--json",
                "-n",
                "0",
                "--has-metadata-key",
                "work_dir",
            ])
            .map(|beads| index_work_dir_tasks(&beads))
            .map_err(|error| error.to_string());
        self.work_dir_tasks
            .borrow_mut()
            .insert(rig.to_string(), read);
    }

    /// Every bead in `rig`'s store whose `work_dir` matches `path` exactly.
    fn tasks_in(&self, rig: &str, path: &Path) -> Result<Vec<Value>, Stop> {
        self.load_work_dir_tasks(rig);
        let cache = self.work_dir_tasks.borrow();
        let index = cache
            .get(rig)
            .expect("loaded")
            .as_ref()
            .map_err(|error| Stop::Failed(error.clone()))?;
        let key = path.display().to_string();
        Ok(index.by_dir.get(&key).cloned().unwrap_or_default())
    }

    /// The parent of `id` from `rig`'s cached `work_dir` listing, if present.
    fn work_dir_parent(&self, rig: &str, id: &str) -> Option<String> {
        self.load_work_dir_tasks(rig);
        self.work_dir_tasks
            .borrow()
            .get(rig)?
            .as_ref()
            .ok()?
            .parent_by_id
            .get(id)?
            .clone()
    }

    /// The parts that own any linked worktree in `outside`, resolved from the
    /// rig's single `work_dir` listing. The flag is true when the worktrees or
    /// a task's owner could not be determined, so the caller falls back
    /// conservatively.
    fn outside_worktree_parts(
        &self,
        rig: &str,
        outside: Result<&[PathBuf], &()>,
    ) -> (HashSet<String>, bool) {
        let Ok(paths) = outside else {
            return (HashSet::new(), true);
        };
        let mut parts = HashSet::new();
        for path in paths {
            let Ok(tasks) = self.tasks_in(rig, path) else {
                return (parts, true);
            };
            for task in &tasks {
                match parent_of(task) {
                    Some(part) => {
                        parts.insert(part);
                    }
                    None => return (parts, true),
                }
            }
        }
        (parts, false)
    }

    /// The parts that own any task with a parked ref in `tasks`, using open
    /// beads and the rig's `work_dir` listing before falling back to `show`.
    /// The flag is true when the refs or a task's owner could not be
    /// determined.
    fn parked_ref_parts(
        &self,
        rig: &str,
        tasks: Result<&[String], &()>,
    ) -> (HashSet<String>, bool) {
        let Ok(tasks) = tasks else {
            return (HashSet::new(), true);
        };
        let mut parts = HashSet::new();
        for task in tasks {
            if let Some(part) = self
                .open_beads
                .get(rig)
                .and_then(|open| open.get(task.as_str()))
                .and_then(Option::as_ref)
                .cloned()
                .or_else(|| self.work_dir_parent(rig, task))
            {
                parts.insert(part);
                continue;
            }
            let Ok(bead) = self.store(Some(rig)).show(task) else {
                return (parts, true);
            };
            match parent_of(&bead) {
                Some(part) => {
                    parts.insert(part);
                }
                None => return (parts, true),
            }
        }
        (parts, false)
    }

    /// The ID of the closed task whose `work_dir` is `path`, when its part
    /// records a merge.
    fn merged_task_of(&self, rig: &str, path: &Path) -> Result<Option<String>, Stop> {
        let tasks = self.tasks_in(rig, path)?;
        if tasks.is_empty()
            || tasks
                .iter()
                .any(|task| task["status"].as_str() != Some("closed"))
        {
            return Ok(None);
        }
        let merged_parts = self.merged_parts.borrow();
        for task in &tasks {
            let Some(parent) = parent_of(task) else {
                continue;
            };
            if merged_parts.contains(&(rig.to_string(), parent.clone())) {
                return Ok(text(task, "id").map(String::from));
            }
            let part = self.store(Some(rig)).show(&parent)?;
            let merged = meta(&part, MERGED_COMMIT).is_some()
                || text(&part, "close_reason")
                    .is_some_and(|reason| reason.starts_with("Merged as "));
            if merged {
                return Ok(text(task, "id").map(String::from));
            }
        }
        Ok(None)
    }

    fn remove_item(&self, repo: &Repo, worktree: &ListedWorktree, task: &str) -> Result<(), Stop> {
        self.remove_listed_worktree(&repo.path, &worktree.path)?;
        remove_parked_refs(self.env, &repo.path, task, self.dry)
    }

    // 3. The convoys and the parts.

    fn convoys_and_parts(&self) {
        for (_, rig) in self.rigs() {
            // Gas City's own check closes the convoys it can prove finished,
            // so a dry run leaves it out: it has no mode that only reads.
            if !self.dry {
                match self.store(None).call(&["convoy", "--rig", rig, "check"]) {
                    Ok(output) => {
                        for id in output
                            .stdout
                            .lines()
                            .filter_map(|line| line.strip_prefix("Auto-closed convoy "))
                            .filter_map(|rest| rest.split_whitespace().next())
                        {
                            say(&format!("closed: convoy {id}"));
                        }
                    }
                    Err(error) => self.fail(&format!("convoy check of {rig}"), error),
                }
            }
            for part in self.open_parts.iter().filter(|part| part.rig == rig) {
                if self.handled.has_part(&part.id) {
                    continue;
                }
                if let Err(error) = self.finish_part(part) {
                    self.fail(&format!("part {}", part.id), error);
                }
            }
        }
    }

    /// Close a part that records a merge when no bead beneath it is open.
    fn finish_part(&self, part: &OpenPart) -> Result<(), Stop> {
        if self.store(Some(&part.rig)).has_open_child(&part.id)? {
            return Ok(());
        }
        if self.dry {
            say(&format!("would-close: part {}", part.id));
            return Ok(());
        }
        let reason = format!("Merged as {}", part.commit);
        self.store(None).call(&[
            "bd", "--rig", &part.rig, "close", &part.id, "--reason", &reason,
        ])?;
        say(&format!("closed: part {}", part.id));
        Ok(())
    }

    // 4. A closed hand's worktree.

    fn hands(&self) {
        for repo in self.repos.iter().filter(|repo| repo.owned) {
            let Ok((_, head)) = &repo.forge else {
                continue;
            };
            let worktrees = match self.worktrees(&repo.path) {
                Ok(worktrees) => worktrees,
                Err(error) => {
                    self.fail(&format!("worktrees of {}", repo.path.display()), error);
                    continue;
                }
            };
            for worktree in worktrees {
                if worktree.prunable || is_missing(&worktree.path) {
                    continue;
                }
                let hand = worktree
                    .path
                    .file_name()
                    .and_then(OsStr::to_str)
                    .is_some_and(|name| name.starts_with(HAND_PREFIX));
                let Some(branch) = worktree.branch.as_deref().filter(|_| hand) else {
                    continue;
                };
                if self.handled.has_worktree(&worktree.path)
                    || self.handled.has_left(&worktree.path)
                    || self.guard(&worktree.path).is_some()
                {
                    continue;
                }
                let reference = format!("refs/heads/{branch}");
                let tip = || commit_at(self.env, &repo.path, &reference);
                // Merged by `close hand`'s rule: the branch's tip is on the
                // default branch, and the worktree holds that tip and no change.
                let merged = tip().is_ok_and(|tip| tip.as_deref() == Some(&worktree.head))
                    && merged::holds(self.env, &repo.path, head, &worktree.head);
                if !merged {
                    continue;
                }
                match self.changes(&worktree.path) {
                    Ok(None) => {}
                    Ok(Some(why)) => {
                        say(&format!(
                            "left: worktree {}: {why}",
                            worktree.path.display()
                        ));
                        self.handled.leave(&worktree.path);
                        continue;
                    }
                    Err(error) => {
                        self.fail(&format!("worktree {}", worktree.path.display()), error);
                        self.handled.leave(&worktree.path);
                        continue;
                    }
                }
                let still =
                    || Ok(tip()?.as_deref() == Some(&worktree.head) && self.as_listed(&worktree)?);
                let Some(_held) =
                    self.clear("worktree", repo.rig.as_deref(), &worktree.path, &still)
                else {
                    continue;
                };
                let result = self
                    .remove_listed_worktree(&repo.path, &worktree.path)
                    .and_then(|()| self.remove_branch(&repo.path, branch));
                if let Err(error) = result {
                    self.fail(&format!("hand {}", worktree.path.display()), error);
                }
            }
        }
    }

    fn remove_branch(&self, repo: &Path, branch: &str) -> Result<(), Stop> {
        delete_branch(self.env, repo, branch, self.dry, Some(&self.handled))
    }

    /// Whether the worktree holds no change to a tracked file and no untracked
    /// file but a session's litter, by `close hand`'s rule; otherwise what it
    /// holds.
    fn changes(&self, worktree: &Path) -> Result<Option<String>, Stop> {
        Ok(
            change_beyond_litter(self.env, worktree)?.map(|change| match change {
                Change::Tracked(entry) => format!(
                    "it has a change to a tracked file, {}",
                    entry.get(3..).unwrap_or(&entry)
                ),
                Change::Untracked(path) => format!("it has an untracked file, {path}"),
            }),
        )
    }

    fn unchanged(&self, worktree: &Path) -> Result<bool, Stop> {
        Ok(self.changes(worktree)?.is_none())
    }

    /// Whether `worktree` still holds the head it was listed with and no
    /// change.
    fn as_listed(&self, worktree: &ListedWorktree) -> Result<bool, Stop> {
        let head = commit_at(self.env, &worktree.path, "HEAD")?;
        Ok(head.as_deref() == Some(&worktree.head) && self.unchanged(&worktree.path)?)
    }

    // 5. Any other worktree under a worktrees root.

    fn other_worktrees(&self) {
        for repo in &self.repos {
            let worktrees = match self.worktrees(&repo.path) {
                Ok(worktrees) => worktrees,
                Err(error) => {
                    self.fail(&format!("worktrees of {}", repo.path.display()), error);
                    continue;
                }
            };
            for worktree in worktrees {
                if self.handled.has_worktree(&worktree.path)
                    || self.handled.has_left(&worktree.path)
                {
                    continue;
                }
                let path = worktree.path.display();
                if let Some(why) = self.guard(&worktree.path) {
                    say(&format!("left: worktree {path}: {why}"));
                    continue;
                }
                if worktree.prunable || is_missing(&worktree.path) {
                    self.missing_worktree(repo, &worktree);
                    continue;
                }
                let Ok((_, head)) = &repo.forge else {
                    say(&format!(
                        "left: worktree {path}: the forge's default branch is unknown"
                    ));
                    continue;
                };
                if !merged::holds(self.env, &repo.path, head, &worktree.head) {
                    say(&format!(
                        "left: worktree {path}: its head {} is not on the default branch",
                        short(&worktree.head)
                    ));
                    continue;
                }
                match self.changes(&worktree.path) {
                    Ok(None) => {}
                    Ok(Some(why)) => {
                        say(&format!("left: worktree {path}: {why}"));
                        continue;
                    }
                    Err(error) => {
                        self.fail(&format!("worktree {path}"), error);
                        continue;
                    }
                }
                let still = || self.as_listed(&worktree);
                let Some(_held) =
                    self.clear("worktree", repo.rig.as_deref(), &worktree.path, &still)
                else {
                    continue;
                };
                if let Err(error) = self.remove_listed_worktree(&repo.path, &worktree.path) {
                    self.fail(&format!("worktree {path}"), error);
                }
            }
        }
    }

    /// One worktree registration whose directory is gone: prune it when git
    /// marks it prunable and its head is on the default branch (or unborn),
    /// else leave it with its reason so the rest of the sweep goes on.
    fn missing_worktree(&self, repo: &Repo, worktree: &ListedWorktree) {
        let path = worktree.path.display();
        if !worktree.prunable {
            say(&format!("left: worktree {path}: its directory is gone"));
            self.handled.leave(&worktree.path);
            return;
        }
        let Ok((_, head)) = &repo.forge else {
            say(&format!(
                "left: worktree {path}: the forge's default branch is unknown"
            ));
            self.handled.leave(&worktree.path);
            return;
        };
        let has_commit =
            !worktree.head.is_empty() && !worktree.head.bytes().all(|byte| byte == b'0');
        if has_commit && !merged::holds(self.env, &repo.path, head, &worktree.head) {
            say(&format!(
                "left: worktree {path}: its head {} is not on the default branch",
                short(&worktree.head)
            ));
            self.handled.leave(&worktree.path);
            return;
        }
        let Some(_held) = self.clear_prunable(repo, worktree) else {
            return;
        };
        self.handled.worktree(&worktree.path);
        if self.dry {
            say(&format!("would-remove: worktree {path}"));
            return;
        }
        match remove_worktree(self.env, &repo.path, &worktree.path) {
            Ok(()) => say(&format!("removed: worktree {path}")),
            Err(error) => self.fail(&format!("worktree {path}"), error),
        }
    }

    // 6. Local branches.

    fn local_branches(&self) {
        for repo in self.repos.iter().filter(|repo| repo.owned) {
            let Ok((default, head)) = &repo.forge else {
                continue;
            };
            if let Err(error) = self.local_branches_of(repo, default, head) {
                self.fail(&format!("branches of {}", repo.path.display()), error);
            }
        }
    }

    fn local_branches_of(&self, repo: &Repo, default: &str, head: &str) -> Result<(), Stop> {
        let mut held: HashSet<String> = HashSet::new();
        // The main checkout holds its branch; so does each worktree left.
        let mut listed = self.repo_worktrees(&repo.path)?.into_iter();
        if let Some(main) = listed.next()
            && let Some(branch) = main.branch
        {
            held.insert(branch);
        }
        for worktree in listed {
            if self.handled.has_worktree(&worktree.path) {
                continue;
            }
            if let Some(branch) = worktree.branch {
                held.insert(branch);
            }
        }
        let listing = git(
            self.env,
            &repo.path,
            &[
                "for-each-ref",
                "--format=%(refname) %(objectname)",
                "refs/heads",
            ],
            &[],
        )?;
        for line in listing.stdout.lines() {
            let Some((name, tip)) = line.split_once(' ') else {
                continue;
            };
            let Some(branch) = name.strip_prefix("refs/heads/") else {
                continue;
            };
            if branch == default
                || held.contains(branch)
                || self.handled.has_branch(&repo.path, branch)
            {
                continue;
            }
            if !merged::holds(self.env, &repo.path, head, tip) {
                say(&format!(
                    "left: branch {branch}: its tip {} is not on the default branch",
                    short(tip)
                ));
                continue;
            }
            // A branch that will not go does not keep the repository's others.
            if let Err(error) = self.remove_branch(&repo.path, branch) {
                self.fail(&format!("branch {branch}"), error);
            }
        }
        Ok(())
    }

    // 7. Forge branches.

    fn forge_branches(&self) {
        for repo in self.repos.iter().filter(|repo| repo.owned) {
            let (Ok((_, head)), Ok(branches)) = (&repo.forge, &repo.branches) else {
                continue;
            };
            for (name, tip) in branches {
                // A build's close has said what became of it.
                if self.handled.has_forge_branch(&repo.path, name) {
                    continue;
                }
                if !merged::holds(self.env, &repo.path, head, tip) {
                    say(&format!(
                        "left: forge-branch {name}: its head {} is not on the default branch",
                        short(tip)
                    ));
                    continue;
                }
                if self.dry {
                    say(&format!("would-remove: forge-branch {name}"));
                    continue;
                }
                let reference = format!("refs/heads/{name}");
                let removed = forge(
                    self.env,
                    &repo.path,
                    &["delete-ref", &reference, "--lease", tip],
                );
                match removed {
                    Ok(_) => say(&format!("removed: forge-branch {name}")),
                    Err(error) => self.fail(&format!("forge-branch {name}"), error),
                }
            }
        }
    }

    // 8. Directories.

    fn directories(&self) {
        // Every worktree git lists, and every directory a repository's
        // `worktrees` link names, is somebody's.
        let mut listed: HashSet<PathBuf> = HashSet::new();
        for repo in &self.repos {
            match self.repo_worktrees(&repo.path) {
                Ok(worktrees) => listed.extend(
                    worktrees
                        .into_iter()
                        .map(|worktree| real(&worktree.path))
                        .filter(|path| !self.handled.has_worktree(path)),
                ),
                Err(error) => {
                    self.fail(&format!("worktrees of {}", repo.path.display()), error);
                    return;
                }
            }
        }
        let named: HashSet<&PathBuf> = self.roots.iter().map(|(root, _)| root).collect();
        for (root, rig) in &self.roots {
            for dir in children(root) {
                let path = real(&dir);
                let metadata = fs::symlink_metadata(&dir);
                // A directory that holds a worktree git lists is that
                // worktree's to account for.
                if metadata.map(|m| !m.is_dir()).unwrap_or(true)
                    || listed.iter().any(|worktree| worktree.starts_with(&path))
                    || named.contains(&path)
                    || self.handled.has_worktree(&path)
                    || self.handled.has_left(&path)
                {
                    continue;
                }
                if let Some(why) = self.guard(&path) {
                    say(&format!("left: directory {}: {why}", dir.display()));
                    continue;
                }
                match only_litter(&path) {
                    Ok(true) => {}
                    Ok(false) => {
                        say(&format!(
                            "left: directory {}: {}",
                            dir.display(),
                            self.why_a_directory_stays(&dir, &path)
                        ));
                        continue;
                    }
                    Err(error) => {
                        self.fail(&format!("directory {}", dir.display()), error);
                        continue;
                    }
                }
                let still = || {
                    only_litter(&path)
                        .map_err(|error| Stop::Failed(format!("{}: {error}", path.display())))
                };
                let Some(_held) = self.clear("directory", rig.as_deref(), &dir, &still) else {
                    continue;
                };
                if self.dry {
                    say(&format!("would-remove: directory {}", dir.display()));
                    continue;
                }
                match fs::remove_dir_all(&path) {
                    Ok(()) => say(&format!("removed: directory {}", dir.display())),
                    Err(error) => self.fail(&format!("directory {}", dir.display()), error),
                }
            }
        }
    }

    /// Why a directory under a worktrees root that git does not list holds
    /// more than litter.
    fn why_a_directory_stays(&self, dir: &Path, real_path: &Path) -> &'static str {
        if self
            .artifact_roots
            .borrow()
            .iter()
            .any(|root| root == real_path)
        {
            "a build's records name it as its working directory"
        } else if dir.join(".git").is_file() {
            "its .git names a path git does not list"
        } else {
            "it holds more than a session's litter"
        }
    }

    // 9. Store processes of a scope that is gone.

    fn store_processes(&self) {
        let roots = self.removed_scopes();
        if roots.is_empty() {
            return;
        }
        let mut table: Vec<(i32, Vec<String>)> = self
            .processes()
            .into_iter()
            .map(|(pid, entry)| (pid, arguments(&entry)))
            .collect();
        table.sort_by_key(|(pid, _)| *pid);
        for root in &roots {
            let root = root.to_string_lossy().trim_end_matches('/').to_string();
            let mut restarters = Vec::new();
            let mut servers = Vec::new();
            for (pid, argv) in &table {
                if restarts(argv, &root) {
                    restarters.push(*pid);
                } else if serves(argv, &root) {
                    servers.push(*pid);
                }
            }
            for pid in restarters.into_iter().chain(servers) {
                if self.dry {
                    say(&format!("would-remove: store-process {pid} {root}"));
                    continue;
                }
                // SAFETY: `kill` takes a process ID and a signal number.
                let status = unsafe { libc::kill(pid, libc::SIGTERM) };
                if status == 0 {
                    say(&format!("removed: store-process {pid} {root}"));
                    continue;
                }
                // A process that stopped after the table was read, as a server
                // does when its restarter is signalled first, is already gone.
                let error = std::io::Error::last_os_error();
                if error.raw_os_error() == Some(libc::ESRCH) {
                    say(&format!("gone: store-process {pid} {root}"));
                } else {
                    self.fail(&format!("store-process {pid}"), error);
                }
            }
        }
    }

    /// The scopes the city's ownership journal names that are neither the
    /// city nor a rig.
    fn removed_scopes(&self) -> Vec<PathBuf> {
        let Ok(journal) = fs::read_to_string(self.city.join(".gc/scope-ownership.json")) else {
            return Vec::new();
        };
        let Ok(journal) = serde_json::from_str::<Value>(&journal) else {
            self.fail("scope-ownership.json", "it is not JSON");
            return Vec::new();
        };
        let mut roots = Vec::new();
        for entry in journal["scopes"]
            .as_object()
            .into_iter()
            .flat_map(|scopes| scopes.values())
        {
            let Some(path) = text(entry, "scope_path") else {
                continue;
            };
            let path = PathBuf::from(path);
            if !self.scopes.contains(&real(&path)) && !roots.contains(&path) {
                roots.push(path);
            }
        }
        roots
    }

    /// Each process's ID and its directory in the process table.
    fn processes(&self) -> Vec<(i32, PathBuf)> {
        let proc = self
            .env
            .get(OsStr::new(PROC))
            .map_or_else(|| PathBuf::from("/proc"), PathBuf::from);
        children(&proc)
            .into_iter()
            .filter_map(|entry| {
                let pid = entry.file_name()?.to_str()?.parse().ok()?;
                Some((pid, entry))
            })
            .collect()
    }

    // 10. The pack cache.

    fn pack_cache(&self) {
        let mut rest = vec!["import", "prune"];
        if !self.dry {
            rest.push("--apply");
        }
        let output = match self.store(None).call(&rest) {
            Ok(output) => output,
            Err(error) => return self.fail("pack cache", error),
        };
        let verb = if self.dry { "would-remove" } else { "removed" };
        for clone in output
            .stdout
            .lines()
            .filter(|line| line.starts_with("  "))
            .filter_map(|line| line.split_whitespace().next())
        {
            say(&format!("{verb}: pack-clone {clone}"));
        }
    }

    // 11. The checkouts, level, and the litter's exclusion.

    fn checkouts(&self) {
        for repo in self.repos.iter().filter(|repo| repo.owned) {
            if !self.dry
                && let Err(error) = self.write_exclusion(&repo.path)
            {
                self.fail(&format!("exclusion of {}", repo.path.display()), error);
            }
            if repo.rig.is_some() {
                self.level(repo);
            }
            if let Err(error) = self.untracked(repo) {
                self.fail(&format!("status of {}", repo.path.display()), error);
            }
        }
    }

    fn level(&self, repo: &Repo) {
        let Ok((branch, head)) = &repo.forge else {
            return;
        };
        if !self.dry {
            return bring_level_mode(self.env, &repo.path, branch, head, Level::Head, false, None);
        }
        if self.handled.has_moved(&repo.path) {
            return;
        }
        match level_check(self.env, &repo.path, branch, head, Level::Head) {
            Ok(Some(_)) => say(&format!(
                "left: checkout {}: behind {}",
                repo.path.display(),
                short(head)
            )),
            Ok(None) => {}
            Err(why) => say(&format!("left: checkout {}: {why}", repo.path.display())),
        }
    }

    /// Record the litter's exclusion in the repository's own ignore file,
    /// adding the marker and any name that is missing.
    fn write_exclusion(&self, repo: &Path) -> Result<(), Stop> {
        let common = git(self.env, repo, &["rev-parse", "--git-common-dir"], &[])?;
        let common = PathBuf::from(common.stdout.trim());
        let common = if common.is_absolute() {
            common
        } else {
            repo.join(common)
        };
        let file = common.join("info/exclude");
        let current = fs::read_to_string(&file).unwrap_or_default();
        let has_marker = current.lines().any(|line| line == MARKER);
        let missing: Vec<String> = LITTER
            .iter()
            .map(|name| format!("/{name}/"))
            .filter(|entry| !current.lines().any(|line| line == entry))
            .collect();
        if has_marker && missing.is_empty() {
            return Ok(());
        }
        let mut block = String::new();
        if !current.is_empty() && !current.ends_with('\n') {
            block.push('\n');
        }
        if !has_marker {
            block.push_str(MARKER);
            block.push('\n');
        }
        for entry in missing {
            block.push_str(&entry);
            block.push('\n');
        }
        let failed = |error: std::io::Error| Stop::Failed(format!("{}: {error}", file.display()));
        fs::create_dir_all(file.parent().unwrap_or(&common)).map_err(failed)?;
        fs::write(&file, format!("{current}{block}")).map_err(failed)?;
        say(&format!("recorded: exclude {}", file.display()));
        Ok(())
    }

    /// A session's litter that shows in a checkout (a dry run, or an exclusion
    /// that did not take), and each untracked file of a rig's checkout that no
    /// build names.
    fn untracked(&self, repo: &Repo) -> Result<(), Stop> {
        let status = git(
            self.env,
            &repo.path,
            &["status", "--porcelain", "-z", "--untracked-files=all"],
            &[],
        )?;
        for entry in status.stdout.split('\0') {
            let Some(path) = entry.strip_prefix("?? ") else {
                continue;
            };
            let top = path.split('/').next().unwrap_or(path);
            if LITTER.contains(&top) {
                say(&format!("untracked: {} {path}", repo.path.display()));
            } else if repo.rig.is_some() && top != "worktrees" {
                let file = repo.path.join(path);
                if !self.tied_to_a_build(&file) {
                    say(&format!(
                        "left: report {}: no build names it",
                        file.display()
                    ));
                }
            }
        }
        Ok(())
    }

    // 12. A closed change's scratch.

    /// Remove each entry directly under the scratch directory, and under the
    /// publish evidence, whose text `push` has committed, that a closed
    /// change owns: its name is the change's slug, or the slug and a suffix
    /// set apart by `-` or `.`, the longest slug that matches owning it, and
    /// every epic carrying that slug is closed. An entry an open session or
    /// an open task names, that a process works in or names, or that changed
    /// since the sweep began, as when a publish begins meanwhile, is left.
    fn scratch(&self) {
        let Some(dir) = &self.scratch else {
            return;
        };
        let mut used: Option<Vec<PathBuf>> = None;
        let evidence = children(&state::evidence_root(&self.city));
        for entry in children(dir).into_iter().chain(evidence) {
            let Some(name) = entry.file_name().and_then(OsStr::to_str) else {
                continue;
            };
            let Some(slug) = owner(name, &self.changes) else {
                continue;
            };
            if !self.changes[slug] {
                continue;
            }
            if let Some(why) = self.guard(&entry) {
                say(&format!("left: scratch {}: {why}", entry.display()));
                continue;
            }
            if self.dry {
                if self.process_holds(&entry) {
                    say(&format!(
                        "left: scratch {}: a process works in it",
                        entry.display()
                    ));
                    continue;
                }
            } else if held(used.get_or_insert_with(|| self.paths_in_use()), &entry) {
                say(&format!(
                    "left: scratch {}: a process works in it",
                    entry.display()
                ));
                continue;
            }
            if self.changed_since(&entry) {
                say(&format!(
                    "left: scratch {}: it changed during this sweep",
                    entry.display()
                ));
                continue;
            }
            if self.dry {
                say(&format!("would-remove: scratch {}", entry.display()));
                continue;
            }
            let removed = match fs::symlink_metadata(&entry) {
                Ok(metadata) if metadata.is_dir() => fs::remove_dir_all(&entry),
                Ok(_) => fs::remove_file(&entry),
                Err(error) => Err(error),
            };
            match removed {
                Ok(()) => say(&format!("removed: scratch {}", entry.display())),
                Err(error) => self.fail(&format!("scratch {}", entry.display()), error),
            }
        }
    }

    /// The paths the running processes work in, hold open or name: each one's
    /// working directory, program and open files, and each absolute path among
    /// its arguments, an argument's value after `=` among them, also as it
    /// resolves, from the process table. A process whose links cannot be read
    /// is not this account's, and is not counted.
    fn paths_in_use(&self) -> Vec<PathBuf> {
        let mut paths = Vec::new();
        for (_, entry) in self.processes() {
            let links = ["cwd", "exe"].map(|name| entry.join(name));
            paths.extend(
                links
                    .into_iter()
                    .chain(children(&entry.join("fd")))
                    .filter_map(|link| fs::read_link(link).ok()),
            );
            paths.extend(
                arguments(&entry)
                    .into_iter()
                    .flat_map(|arg| {
                        let value = arg.split_once('=').map(|(_, value)| value.to_string());
                        [Some(arg), value]
                    })
                    .flatten()
                    .map(PathBuf::from)
                    .filter(|arg| arg.is_absolute())
                    .flat_map(|arg| [real(&arg), arg]),
            );
        }
        paths
    }
}

/// The arguments of the process whose directory in the process table is
/// `entry`; none when they cannot be read.
fn arguments(entry: &Path) -> Vec<String> {
    fs::read(entry.join("cmdline"))
        .unwrap_or_default()
        .split(|byte| *byte == 0)
        .filter(|arg| !arg.is_empty())
        .map(|arg| String::from_utf8_lossy(arg).into_owned())
        .collect()
}

impl Repo {
    fn new(rig: Option<String>, path: &str, owned: bool) -> Repo {
        Repo {
            rig,
            path: PathBuf::from(path),
            owned,
            forge: Err("not read".into()),
            branches: Ok(Vec::new()),
        }
    }
}

/// Add to `busy` where the open beads of `list` were claimed, since a claim
/// records its session's directory as `gc.work_dir`.
fn add_claims(busy: &mut Busy, list: &Value) {
    for bead in list.as_array().into_iter().flatten() {
        if let Some(path) = meta(bead, "gc.work_dir") {
            busy.tasks.insert(real(Path::new(path)));
        }
    }
}

/// Whether one of the paths `used` is `path` or lies below it.
fn held(used: &[PathBuf], path: &Path) -> bool {
    let resolved = real(path);
    used.iter()
        .any(|held| held.starts_with(&resolved) || held.starts_with(path))
}

/// The slug among `changes` that owns the scratch entry `name`: the longest
/// that is `name`, or that `name` continues with `-` or `.`.
fn owner<'a>(name: &str, changes: &'a HashMap<String, bool>) -> Option<&'a str> {
    changes
        .keys()
        .filter(|slug| {
            name.strip_prefix(slug.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with(['-', '.']))
        })
        .max_by_key(|slug| slug.len())
        .map(String::as_str)
}

/// The slugs among a bead's labels.
fn slugs(bead: &Value) -> impl Iterator<Item = &str> {
    bead["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|label| is_slug(label))
}

/// Whether `label` has a slug's shape, as weforge-commons' CONTRIBUTING gives
/// it: two words or more in kebab case, lowercase letters and digits joined by
/// single hyphens. A one-word label, such as `finding`, or `archive` were one
/// given, is never a change's slug, so it owns no scratch.
fn is_slug(label: &str) -> bool {
    label.contains('-')
        && label.split('-').all(|word| {
            !word.is_empty()
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Index the beads from `bd list --all --json -n 0 --has-metadata-key work_dir`
/// by exact `work_dir` value and by bead ID.
fn index_work_dir_tasks(beads: &Value) -> WorkDirTasks {
    let mut by_dir: HashMap<String, Vec<Value>> = HashMap::new();
    let mut parent_by_id = HashMap::new();
    for bead in beads.as_array().into_iter().flatten() {
        if let Some(id) = text(bead, "id") {
            parent_by_id.insert(id.to_string(), parent_of(bead));
        }
        if let Some(dir) = meta(bead, "work_dir") {
            by_dir
                .entry(dir.to_string())
                .or_default()
                .push(bead.clone());
        }
    }
    WorkDirTasks {
        by_dir,
        parent_by_id,
    }
}

/// Whether `part` is clear of a per-part hazard set: never when `unknown` is
/// set, always when `parts` is empty, and otherwise only when `part` is known
/// and absent from `parts`.
fn part_clear(parts: &HashSet<String>, unknown: bool, part: Option<&str>) -> bool {
    !unknown && (parts.is_empty() || part.is_some_and(|part| !parts.contains(part)))
}

/// The unique task IDs named under `refs/weforge/parked/` in `repo`. Returns
/// `Err(())` if git fails or a ref does not name a task, so the caller falls
/// back conservatively.
fn parked_ref_tasks(env: &Env, repo: &Path) -> Result<Vec<String>, ()> {
    let output = git(
        env,
        repo,
        &[
            "for-each-ref",
            "--format=%(refname)",
            "refs/weforge/parked/",
        ],
        &[],
    )
    .map_err(|_| ())?;
    let mut tasks = Vec::new();
    let mut seen = HashSet::new();
    for line in output.stdout.lines().filter(|line| !line.is_empty()) {
        let Some(task) = line
            .strip_prefix("refs/weforge/parked/")
            .and_then(|rest| rest.split('/').next())
            .filter(|task| !task.is_empty())
        else {
            return Err(());
        };
        if seen.insert(task.to_string()) {
            tasks.push(task.to_string());
        }
    }
    Ok(tasks)
}

/// The subset of `commits` that `repo`'s `HEAD` already holds, computed in one
/// `git rev-list --stdin` call. Non-full object names are left out of the set
/// so only their builds fall back; if any full object name is absent from
/// `repo`, one `git cat-file --batch-check` filters it out so the rest still
/// resolve in one `rev-list`.
fn batch_held_commits(env: &Env, repo: &Path, commits: &[&str]) -> Option<HashSet<String>> {
    let mut unique: Vec<&str> = Vec::new();
    let mut seen = HashSet::new();
    for commit in commits {
        if crate::wait::is_commit(commit) && seen.insert(*commit) {
            unique.push(*commit);
        }
    }
    if unique.is_empty() {
        return Some(HashSet::new());
    }
    let run_rev_list = |candidates: &[&str]| -> Option<HashSet<String>> {
        if candidates.is_empty() {
            return Some(HashSet::new());
        }
        let mut input = String::new();
        for commit in candidates {
            input.push_str(commit);
            input.push('\n');
        }
        input.push_str("^HEAD\n");
        let args = super::argv!["-C", repo, "rev-list", "--stdin"];
        let output = crate::process::run_bounded(
            OsStr::new("git"),
            &args,
            repo,
            env,
            &[],
            Some(input.as_bytes()),
            Duration::from_secs(300),
        )
        .ok()?;
        let unheld: HashSet<&str> = output
            .stdout
            .lines()
            .filter(|line| !line.is_empty())
            .collect();
        Some(
            candidates
                .iter()
                .filter(|commit| !unheld.contains(**commit))
                .map(|commit| (*commit).to_string())
                .collect(),
        )
    };
    if let Some(held) = run_rev_list(&unique) {
        return Some(held);
    }
    // One absent object name makes rev-list fail for the whole batch; filter to
    // commit objects present in `repo` and retry once.
    let mut input = String::new();
    for commit in &unique {
        input.push_str(commit);
        input.push('\n');
    }
    let args = super::argv!["-C", repo, "cat-file", "--batch-check=%(objecttype)"];
    let output = crate::process::run_bounded(
        OsStr::new("git"),
        &args,
        repo,
        env,
        &[],
        Some(input.as_bytes()),
        Duration::from_secs(300),
    )
    .ok()?;
    let types: Vec<&str> = output.stdout.lines().collect();
    if types.len() != unique.len() {
        return None;
    }
    let unique_len = unique.len();
    let present: Vec<&str> = unique
        .into_iter()
        .zip(types)
        .filter_map(|(commit, kind)| (kind == "commit").then_some(commit))
        .collect();
    if present.len() == unique_len {
        return None;
    }
    run_rev_list(&present)
}

/// Untracked or ignored paths under any of `dirs` (each strictly inside
/// `repo`), computed in one `git ls-files --others -z` call. Returns `None` if
/// git fails, so the caller falls back to checking per build.
fn batch_dirty_reports(env: &Env, repo: &Path, dirs: &[PathBuf]) -> Option<Vec<PathBuf>> {
    if dirs.is_empty() {
        return Some(Vec::new());
    }
    let mut unique: Vec<&PathBuf> = Vec::new();
    let mut seen = HashSet::new();
    for dir in dirs {
        if seen.insert(dir) {
            unique.push(dir);
        }
    }
    let mut rest: Vec<&OsStr> = vec![
        OsStr::new("ls-files"),
        OsStr::new("--others"),
        OsStr::new("-z"),
        OsStr::new("--"),
    ];
    rest.extend(unique.iter().map(|dir| dir.as_os_str()));
    let output = git(env, repo, &rest, &[]).ok()?;
    Some(
        output
            .stdout
            .split('\0')
            .filter(|name| !name.is_empty())
            .map(|name| real(&repo.join(name.trim_end_matches('/'))))
            .collect(),
    )
}

/// Whether `artifact_root` has nothing left to remove or report: absent, or a
/// real directory strictly inside `real_repo` with no dirty report under it.
fn artifact_is_clean(
    artifact: Option<&str>,
    real_repo: &Path,
    dirty_reports: Option<&[PathBuf]>,
) -> bool {
    let Some(artifact) = artifact else {
        return true;
    };
    let path = Path::new(artifact);
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) => return error.kind() == io::ErrorKind::NotFound,
    };
    if metadata.file_type().is_symlink() || !metadata.is_dir() {
        return false;
    }
    let resolved = real(path);
    if resolved == real_repo || !resolved.starts_with(real_repo) {
        return false;
    }
    let Some(dirty) = dirty_reports else {
        return false;
    };
    !dirty
        .iter()
        .any(|entry| entry.starts_with(&resolved) || resolved.starts_with(entry))
}

/// Whether `path` does not exist on disk.
fn is_missing(path: &Path) -> bool {
    fs::symlink_metadata(path).is_err_and(|error| error.kind() == io::ErrorKind::NotFound)
}

/// The entries directly inside `dir`, by path; none when it cannot be read.
fn children(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .collect();
    found.sort();
    found
}

/// Whether the process is what restarts the store server of the scope at
/// `root`: a proxied scope's `bd db-proxy-child --root <root>/.beads/dolt`, or a
/// managed scope's `gc __gc-managed-dolt-scope-watchdog <root>/.gc/runtime/packs/dolt/...`.
fn restarts(argv: &[String], root: &str) -> bool {
    let proxy = format!("{root}/.beads/dolt");
    let managed = format!("{root}/.gc/runtime/packs/dolt");
    let has = |word: &str| argv.iter().any(|arg| arg == word);
    (has("db-proxy-child")
        && argv
            .iter()
            .any(|arg| *arg == proxy || arg.strip_prefix("--root=") == Some(proxy.as_str())))
        || (has("__gc-managed-dolt-scope-watchdog")
            && argv
                .iter()
                .any(|arg| arg == &managed || arg.starts_with(&format!("{managed}/"))))
}

/// Whether the process is the store server of the scope at `root`: `dolt
/// sql-server --config <root>/.beads/dolt/config.yaml`, or `... <root>/.gc/runtime/packs/dolt/dolt-config.yaml`.
fn serves(argv: &[String], root: &str) -> bool {
    let configs = [
        format!("{root}/.beads/dolt/config.yaml"),
        format!("{root}/.gc/runtime/packs/dolt/dolt-config.yaml"),
    ];
    argv.iter().any(|arg| arg == "sql-server")
        && argv.iter().enumerate().any(|(index, arg)| {
            let value = if arg == "--config" {
                argv.get(index + 1).map(String::as_str)
            } else {
                arg.strip_prefix("--config=")
            };
            value.is_some_and(|value| configs.iter().any(|config| config == value))
        })
}
