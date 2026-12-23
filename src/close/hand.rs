//! `close hand`: remove a hand's session, the assignment of its beads, its
//! worktree and its branches once its work is merged, or on a recorded
//! decision with `--discard`.
//!
//! The close proves before it removes. Without `--discard` the branch's tip
//! must be merged (an ancestor of the forge's default branch's head, or of the
//! head a proposal read merged at); with or without it, a worktree that is
//! still there must hold no change to a tracked file and no untracked file but
//! a session's litter. A refusal changes nothing. After that each step skips
//! what is already gone, and a step that fails is printed while the later
//! steps still run. The close releases a hand's beads routed nowhere, closes
//! a session that comes back under the alias while it looks again, and reads
//! the beads it released once more at the end.
//!
//! The steps run every call from the city, which the close does not remove.
//! A close run by the session it closes hands itself to a process outside
//! the session: the same command, run from the city with no variable that
//! names the session, as it would be run from another session there. No one
//! reads what that run writes, so it mails the Mayor when it does not finish.

use std::cell::RefCell;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::ORDER_MAIL_SENDER;
use crate::clock::Utc;
use crate::hand::{self, Stop, Target};
use crate::litter::{self, LITTER};
use crate::merged;

use super::{
    Change, Env, HAND_PREFIX, argv, bring_level, call, call_json, change_beyond_litter,
    delete_branch, find_city, forge, git, is_ancestor, list_worktrees, remove_worktree, say, short,
};

/// How long to look again for Gas City's last write, in seconds.
const LOOK_AGAIN: &str = "WEFORGE_CLOSE_LOOK_AGAIN";
const LOOK_AGAIN_DEFAULT: u64 = 150;
/// How often the look-again reads the path.
const POLL: Duration = Duration::from_secs(5);
/// What a release removes from a bead in the same write that returns it to
/// open and unassigned: the routes and the claim's work metadata. Gas City
/// routes an open, unassigned bead that keeps a work branch and the claiming
/// session's id or name back to that session's agent, and restores a route
/// from `gc.run_target`; nothing is ever routed to the agent a hand's session
/// belongs to.
const RELEASE_KEYS: [&str; 9] = [
    "gc.routed_to",
    "gc.run_target",
    "gc.work_branch",
    "gc.work_dir",
    "gc.session_id",
    "gc.session_name",
    "gc.claimed_at",
    "gc.continuation_group",
    "gc.session_affinity",
];
/// The variables that name the hand's session or its directory, which the
/// close a session hands on is run without. Gas City's sweep of the process
/// table ends a process started with the `GC_SESSION_ID` of a closed session,
/// as that session's orphan; the close takes a run with the session's alias
/// or ID for the session itself; and `GC_DIR` is the worktree it removes.
const SESSION_NAMES: [&str; 5] = [
    "GC_SESSION_ID",
    "GC_SESSION_NAME",
    "GC_ALIAS",
    "GC_AGENT",
    "GC_DIR",
];

/// A bead this close released, and the rig whose scope holds it (`None` for
/// the city's).
struct Released {
    rig: Option<String>,
    id: String,
}

/// What `close hand` was asked for.
pub struct Args {
    /// A rig's name, or `city`.
    pub target: String,
    /// The feature's slug.
    pub slug: String,
    /// The repository, for `city` only.
    pub repo: Option<PathBuf>,
    /// A proposal that reads merged at a head holding the tip, or is withdrawn by `--discard`.
    pub proposal: Option<String>,
    /// Skip the proof and remove the branches at any tip.
    pub discard: bool,
    /// This is the run a session's own close handed on.
    pub detached: bool,
}

enum Outcome {
    /// Every step ran; whether one of them failed, and what of the hand's
    /// they left.
    Done {
        failed: bool,
        left: Vec<&'static str>,
    },
    /// This was the session being closed: the parent has printed `detached:`.
    Detached,
    /// This is the child it forked, which could not become the run.
    Unstarted(Stop),
}

