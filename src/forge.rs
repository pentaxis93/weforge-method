//! The forge contract and its Radicle adapter.
//!
//! Radicle 1.10 uses `cob show` for machine-readable patch state. Git pushes
//! use no-sync, so a push never waits on the network; each verb that writes to
//! the forge then announces the repository's refs to its seeds, and reports in
//! `announced` whether they took it. A failed announcement leaves the write
//! standing: it is reported, never an error, and the next announcement of the
//! repository carries it.

use std::cell::Cell;
use std::collections::HashMap;
use std::ffi::{CStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::{Value, json};

use crate::clock::Utc;
use crate::process::{self, CommandError, Output};
use crate::radicle_settings;

/// Why a verb did not produce its result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForgeError {
    /// A forge decision the caller must resolve before trying again.
    Refused(String),
    /// A lease the forge's storage no longer holds: what it holds instead, if anything.
    StaleLease(Option<String>),
    /// An update that would replace a commit the factory did not make: the head the patch has.
    ProposalMoved(String),
    /// A failure; the message is reported as `{"error": ...}`.
    Failed(String),
}

impl fmt::Display for ForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ForgeError::Refused(message) | ForgeError::Failed(message) => f.write_str(message),
            ForgeError::StaleLease(_) => f.write_str("stale-lease"),
            ForgeError::ProposalMoved(_) => f.write_str("proposal-moved"),
        }
    }
}

impl std::error::Error for ForgeError {}

impl From<CommandError> for ForgeError {
    fn from(error: CommandError) -> ForgeError {
        ForgeError::Failed(error.to_string())
    }
}

type Result<T> = std::result::Result<T, ForgeError>;

fn failed<T>(message: impl Into<String>) -> Result<T> {
    Err(ForgeError::Failed(message.into()))
}

/// Require one fully qualified ref, never a refspec or push option.
pub fn check_ref(r: &str) -> Result<()> {
    let bad = !r.starts_with("refs/")
        || r.ends_with('/')
        || r.ends_with('.')
        || r.chars()
            .any(|c| c.is_whitespace() || (c as u32) < 32 || c as u32 == 127)
        || r.chars().any(|c| "~^:?*[\\".contains(c))
        || r.contains("..")
        || r.contains("@{")
        || r.split('/')
            .any(|part| part.is_empty() || part.starts_with('.') || part.ends_with(".lock"));
    if bad {
        return failed(format!("invalid ref: {r}"));
    }
    Ok(())
}

/// Fold a patch message to the characters git passes to a remote helper
/// unquoted. git C-quotes a push option holding a byte above ASCII, a double
/// quote, a backslash, a control character (tab included) or DEL, and
/// git-remote-rad then reads the quoted option's name as unknown and refuses
/// the push. Every quotation mark becomes `'`, a backslash `/`, other
/// typographic punctuation its ASCII form, whitespace a space, and any other
/// character `?`.
fn unquoted(message: &str) -> String {
    let mut folded = String::with_capacity(message.len());
    for c in message.chars() {
        match c {
            '"' | '\u{2018}' | '\u{2019}' | '\u{201a}' | '\u{201b}' | '\u{2032}' | '\u{201c}'
            | '\u{201d}' | '\u{201e}' | '\u{201f}' | '\u{2033}' => folded.push('\''),
            '\\' => folded.push('/'),
            ' '..='~' => folded.push(c),
            '\u{2010}' | '\u{2011}' | '\u{2012}' | '\u{2013}' | '\u{2212}' => folded.push('-'),
            '\u{2014}' | '\u{2015}' => folded.push_str("--"),
            '\u{2026}' => folded.push_str("..."),
            '\u{2192}' => folded.push_str("->"),
            '\u{2264}' => folded.push_str("<="),
            '\u{2265}' => folded.push_str(">="),
            '\u{d7}' => folded.push('x'),
            c if c.is_whitespace() => folded.push(' '),
            _ => folded.push('?'),
        }
    }
    folded
}

/// A repository or node identifier: nonempty and alphanumeric.
fn is_plain(part: &str) -> bool {
    !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric())
}

