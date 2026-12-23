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
//! One key is not such a set. `weforge.wait.for` says what of other beads a
//! bead waits for beyond its blocking edges, which bd holds within one scope
//! and until a close alone: `none`, or entries `<bead>:merged` and
//! `<bead>:closed`. Each writer replaces it whole, and a value that does not
//! fit is an error to [`waits_for`], never read as no order.
//!
//! `weforge.wait.on` says that the hand holding a bead waits on its `owner` or
//! on the `liaison`, with no proposal to name. `--on` writes it, `--off` removes
//! it, and neither touches another key or the bead's status. Their lines:
//! `recorded: weforge.wait.on`, `removed: weforge.wait.on`, and `level: <bead>`.
//!
//! `--for` and `--for-none` record what a bead waits for ([`Scopes::order`]).
//!
//! `record` writes the proposal, the repository and the time where the bead
//! holds no record, adds the head to `heads`, and changes nothing else, so
//! that running it again writes nothing. Its lines, one each on standard
//! output: `recorded: <key>` for a key it wrote, and `level: <bead>` where it
//! wrote nothing.
//!
//! Exit 0 done or level; 1 a command failed; 2 refused, before any write.

use std::collections::{BTreeSet, HashMap};
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::clock::Utc;
use crate::close::{Env, argv, call, find_city, git, meta, say, text};
use crate::forge::project::{self, Forge};
use crate::hand::Stop;
use crate::state;
use crate::waits::{Listing, listed, owner};
use crate::wake::{Wake, lock};
use crate::workflow::{self, StoreRead, rig_of};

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
pub const FOR: &str = "weforge.wait.for";
pub const ON: &str = "weforge.wait.on";

/// The key a close writes on a bead whose work it merged.
pub const MERGED_COMMIT: &str = "weforge.close.merged_commit";

/// Whom the hand that holds a bead waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum On {
    Owner,
    Liaison,
}

impl On {
    /// `owner` or `liaison`.
    pub fn parse(text: &str) -> Result<On, String> {
        match text {
            "owner" => Ok(On::Owner),
            "liaison" => Ok(On::Liaison),
            _ => Err(format!("{text:?} is not owner or liaison")),
        }
    }

    fn word(self) -> &'static str {
        match self {
            On::Owner => "owner",
            On::Liaison => "liaison",
        }
    }
}

/// One bead a bead waits for, and whether that bead's merge is enough.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub bead: String,
    pub merged: bool,
}

impl Entry {
    /// `<bead>:merged` or `<bead>:closed`.
    pub fn parse(text: &str) -> Result<Entry, String> {
        match text.rsplit_once(':') {
            Some((bead, until @ ("merged" | "closed")))
                if !bead.is_empty() && !bead.contains([' ', ':']) =>
            {
                Ok(Entry {
                    bead: bead.to_string(),
                    merged: until == "merged",
                })
            }
            _ => Err(format!("{text:?} is not <bead>:merged or <bead>:closed")),
        }
    }
}

