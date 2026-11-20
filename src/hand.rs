//! Start a hand in a change's worktree: make the worktree, start the hand
//! session in it with the slug as its alias, and attach.
//!
//! Exit 0 done, 1 failed (git, gc or the forge), 2 usage or refused.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::{litter, process};

type Env = HashMap<OsString, OsString>;

/// What the command was asked for.
pub struct Args {
    /// A rig's name, or `city`.
    pub target: String,
    /// The change's slug.
    pub slug: String,
    /// The repository, for `city` only.
    pub repo: Option<PathBuf>,
    /// The city, when `GC_CITY` does not name it.
    pub city: Option<PathBuf>,
    /// Create the session without attaching to it.
    pub no_attach: bool,
}

/// Why the command stopped: refused (exit 2) or failed (exit 1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    Refused(String),
    Failed(String),
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Stop::Refused(message) | Stop::Failed(message) => f.write_str(message),
        }
    }
}

impl From<process::CommandError> for Stop {
    fn from(error: process::CommandError) -> Stop {
        Stop::Failed(error.to_string())
    }
}

macro_rules! argv {
    ($($arg:expr),* $(,)?) => { [$(OsString::from($arg)),*] };
}

/// Where the hand works and what it is called.
pub struct Target {
    /// The repository the worktree belongs to.
    pub repo: PathBuf,
    /// The directory the change's worktree goes in.
    pub worktrees: PathBuf,
    /// The session's template: `<rig>/weforge-method.hand` or `weforge-method.hand`.
    pub template: String,
    /// The session's alias: `<rig>/weforge-method.<slug>` or `weforge-method.<slug>`.
    pub alias: String,
}

/// Run the command; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    match start(&args, env) {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("hand: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("hand: {message}");
            1
        }
    }
}

fn start(args: &Args, env: &Env) -> Result<(), Stop> {
    let here = std::env::current_dir().map_err(|error| Stop::Failed(error.to_string()))?;
    check_slug(&args.slug, &here, env)?;
    let city = find_city(args, env)?;
    let target = resolve_target(args, &city, &here, env)?;
    // The worktrees directory is often a link; the path printed, and the one
    // git lists, is the real one.
    fs::create_dir_all(&target.worktrees)
        .map_err(|error| Stop::Failed(format!("{}: {error}", target.worktrees.display())))?;
    let worktree = fs::canonicalize(&target.worktrees)
        .map_err(|error| Stop::Failed(format!("{}: {error}", target.worktrees.display())))?
        .join(format!("weforge-method.{}", args.slug));
    let (made, branch) = ensure_worktree(&target, &worktree, &args.slug, env)?;
    say(&format!(
        "worktree: {} {}",
        worktree.display(),
        if made { "made" } else { "reused" }
    ));
    say(&format!(
        "branch: {} {}",
        args.slug,
        if branch { "made" } else { "existing" }
    ));
    let existing = find_session(&city, &target.alias, &here, env)?;
    let outcome = start_or_attach(args, &city, &target, existing.as_deref(), &here, env)?;
    say(&format!("session: {} {outcome}", target.alias));
    say(&format!("mail: {}", target.alias));
    Ok(())
}

fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
}

fn call(
    env: &Env,
    cwd: &Path,
    program: &str,
    args: &[OsString],
    allowed: &[i32],
) -> Result<process::Output, Stop> {
    Ok(process::run(OsStr::new(program), args, cwd, env, allowed)?)
}

/// A slug is a valid branch name and one path component.
pub fn check_slug(slug: &str, here: &Path, env: &Env) -> Result<(), Stop> {
    if slug.contains('/') {
        return Err(Stop::Refused(format!("the slug {slug:?} holds a slash")));
    }
    // `--branch` expands `@{-N}` to the branch last checked out, so the slug
    // is a branch name only when git prints it back unchanged.
    let valid = process::run(
        OsStr::new("git"),
        &argv!["check-ref-format", "--branch", slug],
        here,
        env,
        &(1..=255).collect::<Vec<_>>(),
    )
    .map(|output| output.status == 0 && output.stdout.trim() == slug)
    .unwrap_or(false);
    if valid && !slug.starts_with('-') {
        Ok(())
    } else {
        Err(Stop::Refused(format!(
            "the slug {slug:?} is not a valid branch name"
        )))
    }
}

