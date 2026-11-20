//! `close build`: remove what a merged build left, close its convoy and close
//! its part or record the merge on it, or on a recorded decision with
//! `--discard` do so for a build given up.
//!
//! The close proves before it removes. Without `--discard` the build's
//! proposal must read merged at its tested commit; a refusal changes nothing.
//! A build whose publish ended at `proposed` is the exception: it first leaves
//! the wait's record on its part, and while its proposal is open it stops there
//! with `waits:` and removes nothing.
//! After that each step skips what is already gone, and a step that fails is
//! printed while the later steps still run.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::clock;
use crate::hand::Stop;
use crate::merged;
use crate::stop::rig_for_root;
use crate::wait::{self, Record};

use super::{
    Env, Gc, Handled, Level, argv, bring_level_mode, call_json, delete_branch, find_city, forge,
    git, list_worktrees, meta, remove_linked_worktree, remove_parked_refs, say, short,
};

/// Run the command; the status is its exit code.
pub fn run(
    build_root: String,
    rig: Option<String>,
    discard: bool,
    city: Option<PathBuf>,
    env: &Env,
) -> i32 {
    let args = Args {
        build_root,
        rig,
        discard,
    };
    match close(&args, city, env) {
        Ok(false) => 0,
        Ok(true) => 1,
        Err(Stop::Refused(message)) => {
            eprintln!("close build: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("close build: {message}");
            1
        }
    }
}

struct Args {
    build_root: String,
    rig: Option<String>,
    discard: bool,
}

/// Why a path must not be removed whatever else holds, if it must not: the
/// sweep's rule that an open session or an open task names it.
pub type Guard<'a> = dyn Fn(&Path) -> Option<&'static str> + 'a;

/// What the steps need to know.
struct Plan<'a> {
    /// `--discard`: the work is given up, so no proof stands and the part stays.
    discard: bool,
    /// A dry run says what it would do and changes nothing.
    dry: bool,
    /// What the sweep's earlier steps handled, when the sweep runs the steps.
    handled: Option<&'a Handled>,
    /// The sweep's guard on a worktree or a working directory it must not
    /// remove, when the sweep runs the steps.
    guard: Option<&'a Guard<'a>>,
    /// The helper root's ID, when the sweep runs the steps: the copies of the
    /// delivery that an older publish renamed and kept are named after it.
    copies_of: Option<String>,
    city: PathBuf,
    here: PathBuf,
    rig: String,
    repo: PathBuf,
    /// The delivery worktree, branch and working directory the helper records.
    worktree: Option<PathBuf>,
    branch: Option<String>,
    artifact_root: Option<PathBuf>,
    tested: Option<String>,
    convoy: Option<String>,
    part: Option<String>,
    /// The forge's default branch and the commit the checkout is brought to
    /// (the merged commit, or under `--discard` the forge's head), or why the
    /// forge would not say.
    checkout: Result<(String, String), String>,
    /// The commit the proposal merged as, when it was proved.
    merged: Option<String>,
    env: &'a Env,
}