fn is_full_sha(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// `rad cob show` of patch `id` in repository `rid`.
fn patch_args(rid: &str, id: &str) -> Vec<String> {
    [
        "cob",
        "show",
        "--repo",
        rid,
        "--type",
        "xyz.radicle.patch",
        "--object",
        id,
    ]
    .map(String::from)
    .to_vec()
}

/// `value[key]`, failing with the missing key's name in single quotes.
fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value> {
    match value.get(name) {
        Some(found) => Ok(found),
        None => failed(format!("'{name}'")),
    }
}

/// The lines of `text`, split at each line boundary listed below (`\r\n` as
/// one), so that a message folded from them keeps no break of any kind.
fn splitlines(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut chars = text.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        if matches!(
            c,
            '\n' | '\r'
                | '\x0b'
                | '\x0c'
                | '\x1c'
                | '\x1d'
                | '\x1e'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            lines.push(&text[start..at]);
            start = at + c.len_utf8();
            if c == '\r' && matches!(chars.peek(), Some((_, '\n'))) {
                chars.next();
                start += 1;
            }
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

/// An author as a `did:key:` value, whichever form the object gives: a
/// revision's or a review's is `{"id": "did:key:..."}`, a comment's a bare
/// node ID.
fn did_of(author: &Value) -> Option<String> {
    let id = match author {
        Value::String(id) => id,
        other => other.get("id")?.as_str()?,
    };
    Some(match id.strip_prefix("did:key:") {
        Some(_) => id.to_string(),
        None => format!("did:key:{id}"),
    })
}

/// Whether the message of a failed `rad cob show` says that the node does not
/// hold the patch or its repository.
fn is_missing(message: &str) -> bool {
    Regex::new(r"NotFound|not found|No such file")
        .expect("a regex")
        .is_match(message)
}

/// A time in milliseconds since the epoch, as UTC with milliseconds.
fn millis(at: u64) -> String {
    let whole = Utc(at / 1000).to_string();
    format!("{}.{:03}Z", whole.trim_end_matches('Z'), at % 1000)
}

/// What an entry's edits give: when it was first written, when it last
/// changed, and its last text. An entry with no edit has its own `fallback`
/// time and `body`.
fn edits_of(edits: Option<&Value>, fallback: u64, body: &str) -> (u64, u64, String) {
    let edits = edits.and_then(Value::as_array).filter(|e| !e.is_empty());
    let Some(edits) = edits else {
        return (fallback, fallback, body.to_string());
    };
    let time = |edit: &Value| edit["timestamp"].as_u64().unwrap_or(fallback);
    let last = &edits[edits.len() - 1];
    (
        time(&edits[0]),
        time(last),
        last["body"].as_str().unwrap_or(body).to_string(),
    )
}

/// The file and line a comment on code names: the start of the range it
/// has in the new text, else in the old.
fn place(location: &Value) -> (Value, Value) {
    let line = ["new", "old"]
        .iter()
        .find_map(|side| location[*side]["range"]["start"].as_u64());
    (
        location["path"].clone(),
        line.map(Value::from).unwrap_or(Value::Null),
    )
}

/// The second paragraph of the review's record, which says whose review it is.
const REVIEW_NOTICE: &str = "This is the factory's own review, made by a separate session of the factory, and not a second person's approval.";

/// The review's record, the same text on both forges: its first line names
/// the verdict, the head reviewed and the fingerprint of what was reviewed;
/// then the notice that the review is the factory's own; then the body as
/// written. `fingerprint` is the 64 hex digits alone.
pub fn review_record(verdict: &str, head: &str, fingerprint: &str, body: &str) -> String {
    format!(
        "Review: {verdict}, at {head}, fingerprint sha256:{fingerprint}.\n\n{REVIEW_NOTICE}\n\n{body}"
    )
}

/// The verdict, head and fingerprint a review's text records, where it is a
/// record: its first line is the record's, and its second paragraph is the
/// notice, exactly. Only the record's own first line is read, so a body that
/// itself begins with a review line changes nothing.
pub fn read_review_record(text: &str) -> Option<(String, String, String)> {
    let first = Regex::new(
        r"^Review: (accept|reject), at ([0-9a-f]{40}), fingerprint sha256:([0-9a-f]{64})\.$",
    )
    .expect("a regex");
    let (line, rest) = text.split_once('\n')?;
    let found = first.captures(line)?;
    let notice = rest.strip_prefix('\n')?.strip_prefix(REVIEW_NOTICE)?;
    if !(notice.is_empty() || notice.starts_with("\n\n")) {
        return None;
    }
    Some((
        found[1].to_string(),
        found[2].to_string(),
        found[3].to_string(),
    ))
}

/// An entry as `comments` reads it from the patch object, before the
/// identities are told apart.
struct Written {
    kind: &'static str,
    id: String,
    author: String,
    at: u64,
    version: u64,
    text: String,
    verdict: Value,
    path: Value,
    line: Value,
}

/// The comments of `discussion` (`{comments, timeline}`): `code` where a
/// comment has a location, or where `on_code` says they all are.
fn read_comments(discussion: &Value, on_code: bool, found: &mut Vec<Written>) -> Result<()> {
    let Some(comments) = discussion.get("comments").and_then(Value::as_object) else {
        return Ok(());
    };
    for (id, comment) in comments {
        if comment.is_null() {
            continue;
        }
        let author = did_of(field(comment, "author")?)
            .ok_or_else(|| ForgeError::Failed(format!("comment {id} has no author")))?;
        let body = comment["body"].as_str().unwrap_or_default();
        let (at, version, text) = edits_of(comment.get("edits"), 0, body);
        let location = comment.get("location").filter(|l| !l.is_null());
        let (path, line) = location.map(place).unwrap_or((Value::Null, Value::Null));
        found.push(Written {
            kind: if on_code || location.is_some() {
                "code"
            } else {
                "comment"
            },
            id: id.clone(),
            author,
            at,
            version,
            text,
            verdict: Value::Null,
            path,
            line,
        });
    }
    Ok(())
}

/// The newest revision in `timeline`'s order that `wanted` takes by its author.
fn newest_revision<'a>(
    revisions: &'a Value,
    timeline: &[Value],
    wanted: impl Fn(&str) -> bool,
) -> Result<Option<&'a Value>> {
    for entry in timeline.iter().rev() {
        let Some(revision) = entry.as_str().and_then(|e| revisions.get(e)) else {
            continue;
        };
        if revision.is_null() {
            continue;
        }
        if did_of(field(revision, "author")?).is_some_and(|did| wanted(&did)) {
            return Ok(Some(revision));
        }
    }
    Ok(None)
}

pub(crate) fn passwd() -> Option<(String, String)> {
    let mut buffer = vec![0 as libc::c_char; 16384];
    // SAFETY: getpwuid_r fills `entry` from `buffer`, both of which outlive
    // the reads of the strings it points to below.
    unsafe {
        let mut entry: libc::passwd = std::mem::zeroed();
        let mut found: *mut libc::passwd = std::ptr::null_mut();
        let status = libc::getpwuid_r(
            libc::getuid(),
            &mut entry,
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut found,
        );
        if status != 0 || found.is_null() {
            return None;
        }
        Some((
            CStr::from_ptr(entry.pw_dir).to_string_lossy().into_owned(),
            CStr::from_ptr(entry.pw_name).to_string_lossy().into_owned(),
        ))
    }
}

/// The owner's identities and the factory's, and whether the list holds the factory's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owners {
    pub owner_dids: Vec<String>,
    pub factory: String,
    pub holds_factory: bool,
}

/// The owner's list with the factory's identity, and whether the list holds
/// it. A list that does is refused by the settings' check, and the patrol does
/// not read the comments where it is found, since the factory's entries could
/// not be told from the owner's.
pub fn owners(owner_dids: &[String], factory: &str) -> Owners {
    Owners {
        owner_dids: owner_dids.to_vec(),
        factory: factory.to_string(),
        holds_factory: owner_dids.iter().any(|did| did == factory),
    }
}

/// What the owner's reading starts from (`default-branch --owner`).
struct OwnerFacts {
    delegates: Vec<String>,
    threshold: u64,
    listed: Vec<String>,
    factory: Result<String>,
}

pub struct Radicle {
    repo: PathBuf,
    env: HashMap<OsString, OsString>,
    /// Whether the unreadable settings were already reported on standard error.
    settings_reported: Cell<bool>,
}

impl Radicle {
    pub fn new(repo: &Path) -> Result<Radicle> {
        Radicle::with_passwd(repo, passwd())
    }

    /// `new` with the passwd entry given. The entry is looked up before
    /// anything else, so a missing one stops every verb, whatever `HOME` holds.
    fn with_passwd(repo: &Path, entry: Option<(String, String)>) -> Result<Radicle> {
        // Exec checks replace HOME with the city and strip the login PATH.
        // Restore only an absent/city HOME; keep an explicit non-city HOME.
        // These changes apply to this adapter's children only.
        let Some((pw_dir, pw_name)) = entry else {
            // SAFETY: getuid has no preconditions.
            return failed(format!("getpwuid(): uid not found: {}", unsafe {
                libc::getuid()
            }));
        };
        let mut env: HashMap<OsString, OsString> = std::env::vars_os().collect();
        let get =
            |env: &HashMap<OsString, OsString>, name: &str| env.get(&OsString::from(name)).cloned();
        let home = get(&env, "HOME");
        if home.as_ref().is_none_or(|h| h.is_empty()) || home == get(&env, "GC_CITY_PATH") {
            env.insert("HOME".into(), pw_dir.clone().into());
        }
        let home = PathBuf::from(get(&env, "HOME").unwrap_or_default());
        if get(&env, "RAD_HOME").is_none_or(|h| h.is_empty()) {
            env.insert("RAD_HOME".into(), home.join(".radicle").into());
        }
        // WEFORGE_NIX_PROFILE_BINS replaces the fallback search directories
        // (colon-separated); useful for tests and nonstandard profiles.
        let profiles = match get(&env, "WEFORGE_NIX_PROFILE_BINS") {
            Some(profiles) => profiles,
            None => {
                let user = Path::new(&pw_dir);
                let fallback: [PathBuf; 8] = [
                    home.join(".local/state/nix/profiles/weforge-factory/bin"),
                    home.join(".radicle/bin"),
                    home.join(".local/bin"),
                    user.join(".nix-profile/bin"),
                    user.join(".local/state/nix/profiles/profile/bin"),
                    Path::new("/etc/profiles/per-user")
                        .join(&pw_name)
                        .join("bin"),
                    PathBuf::from("/nix/var/nix/profiles/default/bin"),
                    PathBuf::from("/run/current-system/sw/bin"),
                ];
                let joined: Vec<&str> = fallback.iter().filter_map(|p| p.to_str()).collect();
                joined.join(":").into()
            }
        };
        let path: Vec<OsString> = [get(&env, "PATH").unwrap_or_default(), profiles]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect();
        env.insert("PATH".into(), path.join(&OsString::from(":")));
        Ok(Radicle {
            repo: repo.to_path_buf(),
            env,
            settings_reported: Cell::new(false),
        })
    }

