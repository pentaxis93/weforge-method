//! The Radicle adapter of the forge contract.
//!
//! Radicle 1.10 uses `cob show` for machine-readable patch state. Git pushes
//! use no-sync, so a push never waits on the network; each verb that writes to
//! the forge then announces the repository's refs to its seeds, and reports in
//! `announced` whether its home holds them. A failed announcement leaves the
//! write standing: it is reported, never an error, and the next announcement of
//! the repository carries it.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use regex::Regex;
use serde_json::{Value, json};

use super::{
    Adapter, ForgeError, NewRepository, Owner, Proposal, Result, Review, check_ref, checked_review,
    children_env, classify_push, failed, fetch_retrying_ref_lock, field, is_full_sha, may_merge,
    passwd, read_review_record, review_record,
};
use crate::process::{self, CommandError, Output};
use crate::radicle_settings;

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

/// An author as a `did:key:` value, whichever form the object gives: `{"id":
/// "did:key:..."}` or a bare node ID.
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

/// An issue's name outside `rad`'s commands.
fn reference(name: &str, id: &str) -> String {
    format!("{name} issue {id}")
}

/// A `rad` command's words, `rid` among them: the checkout's repository goes
/// unnamed.
fn naming<'a>(before: &[&'a str], rid: Option<&'a str>, after: &[&'a str]) -> Vec<&'a str> {
    let words = before.iter().copied().chain(rid);
    words.chain(after.iter().copied()).collect()
}

/// Whether the repository's identity keeps it to the nodes it names.
fn private(identity: &Value) -> bool {
    identity["visibility"]["type"] == "private"
}

/// The last text of an entry's edits, or `body` where it has none.
fn last_text(edits: Option<&Value>, body: &str) -> String {
    edits
        .and_then(Value::as_array)
        .and_then(|edits| edits.last())
        .and_then(|last| last["body"].as_str())
        .unwrap_or(body)
        .to_string()
}

/// The patch's revisions, each with its ID, in the timeline's order: not the
/// JSON map's, and not a wall-clock timestamp's.
fn in_order(patch: &Value) -> Result<Vec<(&str, &Value)>> {
    let revisions = field(patch, "revisions")?;
    let Some(timeline) = field(patch, "timeline")?.as_array() else {
        return failed("'timeline' is not a list");
    };
    let mut found = Vec::new();
    for (position, entry) in timeline.iter().enumerate() {
        let Some(id) = entry.as_str() else {
            return failed(format!("'timeline' entry {position} is not a string"));
        };
        if let Some(revision) = revisions.get(id).filter(|r| !r.is_null()) {
            found.push((id, revision));
        }
    }
    Ok(found)
}

/// Refuse a patch that is not open, with its status.
/// A patch's status as the forge program gives it: a draft is open.
fn status_of(patch: &Value) -> Result<&str> {
    match field(field(patch, "state")?, "status")?
        .as_str()
        .unwrap_or_default()
    {
        "open" | "draft" => Ok("open"),
        status @ ("merged" | "archived") => Ok(status),
        status => failed(format!("unknown patch status: {status}")),
    }
}

fn require_open(state: &Value) -> Result<()> {
    match state["status"].as_str() {
        Some("open") => Ok(()),
        status => Err(ForgeError::Refused(status.unwrap_or_default().into())),
    }
}

/// Radicle's side of [`Owner`], which makes no repository.
pub(crate) struct RadicleOwner;

impl Owner for RadicleOwner {
    fn create_repository(&self, _: &NewRepository) -> Result<Value> {
        failed("create-repository is GitHub's")
    }
}

pub struct Radicle {
    repo: PathBuf,
    env: HashMap<OsString, OsString>,
    /// The checkout's repository ID, once an issue verb has read it.
    rid: OnceCell<String>,
}

impl Radicle {
    pub fn new(repo: &Path) -> Result<Radicle> {
        Radicle::with_passwd(repo, passwd())
    }

    /// `new` with the passwd entry given. The entry is looked up before
    /// anything else, so a missing one stops every verb, whatever `HOME` holds.
    fn with_passwd(repo: &Path, entry: Option<(String, String)>) -> Result<Radicle> {
        // These changes apply to this adapter's children only.
        let mut env = children_env(entry, &[".radicle/bin", ".local/bin"])?;
        if env
            .get(&OsString::from("RAD_HOME"))
            .is_none_or(|h| h.is_empty())
        {
            let home = PathBuf::from(
                env.get(&OsString::from("HOME"))
                    .cloned()
                    .unwrap_or_default(),
            );
            env.insert("RAD_HOME".into(), home.join(".radicle").into());
        }
        Ok(Radicle {
            repo: repo.to_path_buf(),
            env,
            rid: OnceCell::new(),
        })
    }

    fn run(
        &self,
        program: &str,
        args: &[&str],
        allowed: &[i32],
    ) -> std::result::Result<Output, CommandError> {
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        process::run(program.as_ref(), &args, &self.repo, &self.env, allowed)
    }

    /// What `program` prints, trimmed.
    fn read(&self, program: &str, args: &[&str]) -> Result<String> {
        Ok(self.run(program, args, &[])?.stdout.trim().to_string())
    }

