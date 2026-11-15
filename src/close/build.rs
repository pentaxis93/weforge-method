//! `close build`: remove what a merged build left, close its convoy and close
//! its part or record the merge on it, or on a recorded decision with
//! `--discard` do so for a build given up.
//!
//! The close proves before it removes. Without `--discard` the build's
//! proposal must read merged at its tested commit; a refusal changes nothing.
//! After that each step skips what is already gone, and a step that fails is
//! printed while the later steps still run.

use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::clock;
use crate::hand::Stop;
use crate::merged;
use crate::stop::rig_for_root;

use super::{
    Env, argv, bring_level, call, call_json, find_city, forge, git, remove_worktree, say, short,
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

/// What the steps need to know.
struct Plan<'a> {
    args: &'a Args,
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

/// The text of a metadata key, when it is there and not empty.
fn meta<'a>(bead: &'a Value, key: &str) -> Option<&'a str> {
    bead["metadata"][key]
        .as_str()
        .filter(|text| !text.is_empty())
}

fn close(args: &Args, city: Option<PathBuf>, env: &Env) -> Result<bool, Stop> {
    let here = std::env::current_dir().map_err(|error| Stop::Failed(error.to_string()))?;
    let city = find_city(city, env)?;
    let rig_list = |here: &Path| {
        call_json(
            env,
            here,
            "gc",
            &argv!["--city", &city, "rig", "list", "--json"],
        )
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
        rig: &rig,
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

    // The proof, and the withdrawal of an open proposal under --discard.
    let mut merged = None;
    if proposal.is_none() {
        say("gone: proposal (none recorded)");
    }
    if let Some(proposal) = &proposal {
        let state = forge(env, &repo, &[OsStr::new("state"), OsStr::new(proposal)])?;
        if args.discard {
            if state["status"].as_str() == Some("open") {
                forge(env, &repo, &[OsStr::new("delete"), OsStr::new(proposal)])?;
                say(&format!("removed: proposal {proposal}"));
            }
        } else {
            let tested = tested.as_deref().unwrap_or_default();
            merged = Some(merged::merged_commit(&state, tested).ok_or_else(|| {
                Stop::Refused(format!(
                    "proposal {proposal} is not merged at the tested commit {tested}"
                ))
            })?);
        }
    }

    // The checkout's target is step 1's own read: a failure of it is that
    // step's failure, and the later steps still run.
    let checkout =
        checkout_target(env, &repo, merged.as_deref()).map_err(|error| error.to_string());

    let plan = Plan {
        args,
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

/// `gc --city <city> ...` for the store of one rig.
struct Gc<'a> {
    env: &'a Env,
    city: &'a Path,
    here: &'a Path,
    rig: &'a str,
}

impl Gc<'_> {
    fn call(&self, rest: &[&str]) -> Result<crate::process::Output, Stop> {
        let mut args = argv!["--city", self.city].to_vec();
        args.extend(rest.iter().map(OsString::from));
        call(self.env, self.here, "gc", &args, &[])
    }

    fn json(&self, rest: &[&str]) -> Result<Value, Stop> {
        let output = self.call(rest)?;
        serde_json::from_str(&output.stdout)
            .map_err(|error| Stop::Failed(format!("gc {}: {error}", rest.join(" "))))
    }

    /// `bd show <id> --json`, the bead itself.
    fn show(&self, id: &str) -> Result<Value, Stop> {
        match self.json(&["bd", "--rig", self.rig, "show", id, "--json"])? {
            Value::Array(mut beads) if !beads.is_empty() => Ok(beads.remove(0)),
            bead @ Value::Object(_) => Ok(bead),
            _ => Err(Stop::Refused(format!("no bead {id}"))),
        }
    }
}

impl Plan<'_> {
    fn gc(&self) -> Gc<'_> {
        Gc {
            env: self.env,
            city: &self.city,
            here: &self.here,
            rig: &self.rig,
        }
    }

    fn steps(&self) -> bool {
        let mut failed = false;
        let mut fail = |step: &str, error: Stop| {
            eprintln!("close build: {step}: {error}");
            failed = true;
        };

        // 1. The checkout, level with the merged commit.
        match &self.checkout {
            Ok((branch, level)) => bring_level(self.env, &self.repo, branch, level),
            Err(reason) => fail("checkout", Stop::Failed(reason.clone())),
        }

        // 2. The delivery worktree and branch.
        match &self.worktree {
            Some(path) => {
                if let Err(error) = self.remove_listed_worktree(path) {
                    fail("worktree", error);
                }
            }
            None => say("gone: worktree (none recorded)"),
        }
        match &self.branch {
            Some(branch) => {
                if let Err(error) = self.remove_branch(branch) {
                    fail("branch", error);
                }
            }
            None => say("gone: branch (none recorded)"),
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
            if open {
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
        if self.part.is_some() || !self.args.discard {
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

    /// Whether git lists `path` as one of the repository's linked worktrees.
    fn is_linked_worktree(&self, path: &Path) -> Result<bool, Stop> {
        let wanted = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let main = fs::canonicalize(&self.repo).unwrap_or_else(|_| self.repo.clone());
        if wanted == main {
            return Ok(false);
        }
        let listing = self.git_output(&["worktree", "list", "--porcelain"], &[])?;
        Ok(listing
            .stdout
            .lines()
            .filter_map(|line| line.strip_prefix("worktree "))
            .any(|listed| {
                fs::canonicalize(listed).unwrap_or_else(|_| PathBuf::from(listed)) == wanted
            }))
    }

    /// Remove a worktree whatever its tree holds, when it is there and git
    /// lists it for this repository.
    fn remove_listed_worktree(&self, path: &Path) -> Result<(), Stop> {
        if fs::symlink_metadata(path).is_err() {
            say(&format!("gone: worktree {}", path.display()));
            return Ok(());
        }
        if !self.is_linked_worktree(path)? {
            say(&format!(
                "left: worktree {}: it is not a worktree of {}",
                path.display(),
                self.repo.display()
            ));
            return Ok(());
        }
        remove_worktree(self.env, &self.repo, path)?;
        say(&format!("removed: worktree {}", path.display()));
        Ok(())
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
        if !(self.args.discard || self.tested.as_deref() == Some(tip.as_str())) {
            say(&format!(
                "left: branch {branch}: its tip {} is not the tested commit",
                short(&tip)
            ));
            return Ok(());
        }
        self.git_output(&["branch", "-D", branch], &[])?;
        say(&format!("removed: branch {branch}"));
        Ok(())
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
            Some(dir) => result = self.remove_listed_worktree(Path::new(dir)),
            None => say(&format!("gone: worktree (none recorded for {member})")),
        }
        let prefix = format!("refs/weforge/parked/{member}/");
        let listing = self.git_output(&["for-each-ref", "--format=%(refname)", &prefix], &[])?;
        for name in listing.stdout.lines().filter(|name| !name.is_empty()) {
            self.git_output(&["update-ref", "-d", name], &[])?;
            say(&format!("removed: parked-ref {name}"));
        }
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
        let repo = fs::canonicalize(&self.repo).unwrap_or_else(|_| self.repo.clone());
        let worktrees = fs::canonicalize(self.repo.join("worktrees")).ok();
        let is_build_directory = real
            .file_name()
            .and_then(OsStr::to_str)
            .is_some_and(build_directory_name);
        if is_build_directory && worktrees.as_deref() == real.parent() && metadata.is_dir() {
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
            run(false)?;
            for name in names {
                say(&format!(
                    "removed: report {}",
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
        let children = gc.json(&[
            "bd", "--rig", &self.rig, "list", "--parent", part, "--all", "--json",
        ])?;
        let open = children
            .as_array()
            .into_iter()
            .flatten()
            .any(|child| child["status"].as_str() != Some("closed"));
        if !open {
            let reason = format!("Merged as {commit}");
            gc.call(&["bd", "--rig", &self.rig, "close", part, "--reason", &reason])?;
            say(&format!("closed: part {part}"));
            return Ok(());
        }
        if meta(&bead, "weforge.close.merged_commit") == Some(commit.as_str()) {
            say(&format!("gone: part {part} weforge.close.merged_commit"));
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