    /// The factory's identity: the DID of the node the adapter runs as.
    pub fn factory_did(&self) -> Result<String> {
        let did = self
            .run_ok("rad", &["self".into(), "--did".into()])?
            .stdout
            .trim()
            .to_string();
        if !did.starts_with("did:key:") {
            return failed(format!("rad self --did gave no did:key: value: {did:?}"));
        }
        Ok(did)
    }

    fn run(
        &self,
        program: &str,
        args: &[String],
        allowed: &[i32],
    ) -> std::result::Result<Output, CommandError> {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        process::run(program.as_ref(), &args, &self.repo, &self.env, allowed)
    }

    fn run_ok(&self, program: &str, args: &[String]) -> Result<Output> {
        Ok(self.run(program, args, &[])?)
    }

    /// Classify explicit push refusals uniformly, without retrying.
    fn push(&self, args: &[String]) -> Result<Output> {
        let mut all = vec!["push".to_string()];
        all.extend_from_slice(args);
        match self.run("git", &all, &[]) {
            Ok(output) => Ok(output),
            Err(error) => {
                let rejected = Regex::new(r"(?i)\[(?:remote )?rejected\]").expect("a regex");
                if rejected.is_match(&error.output) {
                    let moved =
                        Regex::new(r"(?i)non-fast-forward|\(fetch first\)").expect("a regex");
                    let reason = if moved.is_match(&error.output) {
                        "target-moved"
                    } else {
                        "rejected"
                    };
                    return Err(ForgeError::Refused(reason.into()));
                }
                Err(error.into())
            }
        }
    }

    /// Ask the seeds to fetch this repository; true when they did.
    fn announce(&self) -> bool {
        let all: Vec<i32> = (1..=255).collect();
        let args = ["sync", "--announce", "--replicas", "1"].map(String::from);
        match self.run("rad", &args, &all) {
            Ok(output) => output.status == 0,
            Err(_) => false,
        }
    }

    fn read_json(&self, program: &str, args: &[String]) -> Result<Value> {
        let output = self.run_ok(program, args)?;
        serde_json::from_str(&output.stdout).or_else(|error| failed(error.to_string()))
    }

    /// The repository's identity document, as `rad inspect --identity` gives it.
    fn identity(&self) -> Result<Value> {
        self.read_json("rad", &["inspect".into(), "--identity".into()])
    }

    /// The name of the default branch an identity gives.
    fn branch_of(identity: &Value) -> Result<String> {
        let branch = field(
            field(field(identity, "payload")?, "xyz.radicle.project")?,
            "defaultBranch",
        )?;
        let branch = match branch.as_str() {
            Some(text) => text.to_string(),
            None => branch.to_string(),
        };
        check_ref(&format!("refs/heads/{branch}"))?;
        Ok(branch)
    }

    /// The name of the repository's default branch, as its identity gives it.
    fn default_branch_name(&self) -> Result<String> {
        Radicle::branch_of(&self.identity()?)
    }

    pub fn default_branch(&self) -> Result<Value> {
        let branch = self.default_branch_name()?;
        self.canonical_head(&branch)
    }

    /// The canonical head of `branch`, fetched apart from the caller's branches.
    fn canonical_head(&self, branch: &str) -> Result<Value> {
        // Keep the canonical tip separate from branches used by callers.
        let r = format!("refs/weforge/default-branch/{branch}");
        self.run_ok(
            "git",
            &[
                "fetch".into(),
                "--no-tags".into(),
                "rad".into(),
                format!("refs/heads/{branch}:{r}"),
            ],
        )?;
        let head = self
            .run_ok(
                "git",
                &[
                    "rev-parse".into(),
                    "--verify".into(),
                    format!("{r}^{{commit}}"),
                ],
            )?
            .stdout
            .trim()
            .to_string();
        if !is_full_sha(&head) {
            return failed("canonical default branch has no full head commit SHA");
        }
        Ok(json!({"branch": branch, "head": head}))
    }

    /// The default branch, and with it whether the owner can merge there and
    /// whether their word is read there. A reading that fails is the case
    /// `unread` in the answer, never a failure of the verb.
    pub fn default_branch_owned(&self) -> Result<Value> {
        let identity = self.identity()?;
        let branch = Radicle::branch_of(&identity)?;
        let mut answer = self.canonical_head(&branch)?;
        let unread = |result: Result<&'static str>| result.unwrap_or("unread");
        let owner = match self.owner_facts(&identity) {
            Ok(facts) => json!({
                "merge": unread(self.owner_merge(&facts, &branch)),
                "word": unread(self.owner_word(&facts)),
            }),
            Err(_) => json!({"merge": "unread", "word": "unread"}),
        };
        answer["owner"] = owner;
        Ok(answer)
    }

    /// What the owner's reading starts from: the identity's delegates and
    /// threshold, the owner's listed DIDs, and the running node's identity
    /// (whose own failure leaves the reading that needs it `unread`).
    fn owner_facts(&self, identity: &Value) -> Result<OwnerFacts> {
        let delegates: Vec<String> = match field(identity, "delegates")?.as_array() {
            Some(list) => list.iter().filter_map(did_of).collect(),
            None => return failed("'delegates' is not a list"),
        };
        let Some(threshold) = field(identity, "threshold")?.as_u64() else {
            return failed("'threshold' is not a number");
        };
        let Some(listed) = self.owner_list("so the owner's reading is unread") else {
            return failed("the owner's settings could not be read");
        };
        Ok(OwnerFacts {
            delegates,
            threshold,
            listed,
            factory: self.factory_did(),
        })
    }