fn close(args: &Args, city: Option<PathBuf>, env: &Env) -> Result<bool, Stop> {
    let here = std::env::current_dir().map_err(|error| Stop::Failed(error.to_string()))?;
    let city = find_city(city, env)?;
    let rig_list = |here: &Path| {
        crate::rigs::listing_or(&city, || {
            call_json(
                env,
                here,
                "gc",
                &argv!["--city", &city, "rig", "list", "--json"],
            )
        })
    };
    let mut listing = None;
    let rig = match &args.rig {
        Some(rig) => rig.clone(),
        None => {
            let found = rig_list(&here)?;
            let rig = rig_for_root(&found, &args.build_root)?;
            listing = Some(found);
            rig
        }
    };
    let gc = Gc {
        env,
        city: &city,
        here: &here,
        rig: Some(&rig),
    };

    let root = gc.show(&args.build_root)?;
    let helper = match meta(&root, "weforge.publish.helper_root") {
        Some(id) => Some(gc.show(id)?),
        None => None,
    };
    let record = |key: &str| -> Result<Option<String>, Stop> {
        match &helper {
            Some(helper) => match meta(helper, key) {
                Some(value) => Ok(Some(value.to_string())),
                None if args.discard => Ok(None),
                None => Err(Stop::Refused(format!("the helper root records no {key}"))),
            },
            None if args.discard => Ok(None),
            None => Err(Stop::Refused(format!(
                "{} records no weforge.publish.helper_root, so it was not published; \
                 give it up with --discard",
                args.build_root
            ))),
        }
    };
    let proposal = record("weforge.forge.propose.id")?;
    let tested = record("weforge.publish.tested_commit")?;
    let repository = record("weforge.publish.repository")?;
    let worktree = record("weforge.publish.worktree")?;
    let part = record("weforge.publish.part")?;
    let mut convoy = record("weforge.publish.convoy")?;
    let artifact_root = record("weforge.publish.artifact_root")?;
    let branch = helper
        .as_ref()
        .and_then(|helper| meta(helper, "weforge.publish.branch"))
        .map(String::from);

    // A build given up before publish has the root's convoy and the rig's
    // repository.
    if convoy.is_none() {
        convoy = meta(&root, "gc.input_convoy_id").map(String::from);
    }
    let repo = match repository {
        Some(repository) => PathBuf::from(repository),
        None => {
            let found = match listing {
                Some(found) => found,
                None => rig_list(&here)?,
            };
            found["rigs"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|entry| entry["name"].as_str() == Some(rig.as_str()))
                .and_then(|entry| entry["path"].as_str())
                .map(PathBuf::from)
                .ok_or_else(|| Stop::Refused(format!("the city has no rig {rig} with a path")))?
        }
    };

    // A build that ended at its proposal leaves the wait's record before it
    // reads the forge, so that a forge that will not answer, or an owner who
    // merged first, still finds the wait recorded. A discard writes none: a
    // record the Mayor removed must not return.
    let waits = !args.discard
        && helper
            .as_ref()
            .and_then(|helper| meta(helper, "gc.build.publish_reason"))
            == Some("proposed");

    // The proof, and the withdrawal of an open proposal under --discard.
    let mut merged = None;
    if proposal.is_none() {
        say("gone: proposal (none recorded)");
    }
    if let Some(proposal) = &proposal {
        if waits {
            let part = part.as_deref().unwrap_or_default();
            let tested = tested.as_deref().unwrap_or_default();
            leave_record(&gc, env, &repo, &args.build_root, proposal, part, tested)?;
        }
        let state = forge(env, &repo, &[OsStr::new("state"), OsStr::new(proposal)])?;
        if waits && state["status"].as_str() == Some("open") {
            // The owner has not merged: the work waits and nothing is removed.
            say(&format!(
                "waits: part {}: proposal {proposal}",
                part.as_deref().unwrap_or_default()
            ));
            return Ok(false);
        }
        if args.discard {
            if state["status"].as_str() == Some("open") {
                forge(env, &repo, &[OsStr::new("delete"), OsStr::new(proposal)])?;
                say(&format!("removed: proposal {proposal}"));
            }
        } else {
            let tested = tested.as_deref().unwrap_or_default();
            // Until the close at an owner's merge, a build closes only on its
            // own tested head with its checks passed or absent.
            let at_tested = merged::merged(&state).filter(|merge| {
                merge.head == tested && matches!(state["ci"].as_str(), Some("pass" | "none"))
            });
            merged = Some(
                at_tested
                    .ok_or_else(|| {
                        Stop::Refused(format!(
                            "proposal {proposal} is not merged at the tested commit {tested}"
                        ))
                    })?
                    .commit,
            );
        }
    }

    // The checkout's target is step 1's own read: a failure of it is that
    // step's failure, and the later steps still run.
    let checkout =
        checkout_target(env, &repo, merged.as_deref()).map_err(|error| error.to_string());

    let plan = Plan {
        discard: args.discard,
        dry: false,
        handled: None,
        guard: None,
        copies_of: None,
        city: city.clone(),
        here: here.clone(),
        rig: rig.clone(),
        repo,
        worktree: worktree.map(PathBuf::from),
        branch,
        artifact_root: artifact_root.map(PathBuf::from),
        tested,
        convoy,
        part,
        checkout,
        merged,
        env,
    };
    Ok(plan.steps())
}