/// The city: `--city`, else `GC_CITY`.
fn find_city(args: &Args, env: &Env) -> Result<PathBuf, Stop> {
    args.city
        .clone()
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|city| !city.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| Stop::Refused("the city is unknown: set GC_CITY or pass --city".into()))
}

/// `resolve_target`: the repository, the worktrees directory and the names of
/// the hand session, from a rig's entry in the city or from `--repo`.
pub fn resolve_target(args: &Args, city: &Path, here: &Path, env: &Env) -> Result<Target, Stop> {
    if args.target == "city" {
        let repo = args
            .repo
            .clone()
            .ok_or_else(|| Stop::Refused("city needs --repo <path>".into()))?;
        let is_repository = process::run(
            OsStr::new("git"),
            &argv!["-C", &repo, "rev-parse", "--git-dir"],
            here,
            env,
            &(1..=255).collect::<Vec<_>>(),
        )
        .map(|output| output.status == 0)
        .unwrap_or(false);
        if !is_repository {
            return Err(Stop::Refused(format!(
                "{} is not a git repository",
                repo.display()
            )));
        }
        return Ok(Target {
            repo,
            worktrees: city.join(".gc/worktrees"),
            template: "weforge-method.hand".into(),
            alias: format!("weforge-method.{}", args.slug),
        });
    }
    if args.repo.is_some() {
        return Err(Stop::Refused("--repo is for city only".into()));
    }
    let listing = crate::rigs::listing_or(city, || {
        gc_json(city, &["rig", "list", "--json"], here, env)
    })?;
    let rig = listing["rigs"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|rig| {
            rig["name"].as_str() == Some(args.target.as_str()) && rig["hq"].as_bool() != Some(true)
        })
        .ok_or_else(|| Stop::Refused(format!("no rig named {}", args.target)))?;
    let path = rig["path"]
        .as_str()
        .filter(|path| !path.is_empty())
        .ok_or_else(|| Stop::Failed(format!("the rig {} lists no path", args.target)))?;
    let repo = PathBuf::from(path);
    Ok(Target {
        worktrees: repo.join("worktrees"),
        repo,
        template: format!("{}/weforge-method.hand", args.target),
        alias: format!("{}/weforge-method.{}", args.target, args.slug),
    })
}

fn gc_args(city: &Path, rest: &[&str]) -> Vec<OsString> {
    let mut full = argv!["--city", city].to_vec();
    full.extend(rest.iter().map(OsString::from));
    full
}

fn gc_json(city: &Path, rest: &[&str], here: &Path, env: &Env) -> Result<Value, Stop> {
    let output = call(env, here, "gc", &gc_args(city, rest), &[])?;
    serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("gc {}: {error}", rest.join(" "))))
}