    /// Whether the owner can merge: `ok`, or the case that says why not.
    fn owner_merge(&self, facts: &OwnerFacts, branch: &str) -> Result<&'static str> {
        // Distinct DIDs: a repeat in the settings list adds no delegate key.
        let mut owners: Vec<&String> = Vec::new();
        for did in &facts.listed {
            if facts.delegates.contains(did) && !owners.contains(&did) {
                owners.push(did);
            }
        }
        if owners.is_empty() {
            return Ok("owner-not-delegate");
        }
        if (owners.len() as u64) < facts.threshold {
            return Ok("threshold");
        }
        let factory = facts.factory.clone()?;
        // A node that is no delegate has no copy that counts.
        if !facts.delegates.contains(&factory) {
            return Ok("ok");
        }
        let (storage, _) = self.storage()?;
        let copy = |did: &str| {
            let nid = did.strip_prefix("did:key:").unwrap_or(did);
            if !is_plain(nid) {
                return failed(format!("no node ID: {did}"));
            }
            self.stored(
                &storage,
                &format!("refs/namespaces/{nid}/refs/heads/{branch}"),
            )
        };
        let Some(ours) = copy(&factory)? else {
            return Ok("ok");
        };
        for owner in owners.into_iter().filter(|did| **did != factory) {
            let Some(theirs) = copy(owner)? else {
                continue;
            };
            // One line: either copy holds the other.
            if ours != theirs
                && !self.on_history(&storage, &ours, &theirs)?
                && !self.on_history(&storage, &theirs, &ours)?
            {
                return Ok("diverged");
            }
        }
        Ok("ok")
    }

    /// Whether commit `a` lies on commit `b`'s history in the forge's storage.
    fn on_history(&self, storage: &Path, a: &str, b: &str) -> Result<bool> {
        let args = [
            "--git-dir".to_string(),
            storage.display().to_string(),
            "merge-base".into(),
            "--is-ancestor".into(),
            a.into(),
            b.into(),
        ];
        Ok(self.run("git", &args, &[1])?.status == 0)
    }

    /// Whether the owner's word is read: `ok`, or the case that says why not.
    fn owner_word(&self, facts: &OwnerFacts) -> Result<&'static str> {
        if facts.listed.is_empty() {
            return Ok("owner-unnamed");
        }
        let factory = facts.factory.clone()?;
        if facts.listed.contains(&factory) {
            return Ok("owner-is-factory");
        }
        let devices: Vec<&String> = facts
            .listed
            .iter()
            .filter(|did| !facts.delegates.contains(did))
            .collect();
        if !devices.is_empty() {
            let followed = self.followed()?;
            let unfollowed = devices.iter().any(|did| !followed.contains(*did));
            if unfollowed && !self.seeds_all()? {
                return Ok("device-not-held");
            }
        }
        if !facts.delegates.contains(&factory) {
            return Ok("factory-not-delegate");
        }
        Ok("ok")
    }

    /// The DIDs the node follows, from the rows of `rad follow`'s table.
    fn followed(&self) -> Result<Vec<String>> {
        let table = self.run_ok("rad", &["follow".into()])?.stdout;
        Ok(table
            .lines()
            .filter_map(|line| {
                let cells: Vec<&str> = line
                    .split(|c: char| c.is_whitespace() || c == '│')
                    .filter(|cell| !cell.is_empty())
                    .collect();
                match (cells.first(), cells.last()) {
                    (Some(did), Some(&"allow")) if did.starts_with("did:key:") => {
                        Some(did.to_string())
                    }
                    _ => None,
                }
            })
            .collect())
    }

    /// Whether the node seeds the repository with the scope `all`.
    fn seeds_all(&self) -> Result<bool> {
        let policy = self
            .run_ok("rad", &["inspect".into(), "--policy".into()])?
            .stdout;
        Ok(policy.contains("scope `all`"))
    }

    fn patch(&self, id: &str) -> Result<Value> {
        if !is_full_sha(id) {
            return failed("a full patch ID is required");
        }
        let rid = self.rid()?;
        self.read_json("rad", &patch_args(&rid, id))
    }

    /// The repository's identifier.
    fn rid(&self) -> Result<String> {
        Ok(self
            .run_ok("rad", &["inspect".into(), "--rid".into()])?
            .stdout
            .trim()
            .to_string())
    }

    pub fn state(&self, id: &str) -> Result<Value> {
        Ok(self.read_state(id)?.0)
    }

    /// `state`, with the head also brought into the repository as
    /// `refs/weforge/proposals/<id>/head`.
    pub fn state_fetched(&self, id: &str) -> Result<Value> {
        let (mut state, author) = self.read_state(id)?;
        let Some(author) = author else {
            return failed("the head's revision has no author to fetch it from");
        };
        let fetched = self.fetch_head(id, &author, state["head"].as_str().unwrap_or_default())?;
        state["fetched"] = json!(fetched);
        Ok(state)
    }

    /// The patch's state, and the DID of the author of the revision that is
    /// its head.
    ///
    /// A merged patch's head is the commit its merge recorded, the commit of
    /// the revision it names. An open patch's head is the newest revision, in
    /// the timeline's order (not JSON map order or a wall-clock timestamp),
    /// written by the running node or by one of the owner's listed DIDs; where
    /// neither wrote one, or where the owner's settings cannot be read, it is
    /// the patch author's newest.
    fn read_state(&self, id: &str) -> Result<(Value, Option<String>)> {
        let patch = self.patch(id)?;
        self.state_of(&patch)
    }

    /// `read_state` of a patch already read.
    fn state_of(&self, patch: &Value) -> Result<(Value, Option<String>)> {
        let revisions = field(patch, "revisions")?;
        let timeline = match field(patch, "timeline")?.as_array() {
            Some(timeline) => timeline,
            None => return failed("'timeline' is not a list"),
        };
        for (position, entry) in timeline.iter().enumerate() {
            if !entry.is_string() {
                return failed(format!("'timeline' entry {position} is not a string"));
            }
        }
        let state = field(patch, "state")?;
        let mut status = field(state, "status")?
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| state["status"].to_string());
        if status == "draft" {
            status = "open".into();
        }
        if !["open", "merged", "archived"].contains(&status.as_str()) {
            return failed(format!("unknown patch status: {status}"));
        }
        if status == "merged" {
            let commit = field(state, "commit")?.clone();
            let author = state
                .get("revision")
                .and_then(Value::as_str)
                .and_then(|merged| revisions.get(merged))
                .and_then(|revision| revision.get("author"))
                .and_then(did_of);
            let answer = json!({
                "status": status,
                "head": commit.clone(),
                "merged_commit": commit,
                "ci": "none",
            });
            return Ok((answer, author));
        }
        let author = field(patch, "author")?;
        let author = did_of(author);
        let ours = self.owned_dids()?;
        let mut latest = None;
        if let Some(ours) = &ours {
            latest = newest_revision(revisions, timeline, |did| ours.iter().any(|d| d == did))?;
        }
        if latest.is_none() {
            latest = newest_revision(revisions, timeline, |did| author.as_deref() == Some(did))?;
        }
        let Some(latest) = latest else {
            return failed("patch has no revision by its author");
        };
        let answer = json!({
            "status": status,
            "head": field(latest, "oid")?.clone(),
            "merged_commit": Value::Null,
            "ci": "none",
        });
        Ok((answer, field(latest, "author").ok().and_then(did_of)))
    }

    /// The identities whose revisions can be a patch's head: the running
    /// node's and the owner's listed ones. `None` where the settings cannot be
    /// read, which is said once on standard error and is no failure, so that a
    /// bad file parks no publish. A node identity that cannot be read is an
    /// error: it must not pass for an unreadable settings file.
    fn owned_dids(&self) -> Result<Option<Vec<String>>> {
        let Some(mut dids) = self.owner_list("so a patch's head is its author's newest revision")
        else {
            return Ok(None);
        };
        dids.push(self.factory_did()?);
        Ok(Some(dids))
    }

    /// The owner's listed DIDs. `None` where the settings cannot be read,
    /// which is said once on standard error, with what follows from it, and is
    /// no failure, so that a bad file parks no publish.
    fn owner_list(&self, consequence: &str) -> Option<Vec<String>> {
        match radicle_settings::read_owner_dids() {
            Ok(dids) => Some(dids),
            Err(error) => {
                // One line, whatever the parser's message spans.
                let message = error.to_string();
                let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
                if !self.settings_reported.replace(true) {
                    eprintln!(
                        "weforge-forge: the owner's settings could not be read, {consequence}: {message}"
                    );
                }
                None
            }
        }
    }

    /// Fetch the head of proposal `id`, a revision of `author`, from the
    /// author's patch branch in the node's storage into
    /// `refs/weforge/proposals/<id>/head`, and read it back.
    ///
    /// The branch supplies objects; it need not hold the head. A merged
    /// patch's head is the revision its merge recorded, which the author's
    /// branch has since moved past or replaced. Where the branch holds another
    /// commit, the head itself is obtained (from the objects the branch
    /// brought, or from the storage by its ID) and the ref is set to exactly
    /// it. A head that cannot be obtained is an error.
    fn fetch_head(&self, id: &str, author: &str, head: &str) -> Result<String> {
        let nid = author.strip_prefix("did:key:").unwrap_or(author);
        if !is_plain(nid) {
            return failed(format!("the head's author is no node ID: {author}"));
        }
        let (storage, _) = self.storage()?;
        let ours = format!("refs/weforge/proposals/{id}/head");
        self.run_ok(
            "git",
            &[
                "fetch".into(),
                "--no-tags".into(),
                storage.display().to_string(),
                format!("+refs/namespaces/{nid}/refs/heads/patches/{id}:{ours}"),
            ],
        )?;
        let fetched = self.commit_of(&ours)?;
        if fetched.as_deref() == Some(head) {
            return Ok(ours);
        }
        if !is_full_sha(head) {
            return failed(format!("the head is no full commit: {head}"));
        }
        if self.commit_of(head)?.is_none() {
            let fetch = [
                "fetch".into(),
                "--no-tags".into(),
                storage.display().to_string(),
                head.to_string(),
            ];
            if let Err(error) = self.run("git", &fetch, &[]) {
                return failed(format!(
                    "the head {head} cannot be obtained from the author's patch branch or the storage: {error}"
                ));
            }
        }
        if self.commit_of(head)?.as_deref() != Some(head) {
            return failed(format!("the head {head} is not a commit in the storage"));
        }
        self.run_ok(
            "git",
            &["update-ref".into(), ours.clone(), head.to_string()],
        )?;
        Ok(ours)
    }

    /// The commit `name` (a ref or a commit's ID) names in the repository, or
    /// `None` where it names none.
    fn commit_of(&self, name: &str) -> Result<Option<String>> {
        let args = [
            "rev-parse".into(),
            "--verify".into(),
            "--quiet".into(),
            format!("{name}^{{commit}}"),
        ];
        let output = self.run("git", &args, &[1])?;
        if output.status == 1 {
            return Ok(None);
        }
        Ok(Some(output.stdout.trim().to_string()))
    }

    /// The DIDs of the repository's delegates, as `rad inspect --delegates`
    /// prints them: one a line, the DID before any alias.
    fn delegates(&self) -> Result<Vec<String>> {
        let output = self.run_ok("rad", &["inspect".into(), "--delegates".into()])?;
        Ok(output
            .stdout
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .filter_map(|did| did_of(&Value::String(did.to_string())))
            .collect())
    }

    /// What is written on a patch, oldest first: each revision's comments, its
    /// reviews and their comments on code, with whether each is the factory's
    /// (written by the running node), counts (written by the factory or a
    /// delegate) and is the owner's (written by a listed device). A closed
    /// patch reads as an open one.
    pub fn comments(&self, id: &str) -> Result<Value> {
        let patch = self.patch(id)?;
        let factory = self.factory_did()?;
        let delegates = self.delegates()?;
        let owners = self
            .owner_list("so no entry is the owner's")
            .unwrap_or_default();
        let mut found = Vec::new();
        let revisions = field(&patch, "revisions")?;
        let Some(revisions) = revisions.as_object() else {
            return failed("'revisions' is not a map");
        };
        for revision in revisions.values().filter(|r| !r.is_null()) {
            if let Some(discussion) = revision.get("discussion") {
                read_comments(discussion, false, &mut found)?;
            }
            let Some(reviews) = revision.get("reviews").and_then(Value::as_object) else {
                continue;
            };
            for review in reviews.values().filter(|r| !r.is_null()) {
                let author = did_of(field(review, "author")?)
                    .ok_or_else(|| ForgeError::Failed("a review has no author".into()))?;
                let written = review["timestamp"].as_u64().unwrap_or_default();
                let (_, version, text) = edits_of(review.get("summary"), written, "");
                found.push(Written {
                    kind: "review",
                    id: field(review, "id")?
                        .as_str()
                        .unwrap_or_default()
                        .to_string(),
                    author,
                    at: written,
                    version,
                    text,
                    verdict: review["verdict"].clone(),
                    path: Value::Null,
                    line: Value::Null,
                });
                if let Some(on_code) = review.get("comments") {
                    read_comments(on_code, true, &mut found)?;
                }
            }
        }
        // Oldest first; entries of one instant keep the patch's own order.
        let order: HashMap<&str, usize> = patch["timeline"]
            .as_array()
            .map(|timeline| {
                timeline
                    .iter()
                    .enumerate()
                    .filter_map(|(at, entry)| Some((entry.as_str()?, at)))
                    .collect()
            })
            .unwrap_or_default();
        found.sort_by_key(|entry| {
            (
                entry.at,
                order.get(entry.id.as_str()).copied().unwrap_or(usize::MAX),
                entry.id.clone(),
            )
        });
        let entries: Vec<Value> = found
            .into_iter()
            .map(|entry| {
                let is_factory = entry.author == factory;
                // The factory's own words never start a round, whatever the
                // owner's list holds.
                let is_owner = !is_factory && owners.contains(&entry.author);
                let counts = is_factory || delegates.contains(&entry.author);
                json!({
                    "kind": entry.kind,
                    "id": entry.id,
                    "author": entry.author,
                    "at": millis(entry.at),
                    "version": millis(entry.version),
                    "text": entry.text,
                    "verdict": entry.verdict,
                    "path": entry.path,
                    "line": entry.line,
                    "factory": is_factory,
                    "counts": counts,
                    "owner": is_owner,
                })
            })
            .collect();
        Ok(json!({"entries": entries}))
    }

    /// Write `body_file` as one comment on the patch's newest revision, under
    /// the factory's identity. A patch the node no longer holds is refused
    /// `gone`.
    pub fn comment(&self, id: &str, body_file: &str) -> Result<Value> {
        if !is_full_sha(id) {
            return failed("a full patch ID is required");
        }
        let body = fs::read_to_string(body_file)
            .map_err(|error| ForgeError::Failed(format!("{body_file}: {error}")))?;
        let body = body.replace("\r\n", "\n").replace('\r', "\n");
        let break_between = Regex::new(r"\n\s*\n").expect("a regex");
        let paragraphs: Vec<&str> = break_between
            .split(body.trim_matches('\n').trim_end())
            .filter(|part| !part.trim().is_empty())
            .collect();
        if paragraphs.is_empty() {
            return failed("the comment body is empty");
        }
        let rid = self.rid()?;
        let patch = match self.run_ok("rad", &patch_args(&rid, id)) {
            Ok(output) => serde_json::from_str::<Value>(&output.stdout)
                .or_else(|error| failed(error.to_string()))?,
            Err(ForgeError::Failed(message)) if is_missing(&message) => {
                return Err(ForgeError::Refused("gone".into()));
            }
            Err(error) => return Err(error),
        };
        let revisions = field(&patch, "revisions")?;
        let timeline = match field(&patch, "timeline")?.as_array() {
            Some(timeline) => timeline,
            None => return failed("'timeline' is not a list"),
        };
        let Some(newest) = timeline
            .iter()
            .rev()
            .filter_map(Value::as_str)
            .find(|entry| revisions.get(entry).is_some_and(|r| !r.is_null()))
        else {
            return failed("patch has no revision");
        };
        // A message is passed as `--message=<paragraph>`: given apart, one that
        // begins with a dash is read as an option.
        let mut write = vec![
            "patch".to_string(),
            "comment".into(),
            newest.to_string(),
            "-q".into(),
        ];
        write.extend(paragraphs.iter().map(|p| format!("--message={p}")));
        let output = self.run_ok("rad", &write)?;
        let written = output.stdout.lines().next().unwrap_or_default().trim();
        if !is_full_sha(written) {
            return failed(format!(
                "rad patch comment gave no comment identifier: {written:?}"
            ));
        }
        Ok(json!({"id": written, "announced": self.announce()}))
    }

    /// Record the factory's review of the patch at `head`, as the review's
    /// record, on the revision whose commit is that head, under the factory's
    /// identity. A patch that is not open is refused with its status, and a
    /// `head` that is not the patch's own is refused `head-moved`, so that a
    /// review is never written on a head an owner has replaced.
    pub fn review(
        &self,
        id: &str,
        head: &str,
        verdict: &str,
        fingerprint: &str,
        body_file: &str,
    ) -> Result<Value> {
        if !is_full_sha(id) {
            return failed("a full patch ID is required");
        }
        if !is_full_sha(head) {
            return failed("a full head commit SHA is required");
        }
        let flag = match verdict {
            "accept" => "--accept",
            "reject" => "--reject",
            other => return failed(format!("a verdict is accept or reject, not {other:?}")),
        };
        if fingerprint.len() != 64
            || !fingerprint
                .bytes()
                .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        {
            return failed("a fingerprint is 64 lower-case hex digits");
        }
        let body = fs::read_to_string(body_file)
            .map_err(|error| ForgeError::Failed(format!("{body_file}: {error}")))?;
        let patch = self.patch(id)?;
        let (state, _) = self.state_of(&patch)?;
        if state["status"] != "open" {
            return Err(ForgeError::Refused(
                state["status"].as_str().unwrap_or_default().to_string(),
            ));
        }
        if state["head"] != head {
            return Err(ForgeError::Refused("head-moved".into()));
        }
        let revisions = field(&patch, "revisions")?;
        let timeline = field(&patch, "timeline")?
            .as_array()
            .ok_or_else(|| ForgeError::Failed("'timeline' is not a list".into()))?;
        let Some(revision) = timeline
            .iter()
            .rev()
            .filter_map(Value::as_str)
            .find(|entry| {
                revisions
                    .get(entry)
                    .is_some_and(|r| r.get("oid").and_then(Value::as_str) == Some(head))
            })
        else {
            return failed(format!("patch has no revision at {head}"));
        };
        let record = review_record(verdict, head, fingerprint, &body);
        let write = [
            "patch",
            "review",
            id,
            "--revision",
            revision,
            flag,
            "-m",
            &record,
        ]
        .map(String::from);
        self.run_ok("rad", &write)?;
        Ok(json!({"announced": self.announce()}))
    }

    /// The reviews written on the patch, each revision's in the timeline's
    /// order: the verdict, the head and the fingerprint its record gives, or,
    /// where its text is no record, Radicle's verdict, its revision's commit
    /// and no fingerprint; its author; and whether it counts (written by the
    /// factory or a delegate). A closed patch reads as an open one.
    pub fn reviews(&self, id: &str) -> Result<Value> {
        let patch = self.patch(id)?;
        let factory = self.factory_did()?;
        let delegates = self.delegates()?;
        let revisions = field(&patch, "revisions")?;
        let timeline = field(&patch, "timeline")?
            .as_array()
            .ok_or_else(|| ForgeError::Failed("'timeline' is not a list".into()))?;
        let mut found = Vec::new();
        for revision in timeline
            .iter()
            .filter_map(Value::as_str)
            .filter_map(|entry| revisions.get(entry))
            .filter(|r| !r.is_null())
        {
            let Some(reviews) = revision.get("reviews").and_then(Value::as_object) else {
                continue;
            };
            for review in reviews.values().filter(|r| !r.is_null()) {
                let author = did_of(field(review, "author")?)
                    .ok_or_else(|| ForgeError::Failed("a review has no author".into()))?;
                let (_, _, text) = edits_of(review.get("summary"), 0, "");
                let (verdict, head, fingerprint) = match read_review_record(&text) {
                    Some((verdict, head, fingerprint)) => {
                        (json!(verdict), json!(head), json!(fingerprint))
                    }
                    None => (
                        review["verdict"].clone(),
                        field(revision, "oid")?.clone(),
                        Value::Null,
                    ),
                };
                let counts = author == factory || delegates.contains(&author);
                found.push(json!({
                    "verdict": verdict,
                    "head": head,
                    "fingerprint": fingerprint,
                    "author": author,
                    "counts": counts,
                }));
            }
        }
        Ok(json!({"reviews": found}))
    }

    pub fn propose(
        &self,
        head: &str,
        base: &str,
        title: &str,
        body_file: &str,
        id: Option<&str>,
        lease: Option<&str>,
    ) -> Result<Value> {
        if !is_full_sha(head) {
            return failed("a full head commit SHA is required");
        }
        if !is_full_sha(base) {
            return failed("a full base commit SHA is required");
        }
        if title.trim().is_empty() || title.contains('\n') || title.contains('\r') {
            return failed("patch title must be a nonempty single line");
        }
        let id = id.filter(|id| !id.is_empty());
        if let Some(lease) = lease {
            if id.is_none() {
                return failed("a lease is for updating a patch, which takes --id");
            }
            if !is_full_sha(lease) {
                return failed("a lease must be a full commit SHA");
            }
        }
        // Git push options cannot contain newlines. Preserve paragraph breaks
        // with repeated options and fold wrapped lines within each paragraph.
        let body = fs::read_to_string(body_file)
            .map_err(|error| ForgeError::Failed(format!("{body_file}: {error}")))?;
        let body = body.replace("\r\n", "\n").replace('\r', "\n");
        let break_between = Regex::new(r"\n\s*\n").expect("a regex");
        let mut messages = vec![unquoted(title)];
        for part in break_between.split(body.trim()) {
            if !part.trim().is_empty() {
                messages.push(unquoted(splitlines(part).join(" ").trim()));
            }
        }
        let options: Vec<String> = messages
            .iter()
            .flat_map(|message| ["-o".to_string(), format!("patch.message={message}")])
            .collect();
        let mut push: Vec<String> = vec!["-o".into(), "no-sync".into()];
        let patch_id = if let Some(id) = id {
            let old = self.state(id)?;
            if old["status"] != "open" {
                return Err(ForgeError::Refused(
                    old["status"].as_str().unwrap_or_default().to_string(),
                ));
            }
            let present = old["head"].as_str().unwrap_or_default();
            // The push replaces the factory's own ref and nothing else. What
            // the patch has as its head may be the owner's revision, which the
            // factory did not make and replaces never.
            let (storage, own_ref) = self.storage_ref(&format!("refs/heads/patches/{id}"))?;
            let own = self.stored(&storage, &own_ref)?;
            let descends = self
                .run(
                    "git",
                    &[
                        "merge-base".into(),
                        "--is-ancestor".into(),
                        present.into(),
                        head.into(),
                    ],
                    &[1],
                )?
                .status
                == 0;
            let git_lease = if descends {
                // A round on top of a head that is not the factory's own
                // replaces only the commit the factory's own ref holds.
                own.filter(|own| own != present)
            } else if lease == Some(present) {
                // A rewrite, over the head the caller last proposed, which the
                // patch still has. The push replaces the factory's own ref,
                // leased on the commit the storage holds there, which is not
                // the present head where the owner's revision is.
                own
            } else {
                return Err(ForgeError::ProposalMoved(present.to_string()));
            };
            if let Some(git_lease) = git_lease {
                push.push(format!(
                    "--force-with-lease=refs/heads/patches/{id}:{git_lease}"
                ));
            }
            push.extend(options);
            push.push("rad".into());
            push.push(format!("{head}:refs/heads/patches/{id}"));
            self.push(&push)?;
            let mut edit = vec!["patch".to_string(), "edit".into(), id.into()];
            edit.extend(messages.iter().flat_map(|m| ["-m".to_string(), m.clone()]));
            self.run_ok("rad", &edit)?;
            id.to_string()
        } else {
            let base_oid = self
                .run_ok(
                    "git",
                    &[
                        "rev-parse".into(),
                        "--verify".into(),
                        format!("{base}^{{commit}}"),
                    ],
                )?
                .stdout
                .trim()
                .to_string();
            push.push("-o".into());
            push.push(format!("patch.base={base_oid}"));
            push.extend(options);
            push.push("rad".into());
            push.push(format!("{head}:refs/patches"));
            let result = self.push(&push)?;
            let ansi = Regex::new(r"\x1b\[[0-?]*[ -/]*[@-~]").expect("a regex");
            let output = ansi
                .replace_all(&format!("{}{}", result.stdout, result.stderr), "")
                .into_owned();
            let reported = Regex::new(r"\bPatch\s+([0-9a-f]{40})\b").expect("a regex");
            let Some(found) = reported.captures(&output) else {
                return failed("patch push succeeded but did not report a full patch ID");
            };
            let patch_id = found[1].to_string();
            self.run_ok("rad", &["patch".into(), "set".into(), patch_id.clone()])?;
            patch_id
        };
        Ok(json!({"id": patch_id, "revision": head, "announced": self.announce()}))
    }

    pub fn merge(&self, id: &str) -> Result<Value> {
        let state = self.state(id)?;
        if state["status"] == "merged" {
            return Ok(json!({"merged_commit": state["merged_commit"]}));
        }
        if state["status"] != "open" {
            return Err(ForgeError::Refused(
                state["status"].as_str().unwrap_or_default().to_string(),
            ));
        }
        let target = self.default_branch()?["branch"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        // Never force or retry this push. A rejected target needs a new
        // proposal revision, which is a separate caller action.
        let head = state["head"].as_str().unwrap_or_default();
        self.push(&[
            "-o".into(),
            "no-sync".into(),
            "rad".into(),
            format!("{head}:refs/heads/{target}"),
        ])?;
        let merged = self.state(id)?;
        if merged["status"] != "merged" || merged["merged_commit"] != state["head"] {
            return failed("push succeeded but the forge did not confirm the expected merge");
        }
        Ok(json!({"merged_commit": merged["merged_commit"], "announced": self.announce()}))
    }

    pub fn delete(&self, id: &str) -> Result<Value> {
        if !is_full_sha(id) {
            return failed("a full patch ID is required");
        }
        self.run_ok("rad", &["patch".into(), "delete".into(), id.into()])?;
        self.push(&[
            "-o".into(),
            "no-sync".into(),
            "rad".into(),
            format!(":refs/heads/patches/{id}"),
        ])?;
        Ok(json!({"announced": self.announce()}))
    }

    /// Push `r` to the forge. With a lease, replace it even when the push is not
    /// a fast-forward, but only while the forge's storage still holds the leased
    /// commit: Radicle's remote helper does not list such refs, so git's own
    /// lease cannot see them.
    pub fn push_ref(&self, r: &str, lease: Option<&str>) -> Result<Value> {
        check_ref(r)?;
        let Some(lease) = lease else {
            // The default branch moves by `merge` alone, which the city's line
            // holds.
            if let Some(branch) = r.strip_prefix("refs/heads/")
                && branch == self.default_branch_name()?
            {
                return Err(ForgeError::Refused(
                    "default-branch: only `merge` moves it".into(),
                ));
            }
            self.push(&[
                "-o".into(),
                "no-sync".into(),
                "rad".into(),
                format!("{r}:{r}"),
            ])?;
            return Ok(json!({"announced": self.announce()}));
        };
        if !is_full_sha(lease) {
            return failed("a lease must be a full commit SHA");
        }
        if r.starts_with("refs/heads/") {
            return failed("a lease is refused for a branch, which only a merge moves");
        }
        let (storage, stored_ref) = self.storage_ref(r)?;
        let held = self.stored(&storage, &stored_ref)?;
        if held.as_deref() != Some(lease) {
            return Err(ForgeError::StaleLease(held));
        }
        let local = self
            .run_ok(
                "git",
                &[
                    "rev-parse".into(),
                    "--verify".into(),
                    format!("{r}^{{commit}}"),
                ],
            )?
            .stdout
            .trim()
            .to_string();
        if !is_full_sha(&local) {
            return failed(format!("{r} names no full commit SHA"));
        }
        self.push(&[
            "-o".into(),
            "no-sync".into(),
            "rad".into(),
            format!("+{r}:{r}"),
        ])?;
        if self.stored(&storage, &stored_ref)?.as_deref() != Some(local.as_str()) {
            return failed("push succeeded but the forge did not confirm the replaced ref");
        }
        Ok(json!({"announced": self.announce(), "replaced": lease}))
    }

    /// Delete `r` from the forge, but only while the forge's storage still
    /// holds the leased commit. The default branch and a patch's head are not
    /// deleted here. A push git rejects is read again from storage before it
    /// is reported, so that a ref moved between the read and the push is a
    /// stale lease.
    pub fn delete_ref(&self, r: &str, lease: &str) -> Result<Value> {
        check_ref(r)?;
        if !is_full_sha(lease) {
            return failed("a lease must be a full commit SHA");
        }
        if r.starts_with("refs/heads/patches/") {
            return failed("a patch's head is delete's");
        }
        if let Some(name) = r.strip_prefix("refs/heads/")
            && name == self.default_branch_name()?
        {
            return failed("the default branch is not deleted");
        }
        let (storage, stored_ref) = self.storage_ref(r)?;
        match self.stored(&storage, &stored_ref)? {
            None => return Ok(json!({"deleted": false})),
            Some(held) if held != lease => return Err(ForgeError::StaleLease(Some(held))),
            Some(_) => {}
        }
        let pushed = self.push(&[
            "-o".into(),
            "no-sync".into(),
            format!("--force-with-lease={r}:{lease}"),
            "rad".into(),
            format!(":{r}"),
        ]);
        if let Err(error) = pushed {
            return match self.stored(&storage, &stored_ref) {
                Ok(None) => Ok(json!({"deleted": false})),
                Ok(Some(held)) if held != lease => Err(ForgeError::StaleLease(Some(held))),
                _ => Err(error),
            };
        }
        if self.stored(&storage, &stored_ref)?.is_some() {
            return failed(format!("push succeeded but the forge still holds {r}"));
        }
        Ok(json!({"deleted": true, "announced": self.announce()}))
    }

    /// The branches of the node's namespace but the default branch and the
    /// patches' heads, in the order git lists them.
    pub fn branches(&self) -> Result<Value> {
        let default = self.default_branch_name()?;
        let (storage, prefix) = self.storage_ref("refs/heads/")?;
        let listing = self.run_ok(
            "git",
            &[
                "--git-dir".into(),
                storage.display().to_string(),
                "for-each-ref".into(),
                "--format=%(refname) %(objectname)".into(),
                prefix.clone(),
            ],
        )?;
        let mut branches = Vec::new();
        for line in listing.stdout.lines().filter(|line| !line.is_empty()) {
            let Some((name, head)) = line
                .split_once(' ')
                .and_then(|(r, head)| Some((r.strip_prefix(prefix.as_str())?, head)))
            else {
                return failed(format!(
                    "the forge's storage listed an unexpected line: {line}"
                ));
            };
            if name == default || name.starts_with("patches/") {
                continue;
            }
            branches.push(json!({"name": name, "head": head}));
        }
        Ok(json!({"branches": branches}))
    }

    /// The repository's storage under `RAD_HOME`, and the ID of the node the
    /// `rad` remote pushes as.
    fn storage(&self) -> Result<(PathBuf, String)> {
        let url = self
            .run_ok(
                "git",
                &["config".into(), "--get".into(), "remote.rad.pushurl".into()],
            )?
            .stdout
            .trim()
            .to_string();
        let Some((rid, nid)) = url
            .strip_prefix("rad://")
            .and_then(|rest| rest.split_once('/'))
            .filter(|(rid, nid)| is_plain(rid) && is_plain(nid))
        else {
            return failed(format!("the rad remote names no push namespace: {url}"));
        };
        let home = self
            .env
            .get(&OsString::from("RAD_HOME"))
            .map(PathBuf::from)
            .unwrap_or_default();
        Ok((home.join("storage").join(rid), nid.to_string()))
    }

    /// The repository's storage, and `r` within the namespace of the node the
    /// `rad` remote pushes as.
    fn storage_ref(&self, r: &str) -> Result<(PathBuf, String)> {
        let (storage, nid) = self.storage()?;
        Ok((storage, format!("refs/namespaces/{nid}/{r}")))
    }

    /// The commit `r` names in the forge's storage, or `None` when it is absent.
    fn stored(&self, storage: &Path, r: &str) -> Result<Option<String>> {
        let args = [
            "--git-dir".to_string(),
            storage.display().to_string(),
            "rev-parse".into(),
            "--verify".into(),
            "--quiet".into(),
            r.into(),
        ];
        let output = self.run("git", &args, &[1])?;
        if output.status == 1 {
            return Ok(None);
        }
        let commit = output.stdout.trim().to_string();
        if !is_full_sha(&commit) {
            return failed(format!("the forge's storage names no full commit for {r}"));
        }
        Ok(Some(commit))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_passwd_entry_stops_the_adapter() {
        let error = Radicle::with_passwd(Path::new("."), None)
            .err()
            .expect("an error");
        assert!(
            matches!(error, ForgeError::Failed(m) if m.starts_with("getpwuid(): uid not found"))
        );
        assert!(Radicle::with_passwd(Path::new("."), Some(("/h".into(), "u".into()))).is_ok());
    }

    const HEAD: &str = "2ae389e3811eedf256bca64ee05e0a1265088fb5";
    const PRINT: &str = "8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0";
    const FIXED: &str = "This is the factory's own review, made by a separate session of the factory, and not a second person's approval.";

    #[test]
    fn the_record_carries_its_fixed_part_and_the_body() {
        for verdict in ["accept", "reject"] {
            let record = review_record(verdict, HEAD, PRINT, "A body.\n\nIts second paragraph.");
            assert_eq!(
                record,
                format!(
                    "Review: {verdict}, at {HEAD}, fingerprint sha256:{PRINT}.\n\n{FIXED}\n\nA body.\n\nIts second paragraph."
                )
            );
            assert_eq!(
                read_review_record(&record),
                Some((verdict.to_string(), HEAD.to_string(), PRINT.to_string()))
            );
        }
        // The fixed paragraph is required exactly, and the first line whole.
        let first = format!("Review: accept, at {HEAD}, fingerprint sha256:{PRINT}.");
        for text in [
            first.clone(),
            format!("{first}\n\n{FIXED} More.\n\nBody."),
            format!("{first}\n\nAnother paragraph.\n\nBody."),
            format!("{first}\n{FIXED}\n\nBody."),
            format!("{first} \n\n{FIXED}"),
            format!("{}\n\n{FIXED}", first.replace("accept", "approve")),
            format!("{}\n\n{FIXED}", first.replace(PRINT, &PRINT.to_uppercase())),
            format!("{}\n\n{FIXED}", first.replace(PRINT, &PRINT[..63])),
            format!("{}\n\n{FIXED}", first.replace(HEAD, &HEAD[..39])),
            format!("{}\n\n{FIXED}", first.replace("sha256:", "")),
            String::new(),
        ] {
            assert_eq!(read_review_record(&text), None, "{text:?}");
        }
    }

    #[test]
    fn only_the_record_s_own_first_line_is_read() {
        // A body that itself begins with a review line sits after the fixed
        // part, and changes nothing.
        let other = format!(
            "Review: reject, at {}, fingerprint sha256:{}.",
            "f".repeat(40),
            "e".repeat(64)
        );
        let record = review_record("accept", HEAD, PRINT, &format!("{other}\n\nThe rest."));
        assert_eq!(
            read_review_record(&record),
            Some(("accept".to_string(), HEAD.to_string(), PRINT.to_string()))
        );
        // A text that begins with a review line and not the record's fixed
        // paragraph is not the record; nor is one that begins with anything else.
        assert_eq!(read_review_record(&format!("{other}\n\nThe rest.")), None);
        let record = review_record("accept", HEAD, PRINT, "Body.");
        assert_eq!(read_review_record(&format!("Some text.\n\n{record}")), None);
        assert_eq!(read_review_record(&format!("\n{record}")), None);
    }
}