/// Write the wait's record on the build's part from the helper's values: the
/// proposal, the repository, the time, the build and the tested commit among
/// the heads, each only where the part holds none. A record already there, a
/// hand's among them, is kept as it is.
fn leave_record(
    gc: &Gc,
    env: &Env,
    repo: &Path,
    build: &str,
    proposal: &str,
    part: &str,
    tested: &str,
) -> Result<(), Stop> {
    if !wait::is_commit(tested) {
        return Err(Stop::Refused(format!(
            "the tested commit {tested:?} is not a full commit"
        )));
    }
    let record = Record::read(&gc.show(part)?);
    let since = clock::now(env).map_err(|error| Stop::Failed(error.to_string()))?;
    let mut writes = record.writes(proposal, repo, &since, tested)?;
    if record.build.is_none() {
        let at = writes
            .iter()
            .position(|(key, _)| *key == wait::HEADS)
            .unwrap_or(writes.len());
        writes.insert(at, (wait::BUILD, build.to_string()));
    }
    if writes.is_empty() {
        return Ok(());
    }
    let mut args: Vec<String> = wait::update_args(part, &writes, &[])
        .into_iter()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    // `bd` runs in the rig's store, as every other call of the close does.
    args.splice(
        1..1,
        ["--rig".to_string(), gc.rig.unwrap_or_default().to_string()],
    );
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    gc.call(&args)?;
    Ok(())
}

/// What a sweep needs to close a build whose merge it has confirmed.
pub struct Confirmed<'a> {
    pub env: &'a Env,
    pub city: &'a Path,
    pub here: &'a Path,
    pub rig: &'a str,
    pub repo: &'a Path,
    /// The helper root as `bd show` printed it, and its ID.
    pub helper: &'a Value,
    pub helper_id: &'a str,
    /// The commit the proposal merged as.
    pub merged: &'a str,
    pub dry: bool,
    pub handled: &'a Handled,
    /// What the sweep will not remove: a worktree or working directory an open
    /// session or an open task names. The confirmed merge is the proof of the
    /// work in them, not of nobody using them.
    pub guard: &'a Guard<'a>,
}

/// Take the steps of `close build` for a build whose helper root records a
/// confirmed merge. A record the helper lacks is a step that finds nothing to
/// do. The status is whether any step failed.
pub fn close_confirmed(build: &Confirmed) -> bool {
    let helper = |key: &str| meta(build.helper, key).map(String::from);
    let plan = Plan {
        discard: false,
        dry: build.dry,
        handled: Some(build.handled),
        guard: Some(build.guard),
        copies_of: Some(build.helper_id.to_string()),
        city: build.city.to_path_buf(),
        here: build.here.to_path_buf(),
        rig: build.rig.to_string(),
        repo: build.repo.to_path_buf(),
        worktree: helper("weforge.publish.worktree").map(PathBuf::from),
        branch: helper("weforge.publish.branch"),
        artifact_root: helper("weforge.publish.artifact_root").map(PathBuf::from),
        tested: helper("weforge.publish.tested_commit"),
        convoy: helper("weforge.publish.convoy"),
        part: helper("weforge.publish.part"),
        checkout: checkout_target(build.env, build.repo, Some(build.merged))
            .map_err(|error| error.to_string()),
        merged: Some(build.merged.to_string()),
        env: build.env,
    };
    plan.steps()
}

