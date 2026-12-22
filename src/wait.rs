//! The wait's record: the few keys on a bead that say a proposal waits for its
//! owner, and `weforge-wait record`, which writes them for a hand's or the
//! Mayor's proposal.
//!
//! This module names the keys and alone reads and writes them. Each key is
//! one key of the bead's metadata; a set is a value of members separated by
//! single spaces. A writer of a set adds what is missing and keeps the rest; a
//! reader asks membership alone. A value that does not fit its layout is read
//! as absent and reported once on standard error, so that a hand-edited key
//! costs a mail and never hides an entry.
//!
//! `record` writes the proposal, the repository and the time where the bead
//! holds no record, adds the head to `heads`, and changes nothing else, so
//! that running it again writes nothing. Its lines, one each on standard
//! output: `recorded: <key>` for a key it wrote, and `level: <bead>` where it
//! wrote nothing.
//!
//! Exit 0 done or level; 1 a command failed; 2 refused, before any write.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::clock::Utc;
use crate::close::{Env, argv, call, git, meta, say};
use crate::hand::Stop;

pub const PROPOSAL: &str = "weforge.wait.proposal";
pub const REPOSITORY: &str = "weforge.wait.repository";
pub const SINCE: &str = "weforge.wait.since";
pub const BUILD: &str = "weforge.wait.build";
pub const HEADS: &str = "weforge.wait.heads";
pub const DECLINED: &str = "weforge.wait.declined";
pub const READ: &str = "weforge.wait.read";
pub const MERGED: &str = "weforge.wait.merged";
pub const REPORTED: &str = "weforge.wait.reported";
pub const UNANSWERED: &str = "weforge.wait.unanswered";

/// What an owner's entry on a proposal can be.
const KINDS: [&str; 3] = ["comment", "review", "code"];

/// The cases the patrol reports, each at most once in `reported`.
const CASES: [&str; 6] = [
    "unreadable",
    "cannot-merge",
    "owner-unnamed",
    "owner-is-factory",
    "close-failed",
    "merged",
];

/// A wait's record as a bead holds it. A key that is absent, or whose value
/// does not fit its layout, is `None` or empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    pub proposal: Option<String>,
    pub repository: Option<PathBuf>,
    pub since: Option<String>,
    pub build: Option<String>,
    pub heads: Vec<String>,
    pub declined: Option<String>,
    pub read: Vec<String>,
    pub merged: Option<String>,
    pub reported: Vec<String>,
    pub unanswered: Option<String>,
}

impl Record {
    /// The record in a bead's metadata, and one line for each value that was
    /// read as absent.
    pub fn parse(bead: &Value) -> (Record, Vec<String>) {
        let mut problems = Vec::new();
        let mut take = |key: &str, parse: fn(&str) -> Result<Parsed, String>| -> Parsed {
            let Some(value) = meta(bead, key) else {
                return Parsed::Absent;
            };
            match parse(value) {
                Ok(parsed) => parsed,
                Err(why) => {
                    problems.push(format!("{key} is read as absent: {why}"));
                    Parsed::Absent
                }
            }
        };
        let record = Record {
            proposal: take(PROPOSAL, line).text(),
            repository: take(REPOSITORY, absolute_path).text().map(PathBuf::from),
            since: take(SINCE, instant).text(),
            build: take(BUILD, line).text(),
            heads: take(HEADS, commits).members(),
            declined: take(DECLINED, instant).text(),
            read: take(READ, entries).members(),
            merged: take(MERGED, commit).text(),
            reported: take(REPORTED, cases).members(),
            unanswered: take(UNANSWERED, reason).text(),
        };
        (record, problems)
    }

    /// Whether the record names what the bead waits on: a proposal its owner
    /// has to answer.
    pub fn waits(&self) -> bool {
        self.proposal.is_some()
    }

    /// [`Record::parse`], saying each problem on standard error.
    pub fn read(bead: &Value) -> Record {
        let (record, problems) = Record::parse(bead);
        for problem in problems {
            eprintln!("wait: {problem}");
        }
        record
    }

