//! The forge contract: what each adapter answers and what every adapter shares.
//!
//! A project names its forge in its own `.weforge/config.toml` ([`project`]),
//! and [`open`] builds that forge's adapter. A rule that is the factory's own,
//! not a forge's, is read here or before the adapter, so that it is written
//! once.

use std::collections::HashMap;
use std::ffi::{CStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use regex::Regex;
use serde_json::Value;

use crate::process::CommandError;

pub(crate) mod github;
pub mod issues;
pub mod project;
mod radicle;

pub use radicle::Radicle;

/// Why a verb did not produce its result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForgeError {
    /// A forge decision the caller must resolve before trying again.
    Refused(String),
    /// A decision with the forge's own words beside its reason.
    RefusedWith { reason: String, message: String },
    /// A refusal because something already stands, named by its identifier.
    Exists { reason: String, id: String },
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
            ForgeError::RefusedWith { reason, message } => write!(f, "{reason}: {message}"),
            ForgeError::Exists { reason, id } => write!(f, "{reason}: {id}"),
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

pub(crate) type Result<T> = std::result::Result<T, ForgeError>;

pub(crate) fn failed<T>(message: impl Into<String>) -> Result<T> {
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

pub fn is_full_sha(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// How many times a ref-updating fetch tries again when a concurrent fetch
/// moved or locked the local tracking ref between read and write.
const FETCH_LOCK_ATTEMPTS: usize = 4;

/// Run a ref-updating `git fetch` and retry only when git fails to lock the
/// local ref `r`. Any other fetch error fails closed at once, and a lock that
/// does not clear fails closed once the attempts are spent.
pub(crate) fn fetch_retrying_ref_lock<T>(
    r: &str,
    mut fetch: impl FnMut() -> Result<T>,
) -> Result<T> {
    let lock_error = format!("cannot lock ref '{r}'");
    let mut attempt = 0;
    loop {
        match fetch() {
            Ok(value) => return Ok(value),
            Err(ForgeError::Failed(message))
                if attempt + 1 < FETCH_LOCK_ATTEMPTS && message.contains(&lock_error) =>
            {
                attempt += 1;
                thread::sleep(Duration::from_millis(50 * attempt as u64));
            }
            Err(error) => return Err(error),
        }
    }
}

/// Classify a push git rejected, alike on both forges: a target that moved, or
/// another rejection. Anything else is an error.
pub(crate) fn classify_push(error: CommandError) -> ForgeError {
    let rejected = Regex::new(r"(?i)\[(?:remote )?rejected\]").expect("a regex");
    if rejected.is_match(&error.output) {
        let moved = Regex::new(r"(?i)non-fast-forward|\(fetch first\)").expect("a regex");
        let reason = if moved.is_match(&error.output) {
            "target-moved"
        } else {
            "rejected"
        };
        return ForgeError::Refused(reason.into());
    }
    error.into()
}

/// `value[key]`, failing with the missing key's name in single quotes.
pub(crate) fn field<'a>(value: &'a Value, name: &str) -> Result<&'a Value> {
    match value.get(name) {
        Some(found) => Ok(found),
        None => failed(format!("'{name}'")),
    }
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

/// A new proposal, or with `id` the update of one.
pub struct Proposal<'a> {
    pub head: &'a str,
    pub base: &'a str,
    pub title: &'a str,
    pub body_file: &'a str,
    pub id: Option<&'a str>,
    pub lease: Option<&'a str>,
    pub branch: Option<&'a str>,
    pub resolves: &'a [String],
}

/// A review of a proposal at `head`.
pub struct Review<'a> {
    pub head: &'a str,
    pub verdict: &'a str,
    pub fingerprint: &'a str,
    pub body_file: &'a str,
}

/// Validate the review arguments shared by both adapters and read its body.
pub(crate) fn checked_review(review: &Review<'_>) -> Result<String> {
    if !is_full_sha(review.head) {
        return failed("a full head commit SHA is required");
    }
    if !matches!(review.verdict, "accept" | "reject") {
        return failed(format!(
            "a verdict is accept or reject, not {:?}",
            review.verdict
        ));
    }
    if review.fingerprint.len() != 64
        || !review
            .fingerprint
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
    {
        return failed("a fingerprint is 64 lower-case hex digits");
    }
    std::fs::read_to_string(review.body_file)
        .map_err(|error| ForgeError::Failed(format!("{}: {error}", review.body_file)))
}

/// A new repository.
pub struct NewRepository<'a> {
    pub name: &'a str,
    pub private: bool,
    pub description_file: Option<&'a str>,
}

