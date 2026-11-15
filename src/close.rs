//! Remove what a change's merged work left.
//!
//! `weforge-close` has three entries: `hand` for a hand's worktree, session and
//! branches, `build` for a build's convoy and part, and `sweep` for what no
//! entry names. Only `sweep` is not made yet: the parser accepts it and the
//! program refuses until its task lands.
//!
//! A close removes only what it can prove is merged or empty, prints what it
//! leaves and why, and removes work that will never merge only when `--discard`
//! says someone decided it. Its lines, one each on standard output: `removed:`,
//! `closed:`, `moved:`, `gone:` for a thing already absent, `left:` with a
//! reason, `waiting:`, `returned:` and `detached:`.
//!
//! Exit 0 done; 1 a command it ran failed, after every later step has run; 2 a
//! refusal or invalid arguments, before anything is changed.

pub mod build;
pub mod hand;

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::hand::Stop;
use crate::process;

pub type Env = HashMap<OsString, OsString>;

macro_rules! argv {
    ($($arg:expr),* $(,)?) => { [$(::std::ffi::OsString::from($arg)),*] };
}
pub(crate) use argv;

/// The entry the command was asked for.
pub enum Entry {
    Build {
        build_root: String,
        rig: Option<String>,
        discard: bool,
    },
    Hand(hand::Args),
    Sweep {
        dry_run: bool,
    },
}

/// What the command was asked for.
pub struct Args {
    /// The city, when `GC_CITY` does not name it.
    pub city: Option<PathBuf>,
    pub entry: Entry,
}

/// Run the command; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    match args.entry {
        Entry::Hand(hand_args) => hand::run(hand_args, args.city, env),
        Entry::Build {
            build_root,
            rig,
            discard,
        } => build::run(build_root, rig, discard, args.city, env),
        Entry::Sweep { .. } => not_yet("sweep"),
    }
}

fn not_yet(entry: &str) -> i32 {
    eprintln!("close: {entry} is not made yet");
    2
}

/// One line on standard output, flushed at once: a close that dies part-way
/// has said what it did.
pub fn say(line: &str) {
    println!("{line}");
    let _ = std::io::stdout().flush();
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
pub fn forge(env: &Env, repo: &Path, rest: &[&OsStr]) -> Result<Value, Stop> {
    let mut args = argv!["--repo", repo].to_vec();
    args.extend(rest.iter().map(|arg| arg.to_os_string()));
    call_json(env, repo, "weforge-forge", &args)
}

/// Git in `repo`; the output of a command that exited 0 or one of `allowed`.
pub fn git(
    env: &Env,
    repo: &Path,
    rest: &[&OsStr],
    allowed: &[i32],
) -> Result<process::Output, Stop> {
    let mut args = argv!["-C", repo].to_vec();
    args.extend(rest.iter().map(|arg| arg.to_os_string()));
    call(env, repo, "git", &args, allowed)
}

/// Whether `ancestor` is an ancestor of, or the same as, `descendant` in
/// `repo`. A commit the repository lacks is no ancestor.
pub fn is_ancestor(env: &Env, repo: &Path, ancestor: &str, descendant: &str) -> bool {
    git(
        env,
        repo,
        &[
            OsStr::new("merge-base"),
            OsStr::new("--is-ancestor"),
            OsStr::new(ancestor),
            OsStr::new(descendant),
        ],
        &(1..=255).collect::<Vec<_>>(),
    )
    .is_ok_and(|output| output.status == 0)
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

/// The first twelve hex digits of a commit.
pub fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
}

/// Bring `checkout` level with `commit`, the forge's default branch's head, by
/// a fast-forward, when it is on that branch with no change to a tracked file.
/// Any other case, or a refused merge, is left with its reason.
pub fn bring_level(env: &Env, checkout: &Path, branch: &str, commit: &str) {
    let reason = |why: String| {
        say(&format!("left: checkout {}: {why}", checkout.display()));
    };
    let current = match git(
        env,
        checkout,
        &[OsStr::new("rev-parse"), OsStr::new("HEAD")],
        &[],
    ) {
        Ok(output) => output.stdout.trim().to_string(),
        Err(error) => return reason(error.to_string()),
    };
    if current == commit {
        return;
    }
    let on = git(
        env,
        checkout,
        &[
            OsStr::new("symbolic-ref"),
            OsStr::new("--short"),
            OsStr::new("--quiet"),
            OsStr::new("HEAD"),
        ],
        &[1],
    )
    .map(|output| output.stdout.trim().to_string())
    .unwrap_or_default();
    if on != branch {
        return reason(if on.is_empty() {
            format!("it is on no branch, not {branch}")
        } else {
            format!("it is on {on}, not {branch}")
        });
    }
    match git(
        env,
        checkout,
        &[
            OsStr::new("status"),
            OsStr::new("--porcelain"),
            OsStr::new("--untracked-files=no"),
        ],
        &[],
    ) {
        Ok(output) if output.stdout.trim().is_empty() => {}
        Ok(_) => return reason("it has changes to tracked files".into()),
        Err(error) => return reason(error.to_string()),
    }
    match git(
        env,
        checkout,
        &[
            OsStr::new("merge"),
            OsStr::new("--ff-only"),
            OsStr::new(commit),
        ],
        &[],
    ) {
        Ok(_) => say(&format!(
            "moved: {} {}..{}",
            checkout.display(),
            short(&current),
            short(commit)
        )),
        Err(error) => reason(
            error
                .to_string()
                .lines()
                .next()
                .unwrap_or("the merge was refused")
                .to_string(),
        ),
    }
}