    /// The keys that make `proposal` wait on this bead, with `head` among its
    /// heads: what is missing, and nothing else. A bead whose record names
    /// another proposal is refused.
    pub fn writes(
        &self,
        proposal: &str,
        repository: &Path,
        since: &Utc,
        head: &str,
    ) -> Result<Vec<(&'static str, String)>, Stop> {
        let mut writes = Vec::new();
        match &self.proposal {
            Some(held) if held != proposal => {
                return Err(Stop::Refused(format!(
                    "the bead's record is of proposal {held}, not {proposal}"
                )));
            }
            Some(_) => {}
            None => {
                writes.push((PROPOSAL, proposal.to_string()));
                writes.push((REPOSITORY, repository.display().to_string()));
                writes.push((SINCE, since.to_string()));
            }
        }
        if !self.heads.iter().any(|held| held == head) {
            writes.push((HEADS, with_members(&self.heads, &[head.to_string()])));
        }
        Ok(writes)
    }
}

/// One value read.
enum Parsed {
    Absent,
    Text(String),
    Members(Vec<String>),
}

impl Parsed {
    fn text(self) -> Option<String> {
        match self {
            Parsed::Text(text) => Some(text),
            _ => None,
        }
    }

    fn members(self) -> Vec<String> {
        match self {
            Parsed::Members(members) => members,
            _ => Vec::new(),
        }
    }
}

fn line(value: &str) -> Result<Parsed, String> {
    if value.trim().is_empty() || value.contains('\n') {
        return Err("it is not one line of text".into());
    }
    Ok(Parsed::Text(value.to_string()))
}

fn absolute_path(value: &str) -> Result<Parsed, String> {
    if !value.starts_with('/') {
        return Err("it is not an absolute path".into());
    }
    Ok(Parsed::Text(value.to_string()))
}

fn instant(value: &str) -> Result<Parsed, String> {
    match Utc::parse(value) {
        Ok(time) if time.to_string() == value => Ok(Parsed::Text(value.to_string())),
        _ => Err("it is not YYYY-MM-DDTHH:MM:SSZ".into()),
    }
}