/// Run the command; the status is its exit code.
pub fn run(mut args: Args, city: Option<PathBuf>, env: &Env) -> i32 {
    // The repository is named by where it is, before a removal can take a
    // directory its path goes through. One that does not resolve is refused
    // as given.
    if let Some(repo) = args.repo.take() {
        args.repo = Some(lasting_path(repo.clone()).unwrap_or(repo));
    }
    let ended = close(&args, city.clone(), env);
    let code = match &ended {
        Ok(Outcome::Done { failed: false, .. }) | Ok(Outcome::Detached) => 0,
        Ok(Outcome::Done { failed: true, .. }) => 1,
        Ok(Outcome::Unstarted(error)) => {
            eprintln!("close hand: {error}");
            1
        }
        Err(Stop::Refused(message)) => {
            eprintln!("close hand: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("close hand: {message}");
            1
        }
    };
    // The run a session handed on writes to a log: how it ended, where it did
    // not finish, goes to the Mayor. The log holds the reason first, since a
    // mail may take long or never return, and the start lock is let go.
    if (args.detached || matches!(ended, Ok(Outcome::Unstarted(_))))
        && let Some(how) = unfinished(&ended)
    {
        report(&args, city, env, &how);
    }
    code
}

/// How a close that did not finish ended, in words that hold none of its
/// lines, which carry store text.
fn unfinished(ended: &Result<Outcome, Stop>) -> Option<String> {
    let (failed, left) = match ended {
        Err(Stop::Refused(_)) => return Some("was refused and removed nothing".into()),
        Err(Stop::Failed(_)) => return Some("stopped on a failure".into()),
        Ok(Outcome::Detached) => return None,
        Ok(Outcome::Unstarted(_)) => {
            return Some("could not start the run that does its steps".into());
        }
        Ok(Outcome::Done { failed, left }) => (*failed, left),
    };
    let mut how = Vec::new();
    if failed {
        how.push("had a step fail".to_string());
    }
    if !left.is_empty() {
        how.push(format!("left the {}", left.join(" and the ")));
    }
    (!how.is_empty()).then(|| how.join(" and "))
}

/// Where the run a session's own close hands on writes, under the city.
fn log_of(slug: &str) -> String {
    format!(".gc/runtime/packs/weforge-method/close-hand-{slug}.log")
}

/// `word` as a shell reads it back: as written where no character of it means
/// anything to a shell, else in single quotes.
fn quoted(word: &str) -> String {
    let plain = !word.is_empty()
        && word
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-./:,@%+=".contains(&byte));
    if plain {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// Mail the Mayor that the close a session ran on itself ended `how`. A mail
/// that cannot be sent is said on standard error.
fn report(args: &Args, city: Option<PathBuf>, env: &Env, how: &str) {
    let Args { target, slug, .. } = args;
    let alias = if target == "city" {
        format!("{HAND_PREFIX}{slug}")
    } else {
        format!("{target}/{HAND_PREFIX}{slug}")
    };
    let mut command = format!(
        "gc weforge-method close hand {} {}",
        quoted(target),
        quoted(slug)
    );
    if let Some(repo) = &args.repo {
        command += &format!(" --repo {}", quoted(&repo.to_string_lossy()));
    }
    // Under `--discard` the withdrawal is the proposal's only use, and it is
    // done before the close detaches.
    if args.discard {
        command += " --discard";
    } else if let Some(proposal) = &args.proposal {
        // A word of its own that begins with a hyphen would be read as a flag.
        let joint = if proposal.starts_with('-') { "=" } else { " " };
        command += &format!(" --proposal{joint}{}", quoted(proposal));
    }
    let subject = format!("close hand {target} {slug} did not finish");
    let body = format!(
        "The close that {alias} ran on itself {how}. Its lines are in {} under the city. \
         Finish it from the city with `{command}`.",
        log_of(slug)
    );
    let sent = find_city(city, env)
        .and_then(lasting_path)
        .and_then(|city| {
            let mail = argv![
                "--city",
                &city,
                "mail",
                "send",
                "mayor",
                "--notify",
                "--from",
                ORDER_MAIL_SENDER,
                "-s",
                &subject,
                "-m",
                &body,
            ];
            call(env, &city, "gc", &mail, &[])
        });
    if let Err(error) = sent {
        eprintln!("close hand: the Mayor was not mailed: {error}");
    }
}

/// What the steps need to know.
struct Plan<'a> {
    args: &'a Args,
    /// The city, as an absolute path; the steps' calls run from it.
    city: PathBuf,
    target: Target,
    worktree: PathBuf,
    /// Where the hand command keeps the kind record.
    kind_dir: Option<PathBuf>,
    /// The forge's default branch and its head.
    branch: String,
    head: String,
    /// The commit proved merged, when there was a branch to prove.
    proved: Option<String>,
    /// What of the hand's a step has left in place.
    left: RefCell<Vec<&'static str>>,
    env: &'a Env,
}

fn close(args: &Args, city: Option<PathBuf>, env: &Env) -> Result<Outcome, Stop> {
    let here = std::env::current_dir().map_err(|error| Stop::Failed(error.to_string()))?;
    hand::check_slug(&args.slug, &here, env)?;
    let city = lasting_path(find_city(city, env)?)?;
    let hand_args = hand::Args {
        target: args.target.clone(),
        slug: args.slug.clone(),
        repo: args.repo.clone(),
        city: Some(city.clone()),
        no_attach: true,
        kind: None,
        moved: None,
        reason: None,
    };
    let target = hand::resolve_target(&hand_args, &city, &here, env)?;
    let kind_dir = crate::capacity::table::load(&city)
        .ok()
        .map(|table| table.dir(&city));
    let _start_lock = kind_dir
        .as_deref()
        .map(|dir| crate::policy::hands::session_lock(dir, &target.alias))
        .transpose()
        .map_err(Stop::Failed)?;
    // The worktrees directory is often a link; the path git lists, and the one
    // printed, is the real one.
    let worktree = fs::canonicalize(&target.worktrees)
        .unwrap_or_else(|_| target.worktrees.clone())
        .join(format!("{HAND_PREFIX}{}", args.slug));

    let answer = forge(env, &target.repo, &[OsStr::new("default-branch")])?;
    let full = |value: &serde_json::Value| {
        value
            .as_str()
            .filter(|head| head.len() == 40 && head.bytes().all(|b| b.is_ascii_hexdigit()))
            .map(String::from)
    };
    let head = full(&answer["head"]).ok_or_else(|| {
        Stop::Failed("weforge-forge default-branch gave no full head commit".into())
    })?;
    let branch = answer["branch"]
        .as_str()
        .filter(|branch| !branch.is_empty())
        .map(String::from)
        .ok_or_else(|| Stop::Failed("weforge-forge default-branch gave no branch".into()))?;

    let mut plan = Plan {
        args,
        city,
        target,
        worktree,
        kind_dir,
        branch,
        head,
        proved: None,
        left: RefCell::new(Vec::new()),
        env,
    };
    plan.proved = plan.prove()?;
    plan.check_worktree()?;
    plan.steps()
}

impl Plan<'_> {
    fn repo(&self) -> &Path {
        &self.target.repo
    }

    /// Note that `what` of the hand's is left in place.
    fn leaves(&self, what: &'static str) {
        let mut left = self.left.borrow_mut();
        if !left.contains(&what) {
            left.push(what);
        }
    }

    fn slug_ref(&self) -> String {
        format!("refs/heads/{}", self.args.slug)
    }

    /// The local branch's tip.
    fn local_tip(&self) -> Result<Option<String>, Stop> {
        let output = git(
            self.env,
            self.repo(),
            &[
                OsStr::new("rev-parse"),
                OsStr::new("--verify"),
                OsStr::new("--quiet"),
                OsStr::new(&self.slug_ref()),
            ],
            &[1],
        )?;
        Ok((output.status == 0).then(|| output.stdout.trim().to_string()))
    }

    /// The forge's branch of the slug and its head.
    fn forge_branch(&self) -> Result<Option<String>, Stop> {
        let listing = forge(self.env, self.repo(), &[OsStr::new("branches")])?;
        Ok(listing["branches"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|entry| entry["name"].as_str() == Some(self.args.slug.as_str()))
            .and_then(|entry| entry["head"].as_str())
            .map(String::from))
    }

    /// Whether `tip` is merged: in the default branch's head, or in the head a
    /// proposal read merged at.
    fn merged(&self, tip: &str) -> Result<bool, Stop> {
        if is_ancestor(self.env, self.repo(), tip, &self.head) {
            return Ok(true);
        }
        let Some(id) = &self.args.proposal else {
            return Ok(false);
        };
        // `--fetch` brings the merged head into the repository, which an
        // owner's own revision is not yet in, before the proof asks `holds`.
        let state = forge(
            self.env,
            self.repo(),
            &[OsStr::new("state"), OsStr::new(id), OsStr::new("--fetch")],
        )?;
        Ok(merged::merged(&state)
            .is_some_and(|merge| merged::proven(self.env, self.repo(), &merge, &self.head, tip)))
    }

    /// The commit proved merged. A refusal names the tip and the head.
    fn prove(&self) -> Result<Option<String>, Stop> {
        if self.args.discard {
            return Ok(None);
        }
        let tip = match self.local_tip()? {
            Some(tip) => tip,
            // After a run that failed part-way the local branch is gone and
            // the forge's is what is left to prove.
            None => match self.forge_branch()? {
                Some(tip) => tip,
                None => return Ok(None),
            },
        };
        if self.merged(&tip)? {
            Ok(Some(tip))
        } else {
            Err(Stop::Refused(format!(
                "the branch {} is at {tip}, which the default branch's head {} does not hold",
                self.args.slug, self.head
            )))
        }
    }

    /// Whether git lists the worktree.
    fn listed(&self) -> Result<bool, Stop> {
        Ok(list_worktrees(self.env, self.repo())?
            .iter()
            .any(|listed| same_path(&listed.path, &self.worktree)))
    }

    /// A worktree that is still there holds no change to a tracked file and no
    /// untracked file but a session's litter.
    fn check_worktree(&self) -> Result<(), Stop> {
        if !self.listed()? || fs::symlink_metadata(&self.worktree).is_err() {
            return Ok(());
        }
        // Removing the worktree takes its own HEAD with it. A commit only that
        // HEAD holds, as after a detached checkout or a rebase stopped at an
        // edit, would be lost, so the HEAD must be the branch's tip or be
        // merged. This holds under `--discard` too: a decision about a branch
        // is no decision about a commit no branch holds.
        let held = git(
            self.env,
            &self.worktree,
            &[OsStr::new("rev-parse"), OsStr::new("HEAD")],
            &[],
        )?
        .stdout
        .trim()
        .to_string();
        let on_branch = self.local_tip()?.as_deref() == Some(held.as_str());
        if !on_branch && !is_ancestor(self.env, self.repo(), &held, &self.head) {
            return Err(Stop::Refused(format!(
                "{} is at {held}, which is neither the branch {}'s tip nor held by the default branch's head {}",
                self.worktree.display(),
                self.args.slug,
                self.head
            )));
        }
        match change_beyond_litter(self.env, &self.worktree)? {
            None => Ok(()),
            Some(Change::Tracked(entry)) => Err(Stop::Refused(format!(
                "{} has a change to a tracked file: {entry}",
                self.worktree.display()
            ))),
            Some(Change::Untracked(path)) => Err(Stop::Refused(format!(
                "{} holds a file that is not a session's: ?? {path}",
                self.worktree.display()
            ))),
        }
    }

    fn steps(&self) -> Result<Outcome, Stop> {
        let mut failed = false;
        let mut fail = |step: &str, error: Stop| {
            eprintln!("close hand: {step}: {error}");
            failed = true;
        };
        self.withdraw()?;

        let mut released = Vec::new();
        let mut closed_here = false;

        // The session, detaching first when this is the session.
        let alias = &self.target.alias;
        let mut session_closed = true;
        match hand::find_session(&self.city, alias, &self.city, self.env) {
            Err(error) => {
                session_closed = false;
                fail("session", error);
            }
            Ok(None) => say(&format!("gone: session {alias}")),
            Ok(Some(id)) => {
                if self.is_this_session(alias, &id) {
                    return self.detach();
                }
                let closed = call(
                    self.env,
                    &self.city,
                    "gc",
                    &argv!["--city", &self.city, "session", "close", alias],
                    &[],
                );
                match closed {
                    Ok(_) => {
                        say(&format!("closed: session {alias}"));
                        closed_here = true;
                    }
                    Err(error) => {
                        session_closed = false;
                        fail("session", error);
                    }
                }
            }
        }

        // The alias's beads, once the session is closed or gone: a live hand
        // may still be working its bead.
        if session_closed {
            if let Err(error) = self.release_beads(&mut released) {
                fail("beads", error);
            }
        } else {
            self.leaves("beads");
            say(&format!(
                "left: beads of {alias}, its session did not close"
            ));
        }

        // The hand's kind record goes once its session is closed or gone.
        if session_closed && let Err(error) = self.release_kind_record() {
            fail("kind record", error);
        }

        // The worktree, then a look again for Gas City's last write.
        let mut removed = false;
        match self.remove_worktree() {
            Ok(did) => removed = did,
            Err(error) => fail("worktree", error),
        }
        let watch_failed =
            (removed || closed_here || !released.is_empty()) && self.watch(removed, &mut released);
        if let Err(error) = self.check_released(&released) {
            fail("beads", error);
        }

        // The local branch and its remote-tracking refs.
        if let Err(error) = self.remove_branch() {
            fail("branch", error);
        }
        // The forge's branch.
        if let Err(error) = self.remove_forge_branch() {
            fail("forge-branch", error);
        }
        // The main checkout.
        self.bring_level();
        if fs::symlink_metadata(&self.worktree).is_ok() {
            self.leaves("worktree's directory");
        }
        Ok(Outcome::Done {
            failed: failed || watch_failed,
            left: self.left.take(),
        })
    }

    /// Remove the alias's entry from the record of hands' kinds, if the city
    /// has a policy and the record holds one.
    fn release_kind_record(&self) -> Result<(), Stop> {
        let Some(dir) = &self.kind_dir else {
            return Ok(());
        };
        let removed =
            crate::policy::hands::remove(dir, &self.target.alias).map_err(Stop::Failed)?;
        if removed {
            say("released: kind record");
        }
        Ok(())
    }

    /// Release every unclosed bead assigned to the hand's alias, in the
    /// rig's scope and the city's (the city's alone for a hand at the city):
    /// each bead is released by one write while the alias still holds it,
    /// returning it to open and unassigned and removing `RELEASE_KEYS`.
    fn release_beads(&self, released: &mut Vec<Released>) -> Result<(), Stop> {
        let rig = (self.args.target != "city").then_some(self.args.target.as_str());
        for scope in rig.into_iter().map(Some).chain([None]) {
            self.release_scope(scope, released)?;
        }
        Ok(())
    }

    /// The arguments of a `gc bd` call in a rig's scope, or the city's when
    /// `rig` is `None`.
    fn bd(&self, rig: Option<&str>, rest: &[&str]) -> Vec<OsString> {
        let mut args = argv!["--city", &self.city, "bd"].to_vec();
        if let Some(rig) = rig {
            args.extend(argv!["--rig", rig]);
        }
        args.extend(rest.iter().map(OsString::from));
        args
    }

    /// The beads of one scope: a rig's, or the city's when `rig` is `None`.
    fn release_scope(&self, rig: Option<&str>, released: &mut Vec<Released>) -> Result<(), Stop> {
        let alias = self.target.alias.as_str();
        let scope = rig.map_or_else(|| "the city's scope".to_string(), |r| format!("rig {r}"));
        let listing = call_json(
            self.env,
            &self.city,
            "gc",
            &self.bd(
                rig,
                &[
                    "list",
                    "--assignee",
                    alias,
                    "--status",
                    "open,in_progress",
                    "--json",
                    "-n",
                    "0",
                ],
            ),
        )
        .map_err(|error| Stop::Failed(format!("{scope}: list: {error}")))?;
        let beads = listing
            .as_array()
            .ok_or_else(|| Stop::Failed(format!("{scope}: gc bd list gave no list")))?;
        for bead in beads {
            let id = bead["id"]
                .as_str()
                .ok_or_else(|| Stop::Failed("gc bd list gave a bead with no id".into()))?;
            let status = bead["status"].as_str().ok_or_else(|| {
                Stop::Failed(format!("{scope}: gc bd list gave bead {id} with no status"))
            })?;
            let mut rest = vec![
                "update",
                id,
                "--status",
                "open",
                "--assignee",
                "",
                "--if-assignee",
                alias,
                "--if-status",
                status,
            ];
            for key in RELEASE_KEYS {
                rest.extend(["--unset-metadata", key]);
            }
            // Exits 13, having written nothing, when the alias no longer holds
            // the bead or its status has moved.
            let output = call(self.env, &self.city, "gc", &self.bd(rig, &rest), &[13])
                .map_err(|error| Stop::Failed(format!("bead {id}: release: {error}")))?;
            if output.status != 0 {
                say(&format!("left: bead {id} held by another"));
                continue;
            }
            say(&format!("released: bead {id}"));
            released.push(Released {
                rig: rig.map(String::from),
                id: id.to_string(),
            });
        }
        Ok(())
    }

    /// `--discard` withdraws an open proposal before anything is removed.
    fn withdraw(&self) -> Result<(), Stop> {
        let (true, Some(id)) = (self.args.discard, &self.args.proposal) else {
            return Ok(());
        };
        let state = forge(
            self.env,
            self.repo(),
            &[OsStr::new("state"), OsStr::new(id)],
        )?;
        if state["status"].as_str() == Some("open") {
            forge(
                self.env,
                self.repo(),
                &[OsStr::new("delete"), OsStr::new(id)],
            )?;
            say(&format!("removed: proposal {id}"));
        }
        Ok(())
    }

    /// The close is being run by the session it closes.
    fn is_this_session(&self, alias: &str, id: &str) -> bool {
        let is = |name: &str, value: &str| {
            self.env
                .get(OsStr::new(name))
                .is_some_and(|have| !have.is_empty() && have == OsStr::new(value))
        };
        is("GC_ALIAS", alias) || (!id.is_empty() && is("GC_SESSION_ID", id))
    }

    /// Fork, so that the steps run outside the session's process tree and its
    /// process group: the child makes its own session and, once its parent
    /// has exited, becomes the same close run from the city without the
    /// session's names. The parent prints the child's pid and returns
    /// `Detached`; the child returns only where it could not become that run.
    fn detach(&self) -> Result<Outcome, Stop> {
        let program = std::env::current_exe()
            .map_err(|error| Stop::Failed(format!("the close's own program: {error}")))?;
        let mut again = Command::new(program);
        again
            .args(self.again_args()?)
            .current_dir(&self.city)
            .env_clear()
            .envs(
                self.env.iter().filter(|(name, _)| {
                    !SESSION_NAMES.iter().any(|drop| name.as_os_str() == *drop)
                }),
            )
            .env("PWD", &self.city);
        let log = self.city.join(log_of(&self.args.slug));
        let failed = |path: &Path, error: std::io::Error| {
            Stop::Failed(format!("{}: {error}", path.display()))
        };
        if let Some(parent) = log.parent() {
            fs::create_dir_all(parent).map_err(|error| failed(parent, error))?;
        }
        let file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log)
            .map_err(|error| failed(&log, error))?;
        let null =
            fs::File::open("/dev/null").map_err(|error| failed(Path::new("/dev/null"), error))?;
        let parent = std::process::id() as libc::pid_t;
        // SAFETY: `fork` is sound here because no thread but this one is
        // running: everything before it starts its children through
        // `process::run`, whose `Command::output` starts no thread, and
        // nothing in `close` spawns one. The child therefore goes on to run
        // ordinary Rust code, as a program started fresh would, with no lock
        // held by a thread that no longer exists.
        let pid = unsafe { libc::fork() };
        if pid == -1 {
            return Err(Stop::Failed(format!(
                "fork: {}",
                std::io::Error::last_os_error()
            )));
        }
        if pid > 0 {
            say(&format!("detached: {pid}"));
            return Ok(Outcome::Detached);
        }

        // The child. A failure from here goes up to `run`, which lets go of
        // the start lock, prints it on standard error, which is the log once
        // its descriptor is in place, and tells the Mayor, since the parent
        // has already reported `detached:`.
        Ok(Outcome::Unstarted(Self::become_run(
            again, &file, &null, parent,
        )))
    }

    /// In the forked child: leave the session, send what is written to `file`,
    /// wait for `parent` to exit and become `again`. Returns only why it could
    /// not.
    fn become_run(
        mut again: Command,
        file: &fs::File,
        null: &fs::File,
        parent: libc::pid_t,
    ) -> Stop {
        let os_error =
            |call: &str| Stop::Failed(format!("{call}: {}", std::io::Error::last_os_error()));
        // SAFETY: `setsid` takes no argument and touches no memory; it fails
        // only for a process-group leader, which a fresh child is not.
        if unsafe { libc::setsid() } == -1 {
            return os_error("setsid");
        }
        // Standard error first, so that a later failure reaches the log.
        for (from, onto) in [(file, 2), (file, 1), (null, 0)] {
            // SAFETY: both descriptors are open, `from` owned by a `File` that
            // outlives the call, and `dup2` only copies a descriptor.
            if unsafe { libc::dup2(from.as_raw_fd(), onto) } == -1 {
                return os_error("dup2");
            }
        }
        // Run the steps only when the parent, which is the session's own
        // process tree, has exited.
        while std::os::unix::process::parent_id() as libc::pid_t == parent {
            std::thread::sleep(Duration::from_millis(100));
        }
        // A forked process keeps the environment its parent was started with
        // in `/proc/<pid>/environ`, whatever it sets later, so only a new
        // program image leaves the session's names behind. The new image
        // proves again before it removes, as a close from the city does.
        let error = again.exec();
        Stop::Failed(format!(
            "{}: {error}",
            again.get_program().to_string_lossy()
        ))
    }

    /// The close's own arguments, with every path absolute, for the run from
    /// the city. Under `--discard` the proposal is left out: the withdrawal,
    /// its only use there, is done before the close detaches, and a second
    /// read of a deleted proposal would fail the run.
    fn again_args(&self) -> Result<Vec<OsString>, Stop> {
        let args = self.args;
        let mut again = argv![
            "hand",
            &args.target,
            &args.slug,
            "--city",
            &self.city,
            "--detached",
        ]
        .to_vec();
        if let Some(repo) = &args.repo {
            again.extend(argv!["--repo", repo]);
        }
        if let Some(proposal) = &args.proposal
            && !args.discard
        {
            // Joined, so that one beginning with a hyphen is still its value.
            again.push(format!("--proposal={proposal}").into());
        }
        if args.discard {
            again.push("--discard".into());
        }
        Ok(again)
    }

    /// Remove the worktree and say so. Returns whether something was removed.
    fn remove_worktree(&self) -> Result<bool, Stop> {
        let path = &self.worktree;
        if self.listed()? {
            remove_worktree(self.env, self.repo(), path)?;
            say(&format!("removed: worktree {}", path.display()));
            return Ok(true);
        }
        if fs::symlink_metadata(path).is_err() {
            say(&format!("gone: worktree {}", path.display()));
            return Ok(false);
        }
        self.settle_directory()
    }

    /// A directory at the worktree's path that git does not list: removed when
    /// it holds nothing but litter, else left.
    fn settle_directory(&self) -> Result<bool, Stop> {
        let path = &self.worktree;
        let meta = fs::symlink_metadata(path)
            .map_err(|error| Stop::Failed(format!("{}: {error}", path.display())))?;
        let first_other = if meta.is_dir() {
            if litter::only_litter(path)
                .map_err(|error| Stop::Failed(format!("{}: {error}", path.display())))?
            {
                fs::remove_dir_all(path)
                    .map_err(|error| Stop::Failed(format!("{}: {error}", path.display())))?;
                say(&format!("removed: directory {}", path.display()));
                return Ok(true);
            }
            entries(path)
                .into_iter()
                .find(|name| !LITTER.contains(&name.as_str()))
                .unwrap_or_default()
        } else {
            "it is not a directory".to_string()
        };
        self.leaves("worktree's directory");
        say(&format!(
            "left: directory {}: it holds {first_other}",
            path.display()
        ));
        Ok(false)
    }

    /// Look again every five seconds for the seconds the variable gives, for
    /// what Gas City does after a session closes: it writes into the
    /// session's directory, and it may start a session under the alias
    /// again. A directory that comes back holding nothing but litter is
    /// removed again, and one holding anything else is left and no longer
    /// watched. A session open under the alias is closed, and the alias's
    /// beads are released again, since it may have claimed one. Returns
    /// whether a step failed, each failure printed.
    fn watch(&self, removed: bool, released: &mut Vec<Released>) -> bool {
        let seconds = self
            .env
            .get(OsStr::new(LOOK_AGAIN))
            .and_then(|value| value.to_str())
            .and_then(|value| value.trim().parse::<u64>().ok())
            .unwrap_or(LOOK_AGAIN_DEFAULT);
        if seconds == 0 {
            return false;
        }
        let path = &self.worktree;
        let alias = &self.target.alias;
        let mut directory = removed;
        let mut failed = false;
        if directory {
            say(&format!(
                "waiting: {} for Gas City's last write",
                path.display()
            ));
        }
        let deadline = Instant::now() + Duration::from_secs(seconds);
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return failed;
            }
            std::thread::sleep(POLL.min(remaining));
            if directory && fs::symlink_metadata(path).is_ok() {
                say(&format!(
                    "returned: {} at {}, its newest file written at {}: {}",
                    path.display(),
                    utc(SystemTime::now()),
                    utc(newest(path)),
                    entries(path).join(", ")
                ));
                match self.settle_directory() {
                    Ok(true) => {}
                    Ok(false) => directory = false,
                    Err(error) => {
                        eprintln!("close hand: directory: {error}");
                        failed = true;
                        directory = false;
                    }
                }
            }
            match hand::find_session(&self.city, alias, &self.city, self.env) {
                Ok(None) => {}
                Err(error) => {
                    eprintln!("close hand: session: {error}");
                    failed = true;
                }
                Ok(Some(_)) => {
                    say(&format!(
                        "returned: session {alias} at {}",
                        utc(SystemTime::now())
                    ));
                    let closed = call(
                        self.env,
                        &self.city,
                        "gc",
                        &argv!["--city", &self.city, "session", "close", alias],
                        &[],
                    );
                    match closed {
                        Ok(_) => {
                            say(&format!("closed: session {alias}"));
                            if let Err(error) = self.release_beads(released) {
                                eprintln!("close hand: beads: {error}");
                                failed = true;
                            }
                        }
                        Err(error) => {
                            eprintln!("close hand: session: {error}");
                            failed = true;
                        }
                    }
                }
            }
        }
    }

    /// Read each bead this close released, and clear one that, open and
    /// unassigned, has come to carry a route or a claim's key since, so that
    /// no bead the close released is left routed. One that someone holds now
    /// is theirs, and is left.
    fn check_released(&self, released: &[Released]) -> Result<(), Stop> {
        for bead in released {
            let (rig, id) = (bead.rig.as_deref(), bead.id.as_str());
            let shown = call_json(
                self.env,
                &self.city,
                "gc",
                &self.bd(rig, &["show", id, "--json"]),
            )
            .map_err(|error| Stop::Failed(format!("bead {id}: show: {error}")))?;
            // `bd show --json` gives a list of the one bead.
            let row = shown
                .as_array()
                .and_then(|rows| rows.first())
                .unwrap_or(&shown);
            // A key counts only with a value: upstream writes some as "".
            let carries = RELEASE_KEYS.iter().any(|key| {
                row["metadata"][*key]
                    .as_str()
                    .is_some_and(|value| !value.is_empty())
            });
            if !carries {
                continue;
            }
            let open = row["status"].as_str() == Some("open");
            let unassigned = row["assignee"].as_str().unwrap_or("").is_empty();
            if !(open && unassigned) {
                say(&format!("left: bead {id} held by another"));
                continue;
            }
            let mut rest = vec!["update", id, "--if-assignee", "", "--if-status", "open"];
            for key in RELEASE_KEYS {
                rest.extend(["--unset-metadata", key]);
            }
            // Exits 13, having written nothing, when someone claimed it since.
            let output = call(self.env, &self.city, "gc", &self.bd(rig, &rest), &[13])
                .map_err(|error| Stop::Failed(format!("bead {id}: clear: {error}")))?;
            if output.status == 0 {
                say(&format!("unrouted: bead {id}"));
            } else {
                say(&format!("left: bead {id} held by another"));
            }
        }
        Ok(())
    }

    /// The local branch, and the remote-tracking refs that follow it. A
    /// remote-tracking ref holds no work, so it goes whenever the local branch
    /// is deleted or already gone, and stays only with a branch that is left.
    fn remove_branch(&self) -> Result<(), Stop> {
        let slug = &self.args.slug;
        match self.local_tip()? {
            None => say(&format!("gone: branch {slug}")),
            Some(tip) => {
                if !(self.args.discard || self.proved.as_deref() == Some(tip.as_str())) {
                    self.leaves("branch");
                    say(&format!(
                        "left: branch {slug}: its tip {} is not the commit proved merged",
                        short(&tip)
                    ));
                    return Ok(());
                }
                delete_branch(self.env, self.repo(), slug, false, None)?;
            }
        }
        self.remove_tracking_refs()
    }

    /// Each `refs/remotes/<remote>/<slug>`.
    fn remove_tracking_refs(&self) -> Result<(), Stop> {
        let slug = &self.args.slug;
        let listing = git(
            self.env,
            self.repo(),
            &[
                OsStr::new("for-each-ref"),
                OsStr::new("--format=%(refname)"),
                OsStr::new(&format!("refs/remotes/*/{slug}")),
            ],
            &[],
        )?;
        for name in listing.stdout.lines() {
            // `refs/remotes/<remote>/<slug>` alone, not a deeper name that
            // ends with the slug.
            let tracking = name
                .strip_prefix("refs/remotes/")
                .and_then(|rest| rest.strip_suffix(slug.as_str()))
                .and_then(|remote| remote.strip_suffix('/'))
                .is_some_and(|remote| !remote.is_empty() && !remote.contains('/'));
            if tracking {
                git(
                    self.env,
                    self.repo(),
                    &[OsStr::new("update-ref"), OsStr::new("-d"), OsStr::new(name)],
                    &[],
                )?;
                say(&format!("removed: branch {name}"));
            }
        }
        Ok(())
    }

    /// The forge's branch of the slug, at the commit proved merged or any
    /// commit the default branch holds.
    fn remove_forge_branch(&self) -> Result<(), Stop> {
        let slug = &self.args.slug;
        let Some(head) = self.forge_branch()? else {
            say(&format!("gone: forge-branch {slug}"));
            return Ok(());
        };
        let merged = self.args.discard
            || self.proved.as_deref() == Some(head.as_str())
            || is_ancestor(self.env, self.repo(), &head, &self.head);
        if !merged {
            self.leaves("forge branch");
            say(&format!(
                "left: forge-branch {slug}: its head {} is not merged",
                short(&head)
            ));
            return Ok(());
        }
        forge(
            self.env,
            self.repo(),
            &[
                OsStr::new("delete-ref"),
                OsStr::new(&self.slug_ref()),
                OsStr::new("--lease"),
                OsStr::new(&head),
            ],
        )?;
        say(&format!("removed: forge-branch {slug}"));
        Ok(())
    }

    /// The repository's main checkout, the first worktree git lists, is
    /// brought level with the default branch's head.
    fn bring_level(&self) {
        let main = list_worktrees(self.env, self.repo())
            .ok()
            .and_then(|listed| listed.into_iter().next())
            .map_or_else(|| self.repo().to_path_buf(), |main| main.path);
        bring_level(self.env, &main, &self.branch, &self.head);
    }
}

/// A path the close was given, the city or the repository, as an absolute path
/// that does not pass through the worktree the close removes: one with a `..`
/// in it, such as `--city ../../..` from inside the worktree, is resolved to
/// its real path while it still exists; any other is kept as given, made
/// absolute.
fn lasting_path(path: PathBuf) -> Result<PathBuf, Stop> {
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

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The names at the top of a directory, sorted.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The newest modification time under `dir`, `dir` itself included.
fn newest(dir: &Path) -> SystemTime {
    let mut latest = fs::symlink_metadata(dir)
        .and_then(|meta| meta.modified())
        .unwrap_or(UNIX_EPOCH);
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let modified = match entry.file_type() {
            Ok(kind) if kind.is_dir() => newest(&path),
            _ => entry
                .metadata()
                .and_then(|meta| meta.modified())
                .unwrap_or(UNIX_EPOCH),
        };
        latest = latest.max(modified);
    }
    latest
}

fn utc(time: SystemTime) -> Utc {
    Utc(time
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or(0))
}