    fn read_json(&self, program: &str, args: &[&str]) -> Result<Value> {
        serde_json::from_str(&self.read(program, args)?).or_else(|error| failed(error.to_string()))
    }

    fn issue_rid(&self, repository: Option<&str>) -> Result<String> {
        let rid = match (repository, self.rid.get()) {
            (Some(rid), _) => rid.to_string(),
            (None, Some(rid)) => rid.clone(),
            (None, None) => {
                let rid = self.read("rad", &["inspect", "--rid"])?;
                self.rid.get_or_init(|| rid).clone()
            }
        };
        if !rid.starts_with("rad:z")
            || rid.len() <= 5
            || !rid[5..]
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() && !matches!(b, b'0' | b'O' | b'I' | b'l'))
        {
            return failed("a Radicle repository must be a RID (rad:z...)");
        }
        Ok(rid)
    }

    fn issue_ids(&self, rid: &str) -> Result<Vec<String>> {
        Ok(self
            .read(
                "rad",
                &["cob", "list", "--repo", rid, "--type", "xyz.radicle.issue"],
            )?
            .lines()
            .map(str::to_string)
            .collect())
    }

    fn issue_object(&self, rid: &str, id: &str) -> Result<Option<Value>> {
        match self.run(
            "rad",
            &[
                "cob",
                "show",
                "--repo",
                rid,
                "--type",
                "xyz.radicle.issue",
                "--object",
                id,
            ],
            &[],
        ) {
            Ok(output) => serde_json::from_str(&output.stdout)
                .map(Some)
                .map_err(|error| ForgeError::Failed(error.to_string())),
            Err(error)
                if error.output.contains(&format!(
                    "object `{id}` of type `xyz.radicle.issue` was not found"
                )) =>
            {
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }

    fn issue_name(&self, rid: &str) -> Result<String> {
        let payload = self.read_json("rad", &["inspect", rid, "--payload"])?;
        payload["xyz.radicle.project"]["name"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| ForgeError::Failed("repository has no name".into()))
    }

    fn issue_context(&self, rid: &str) -> Result<(String, String, Vec<String>)> {
        let name = self.issue_name(rid)?;
        let factory = self.factory_did()?;
        let delegates = self
            .read("rad", &["inspect", rid, "--delegates"])?
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .filter_map(|did| did_of(&Value::String(did.to_string())))
            .collect();
        Ok((name, factory, delegates))
    }

    fn issue_value(
        &self,
        id: &str,
        value: &Value,
        context: &(String, String, Vec<String>),
    ) -> Result<super::issues::Issue> {
        let thread = field(value, "thread")?;
        let timeline = field(thread, "timeline")?
            .as_array()
            .ok_or_else(|| ForgeError::Failed("issue timeline is not a list".into()))?;
        let comments = field(thread, "comments")?;
        let mut ordered = Vec::new();
        for item in timeline {
            let Some(comment_id) = item.as_str() else {
                return failed("issue timeline has a non-string entry");
            };
            let Some(comment) = comments.get(comment_id).filter(|c| !c.is_null()) else {
                continue;
            };
            let author = did_of(field(comment, "author")?)
                .ok_or_else(|| ForgeError::Failed("comment has no author".into()))?;
            let factory = author == context.1;
            let counts = factory || context.2.contains(&author);
            let at = comment["edits"]
                .as_array()
                .and_then(|edits| edits.first())
                .and_then(|edit| edit["timestamp"].as_u64())
                .map_or(Value::Null, |millis| {
                    json!(crate::clock::Utc(millis / 1000).to_string())
                });
            ordered.push(super::issues::IssueComment {
                id: comment_id.to_string(),
                author,
                at,
                text: last_text(
                    comment.get("edits"),
                    comment["body"].as_str().unwrap_or_default(),
                ),
                factory,
                counts,
            });
        }
        if ordered.is_empty() {
            return failed("issue has no description");
        }
        let first = ordered.remove(0);
        Ok(super::issues::Issue {
            id: id.into(),
            reference: reference(&context.0, id),
            title: value["title"].as_str().unwrap_or_default().into(),
            author: first.author,
            factory: first.factory,
            counts: first.counts,
            at: first.at,
            text: first.text,
            status: match value["state"]["status"].as_str() {
                Some("open") => "open",
                Some("closed") if value["state"]["reason"] == "solved" => "solved",
                Some("closed") => "closed",
                _ => return failed("unknown issue status"),
            }
            .into(),
            labels: value["labels"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
            comments: ordered,
        })
    }

    /// `git push` without a sync. Explicit refusals are classified alike for
    /// every verb, and nothing is retried.
    fn push(&self, args: &[&str]) -> Result<Output> {
        let all = [&["push", "-o", "no-sync"][..], args].concat();
        self.run("git", &all, &[]).map_err(classify_push)
    }

    /// Announce the refs of `rid`, or of the checkout's repository; true when
    /// its home then holds them.
    fn announce(&self, rid: Option<&str>) -> bool {
        let identity = self.read_json("rad", &naming(&["inspect"], rid, &["--identity"]));
        let identity = identity.unwrap_or_default();
        // `rad sync` ends once every preferred seed is in sync, or any
        // `--replicas` peers, those already in sync among them: a public
        // repository asks for more than there are. A private one's peers are
        // the nodes it is shared with, and the first will do, where waiting for
        // all would wait out one that does not carry it.
        let replicas = if private(&identity) { "1" } else { "1000" };
        let asked = ["--announce", "--replicas", replicas, "--timeout", "30s"];
        let args = naming(&["sync"], rid, &asked);
        // It exits 0 also where the home took nothing: the status alone says
        // what arrived, whatever the sync answers.
        let _ = self.run("rad", &args, &[]);
        self.held_at_home(rid, &identity).unwrap_or(false)
    }

    /// Whether the repository's home holds this node's refs, as the home has
    /// announced itself and `rad sync -v status` marks `✓`. A public
    /// repository's home is every preferred seed of the node. A private one's
    /// is another delegate, or where this node is the only delegate, a node the
    /// repository is shared with.
    fn held_at_home(&self, rid: Option<&str>, identity: &Value) -> Result<bool> {
        let (_, me) = self.storage()?;
        let private = private(identity);
        let homes: Vec<String> = if private {
            let others = |dids: &Value| -> Vec<String> {
                let dids = dids.as_array().into_iter().flatten();
                dids.filter_map(did_of)
                    .filter_map(|did| did.strip_prefix("did:key:").map(str::to_string))
                    .filter(|nid| *nid != me)
                    .collect()
            };
            let delegates = others(&identity["delegates"]);
            if delegates.is_empty() {
                others(&identity["visibility"]["allow"])
            } else {
                delegates
            }
        } else {
            self.read("rad", &["config", "get", "preferredSeeds"])?
                .lines()
                .filter_map(|seed| seed.split('@').next())
                .map(str::to_string)
                .filter(|nid| *nid != me)
                .collect()
        };
        let status = self.read("rad", &naming(&["sync", "-v", "status"], rid, &[]))?;
        // A row is the node, its alias where one is known, then its mark: the
        // last mark there is, since an alias can be one.
        let holds = |home: &String| {
            status.lines().any(|line| {
                let mut words = line.split_whitespace();
                let row = words.any(|word| word == home);
                let mark = words.rfind(|word| ["✓", "✗", "!", "•"].contains(word));
                row && mark == Some("✓")
            })
        };
        Ok(if private {
            homes.iter().any(holds)
        } else {
            !homes.is_empty() && homes.iter().all(holds)
        })
    }

    /// The name of the repository's default branch, as its identity gives it.
    fn default_branch_name(&self) -> Result<String> {
        let identity = self.read_json("rad", &["inspect", "--identity"])?;
        let project = field(field(&identity, "payload")?, "xyz.radicle.project")?;
        let branch = field(project, "defaultBranch")?
            .as_str()
            .unwrap_or_default();
        check_ref(&format!("refs/heads/{branch}"))?;
        Ok(branch.to_string())
    }

    fn patch(&self, id: &str) -> Result<Value> {
        if !is_full_sha(id) {
            return failed("a full patch ID is required");
        }
        let rid = self.read("rad", &["inspect", "--rid"])?;
        let object = ["--type", "xyz.radicle.patch", "--object", id];
        let show = [&["cob", "show", "--repo", &rid][..], &object].concat();
        self.read_json("rad", &show)
    }

    /// The factory's identity: the DID of the node the adapter runs as.
    fn factory_did(&self) -> Result<String> {
        let did = self.read("rad", &["self", "--did"])?;
        if !did.starts_with("did:key:") {
            return failed(format!("rad self --did gave no did:key: value: {did:?}"));
        }
        Ok(did)
    }

    /// The state a patch's object gives.
    ///
    /// A merged patch's head is the commit its merge recorded. An open patch's
    /// head is the newest revision written by the running node or by one of the
    /// owner's listed DIDs; where neither wrote one, or where the owner's
    /// settings cannot be read, it is the patch author's newest.
    fn state_of(&self, patch: &Value) -> Result<Value> {
        let revisions = in_order(patch)?;
        let status = status_of(patch)?;
        let state = field(patch, "state")?;
        // The description as last edited, of the revision that opened the
        // patch: a later revision's says what that round changed.
        let description = revisions.first().map_or_else(String::new, |(_, first)| {
            let text = first["description"].as_str().unwrap_or_default();
            last_text(first.get("description"), text)
        });
        let (head, merged_commit, base) = if status == "merged" {
            let commit = field(state, "commit")?;
            let base = state["revision"]
                .as_str()
                .map_or(&Value::Null, |merged| &patch["revisions"][merged]["base"]);
            (commit, commit, base)
        } else {
            let (_, latest) = self.head_revision(patch)?;
            (field(latest, "oid")?, &Value::Null, &latest["base"])
        };
        Ok(json!({
            "status": status,
            "head": head,
            "merged_commit": merged_commit,
            "ci": "none",
            "base": base,
            "title": patch["title"],
            "description": description,
            "resolves": super::issues::resolve_ids(&description, false),
        }))
    }

    /// The revision that is an open patch's head, with its ID.
    fn head_revision<'a>(&self, patch: &'a Value) -> Result<(&'a str, &'a Value)> {
        let author = did_of(field(patch, "author")?);
        let ours = self.owned_dids()?;
        // Newest first. A revision that names no author is an error, never
        // passed over for an older one.
        let written = in_order(patch)?
            .into_iter()
            .rev()
            .map(|(id, r)| Ok((did_of(field(r, "author")?), (id, r))))
            .collect::<Result<Vec<_>>>()?;
        let newest = |wanted: &dyn Fn(&str) -> bool| {
            written
                .iter()
                .find(|(did, _)| did.as_deref().is_some_and(wanted))
        };
        let Some((_, latest)) = newest(&|did| ours.iter().any(|d| d == did))
            .or_else(|| newest(&|did| author.as_deref() == Some(did)))
        else {
            return failed("patch has no revision by its author");
        };
        Ok(*latest)
    }

    /// The identities whose revisions come before the author's as a patch's
    /// head: the running node's and the owner's listed ones. None where the
    /// settings cannot be read, which is said on standard error and is no
    /// failure, so that a bad file parks no publish. A node identity that
    /// cannot be read is an error: it must not pass for an unreadable settings
    /// file.
    fn owned_dids(&self) -> Result<Vec<String>> {
        let mut dids = match radicle_settings::read_owner_dids() {
            Ok(dids) => dids,
            Err(error) => {
                // One line, whatever the parser's message spans.
                let message = error.to_string();
                let message = message.split_whitespace().collect::<Vec<_>>().join(" ");
                eprintln!(
                    "weforge-forge: the owner's settings could not be read, so a patch's head is its author's newest revision: {message}"
                );
                return Ok(Vec::new());
            }
        };
        dids.push(self.factory_did()?);
        Ok(dids)
    }

    /// Bring the head of proposal `id` into the repository as
    /// `refs/weforge/proposals/<id>/<name>`. It is fetched by its own ID from
    /// the node's storage, which holds it even where its author's patch branch
    /// has since moved past or replaced it.
    fn fetch_head(&self, id: &str, head: &str, name: &str) -> Result<String> {
        // Git reads an empty source as `HEAD`.
        if !is_full_sha(head) {
            return failed(format!("the head is no full commit: {head}"));
        }
        let (storage, _) = self.storage()?;
        let ours = format!("refs/weforge/proposals/{id}/{name}");
        let refspec = format!("+{head}:{ours}");
        fetch_retrying_ref_lock(&ours, || {
            self.read("git", &["fetch", "--no-tags", &storage, &refspec])
        })?;
        Ok(ours)
    }

    /// The newest revision of `patch`, whoever published it, brought into the
    /// repository as `refs/weforge/proposals/<id>/newest`.
    fn newest_of(&self, id: &str, patch: &Value) -> Result<Value> {
        // Newest in the timeline's order, not by the time its author claims.
        let Some(&(_, revision)) = in_order(patch)?.last() else {
            return failed("patch has no revision");
        };
        let Some(publisher) = did_of(field(revision, "author")?) else {
            return failed("the newest revision names no publisher");
        };
        let head = field(revision, "oid")?.as_str().unwrap_or_default();
        let fetched = self.fetch_head(id, head, "newest")?;
        Ok(json!({"head": head, "publisher": publisher, "fetched": fetched}))
    }

    /// The DIDs of the repository's delegates, as `rad inspect --delegates`
    /// prints them: one a line, the DID before any alias.
    fn delegates(&self) -> Result<Vec<String>> {
        Ok(self
            .read("rad", &["inspect", "--delegates"])?
            .lines()
            .filter_map(|line| line.split_whitespace().next())
            .filter_map(|did| did_of(&Value::String(did.to_string())))
            .collect())
    }

    /// Whether a review that counts accepts the work a merge of `head` would
    /// bring to `target`, and none rejects it. A review counts when the factory
    /// or a delegate wrote it. It covers every revision that makes the same
    /// change, so a clean rebase needs no new one. A revision's change is read
    /// from `target`. Its base is its publisher's choice and is what a reviewer
    /// may have been shown, so an accept counts only where the change from the
    /// base is that change too.
    fn reviewed(&self, patch: &Value, target: &str, head: &str) -> Result<bool> {
        let mut counting = self.delegates()?;
        counting.push(self.factory_did()?);
        let (storage, _) = self.storage()?;
        // The lines a diff adds and removes, without line numbers or blob IDs.
        let change = |range: &[&str]| -> Result<String> {
            let diff = [
                "--git-dir",
                &storage,
                "diff",
                "-U0",
                "--no-color",
                "--no-ext-diff",
                "--no-textconv",
                "--binary",
            ];
            let args = [&diff[..], range].concat();
            Ok(self
                .run("git", &args, &[])?
                .stdout
                .split_inclusive('\n')
                .filter(|line| !line.starts_with("@@") && !line.starts_with("index "))
                .collect())
        };
        let work = change(&[&format!("refs/heads/{target}...{head}")])?;
        let mut accepted = false;
        for (_, revision) in in_order(patch)? {
            let verdicts: Vec<&str> = revision["reviews"]
                .as_object()
                .into_iter()
                .flat_map(|reviews| reviews.values())
                .filter(|review| {
                    did_of(&review["author"]).is_some_and(|did| counting.contains(&did))
                })
                .filter_map(|review| review["verdict"].as_str())
                .collect();
            if verdicts.is_empty() {
                continue;
            }
            let base = field(revision, "base")?.as_str().unwrap_or_default();
            let oid = field(revision, "oid")?.as_str().unwrap_or_default();
            let rejected = verdicts.contains(&"reject");
            let brought = match change(&[&format!("refs/heads/{target}...{oid}")]) {
                Ok(brought) => brought,
                // Storage may lack an old revision. Its accept then covers
                // nothing, but its rejection cannot be passed over.
                Err(_) if !rejected => continue,
                Err(error) => return Err(error),
            };
            if brought != work {
                continue;
            }
            if rejected {
                return Ok(false);
            }
            // The two commits as they stand, as a reviewer is told to diff them:
            // from their merge base, a sibling of the head would hide work.
            accepted |= verdicts.contains(&"accept")
                && change(&[base, oid]).is_ok_and(|shown| shown == work);
        }
        Ok(accepted)
    }

    /// Write one review of the factory's, `flag` its verdict, on the patch's
    /// revision whose commit is `head`. A patch that is not open is refused
    /// with its status, and a `head` that is not the patch's own is refused
    /// `head-moved`, so that nothing is written on a head an owner has
    /// replaced.
    fn write_review(&self, id: &str, head: &str, flag: &str, message: &str) -> Result<Value> {
        let patch = self.patch(id)?;
        require_open(&json!({"status": status_of(&patch)?}))?;
        // The head's own revision: anyone may publish another at its commit.
        let (revision, latest) = self.head_revision(&patch)?;
        if latest["oid"] != head {
            return Err(ForgeError::Refused("head-moved".into()));
        }
        let write = [
            "patch",
            "review",
            id,
            "--revision",
            revision,
            flag,
            "-m",
            message,
        ];
        self.read("rad", &write)?;
        Ok(json!({"announced": self.announce(None)}))
    }

    /// The repository's storage under `RAD_HOME`, and the ID of the node the
    /// `rad` remote pushes as.
    fn storage(&self) -> Result<(String, String)> {
        let url = self.read("git", &["config", "--get", "remote.rad.pushurl"])?;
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
        let storage = home.join("storage").join(rid);
        Ok((storage.display().to_string(), nid.to_string()))
    }

    /// The repository's storage, and `r` within the namespace of the node the
    /// `rad` remote pushes as.
    fn storage_ref(&self, r: &str) -> Result<(String, String)> {
        let (storage, nid) = self.storage()?;
        Ok((storage, format!("refs/namespaces/{nid}/{r}")))
    }

    /// The commit `r` names in the forge's storage, or `None` when it is absent.
    fn stored(&self, storage: &str, r: &str) -> Result<Option<String>> {
        let args = ["--git-dir", storage, "rev-parse", "--verify", "--quiet", r];
        let output = self.run("git", &args, &[1])?;
        Ok((output.status == 0).then(|| output.stdout.trim().to_string()))
    }
}

impl Adapter for Radicle {
    fn issue(&self, repository: Option<&str>, id: &str) -> Result<super::issues::Issue> {
        let rid = self.issue_rid(repository)?;
        let full = if is_full_sha(id) {
            id.to_string()
        } else {
            let matches: Vec<String> = self
                .issue_ids(&rid)?
                .into_iter()
                .filter(|item| item.starts_with(id) && !id.is_empty())
                .collect();
            if matches.len() != 1 {
                return failed("an issue ID must identify exactly one issue");
            }
            matches[0].clone()
        };
        let context = self.issue_context(&rid)?;
        let value = self
            .issue_object(&rid, &full)?
            .ok_or_else(|| ForgeError::Failed(format!("issue {full} was not found")))?;
        self.issue_value(&full, &value, &context)
    }

    fn issues(&self, repository: Option<&str>, all: bool) -> Result<Vec<super::issues::Issue>> {
        let rid = self.issue_rid(repository)?;
        let context = self.issue_context(&rid)?;
        let mut found = Vec::new();
        for id in self.issue_ids(&rid)? {
            if let Some(value) = self.issue_object(&rid, &id)? {
                let mut issue = self.issue_value(&id, &value, &context)?;
                if all || issue.status == "open" {
                    issue.comments.clear();
                    found.push(issue);
                }
            }
        }
        Ok(found)
    }

    /// Radicle takes anyone's issue and comment, as `rad` does today.
    fn may_write_issues(&self, repository: Option<&str>) -> Result<()> {
        repository
            .map(|rid| self.issue_rid(Some(rid)))
            .transpose()?;
        Ok(())
    }

    fn open_issue(&self, repository: Option<&str>, title: &str, body: &str) -> Result<String> {
        let rid = self.issue_rid(repository)?;
        // Each value with its flag, so that one beginning with `-` is a value.
        let title = format!("--title={title}");
        let body = format!("--description={body}");
        let shown = self.read(
            "rad",
            &[
                "issue",
                "open",
                "--repo",
                &rid,
                &title,
                &body,
                "--no-announce",
            ],
        )?;
        // The first row of the new issue's card that holds its ID.
        Regex::new(r"(?m)^│\s*Issue\s+([0-9a-f]{40})\b")
            .expect("an issue's row")
            .captures(&shown)
            .map(|found| found[1].to_string())
            .ok_or_else(|| ForgeError::Failed("`rad issue open` named no new issue".into()))
    }

    fn write_on_issue(&self, repository: Option<&str>, id: &str, text: &str) -> Result<()> {
        let rid = self.issue_rid(repository)?;
        let message = format!("--message={text}");
        let args = [
            "issue",
            "comment",
            id,
            "--repo",
            &rid,
            &message,
            "--no-announce",
        ];
        self.read("rad", &args)?;
        Ok(())
    }

    fn label_issue(&self, repository: Option<&str>, id: &str, slug: &str) -> Result<()> {
        let rid = self.issue_rid(repository)?;
        let args = [
            "issue",
            "label",
            id,
            "--repo",
            &rid,
            "--add",
            slug,
            "--no-announce",
        ];
        self.read("rad", &args)?;
        Ok(())
    }

    fn end_issue(&self, repository: Option<&str>, id: &str, solved: bool) -> Result<()> {
        let rid = self.issue_rid(repository)?;
        let state = if solved { "--solved" } else { "--closed" };
        let args = ["issue", "state", id, "--repo", &rid, state, "--no-announce"];
        self.read("rad", &args)?;
        Ok(())
    }

    fn announce_issue(&self, repository: Option<&str>) -> bool {
        self.announce(repository)
    }

    fn issue_reference(&self, repository: Option<&str>, id: &str) -> Result<String> {
        let rid = self.issue_rid(repository)?;
        Ok(reference(&self.issue_name(&rid)?, id))
    }

    /// A patch ID and a commit read the same from any repository.
    fn resolution(
        &self,
        _repository: Option<&str>,
        proposal: &str,
        commit: &str,
    ) -> Result<(String, String)> {
        Ok((format!("patch {proposal}"), commit.into()))
    }

    fn default_branch(&self) -> Result<Value> {
        let branch = self.default_branch_name()?;
        // Keep the canonical tip separate from branches used by callers.
        let r = format!("refs/weforge/default-branch/{branch}");
        let refspec = format!("refs/heads/{branch}:{r}");
        fetch_retrying_ref_lock(&r, || {
            self.read("git", &["fetch", "--no-tags", "rad", &refspec])
        })?;
        let head = self.read(
            "git",
            &["rev-parse", "--verify", &format!("{r}^{{commit}}")],
        )?;
        Ok(json!({"branch": branch, "head": head}))
    }

    fn state(&self, id: &str, fetch: bool, newest: bool) -> Result<Value> {
        let patch = self.patch(id)?;
        let mut state = self.state_of(&patch)?;
        if fetch {
            let head = state["head"].as_str().unwrap_or_default();
            state["fetched"] = json!(self.fetch_head(id, head, "head")?);
        }
        if newest {
            state["newest"] = self.newest_of(id, &patch)?;
        }
        Ok(state)
    }

    fn announce_refs(&self) -> Result<Value> {
        Ok(json!({"announced": self.announce(None)}))
    }

    /// The home is a private Radicle repository or nothing is pushed. Its
    /// addresses are read as git will use them, after any rewrite of a URL that
    /// a git config sets, so that no rewrite carries a push past the check.
    fn push_home(&self, replace: bool) -> Result<Value> {
        let tracked = self.run("git", &["config", "branch.main.remote"], &[1])?;
        let home = tracked.stdout.trim();
        if home.is_empty() {
            if !self.read("git", &["remote"])?.is_empty() {
                return failed(
                    "the repository has a remote and main tracks none, so it has no home to push to",
                );
            }
            return Ok(json!({"home": null}));
        }
        let mut urls = Vec::new();
        for push in [&[][..], &["--push"]] {
            let args = [&["remote", "get-url"][..], push, &["--all", home]].concat();
            let listed = self.read("git", &args).or_else(|error| {
                failed(format!(
                    "the addresses of the home {home} cannot be read: {error}"
                ))
            })?;
            urls.extend(listed.lines().map(str::to_string));
        }
        if urls.is_empty() {
            return failed(format!("the addresses of the home {home} cannot be read"));
        }
        for url in urls {
            let Some(rid) = url
                .strip_prefix("rad://")
                .and_then(|rest| rest.split('/').next())
                .filter(|rid| rid.starts_with('z') && is_plain(rid))
            else {
                return failed(format!(
                    "the home {home} is at {url}, which is not a Radicle repository; push nothing to it"
                ));
            };
            let rid = format!("rad:{rid}");
            let seen = self.read("rad", &["inspect", "--visibility", &rid]);
            let seen = seen.unwrap_or_default();
            if seen != "private" {
                let seen = if seen.is_empty() { "nothing" } else { &seen };
                return failed(format!(
                    "Radicle reads {rid} as '{seen}', not private; push nothing to it"
                ));
            }
        }
        let force: &[&str] = if replace { &["--force"] } else { &[] };
        let args: Vec<OsString> = [&["push", "-q"][..], force, &[home, "main"]]
            .concat()
            .iter()
            .map(OsString::from)
            .collect();
        // git-remote-rad announces as it pushes, which a slow seed can stall.
        process::run_bounded(
            "git".as_ref(),
            &args,
            &self.repo,
            &self.env,
            &[],
            None,
            Duration::from_secs(120),
        )
        .or_else(|error| failed(format!("the push to the home {home} failed: {error}")))?;
        Ok(json!({"home": home}))
    }

    fn propose(&self, proposal: &Proposal) -> Result<Value> {
        // The branch is GitHub's: a patch is made from none.
        let &Proposal {
            head,
            base,
            title,
            body_file,
            id,
            lease,
            branch: _,
            resolves,
        } = proposal;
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
        let old_state = id.map(|id| self.state(id, false, false)).transpose()?;
        let old_body = old_state
            .as_ref()
            .and_then(|state| state["description"].as_str())
            .unwrap_or_default();
        let break_between = Regex::new(r"\n\s*\n").expect("a regex");
        // Judge resolution sentences as they will appear in the published description.
        let folded = break_between
            .split(body.trim())
            .map(|part| part.lines().collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n\n");
        let body = super::issues::add_resolutions(&folded, resolves, old_body, false)?;
        let mut messages = vec![unquoted(title)];
        for part in break_between.split(body.trim()) {
            if !part.trim().is_empty() {
                messages.push(unquoted(part.trim()));
            }
        }
        let options: Vec<String> = messages
            .iter()
            .map(|message| format!("patch.message={message}"))
            .collect();
        let options: Vec<&str> = options
            .iter()
            .flat_map(|option| ["-o", option.as_str()])
            .collect();
        let patch_id = if let Some(id) = id {
            let old = old_state.as_ref().expect("state read for an update");
            require_open(old)?;
            let present = old["head"].as_str().unwrap_or_default();
            // The push replaces the factory's own ref and nothing else. What
            // the patch has as its head may be the owner's revision, which the
            // factory did not make and replaces never.
            let branch = format!("refs/heads/patches/{id}");
            let (storage, own_ref) = self.storage_ref(&branch)?;
            let own = self.stored(&storage, &own_ref)?;
            let ancestry = ["merge-base", "--is-ancestor", present, head];
            let descends = self.run("git", &ancestry, &[1])?.status == 0;
            let git_lease = if descends {
                // Work on top of a head that is not the factory's own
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
            let forced = git_lease.map(|held| format!("--force-with-lease={branch}:{held}"));
            let refspec = format!("{head}:{branch}");
            let mut push: Vec<&str> = forced.iter().map(String::as_str).collect();
            push.extend(&options);
            push.extend(["rad", &refspec]);
            self.push(&push)?;
            // Attach each value so clap never reads a paragraph beginning with `-` as an option.
            let edited: Vec<String> = messages
                .iter()
                .map(|message| format!("--message={message}"))
                .collect();
            let mut edit = vec!["patch", "edit", id];
            edit.extend(edited.iter().map(String::as_str));
            self.read("rad", &edit)?;
            id.to_string()
        } else {
            let commit = format!("{base}^{{commit}}");
            let base_oid = self.read("git", &["rev-parse", "--verify", &commit])?;
            let base_option = format!("patch.base={base_oid}");
            let refspec = format!("{head}:refs/patches");
            let mut push = vec!["-o", &base_option];
            push.extend(&options);
            push.extend(["rad", &refspec]);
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
            self.read("rad", &["patch", "set", &patch_id])?;
            patch_id
        };
        Ok(json!({"id": patch_id, "revision": head, "announced": self.announce(None)}))
    }

    fn merge(&self, id: &str, tested: Option<&str>) -> Result<Value> {
        let patch = self.patch(id)?;
        let state = self.state_of(&patch)?;
        if state["status"] == "merged" {
            return Ok(json!({"merged_commit": state["merged_commit"]}));
        }
        require_open(&state)?;
        may_merge(&state, tested)?;
        let target = self.default_branch_name()?;
        // Never force or retry this push. A rejected target needs a new
        // proposal revision, which is a separate caller action.
        let head = state["head"].as_str().unwrap_or_default();
        if !self.reviewed(&patch, &target, head)? {
            return Err(ForgeError::RefusedWith {
                reason: "unreviewed".into(),
                message: format!(
                    "no accepting review by the factory or a delegate covers the work this merge would bring, or one of theirs rejects it, which only changed work answers. Once the work has been reviewed and accepted, record that: weforge-forge --repo <worktree> review {id} --head {head} --verdict accept --fingerprint <64 hex> --body-file <file naming each model that read it and what it concluded>"
                ),
            });
        }
        self.push(&["rad", &format!("{head}:refs/heads/{target}")])?;
        let merged = self.state(id, false, false)?;
        if merged["status"] != "merged" || merged["merged_commit"] != state["head"] {
            return failed("push succeeded but the forge did not confirm the expected merge");
        }
        Ok(json!({"merged_commit": merged["merged_commit"], "announced": self.announce(None)}))
    }

    fn delete(&self, id: &str) -> Result<Value> {
        if !is_full_sha(id) {
            return failed("a full patch ID is required");
        }
        self.read("rad", &["patch", "delete", id])?;
        self.push(&["rad", &format!(":refs/heads/patches/{id}")])?;
        Ok(json!({"announced": self.announce(None)}))
    }

    /// Push `r` to the forge. With a lease, replace it even when the push is not
    /// a fast-forward, but only while the forge's storage still holds the leased
    /// commit: Radicle's remote helper does not list such refs, so git's own
    /// lease cannot see them. The read and the push are two steps, and a push
    /// made between them is lost: such a ref has one writer.
    fn push_ref(&self, r: &str, lease: Option<&str>) -> Result<Value> {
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
            self.push(&["rad", &format!("{r}:{r}")])?;
            return Ok(json!({"announced": self.announce(None)}));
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
        let local = self.read(
            "git",
            &["rev-parse", "--verify", &format!("{r}^{{commit}}")],
        )?;
        self.push(&["rad", &format!("+{r}:{r}")])?;
        if self.stored(&storage, &stored_ref)?.as_deref() != Some(local.as_str()) {
            return failed("push succeeded but the forge did not confirm the replaced ref");
        }
        Ok(json!({"announced": self.announce(None), "replaced": lease}))
    }

    /// Delete `r` from the forge, but only while the forge's storage still
    /// holds the leased commit. The default branch and a patch's head are not
    /// deleted here. A push git rejects is read again from storage before it
    /// is reported, so that a ref moved between the read and the push is a
    /// stale lease.
    fn delete_ref(&self, r: &str, lease: &str) -> Result<Value> {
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
        let forced = format!("--force-with-lease={r}:{lease}");
        if let Err(error) = self.push(&[&forced, "rad", &format!(":{r}")]) {
            return match self.stored(&storage, &stored_ref) {
                Ok(None) => Ok(json!({"deleted": false})),
                Ok(Some(held)) if held != lease => Err(ForgeError::StaleLease(Some(held))),
                _ => Err(error),
            };
        }
        if self.stored(&storage, &stored_ref)?.is_some() {
            return failed(format!("push succeeded but the forge still holds {r}"));
        }
        Ok(json!({"deleted": true, "announced": self.announce(None)}))
    }

    /// The branches of the node's namespace but the default branch and the
    /// patches' heads, in the order git lists them.
    fn branches(&self) -> Result<Value> {
        let default = self.default_branch_name()?;
        let (storage, prefix) = self.storage_ref("refs/heads/")?;
        let listing = self.read(
            "git",
            &[
                "--git-dir",
                &storage,
                "for-each-ref",
                "--format=%(refname) %(objectname)",
                &prefix,
            ],
        )?;
        let mut branches = Vec::new();
        for line in listing.lines() {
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

    /// Record the factory's review of the patch at `head`, as the review's
    /// record, on the revision whose commit is that head, under the factory's
    /// identity.
    fn review(&self, id: &str, review: &Review) -> Result<Value> {
        let &Review {
            head,
            verdict,
            fingerprint,
            body_file: _,
        } = review;
        let body = checked_review(review)?;
        let flag = if verdict == "accept" {
            "--accept"
        } else {
            "--reject"
        };
        let record = review_record(verdict, head, fingerprint, &body);
        self.write_review(id, head, flag, &record)
    }

    fn unread(&self, id: &str, head: &str, to: &str) -> Result<Value> {
        if !is_full_sha(head) || !is_full_sha(to) {
            return failed("a full commit SHA is required");
        }
        let message = format!(
            "No review. A program made this change, which moves a pin to {to}, and no session read it."
        );
        self.write_review(id, head, "--accept", &message)
    }

    /// The reviews written on the patch, each revision's in the timeline's
    /// order: the verdict, the head and the fingerprint its record gives, or,
    /// where its text is no record, Radicle's verdict, its revision's commit
    /// and no fingerprint; its author; and whether it counts (written by the
    /// factory or a delegate). A closed patch reads as an open one.
    fn reviews(&self, id: &str) -> Result<Value> {
        let patch = self.patch(id)?;
        let factory = self.factory_did()?;
        let delegates = self.delegates()?;
        let mut found = Vec::new();
        for (_, revision) in in_order(&patch)? {
            let reviews = revision["reviews"].as_object().into_iter().flatten();
            for (_, review) in reviews.filter(|(_, r)| !r.is_null()) {
                let author = did_of(field(review, "author")?)
                    .ok_or_else(|| ForgeError::Failed("a review has no author".into()))?;
                let text = last_text(review.get("summary"), "");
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