/// Whether `value` is a full commit: 40 lowercase hexadecimal digits, or 64.
pub fn is_commit(value: &str) -> bool {
    matches!(value.len(), 40 | 64)
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn commit(value: &str) -> Result<Parsed, String> {
    if !is_commit(value) {
        return Err("it is not a full commit".into());
    }
    Ok(Parsed::Text(value.to_string()))
}

/// Members separated by single spaces, none empty and none repeated, each
/// checked by `member`.
fn set(value: &str, member: fn(&str) -> Result<(), String>) -> Result<Parsed, String> {
    let members: Vec<&str> = value.split(' ').collect();
    for (at, one) in members.iter().enumerate() {
        member(one)?;
        if members[..at].contains(one) {
            return Err(format!("{one} is repeated"));
        }
    }
    Ok(Parsed::Members(
        members.into_iter().map(String::from).collect(),
    ))
}

fn commits(value: &str) -> Result<Parsed, String> {
    set(value, |one| {
        if is_commit(one) {
            Ok(())
        } else {
            Err(format!("{one:?} is not a full commit"))
        }
    })
}

fn entries(value: &str) -> Result<Parsed, String> {
    set(value, |one| {
        entry(one)
            .map(|_| ())
            .ok_or_else(|| format!("{one:?} is not <kind>:<id>@<version>"))
    })
}

fn cases(value: &str) -> Result<Parsed, String> {
    set(value, |one| {
        let (case, at) = one
            .split_once('@')
            .ok_or_else(|| format!("{one:?} is not <case>@<UTC>"))?;
        if !CASES.contains(&case) {
            return Err(format!("{case:?} is not a case"));
        }
        match instant(at) {
            Ok(_) => Ok(()),
            Err(_) => Err(format!("{at:?} is not YYYY-MM-DDTHH:MM:SSZ")),
        }
    })
    .and_then(|parsed| {
        let Parsed::Members(members) = &parsed else {
            return Ok(parsed);
        };
        for (at, one) in members.iter().enumerate() {
            let case = one.split_once('@').map_or(one.as_str(), |(case, _)| case);
            if members[..at]
                .iter()
                .any(|before| before.split_once('@').map(|(c, _)| c) == Some(case))
            {
                return Err(format!("{case} is reported twice"));
            }
        }
        Ok(parsed)
    })
}

fn reason(value: &str) -> Result<Parsed, String> {
    if value.contains('\n') || !value.contains(": ") {
        return Err("it is not one line, `<reason>: <message>`".into());
    }
    Ok(Parsed::Text(value.to_string()))
}

/// An owner's entry as its members: `<kind>:<id>@<version>`.
pub fn entry_key(kind: &str, id: &str, version: &str) -> String {
    format!("{kind}:{id}@{version}")
}

/// The kind, id and version of an entry key; `None` for a key that is not one.
pub fn entry(key: &str) -> Option<(&str, &str, &str)> {
    let (kind, rest) = key.split_once(':')?;
    let (id, version) = rest.rsplit_once('@')?;
    let plain = |part: &str| !part.is_empty() && !part.contains([' ', '@']);
    (KINDS.contains(&kind) && !id.is_empty() && !id.contains(' ') && plain(version))
        .then_some((kind, id, version))
}

/// A set written whole: the members read, then those of `added` that are not
/// among them, separated by single spaces.
pub fn with_members(held: &[String], added: &[String]) -> String {
    let mut members: Vec<&str> = held.iter().map(String::as_str).collect();
    for one in added {
        if !members.contains(&one.as_str()) {
            members.push(one);
        }
    }
    members.join(" ")
}

/// The arguments of `gc bd update <bead>` that write `set` and remove `unset`.
pub fn update_args(bead: &str, set: &[(&str, String)], unset: &[&str]) -> Vec<OsString> {
    let mut args = argv!["bd", "update", bead].to_vec();
    for (key, value) in set {
        args.push("--set-metadata".into());
        args.push(format!("{key}={value}").into());
    }
    for key in unset {
        args.push("--unset-metadata".into());
        args.push((*key).into());
    }
    args
}

/// What `record` was asked for.
pub struct Args {
    pub bead: String,
    pub proposal: String,
    pub head: String,
    /// The checkout that stays, when the working directory's main checkout is not it.
    pub repo: Option<PathBuf>,
    /// The city whose store holds the bead, when the working directory's `gc bd` does not reach it.
    pub city: Option<PathBuf>,
}

/// Run `record`; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    match record(&args, env) {
        Ok(()) => 0,
        Err(Stop::Refused(message)) => {
            eprintln!("wait: {message}");
            2
        }
        Err(Stop::Failed(message)) => {
            eprintln!("wait: {message}");
            1
        }
    }
}

fn record(args: &Args, env: &Env) -> Result<(), Stop> {
    // Every refusal that needs no read comes before the first call.
    if args.bead.trim().is_empty() {
        return Err(Stop::Refused("the bead is blank".into()));
    }
    if args.proposal.trim().is_empty() || args.proposal.contains(['\n', ' ']) {
        return Err(Stop::Refused(format!(
            "the proposal {:?} is not an identifier",
            args.proposal
        )));
    }
    if !is_commit(&args.head) {
        return Err(Stop::Refused(format!(
            "the head {:?} is not a full commit",
            args.head
        )));
    }
    let here = std::env::current_dir()
        .map_err(|error| Stop::Failed(format!("the working directory: {error}")))?;
    let repository = match &args.repo {
        Some(repo) if repo.is_absolute() => repo.clone(),
        Some(repo) => here.join(repo),
        None => main_checkout(env, &here)?,
    };
    let since = crate::clock::now(env).map_err(|error| Stop::Failed(error.to_string()))?;

    let shown = gc(
        env,
        &here,
        args.city.as_deref(),
        &argv!["bd", "show", &args.bead, "--json"],
    )?;
    let bead = match serde_json::from_str::<Value>(&shown) {
        Ok(Value::Array(mut beads)) if !beads.is_empty() => beads.remove(0),
        Ok(bead @ Value::Object(_)) => bead,
        Ok(_) => return Err(Stop::Refused(format!("no bead {}", args.bead))),
        Err(error) => return Err(Stop::Failed(format!("gc bd show {}: {error}", args.bead))),
    };
    let writes = Record::read(&bead).writes(&args.proposal, &repository, &since, &args.head)?;
    if writes.is_empty() {
        say(&format!("level: {}", args.bead));
        return Ok(());
    }
    gc(
        env,
        &here,
        args.city.as_deref(),
        &update_args(&args.bead, &writes, &[]),
    )?;
    for (key, _) in &writes {
        say(&format!("recorded: {key}"));
    }
    Ok(())
}