/// `ensure_worktree`: the change's worktree, made on its branch or reused.
/// Returns whether the worktree was made and whether the branch was.
pub fn ensure_worktree(
    target: &Target,
    worktree: &Path,
    slug: &str,
    env: &Env,
) -> Result<(bool, bool), Stop> {
    let repo = &target.repo;
    let listing = call(
        env,
        repo,
        "git",
        &argv!["-C", repo, "worktree", "list", "--porcelain"],
        &[],
    )?;
    let present = fs::symlink_metadata(worktree).is_ok();
    let listed = listing
        .stdout
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .any(|path| same_path(Path::new(path), worktree));
    if present && listed {
        return Ok((false, false));
    }
    if present && !is_litter_directory(worktree) {
        return Err(Stop::Refused(format!(
            "{} exists and is not a worktree of {}",
            worktree.display(),
            repo.display()
        )));
    }
    if present {
        // A session's files alone are no change's work: take the path as
        // absent, as a worktree is made at it below.
        fs::remove_dir_all(worktree)
            .map_err(|error| Stop::Failed(format!("{}: {error}", worktree.display())))?;
    }
    let branch = format!("refs/heads/{slug}");
    let exists = call(
        env,
        repo,
        "git",
        &argv!["-C", repo, "rev-parse", "--verify", "--quiet", &branch],
        &[1],
    )?
    .status
        == 0;
    if exists {
        call(
            env,
            repo,
            "git",
            &argv!["-C", repo, "worktree", "add", worktree, slug],
            &[],
        )?;
        return Ok((true, false));
    }
    let head = default_head(repo, env)?;
    call(
        env,
        repo,
        "git",
        &argv!["-C", repo, "worktree", "add", "-b", slug, worktree, head],
        &[],
    )?;
    Ok((true, true))
}

/// A directory, not a link to one, holding nothing but a session's files.
fn is_litter_directory(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
        && litter::only_litter(path).unwrap_or(false)
}

fn same_path(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// The forge's canonical head of the default branch.
fn default_head(repo: &Path, env: &Env) -> Result<String, Stop> {
    let output = call(
        env,
        repo,
        "weforge-forge",
        &argv!["--repo", repo, "default-branch"],
        &[],
    )?;
    let answer: Value = serde_json::from_str(&output.stdout)
        .map_err(|error| Stop::Failed(format!("weforge-forge default-branch: {error}")))?;
    answer["head"]
        .as_str()
        .filter(|head| head.len() == 40 && head.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(String::from)
        .ok_or_else(|| Stop::Failed("weforge-forge default-branch gave no full head commit".into()))
}

/// `find_session`: the id of an open session with the alias, if any.
pub fn find_session(
    city: &Path,
    alias: &str,
    here: &Path,
    env: &Env,
) -> Result<Option<String>, Stop> {
    let listing = gc_json(
        city,
        &["session", "list", "--json", "--state", "all"],
        here,
        env,
    )?;
    Ok(listing["sessions"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|session| {
            session["alias"].as_str() == Some(alias) && session["closed"].as_bool() == Some(false)
        })
        .map(|session| session["id"].as_str().unwrap_or("").to_string()))
}

/// `start_or_attach`: attach to the open session, or start one. Returns the
/// session's outcome for the output: `started`, `existing` or `attached`.
pub fn start_or_attach(
    args: &Args,
    city: &Path,
    target: &Target,
    existing: Option<&str>,
    here: &Path,
    env: &Env,
) -> Result<String, Stop> {
    // The inner tmux client refuses to start inside a pane of the same server;
    // dropping TMUX bypasses that on purpose.
    let mut inner = env.clone();
    inner.remove(OsStr::new("TMUX"));
    match existing {
        Some(id) if args.no_attach => Ok(format!("existing {id}").trim_end().to_string()),
        Some(_) => {
            attach(city, &target.alias, here, &inner)?;
            Ok("attached".into())
        }
        None => {
            let mut rest = vec![
                "session",
                "new",
                &target.template,
                "--alias",
                &args.slug,
                "--title",
                &args.slug,
            ];
            if args.no_attach {
                rest.push("--no-attach");
                call(&inner, here, "gc", &gc_args(city, &rest), &[])?;
            } else {
                run_attached(&inner, here, &gc_args(city, &rest))?;
            }
            Ok("started".into())
        }
    }
}

fn attach(city: &Path, alias: &str, here: &Path, env: &Env) -> Result<(), Stop> {
    run_attached(env, here, &gc_args(city, &["session", "attach", alias]))
}

fn run_attached(env: &Env, here: &Path, args: &[OsString]) -> Result<(), Stop> {
    let status = process::run_attached(OsStr::new("gc"), args, here, env)?;
    if status == 0 {
        Ok(())
    } else {
        Err(Stop::Failed(format!("gc exited {status}")))
    }
}