/// The default branch to bring level and the commit to bring it to: the merged
/// commit, else the forge's head.
fn checkout_target(env: &Env, repo: &Path, merged: Option<&str>) -> Result<(String, String), Stop> {
    let answer = forge(env, repo, &[OsStr::new("default-branch")])?;
    let branch = answer["branch"]
        .as_str()
        .filter(|branch| !branch.is_empty())
        .map(String::from)
        .ok_or_else(|| Stop::Failed("weforge-forge default-branch gave no branch".into()))?;
    let head = answer["head"]
        .as_str()
        .filter(|head| head.len() == 40 && head.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(String::from);
    match (merged, head) {
        (Some(merged), _) => Ok((branch, merged.to_string())),
        (None, Some(head)) => Ok((branch, head)),
        (None, None) => Err(Stop::Failed(
            "weforge-forge default-branch gave no full head commit".into(),
        )),
    }
}

impl Plan<'_> {
    fn gc(&self) -> Gc<'_> {
        Gc {
            env: self.env,
            city: &self.city,
            here: &self.here,
            rig: Some(&self.rig),
        }
    }

    fn steps(&self) -> bool {
        let mut failed = false;
        let mut fail = |step: &str, error: Stop| {
            eprintln!("close build: {step}: {error}");
            failed = true;
        };

        // 1. The checkout, level with the merged commit, or under `--discard`
        // or with no proposal recorded, with the forge's head: a checkout past
        // a merged commit holds it, one past the head holds a commit the forge
        // lacks.
        let target = if self.merged.is_some() {
            Level::Merged
        } else {
            Level::Head
        };
        match &self.checkout {
            Ok((branch, level)) => bring_level_mode(
                self.env,
                &self.repo,
                branch,
                level,
                target,
                self.dry,
                self.handled,
            ),
            Err(reason) => fail("checkout", Stop::Failed(reason.clone())),
        }

        // 2. The delivery worktree and branch.
        let mut delivery_kept = false;
        match &self.worktree {
            Some(path) => {
                delivery_kept = self.kept(path);
                if !delivery_kept && let Err(error) = self.remove_listed_worktree(path) {
                    fail("worktree", error);
                }
            }
            None => say("gone: worktree (none recorded)"),
        }
        match &self.branch {
            Some(branch) if delivery_kept => {
                say(&format!("left: branch {branch}: its worktree is left"));
            }
            Some(branch) => {
                if let Err(error) = self.remove_branch(branch) {
                    fail("branch", error);
                }
            }
            None => say("gone: branch (none recorded)"),
        }
        if let Some(helper) = &self.copies_of
            && let Err(error) = self.remove_copies(helper)
        {
            fail("copies", error);
        }

        // 3. The convoy's members: their worktrees and parked refs.
        let mut convoy_open = None;
        let mut first_member = None;
        if let Some(convoy) = &self.convoy {
            match self.members(convoy) {
                Ok((open, members)) => {
                    convoy_open = Some(open);
                    first_member = members.first().cloned();
                    for member in &members {
                        if let Err(error) = self.remove_member(member) {
                            fail(&format!("member {member}"), error);
                        }
                    }
                }
                Err(error) => fail("convoy", error),
            }
        } else {
            say("gone: convoy (none recorded)");
        }

        // 4. The build's working directory or its untracked reports.
        match &self.artifact_root {
            Some(root) => {
                if let Err(error) = self.remove_artifact_root(root) {
                    fail("working-directory", error);
                }
            }
            None => say("gone: working-directory (none recorded)"),
        }

        // 5. The convoy, then the part.
        if let (Some(convoy), Some(open)) = (&self.convoy, convoy_open) {
            if open && self.dry {
                say(&format!("would-close: convoy {convoy}"));
            } else if open {
                let closed = self
                    .gc()
                    .call(&["convoy", "--rig", &self.rig, "close", convoy]);
                match closed {
                    Ok(_) => say(&format!("closed: convoy {convoy}")),
                    Err(error) => fail("convoy", error),
                }
            } else {
                say(&format!("gone: convoy {convoy}"));
            }
        }
        match self.part_id(first_member.as_deref()) {
            Ok(Some(part)) => {
                if let Err(error) = self.finish_part(&part) {
                    fail("part", error);
                }
            }
            Ok(None) => say("gone: part (none recorded)"),
            Err(error) => fail("part", error),
        }
        failed
    }

    /// The part: the helper's record, else under `--discard` the parent of the
    /// convoy's first member.
    fn part_id(&self, first_member: Option<&str>) -> Result<Option<String>, Stop> {
        if self.part.is_some() || !self.discard {
            return Ok(self.part.clone());
        }
        let Some(member) = first_member else {
            return Ok(None);
        };
        let bead = self.gc().show(member)?;
        Ok(bead["parent"]
            .as_str()
            .or_else(|| {
                bead["dependencies"].as_array()?.iter().find(|dependency| {
                    dependency["dependency_type"].as_str() == Some("parent-child")
                })?["id"]
                    .as_str()
            })
            .filter(|parent| !parent.is_empty())
            .map(String::from))
    }

    fn git_output(&self, rest: &[&str], allowed: &[i32]) -> Result<crate::process::Output, Stop> {
        let rest: Vec<&OsStr> = rest.iter().map(OsStr::new).collect();
        git(self.env, &self.repo, &rest, allowed)
    }

    fn remove_listed_worktree(&self, path: &Path) -> Result<(), Stop> {
        remove_linked_worktree(self.env, &self.repo, path, self.dry, self.handled)
    }

    /// The delivery branch, while its tip is the tested commit (any tip under
    /// `--discard`).
    fn remove_branch(&self, branch: &str) -> Result<(), Stop> {
        let name = format!("refs/heads/{branch}");
        let tip = self.git_output(&["rev-parse", "--verify", "--quiet", &name], &[1])?;
        let tip = tip.stdout.trim().to_string();
        if tip.is_empty() {
            say(&format!("gone: branch {branch}"));
            return Ok(());
        }
        if !(self.discard || self.tested.as_deref() == Some(tip.as_str())) {
            say(&format!(
                "left: branch {branch}: its tip {} is not the tested commit",
                short(&tip)
            ));
            return Ok(());
        }
        self.delete_branch(branch)
    }

    fn delete_branch(&self, branch: &str) -> Result<(), Stop> {
        delete_branch(self.env, &self.repo, branch, self.dry, self.handled)
    }

    /// Say a worktree is left, and return true, when an open session or an open
    /// task names it.
    fn kept(&self, path: &Path) -> bool {
        if fs::symlink_metadata(path).is_err() {
            return false;
        }
        let Some(why) = self.guard.and_then(|guard| guard(path)) else {
            return false;
        };
        say(&format!("left: worktree {}: {why}", path.display()));
        if let Some(handled) = self.handled {
            handled.leave(path);
        }
        true
    }

    /// The copies of the delivery that an older publish moved aside when it
    /// assembled again: worktrees and branches named `publish-<helper root
    /// id>` and a suffix, set apart from it by `-`, `.` or `_`. The confirmed
    /// merge is the proof of the work in them, as it is of the item worktrees',
    /// so their tips need not be the tested commit.
    fn remove_copies(&self, helper: &str) -> Result<(), Stop> {
        let prefix = format!("publish-{helper}");
        let is_copy = |name: &str| {
            name.strip_prefix(prefix.as_str())
                .is_some_and(|suffix| suffix.len() > 1 && suffix.starts_with(['-', '.', '_']))
        };
        let mut first_error = None;
        let mut note = |result: Result<(), Stop>| {
            if let Err(error) = result {
                first_error.get_or_insert(error);
            }
        };
        // A branch held by a worktree that is left stays with it.
        let mut done: HashSet<String> = HashSet::new();
        for listed in list_worktrees(self.env, &self.repo)?.into_iter().skip(1) {
            let (path, branch) = (listed.path, listed.branch);
            if !path
                .file_name()
                .and_then(OsStr::to_str)
                .is_some_and(&is_copy)
            {
                continue;
            }
            if let Some(branch) = &branch {
                done.insert(branch.clone());
            }
            if self.kept(&path) {
                if let Some(branch) = &branch {
                    say(&format!("left: branch {branch}: its worktree is left"));
                }
                continue;
            }
            note(self.remove_listed_worktree(&path));
            if let Some(branch) = &branch {
                note(self.delete_branch(branch));
            }
        }
        let branches = self.git_output(
            &["for-each-ref", "--format=%(refname:short)", "refs/heads/"],
            &[],
        )?;
        for branch in branches.stdout.lines().filter(|name| is_copy(name)) {
            if done.insert(branch.to_string()) {
                note(self.delete_branch(branch));
            }
        }
        first_error.map_or(Ok(()), Err)
    }

    /// Whether the convoy is open, and the IDs of its members.
    fn members(&self, convoy: &str) -> Result<(bool, Vec<String>), Stop> {
        let status = self
            .gc()
            .json(&["convoy", "--rig", &self.rig, "status", convoy, "--json"])?;
        let open = status["convoy"]["status"].as_str() != Some("closed");
        let members = status["children"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|child| child["id"].as_str())
            .map(String::from)
            .collect();
        Ok((open, members))
    }

    /// A member's worktree, from the `work_dir` its record gives, and its
    /// parked refs.
    fn remove_member(&self, member: &str) -> Result<(), Stop> {
        let bead = self.gc().show(member)?;
        let mut result = Ok(());
        match meta(&bead, "work_dir") {
            Some(dir) => {
                if !self.kept(Path::new(dir)) {
                    result = self.remove_listed_worktree(Path::new(dir));
                }
            }
            None => say(&format!("gone: worktree (none recorded for {member})")),
        }
        remove_parked_refs(self.env, &self.repo, member, self.dry)?;
        result
    }

    /// The build's working directory, whole when it is a build directory of
    /// the rig's worktrees directory, else only the untracked files it holds
    /// in the checkout.
    fn remove_artifact_root(&self, root: &Path) -> Result<(), Stop> {
        let metadata = match fs::symlink_metadata(root) {
            Ok(metadata) => metadata,
            Err(_) => {
                say(&format!("gone: working-directory {}", root.display()));
                return Ok(());
            }
        };
        let reason = |why: &str| {
            say(&format!(
                "left: working-directory {}: {why}",
                root.display()
            ));
            Ok(())
        };
        if metadata.file_type().is_symlink() {
            return reason("it is a link");
        }
        let real = fs::canonicalize(root).map_err(|error| Stop::Failed(error.to_string()))?;
        if let Some(why) = self.guard.and_then(|guard| guard(&real)) {
            if let Some(handled) = self.handled {
                handled.leave(&real);
            }
            return reason(why);
        }
        let repo = fs::canonicalize(&self.repo).unwrap_or_else(|_| self.repo.clone());
        let worktrees = fs::canonicalize(self.repo.join("worktrees")).ok();
        let is_build_directory = real
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(build_directory_name);
        if is_build_directory && worktrees.as_deref() == real.parent() && metadata.is_dir() {
            if let Some(handled) = self.handled {
                handled.worktree(&real);
            }
            if self.dry {
                say(&format!(
                    "would-remove: working-directory {}",
                    root.display()
                ));
                return Ok(());
            }
            fs::remove_dir_all(&real)
                .map_err(|error| Stop::Failed(format!("{}: {error}", real.display())))?;
            say(&format!("removed: working-directory {}", root.display()));
            return Ok(());
        }
        if real != repo && real.starts_with(&repo) {
            let target = real.as_os_str();
            let run = |dry: bool| {
                let mut rest = vec![OsStr::new("clean")];
                if dry {
                    rest.push(OsStr::new("-n"));
                }
                rest.extend([
                    OsStr::new("-f"),
                    OsStr::new("-d"),
                    OsStr::new("-x"),
                    OsStr::new("--"),
                    target,
                ]);
                git(self.env, &self.repo, &rest, &[])
            };
            let would = run(true)?;
            let names: Vec<String> = would
                .stdout
                .lines()
                .filter_map(|line| line.strip_prefix("Would remove "))
                .map(|name| name.trim_end_matches('/').to_string())
                .collect();
            if names.is_empty() {
                return Ok(());
            }
            if let Some(handled) = self.handled {
                for name in &names {
                    handled.report(&self.repo.join(name));
                }
            }
            if !self.dry {
                run(false)?;
            }
            let verb = if self.dry { "would-remove" } else { "removed" };
            for name in names {
                say(&format!(
                    "{verb}: report {}",
                    self.repo.join(name).display()
                ));
            }
            return Ok(());
        }
        reason("it is neither a build directory of the rig's worktrees nor inside its checkout")
    }

    /// Close the part when none of its tasks is open and the build is merged,
    /// else record the merge on it (or, under `--discard`, leave it).
    fn finish_part(&self, part: &str) -> Result<(), Stop> {
        if let Some(handled) = self.handled {
            handled.part(part);
        }
        let Some(commit) = &self.merged else {
            say(&format!(
                "left: part {part}: discarded work; the part is the Mayor's"
            ));
            return Ok(());
        };
        // A build that is not discarded was proved merged before any step ran.
        let gc = self.gc();
        let bead = gc.show(part)?;
        if bead["status"].as_str() == Some("closed") {
            say(&format!("gone: part {part}"));
            return Ok(());
        }
        let open = gc.has_open_child(part)?;
        if !open {
            if self.dry {
                say(&format!("would-close: part {part}"));
                return Ok(());
            }
            let reason = format!("Merged as {commit}");
            gc.call(&["bd", "--rig", &self.rig, "close", part, "--reason", &reason])?;
            say(&format!("closed: part {part}"));
            return Ok(());
        }
        if meta(&bead, "weforge.close.merged_commit") == Some(commit.as_str()) {
            say(&format!("gone: part {part} weforge.close.merged_commit"));
            return Ok(());
        }
        if self.dry {
            say(&format!(
                "would-record: part {part} weforge.close.merged_commit"
            ));
            return Ok(());
        }
        let now = clock::now(self.env).map_err(|error| Stop::Failed(error.to_string()))?;
        gc.call(&[
            "bd",
            "--rig",
            &self.rig,
            "update",
            part,
            "--set-metadata",
            &format!("weforge.close.merged_commit={commit}"),
            "--set-metadata",
            &format!("weforge.close.merged_at={now}"),
        ])?;
        say(&format!(
            "recorded: part {part} weforge.close.merged_commit"
        ));
        Ok(())
    }
}

/// `weforge-build.<slug>.<n>`: a build's working directory by name.
fn build_directory_name(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("weforge-build.") else {
        return false;
    };
    match rest.rsplit_once('.') {
        Some((slug, n)) => {
            !slug.is_empty() && !n.is_empty() && n.bytes().all(|byte| byte.is_ascii_digit())
        }
        None => false,
    }
}