/// What a forge does in its owner's account, with no checkout: what it makes
/// does not exist yet.
pub trait Owner {
    fn create_repository(&self, request: &NewRepository) -> Result<Value>;
}

/// The contract's verbs, as one forge serves them.
pub trait Adapter {
    fn issue(&self, repository: Option<&str>, id: &str) -> Result<issues::Issue>;
    fn issues(&self, repository: Option<&str>, all: bool) -> Result<Vec<issues::Issue>>;
    /// Refuse, before anything is written, a repository whose issues the
    /// factory may not write.
    fn may_write_issues(&self, repository: Option<&str>) -> Result<()>;
    /// Open an issue, and give its identifier.
    fn open_issue(&self, repository: Option<&str>, title: &str, body: &str) -> Result<String>;
    fn write_on_issue(&self, repository: Option<&str>, id: &str, text: &str) -> Result<()>;
    /// Mark the issue with `slug`, where the forge has a mark for it.
    fn label_issue(&self, repository: Option<&str>, id: &str, slug: &str) -> Result<()>;
    /// Close the issue, as solved by a change or as answered without one.
    fn end_issue(&self, repository: Option<&str>, id: &str, solved: bool) -> Result<()>;
    /// Send what was written on the repository's issues to whoever else holds
    /// it; true when it arrived.
    fn announce_issue(&self, repository: Option<&str>) -> bool;
    /// The issue's name outside its forge's commands, as `issue` gives it.
    fn issue_reference(&self, repository: Option<&str>, id: &str) -> Result<String>;
    /// How a comment on an issue of `repository` names the checkout's merged
    /// `proposal` and the commit it merged as.
    fn resolution(
        &self,
        repository: Option<&str>,
        proposal: &str,
        commit: &str,
    ) -> Result<(String, String)>;
    fn default_branch(&self) -> Result<Value>;
    /// The proposal as the forge holds it. `fetch` brings its head into the
    /// repository; `newest` brings its newest revision too, whoever published
    /// it, and answers it in `newest`.
    fn state(&self, id: &str, fetch: bool, newest: bool) -> Result<Value>;
    /// Announce the repository's refs again; whether its home then holds them.
    fn announce_refs(&self) -> Result<Value>;
    /// Push the repository's `main` to its private home, replacing what the
    /// home holds where `replace` is set.
    fn push_home(&self, replace: bool) -> Result<Value>;
    fn propose(&self, proposal: &Proposal) -> Result<Value>;
    fn merge(&self, id: &str, head: Option<&str>) -> Result<Value>;
    fn delete(&self, id: &str) -> Result<Value>;
    fn push_ref(&self, r: &str, lease: Option<&str>) -> Result<Value>;
    fn delete_ref(&self, r: &str, lease: &str) -> Result<Value>;
    fn branches(&self) -> Result<Value>;
    fn review(&self, id: &str, review: &Review) -> Result<Value>;
    fn reviews(&self, id: &str) -> Result<Value>;
    /// Record that a program made the proposal's change at `head`, moving a pin
    /// to `to`, and that no session read it.
    fn unread(&self, id: &str, head: &str, to: &str) -> Result<Value>;
}

/// The longest a waiting `state` sleeps between two readings.
const POLL: Duration = Duration::from_secs(10);

/// A wait's duration: `<n>` or `<n>s` seconds, or `<n>m` minutes.
pub fn duration(text: &str) -> Result<Duration> {
    let (number, scale) = match text.strip_suffix('m') {
        Some(number) => (number, 60),
        None => (text.strip_suffix('s').unwrap_or(text), 1),
    };
    number
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then(|| number.parse::<u64>().ok())
        .flatten()
        .and_then(|number| number.checked_mul(scale))
        .map(Duration::from_secs)
        .map_or_else(|| failed(format!("invalid duration: {text}")), Ok)
}

/// `state`, and with `wait`, read again while the proposal is neither merged
/// nor archived, `ci` is `pending` and the time has not passed. The answer is
/// the last reading's.
pub fn state_waiting(
    adapter: &dyn Adapter,
    id: &str,
    wait: Option<Duration>,
    fetch: bool,
    newest: bool,
) -> Result<Value> {
    let started = Instant::now();
    loop {
        let state = adapter.state(id, fetch, newest)?;
        let left = wait.map_or(Duration::ZERO, |wait| {
            wait.saturating_sub(started.elapsed())
        });
        // No merge is left for the checks of an ended proposal to gate.
        let ended = matches!(state["status"].as_str(), Some("merged" | "archived"));
        if ended || state["ci"] != "pending" || left.is_zero() {
            return Ok(state);
        }
        thread::sleep(POLL.min(left));
    }
}