/// The entries of `weforge.wait.for`. `None` where the bead has no such key;
/// `Some` of no entries where it says `none`.
pub fn waits_for(bead: &Value) -> Result<Option<Vec<Entry>>, String> {
    match bead["metadata"].get(FOR) {
        None => Ok(None),
        Some(value) => match value.as_str() {
            Some("none") => Ok(Some(Vec::new())),
            Some(value) => value
                .split(' ')
                .map(Entry::parse)
                .collect::<Result<_, _>>()
                .map(Some),
            None => Err("it is not text".into()),
        },
    }
}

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
    pub on: Option<On>,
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
            on: take(ON, on).text().and_then(|value| On::parse(&value).ok()),
        };
        // `meta` passes over a value that is empty or not text, and a hand's
        // wait is reported for any value it does not read.
        if bead["metadata"].get(ON).is_some() && meta(bead, ON).is_none() {
            problems.push(format!(
                "{ON} is read as absent: it is not owner or liaison"
            ));
        }
        if let Err(why) = waits_for(bead) {
            problems.push(format!("{FOR} cannot be read: {why}"));
        }
        (record, problems)
    }

    /// Whether the record names what the bead waits on: a proposal its owner
    /// has to answer, or whom the hand that holds it waits on.
    pub fn waits(&self) -> bool {
        self.proposal.is_some() || self.on.is_some()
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

fn on(value: &str) -> Result<Parsed, String> {
    On::parse(value).map(|_| Parsed::Text(value.to_string()))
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

/// How long a run waits for the other's read and write of the entries read.
const READ_WAIT: Duration = Duration::from_secs(60);

/// The lock under which `answer` and the patrol each read [`READ`] and write it
/// whole, so that neither drops what the other added.
pub(crate) fn lock_read(city: &Path) -> Result<File, String> {
    let dir = state::city_dir(city);
    fs::create_dir_all(&dir).map_err(|error| error.to_string())?;
    lock(&dir.join("wait-read.lock"), READ_WAIT)?
        .ok_or_else(|| "the lock on the entries read stayed held".into())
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

/// What `--for` and `--for-none` were asked for.
pub struct OrderArgs {
    pub bead: String,
    /// The `--for` values as given; none of them is `--for-none`.
    pub waits: Vec<String>,
    pub city: Option<PathBuf>,
}

/// What `--on` and `--off` were asked for.
pub struct OnArgs {
    pub bead: String,
    /// Whom the hand waits on; `None` is `--off`.
    pub on: Option<On>,
    pub city: Option<PathBuf>,
}

/// What `answer` was asked for.
pub struct AnswerArgs {
    pub bead: String,
    pub body_file: PathBuf,
    /// The keys of the entries the answer covers.
    pub entries: Vec<String>,
    pub city: Option<PathBuf>,
}

/// Why the forge did not take an answer.
struct Unwritten {
    /// The forge's refusal, or `failed`.
    reason: String,
    message: String,
    refused: bool,
}

/// Run `answer`; the status is its exit code.
pub fn run_answer(args: AnswerArgs, env: &Env) -> i32 {
    status(answer(&args, env))
}

fn answer(args: &AnswerArgs, env: &Env) -> Result<(), Stop> {
    // Every refusal that needs no read comes before the first call.
    if args.bead.trim().is_empty() {
        return Err(Stop::Refused("the bead is blank".into()));
    }
    if let Some(key) = args.entries.iter().find(|key| entry(key).is_none()) {
        return Err(Stop::Refused(format!(
            "the entry {key:?} is not <kind>:<id>@<version>"
        )));
    }
    let here = std::env::current_dir()
        .map_err(|error| Stop::Failed(format!("the working directory: {error}")))?;
    let body = here.join(&args.body_file);
    match std::fs::read_to_string(&body) {
        Ok(text) if !text.trim().is_empty() => {}
        Ok(_) => return Err(Stop::Refused("the answer is empty".into())),
        Err(error) => {
            return Err(Stop::Refused(format!(
                "cannot read {}: {error}",
                body.display()
            )));
        }
    }
    let city = here.join(find_city(args.city.clone(), env)?);
    let mut scopes = Scopes::open(env, &here, city)?;
    let record = Record::read(&scopes.named(&args.bead)?);
    let (Some(proposal), Some(repository)) = (&record.proposal, &record.repository) else {
        return Err(Stop::Refused(format!(
            "{} records no proposal that waits",
            args.bead
        )));
    };

    match post(env, &here, repository, proposal, &body) {
        Ok(comment) => {
            say(&format!("answered: {comment}"));
            scopes.answered(&args.bead, &args.entries).map_err(|error| {
                Stop::Failed(format!(
                    "the comment is written, and the record is not: {error}. Running answer again \
                     would write a second comment: add the entries with gc bd update"
                ))
            })
        }
        Err(unwritten) => {
            // The note is what the capacity card shows.
            let note = format!("{}: {}", unwritten.reason, unwritten.message);
            let message = format!("the answer was not written: {note}");
            scopes
                .update(&args.bead, &[(UNANSWERED, note)], &[])
                .map_err(|error| {
                    Stop::Failed(format!("{message}; nor was the note of it: {error}"))
                })?;
            Err(if unwritten.refused {
                Stop::Refused(message)
            } else {
                Stop::Failed(message)
            })
        }
    }
}

/// Write `body` as one comment on the proposal, and give its identifier.
fn post(
    env: &Env,
    here: &Path,
    repository: &Path,
    proposal: &str,
    body: &Path,
) -> Result<String, Unwritten> {
    let args = argv![
        "--repo",
        repository,
        "comment",
        proposal,
        "--body-file",
        body
    ];
    let failed = |message: &str| Unwritten {
        reason: "failed".into(),
        message: one_line(message, env),
        refused: false,
    };
    let output = call(env, here, "weforge-forge", &args, &[1, 3])
        .map_err(|error| failed(&error.to_string()))?;
    let said: Value = serde_json::from_str(&output.stdout).unwrap_or_default();
    match (output.status, text(&said, "refused"), text(&said, "id")) {
        (0, _, Some(comment)) => Ok(comment.to_string()),
        (3, Some(reason), _) => Err(Unwritten {
            reason: reason.to_string(),
            message: one_line(
                text(&said, "message").unwrap_or("the forge refused the comment"),
                env,
            ),
            refused: true,
        }),
        (status, ..) => Err(failed(
            text(&said, "error")
                .or_else(|| Some(output.stderr.trim()).filter(|error| !error.is_empty()))
                .unwrap_or(&format!(
                    "weforge-forge exited {status} and named no comment"
                )),
        )),
    }
}

/// The first line of `message`, with the home directory written `~`: the bead
/// that holds it is public.
fn one_line(message: &str, env: &Env) -> String {
    let line = message
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or("no message");
    match env.get(OsStr::new("HOME")).and_then(|home| home.to_str()) {
        Some(home) if home.len() > 1 => line.replace(home, "~"),
        _ => line.to_string(),
    }
}

/// The check's time, inside the minute `gc doctor` gives it, so that a
/// repository not reached is named here.
const CHECK_TIME: Duration = Duration::from_secs(50);

/// Run `check`, the doctor's `waits-watchable`: print what keeps a waiting
/// proposal from being watched or its owner's word from being read, and give
/// 0 where nothing does, 1 where something does, and 2 where the owner's list
/// holds the factory's identity or the check cannot be made.
pub fn run_check(city: &Path, env: &Env) -> i32 {
    let checked = std::path::absolute(city)
        .map_err(|error| error.to_string())
        .and_then(|city| check(&city, env));
    let (findings, error) = match checked {
        Ok(checked) => checked,
        Err(message) => {
            say(&format!("the waits could not be checked: {message}"));
            return 2;
        }
    };
    if findings.is_empty() {
        say("nothing keeps a proposal from being watched");
        return 0;
    }
    say(&format!(
        "{} finding(s) keep a proposal from being watched or its owner's word from being read",
        findings.len()
    ));
    for finding in &findings {
        say(finding);
    }
    if error { 2 } else { 1 }
}

/// What the check found, one line each, and whether the owner's list holds the
/// factory's identity.
fn check(city: &Path, env: &Env) -> Result<(Vec<String>, bool), String> {
    let wake = Wake {
        city,
        env,
        deadline: Instant::now() + CHECK_TIME,
    };
    let rigs = crate::rigs::listing_or(city, || wake.json(&["rig", "list", "--json"]))?;
    let Listing { waits, skipped } = listed(&wake, &rigs)?;
    let mut findings: Vec<String> = skipped
        .iter()
        .map(|(rig, reason)| format!("{rig}: unread: its waits could not be listed: {reason}"))
        .collect();

    let mut repositories = BTreeSet::new();
    for waiting in &waits {
        match Record::parse(&waiting.bead).0.repository {
            Some(repository) => {
                repositories.insert(repository);
            }
            None => findings.push(format!(
                "{}: unread: a wait there records no repository",
                waiting.rig
            )),
        }
    }
    // Where the owner merges, a proposal may wait in any rig's repository. A
    // file that does not parse sets no line, and `settings-valid` names it.
    if !crate::settings::load(city).is_ok_and(|settings| settings.autonomy.merge) {
        for rig in rigs["rigs"].as_array().into_iter().flatten() {
            let Some(path) = text(rig, "path").filter(|_| rig["hq"] != true) else {
                continue;
            };
            match project::resolve(Path::new(path), None) {
                Ok(Forge::Radicle) => {
                    repositories.insert(PathBuf::from(path));
                }
                Ok(_) => {}
                Err(error) => findings.push(format!("{path}: unread: {error}")),
            }
        }
    }

    let mut error = false;
    for repository in &repositories {
        let shown = repository.display();
        let owner = match owner(&wake, repository) {
            Ok(owner) => owner,
            Err(reason) => {
                findings.push(format!("{shown}: unread: {}", one_line(&reason, env)));
                continue;
            }
        };
        let mut cases: Vec<&str> = [&owner.merge, &owner.word]
            .into_iter()
            .map(|case| case.as_deref().unwrap_or("unread"))
            .filter(|case| *case != "ok")
            .collect();
        cases.dedup();
        for case in cases {
            error |= case == "owner-is-factory";
            findings.push(format!("{shown}: {case}"));
        }
    }
    Ok((findings, error))
}

/// Run `record`; the status is its exit code.
pub fn run(args: Args, env: &Env) -> i32 {
    status(record(&args, env))
}

/// Write what a bead waits for; the status is its exit code.
pub fn run_order(args: OrderArgs, env: &Env) -> i32 {
    status(order(&args, env))
}

/// Write or remove whom the hand waits on; the status is its exit code.
pub fn run_on(args: OnArgs, env: &Env) -> i32 {
    status(mark(&args, env))
}

fn status(run: Result<(), Stop>) -> i32 {
    match run {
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

    let bead = shown_bead(env, &here, args.city.as_deref(), &args.bead)?;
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

/// The bead as `gc bd show` gives it; one the store does not hold is refused.
fn shown_bead(env: &Env, here: &Path, city: Option<&Path>, id: &str) -> Result<Value, Stop> {
    let shown = gc(env, here, city, &argv!["bd", "show", id, "--json"])?;
    match serde_json::from_str::<Value>(&shown) {
        Ok(Value::Array(mut beads)) if !beads.is_empty() => Ok(beads.remove(0)),
        Ok(bead @ Value::Object(_)) => Ok(bead),
        Ok(_) => Err(Stop::Refused(format!("no bead {id}"))),
        Err(error) => Err(Stop::Failed(format!("gc bd show {id}: {error}"))),
    }
}

fn mark(args: &OnArgs, env: &Env) -> Result<(), Stop> {
    if args.bead.trim().is_empty() {
        return Err(Stop::Refused("the bead is blank".into()));
    }
    let here = std::env::current_dir()
        .map_err(|error| Stop::Failed(format!("the working directory: {error}")))?;
    let bead = shown_bead(env, &here, args.city.as_deref(), &args.bead)?;
    let record = Record::read(&bead);
    let update = match args.on {
        Some(on) => (record.on != Some(on)).then(|| {
            let set = [(ON, on.word().to_string())];
            (update_args(&args.bead, &set, &[]), "recorded")
        }),
        // A value that reads as absent is still a key to remove.
        None => bead["metadata"]
            .get(ON)
            .map(|_| (update_args(&args.bead, &[], &[ON]), "removed")),
    };
    let Some((update, done)) = update else {
        say(&format!("level: {}", args.bead));
        return Ok(());
    };
    gc(env, &here, args.city.as_deref(), &update)?;
    say(&format!("{done}: {ON}"));
    Ok(())
}

fn order(args: &OrderArgs, env: &Env) -> Result<(), Stop> {
    let entries: Vec<Entry> = args
        .waits
        .iter()
        .map(|entry| Entry::parse(entry))
        .collect::<Result<_, _>>()
        .map_err(Stop::Refused)?;
    let here = std::env::current_dir()
        .map_err(|error| Stop::Failed(format!("the working directory: {error}")))?;
    let city = here.join(find_city(args.city.clone(), env)?);
    Scopes::open(env, &here, city)?.order(&args.bead, &entries)
}

/// The city's planning stores, one for each scope, each bead read once.
pub struct Scopes<'a> {
    env: &'a Env,
    here: &'a Path,
    city: PathBuf,
    rigs: Value,
    read: HashMap<String, Value>,
}

impl<'a> Scopes<'a> {
    /// The stores of the rigs that `rigs`, as `gc rig list --json` gives
    /// them, lists.
    pub fn new(env: &'a Env, here: &'a Path, city: PathBuf, rigs: Value) -> Self {
        Scopes {
            env,
            here,
            city,
            rigs,
            read: HashMap::new(),
        }
    }

    pub fn open(env: &'a Env, here: &'a Path, city: PathBuf) -> Result<Self, Stop> {
        let rigs = crate::rigs::listing_or(&city, || {
            let listed = gc(env, here, Some(&city), &argv!["rig", "list", "--json"])?;
            serde_json::from_str(&listed)
                .map_err(|error| Stop::Failed(format!("gc rig list: {error}")))
        })?;
        Ok(Scopes::new(env, here, city, rigs))
    }

    /// The rig whose store holds `bead`, `None` for the city's.
    fn scope(&self, bead: &str) -> Result<Option<String>, Stop> {
        rig_of(bead, &self.rigs)
            .map(|(store, _)| store.map(String::from))
            .map_err(|_| Stop::Refused(format!("no scope has the prefix of {bead}")))
    }

    fn bd(&self, bead: &str, rest: &[&str]) -> Result<String, Stop> {
        let store = self.scope(bead)?;
        let mut args = workflow::bd(store.as_deref());
        args.extend(rest);
        let args: Vec<OsString> = args.into_iter().map(OsString::from).collect();
        gc(self.env, self.here, Some(&self.city), &args)
    }

    /// The bead `id`, as `bd show` gives it.
    fn show(&mut self, id: &str) -> Result<Value, Stop> {
        if let Some(bead) = self.read.get(id) {
            return Ok(bead.clone());
        }
        let shown = self.bd(id, &["show", id, "--json"])?;
        let bead = match serde_json::from_str::<Value>(&shown) {
            Ok(Value::Array(mut beads)) if !beads.is_empty() => beads.remove(0),
            Ok(bead @ Value::Object(_)) => bead,
            Ok(_) => return Err(Stop::Failed(format!("the store returned no bead {id}"))),
            Err(error) => return Err(Stop::Failed(format!("gc bd show {id}: {error}"))),
        };
        // bd also answers for a part of an ID, which no record may hold.
        if text(&bead, "id") != Some(id) {
            return Err(Stop::Failed(format!("the store returned no bead {id}")));
        }
        self.read.insert(id.to_string(), bead.clone());
        Ok(bead)
    }

    /// A bead the caller names: one the store does not return is refused.
    fn named(&mut self, id: &str) -> Result<Value, Stop> {
        self.scope(id)?;
        self.show(id)
            .map_err(|error| Stop::Refused(format!("the store does not return {id}: {error}")))
    }

    /// `bead` as its store holds it now.
    fn reread(&mut self, bead: &str) -> Result<Value, Stop> {
        self.read.remove(bead);
        self.show(bead)
    }

    /// Write and remove keys of `bead`.
    fn update(&self, bead: &str, set: &[(&str, String)], unset: &[&str]) -> Result<(), Stop> {
        let store = self.scope(bead)?;
        let mut args: Vec<OsString> = workflow::bd(store.as_deref())
            .into_iter()
            .map(OsString::from)
            .collect();
        args.extend(update_args(bead, set, unset).into_iter().skip(1));
        gc(self.env, self.here, Some(&self.city), &args)?;
        Ok(())
    }

    /// Add the entries an answer covered to what `bead`'s record has read, and
    /// forget an earlier answer that could not be written.
    fn answered(&mut self, bead: &str, entries: &[String]) -> Result<(), Stop> {
        let _lock = lock_read(&self.city).map_err(Stop::Failed)?;
        // Read again: the patrol may have recorded entries since.
        let held = self.reread(bead)?;
        let read = with_members(&Record::read(&held).read, entries);
        let unset: &[&str] = if held["metadata"].get(UNANSWERED).is_some() {
            &[UNANSWERED]
        } else {
            &[]
        };
        self.update(bead, &[(READ, read)], unset)
    }

    /// Record that `bead` waits for `entries`. A wait for a close in the bead's
    /// own scope is bd's blocking edge; every other one is kept in the key,
    /// which is written last and always, so that a bead without it has no order
    /// on record. An edge is never removed, since nothing shows who made it. A
    /// bead that no store returns is refused before any write.
    pub fn order(&mut self, bead: &str, entries: &[Entry]) -> Result<(), Stop> {
        let held = self.named(bead)?;
        let scope = self.scope(bead)?;
        let mut kept = Vec::new();
        let mut linked = Vec::new();
        for entry in entries {
            let on = entry.bead.as_str();
            self.named(on)?;
            if on == bead {
                return Err(Stop::Refused(format!("{bead} cannot wait for itself")));
            }
            if entry.merged {
                kept.push(format!("{on}:merged"));
            } else if self.scope(on)? != scope {
                kept.push(format!("{on}:closed"));
            } else if !held["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .any(|edge| edge["dependency_type"] == "blocks" && edge["id"] == on)
            {
                linked.push(on);
            }
        }
        for on in linked {
            self.bd(bead, &["dep", "add", bead, on])?;
            say(&format!("linked: {on}"));
        }
        let value = if kept.is_empty() {
            "none".to_string()
        } else {
            kept.join(" ")
        };
        self.update(bead, &[(FOR, value)], &[])?;
        say(&format!("recorded: {FOR}"));
        Ok(())
    }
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
    fn a_hand_s_wait_reads_as_owner_or_liaison() {
        let on = |value: Value| Record::parse(&json!({"metadata": {ON: value}}));
        assert_eq!(on(json!("owner")).0.on, Some(On::Owner));
        assert_eq!(on(json!("liaison")).0.on, Some(On::Liaison));
        for value in [
            json!(""),
            json!("Owner"),
            json!("owner liaison"),
            json!("mayor"),
            json!(1),
        ] {
            let (record, problems) = on(value.clone());
            assert_eq!(record.on, None, "{value}");
            assert_eq!(problems.len(), 1, "{value}: {problems:?}");
            assert!(problems[0].starts_with(ON), "{problems:?}");
        }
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
    fn an_order_is_read_from_its_key_and_one_that_does_not_fit_is_an_error() {
        let ordered = |value: Value| waits_for(&json!({"metadata": {FOR: value}}));
        let entry = |bead: &str, merged| Entry {
            bead: bead.into(),
            merged,
        };
        assert_eq!(waits_for(&json!({"metadata": {}})), Ok(None));
        assert_eq!(ordered(json!("none")), Ok(Some(Vec::new())));
        assert_eq!(
            ordered(json!("a-1:merged b-2.3:closed")),
            Ok(Some(vec![entry("a-1", true), entry("b-2.3", false)]))
        );
        for value in ["", "a-1", "a-1:done", ":merged", "a-1:merged  b-2:closed"] {
            assert!(ordered(json!(value)).is_err(), "{value:?}");
        }
        assert!(ordered(json!(3)).is_err());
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