/// `gc [--city <city>] <rest...>`, standard output.
fn gc(env: &Env, here: &Path, city: Option<&Path>, rest: &[OsString]) -> Result<String, Stop> {
    let mut args = Vec::new();
    if let Some(city) = city {
        args.extend(argv!["--city", city]);
    }
    args.extend(rest.iter().cloned());
    Ok(call(env, here, "gc", &args, &[])?.stdout)
}

/// The main checkout of the repository `here` is in: the parent of git's
/// common directory, since a hand's worktree does not stay.
fn main_checkout(env: &Env, here: &Path) -> Result<PathBuf, Stop> {
    let output = git(
        env,
        here,
        &[
            OsStr::new("rev-parse"),
            OsStr::new("--path-format=absolute"),
            OsStr::new("--git-common-dir"),
        ],
        &[128],
    )?;
    let common = output.stdout.trim();
    if output.status != 0 || common.is_empty() {
        return Err(Stop::Refused(format!(
            "{} is in no repository: pass --repo",
            here.display()
        )));
    }
    let common = PathBuf::from(common);
    match common.file_name() {
        Some(name) if name == ".git" => common
            .parent()
            .map(Path::to_path_buf)
            .ok_or_else(|| Stop::Failed(format!("{} has no parent", common.display()))),
        _ => Ok(common),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

    #[test]
    fn a_set_is_written_whole_with_its_new_members() {
        let held = vec![A.to_string()];
        assert_eq!(with_members(&held, &[B.to_string()]), format!("{A} {B}"));
        assert_eq!(with_members(&held, &[A.to_string()]), A);
        assert_eq!(with_members(&[], &[A.to_string()]), A);
    }

    #[test]
    fn a_malformed_value_reads_as_absent() {
        let bead = json!({"metadata": {
            PROPOSAL: "proposal-1",
            HEADS: format!("{A} short"),
            SINCE: "yesterday",
            MERGED: A,
            READ: "comment:7@3 nonsense",
        }});

        let (record, problems) = Record::parse(&bead);

        assert_eq!(record.proposal.as_deref(), Some("proposal-1"));
        assert_eq!(record.merged.as_deref(), Some(A));
        assert!(record.heads.is_empty());
        assert_eq!(record.since, None);
        assert!(record.read.is_empty());
        assert_eq!(problems.len(), 3, "{problems:?}");
        assert!(
            problems.iter().any(|p| p.starts_with(HEADS)),
            "{problems:?}"
        );
    }

    #[test]
    fn an_entry_key_round_trips() {
        let key = entry_key("review", "r-12", "2026-11-20T08:00:00Z");
        assert_eq!(key, "review:r-12@2026-11-20T08:00:00Z");
        assert_eq!(
            entry(&key),
            Some(("review", "r-12", "2026-11-20T08:00:00Z"))
        );
        assert_eq!(entry("note:1@2"), None);
        assert_eq!(entry("comment:1"), None);
        assert_eq!(entry("comment:@2"), None);
    }

    #[test]
    fn a_record_of_the_same_proposal_writes_only_a_new_head() {
        let bead = json!({"metadata": {PROPOSAL: "p", HEADS: A}});
        let record = Record::parse(&bead).0;
        let since = Utc::parse("2026-11-20T08:00:00Z").unwrap();

        let writes = record.writes("p", Path::new("/r"), &since, B).unwrap();

        assert_eq!(writes, [(HEADS, format!("{A} {B}"))]);
        assert!(
            record
                .writes("p", Path::new("/r"), &since, A)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn the_update_arguments_set_and_unset() {
        let args = update_args("b", &[(HEADS, A.to_string())], &[DECLINED]);
        let args: Vec<&str> = args.iter().map(|arg| arg.to_str().unwrap()).collect();
        assert_eq!(
            args,
            [
                "bd",
                "update",
                "b",
                "--set-metadata",
                &format!("{HEADS}={A}"),
                "--unset-metadata",
                DECLINED
            ]
        );
    }
}