/// Refuse a merge of the proposal `state` describes over a head that is not
/// the tested `head`, where one is given, or over checks that are unfinished
/// or failed.
pub(crate) fn may_merge(state: &Value, head: Option<&str>) -> Result<()> {
    let refused = |reason: &str| Err(ForgeError::Refused(reason.into()));
    if head.is_some_and(|head| state["head"] != head) {
        return refused("head-moved");
    }
    match state["ci"].as_str() {
        Some("pending") => refused("ci-pending"),
        Some("fail") => refused("ci-failed"),
        _ => Ok(()),
    }
}

/// The adapter of the forge `repo`'s project names, or `explicit` names.
pub fn open(repo: &Path, explicit: Option<&str>) -> Result<Box<dyn Adapter>> {
    match project::resolve(repo, explicit)? {
        project::Forge::Radicle => Ok(Box::new(Radicle::new(repo)?)),
        project::Forge::GitHub => Ok(Box::new(github::GitHub::new(repo)?)),
    }
}

/// The owner's side of the forge `explicit` names, or of Radicle without it: no
/// project file is read, since there is no checkout to hold one.
pub fn owner(explicit: Option<&str>) -> Result<Box<dyn Owner>> {
    let name = explicit.unwrap_or("radicle");
    match project::resolve(Path::new("."), Some(name))? {
        project::Forge::Radicle => Ok(Box::new(radicle::RadicleOwner)),
        project::Forge::GitHub => Ok(Box::new(github::App::new(None)?)),
    }
}

/// The environment an adapter's children start from: the process's own, with
/// `HOME` and `PATH` restored. `home_bins` are the directories under `HOME`
/// the adapter's tools may be in, searched after the factory's own profile.
pub(crate) fn children_env(
    entry: Option<(String, String)>,
    home_bins: &[&str],
) -> Result<HashMap<OsString, OsString>> {
    // Exec checks replace HOME with the city and strip the login PATH.
    // Restore only an absent/city HOME; keep an explicit non-city HOME.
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
    // WEFORGE_NIX_PROFILE_BINS replaces the fallback search directories
    // (colon-separated); useful for tests and nonstandard profiles.
    let profiles = match get(&env, "WEFORGE_NIX_PROFILE_BINS") {
        Some(profiles) => profiles,
        None => {
            let user = Path::new(&pw_dir);
            let mut fallback = vec![home.join(".local/state/nix/profiles/weforge-factory/bin")];
            fallback.extend(home_bins.iter().map(|bin| home.join(bin)));
            fallback.extend([
                user.join(".nix-profile/bin"),
                user.join(".local/state/nix/profiles/profile/bin"),
                Path::new("/etc/profiles/per-user")
                    .join(&pw_name)
                    .join("bin"),
                PathBuf::from("/nix/var/nix/profiles/default/bin"),
                PathBuf::from("/run/current-system/sw/bin"),
            ]);
            let joined: Vec<&str> = fallback.iter().filter_map(|p| p.to_str()).collect();
            joined.join(":").into()
        }
    };
    let path: Vec<OsString> = [get(&env, "PATH").unwrap_or_default(), profiles]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect();
    env.insert("PATH".into(), path.join(&OsString::from(":")));
    Ok(env)
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = "2ae389e3811eedf256bca64ee05e0a1265088fb5";
    const PRINT: &str = "8f36c9ebacffcc249fe6b063db97afa8b17afab3229289810b9388663db4c4d0";
    const FIXED: &str = "This is the factory's own review, made by a separate session of the factory, and not a second person's approval.";

    #[test]
    fn may_merge_refuses_another_head_and_pending_and_failed_checks() {
        let state = |ci: &str| serde_json::json!({"head": HEAD, "ci": ci});
        let refused = |reason: &str| Err(ForgeError::Refused(reason.into()));
        for ci in ["pass", "none"] {
            assert_eq!(may_merge(&state(ci), None), Ok(()));
            assert_eq!(may_merge(&state(ci), Some(HEAD)), Ok(()));
        }
        assert_eq!(may_merge(&state("pending"), None), refused("ci-pending"));
        assert_eq!(may_merge(&state("fail"), Some(HEAD)), refused("ci-failed"));
        // The head is read first.
        let other = "f".repeat(40);
        for ci in ["pass", "pending", "fail"] {
            assert_eq!(may_merge(&state(ci), Some(&other)), refused("head-moved"));
        }
    }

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
