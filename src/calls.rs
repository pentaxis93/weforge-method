//! What the pack's programs share to call `gc`, git and the forge, and to say
//! what they did.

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

/// The real path of `path`, or `path` itself when it is not there.
pub fn real(path: &Path) -> PathBuf {
    fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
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
    /// The reason it is locked with, empty where none was given.
    pub locked: Option<String>,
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
            let mut locked = None;
            for line in block.lines() {
                if let Some(value) = line.strip_prefix("worktree ") {
                    path = Some(PathBuf::from(value));
                } else if let Some(value) = line.strip_prefix("HEAD ") {
                    head = value.to_string();
                } else if let Some(value) = line.strip_prefix("branch ") {
                    branch = value.strip_prefix("refs/heads/").map(String::from);
                } else if line == "prunable" || line.starts_with("prunable ") {
                    prunable = true;
                } else if let Some(reason) = line.strip_prefix("locked") {
                    locked = Some(reason.trim_start().to_string());
                }
            }
            Some(ListedWorktree {
                path: path?,
                head,
                branch,
                prunable,
                locked,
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

/// The first twelve hex digits of a commit.
pub fn short(commit: &str) -> &str {
    commit.get(..12).unwrap_or(commit)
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
