//! The forge contract and its Radicle adapter.
//!
//! Radicle 1.10 uses `cob show` for machine-readable patch state. Git pushes
//! use no-sync, so a push never waits on the network; each verb that writes to
//! the forge then announces the repository's refs to its seeds, and reports in
//! `announced` whether they took it. A failed announcement leaves the write
//! standing: it is reported, never an error, and the next announcement of the
//! repository carries it.

use std::collections::HashMap;
use std::ffi::{CStr, OsString};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use regex::Regex;
use serde_json::{Value, json};

use crate::process::{self, CommandError, Output};

/// Why a verb did not produce its result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ForgeError {
    /// A forge decision the caller must resolve before trying again.
    Refused(String),
    /// A lease the forge's storage no longer holds: what it holds instead, if anything.
    StaleLease(Option<String>),
    /// A failure; the message is reported as `{"error": ...}`.
    Failed(String),
}

impl fmt::Display for ForgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ForgeError::Refused(message) | ForgeError::Failed(message) => f.write_str(message),
            ForgeError::StaleLease(_) => f.write_str("stale-lease"),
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

fn is_full_sha(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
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

pub struct Radicle {
    repo: PathBuf,
    env: HashMap<OsString, OsString>,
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

    /// The name of the repository's default branch, as its identity gives it.
    fn default_branch_name(&self) -> Result<String> {
        let identity = self.read_json("rad", &["inspect".into(), "--identity".into()])?;
        let branch = field(
            field(field(&identity, "payload")?, "xyz.radicle.project")?,
            "defaultBranch",
        )?;
        let branch = match branch.as_str() {
            Some(text) => text.to_string(),
            None => branch.to_string(),
        };
        check_ref(&format!("refs/heads/{branch}"))?;
        Ok(branch)
    }

    pub fn default_branch(&self) -> Result<Value> {
        let branch = self.default_branch_name()?;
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

    fn patch(&self, id: &str) -> Result<Value> {
        if !is_full_sha(id) {
            return failed("a full patch ID is required");
        }
        let rid = self
            .run_ok("rad", &["inspect".into(), "--rid".into()])?
            .stdout
            .trim()
            .to_string();
        self.read_json(
            "rad",
            &[
                "cob".into(),
                "show".into(),
                "--repo".into(),
                rid,
                "--type".into(),
                "xyz.radicle.patch".into(),
                "--object".into(),
                id.into(),
            ],
        )
    }

    pub fn state(&self, id: &str) -> Result<Value> {
        let patch = self.patch(id)?;
        // Radicle's latest() uses the author's last non-redacted revision in
        // timeline order, not JSON map order or a wall-clock timestamp.
        let revisions = field(&patch, "revisions")?;
        let timeline = match field(&patch, "timeline")?.as_array() {
            Some(timeline) => timeline,
            None => return failed("'timeline' is not a list"),
        };
        for (position, entry) in timeline.iter().enumerate() {
            if !entry.is_string() {
                return failed(format!("'timeline' entry {position} is not a string"));
            }
        }
        let author = field(&patch, "author")?;
        let mut latest = None;
        for entry in timeline.iter().rev() {
            let Some(revision) = entry.as_str().and_then(|e| revisions.get(e)) else {
                continue;
            };
            if revision.is_null() {
                continue;
            }
            if field(revision, "author")? == author {
                latest = Some(revision);
                break;
            }
        }
        let Some(latest) = latest else {
            return failed("patch has no revision by its author");
        };
        let state = field(&patch, "state")?;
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
        let merged_commit = if status == "merged" {
            field(state, "commit")?.clone()
        } else {
            Value::Null
        };
        Ok(json!({
            "status": status,
            "head": field(latest, "oid")?.clone(),
            "merged_commit": merged_commit,
            "ci": "none",
        }))
    }

    pub fn propose(
        &self,
        head: &str,
        base: &str,
        title: &str,
        body_file: &str,
        id: Option<&str>,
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
        let id = id.filter(|id| !id.is_empty());
        let patch_id = if let Some(id) = id {
            let old = self.state(id)?;
            if old["status"] != "open" {
                return Err(ForgeError::Refused(
                    old["status"].as_str().unwrap_or_default().to_string(),
                ));
            }
            let old_head = old["head"].as_str().unwrap_or_default();
            let ancestor = self.run(
                "git",
                &[
                    "merge-base".into(),
                    "--is-ancestor".into(),
                    old_head.into(),
                    head.into(),
                ],
                &[1],
            )?;
            if ancestor.status == 1 {
                push.push(format!(
                    "--force-with-lease=refs/heads/patches/{id}:{old_head}"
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

    /// The repository's storage under `RAD_HOME`, and `r` within the namespace
    /// of the node the `rad` remote pushes as.
    fn storage_ref(&self, r: &str) -> Result<(PathBuf, String)> {
        let url = self
            .run_ok(
                "git",
                &["config".into(), "--get".into(), "remote.rad.pushurl".into()],
            )?
            .stdout
            .trim()
            .to_string();
        let plain =
            |part: &str| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric());
        let Some((rid, nid)) = url
            .strip_prefix("rad://")
            .and_then(|rest| rest.split_once('/'))
            .filter(|(rid, nid)| plain(rid) && plain(nid))
        else {
            return failed(format!("the rad remote names no push namespace: {url}"));
        };
        let home = self
            .env
            .get(&OsString::from("RAD_HOME"))
            .map(PathBuf::from)
            .unwrap_or_default();
        Ok((
            home.join("storage").join(rid),
            format!("refs/namespaces/{nid}/{r}"),
        ))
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
}
