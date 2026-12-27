//! The issue shape shared by forge adapters, the factory's fixed words, and
//! the loop's acts on an issue.
//!
//! An act reads the issue, writes only what is missing, announces and answers,
//! so that the same command run again is how an interrupted one is finished.
use serde::Serialize;
use serde_json::{Value, json};

use super::{Adapter, ForgeError, Result, failed};

#[derive(Debug, Clone, Serialize)]
pub struct Issue {
    pub id: String,
    pub reference: String,
    pub title: String,
    pub author: String,
    pub factory: bool,
    pub counts: bool,
    pub at: Value,
    pub text: String,
    pub status: String,
    pub labels: Vec<String>,
    pub comments: Vec<IssueComment>,
}

#[derive(Debug, Clone, Serialize)]
pub struct IssueComment {
    pub id: String,
    pub author: String,
    pub at: Value,
    pub text: String,
    pub factory: bool,
    pub counts: bool,
}

const TAKE_UP_PREFIX: &str = "Taken up as `";
const TAKE_UP_SUFFIX: &str = "`; it closes when the work lands.";

pub fn take_up_words(slug: &str) -> String {
    format!("{TAKE_UP_PREFIX}{slug}{TAKE_UP_SUFFIX}")
}

pub fn taken_up(issue: &Issue) -> Option<String> {
    let pattern = regex::Regex::new(&format!(
        r"^{}([a-z0-9]+(?:-[a-z0-9]+)*){}$",
        regex::escape(TAKE_UP_PREFIX),
        regex::escape(TAKE_UP_SUFFIX)
    ))
    .expect("take-up pattern");
    issue
        .comments
        .iter()
        .rev()
        .filter(|comment| comment.factory)
        .find_map(|comment| {
            pattern
                .captures(&comment.text)
                .map(|capture| capture[1].to_owned())
        })
}

/// Open an issue as the factory, where it holds no open one of that title.
pub fn open(
    adapter: &dyn Adapter,
    repository: Option<&str>,
    title: &str,
    body_file: &str,
) -> Result<Value> {
    let title = title.trim();
    if title.is_empty() || title.contains(['\n', '\r']) {
        return failed("a title is one line of text");
    }
    let body = read(body_file)?;
    adapter.may_write_issues(repository)?;
    let earlier = adapter
        .issues(repository, false)?
        .into_iter()
        .find(|issue| issue.factory && issue.title.trim() == title);
    if let Some(issue) = earlier {
        adapter.announce_issue(repository);
        return Err(ForgeError::Exists {
            reason: "exists".into(),
            id: issue.id,
        });
    }
    let id = adapter.open_issue(repository, title, &body)?;
    let announced = adapter.announce_issue(repository);
    let reference = adapter.issue_reference(repository, &id)?;
    Ok(json!({"id": id, "reference": reference, "announced": announced}))
}

/// Mark an open issue as held by the change `slug`: the take-up's words, where
/// the factory's newest do not name it, and the slug as a label.
pub fn take_up(
    adapter: &dyn Adapter,
    repository: Option<&str>,
    id: &str,
    slug: &str,
) -> Result<Value> {
    check_slug(slug)?;
    adapter.may_write_issues(repository)?;
    let issue = adapter.issue(repository, id)?;
    if issue.status != "open" {
        return Err(ForgeError::Refused(issue.status));
    }
    if taken_up(&issue).as_deref() != Some(slug) {
        adapter.write_on_issue(repository, &issue.id, &take_up_words(slug))?;
    }
    if !issue.labels.iter().any(|label| label == slug) {
        adapter.label_issue(repository, &issue.id, slug)?;
    }
    Ok(json!({"announced": adapter.announce_issue(repository)}))
}

/// Close an issue as solved by `proposal`, which the checkout's repository has
/// merged.
pub fn close_solved(
    adapter: &dyn Adapter,
    repository: Option<&str>,
    id: &str,
    slug: &str,
    proposal: &str,
) -> Result<Value> {
    check_slug(slug)?;
    adapter.may_write_issues(repository)?;
    let state = adapter.state(proposal, false, false)?;
    if state["status"] != "merged" {
        return Err(ForgeError::Refused("not-merged".into()));
    }
    let Some(commit) = state["merged_commit"].as_str() else {
        return failed("the merged proposal names no commit");
    };
    let (proposal, commit) = adapter.resolution(repository, proposal, commit)?;
    let words = format!("Resolved as `{slug}` by {proposal}, merged as {commit}.");
    end(adapter, repository, id, &words, true)
}

/// Close an issue as answered without a change, with the text of `body_file`.
pub fn close_answered(
    adapter: &dyn Adapter,
    repository: Option<&str>,
    id: &str,
    body_file: &str,
) -> Result<Value> {
    let words = read(body_file)?;
    if words.trim().is_empty() {
        return failed("an answer is not empty");
    }
    adapter.may_write_issues(repository)?;
    end(adapter, repository, id, &words, false)
}

/// Say `words` on the issue and end it. One already ended this way, as a merge
/// ends one, gets the words alone; one ended the other way is left as it is,
/// so that the factory never contradicts whoever closed it.
fn end(
    adapter: &dyn Adapter,
    repository: Option<&str>,
    id: &str,
    words: &str,
    solved: bool,
) -> Result<Value> {
    let issue = adapter.issue(repository, id)?;
    let status = if solved { "solved" } else { "closed" };
    if issue.status != "open" && issue.status != status {
        return Err(ForgeError::Refused(issue.status));
    }
    // A forge may keep a text without the space around it.
    let said = |comment: &IssueComment| comment.factory && comment.text.trim() == words.trim();
    if !issue.comments.iter().any(said) {
        adapter.write_on_issue(repository, &issue.id, words)?;
    }
    if issue.status == "open" {
        adapter.end_issue(repository, &issue.id, solved)?;
    }
    Ok(json!({"status": status, "announced": adapter.announce_issue(repository)}))
}

fn read(file: &str) -> Result<String> {
    std::fs::read_to_string(file).map_err(|error| ForgeError::Failed(format!("{file}: {error}")))
}

fn check_slug(slug: &str) -> Result<()> {
    let part = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    };
    if slug.split('-').all(part) {
        Ok(())
    } else {
        failed(format!(
            "a slug is lower-case letters and digits joined by hyphens, not {slug:?}"
        ))
    }
}

pub fn resolve_ids(body: &str, github: bool) -> Vec<String> {
    let pattern = if github {
        r"^Resolves #(0*[1-9][0-9]*)\.$"
    } else {
        r"^Resolves issue ([0-9a-f]{40})\.$"
    };
    let pattern = regex::Regex::new(pattern).expect("resolution pattern");
    let mut ids = Vec::new();
    for sentence in body.split_inclusive(['.', '!', '?', '\n']) {
        if let Some(capture) = pattern.captures(sentence.trim()) {
            let id = capture[1].to_owned();
            if !ids.contains(&id) {
                ids.push(id);
            }
        }
    }
    ids
}

pub fn add_resolutions(
    body: &str,
    ids: &[String],
    old: &str,
    github: bool,
) -> super::Result<String> {
    let mut all = resolve_ids(body, github);
    let mut add = resolve_ids(old, github);
    add.extend(ids.iter().cloned());
    let mut sentences = Vec::new();
    for id in add {
        let valid = if github {
            id.parse::<u64>().is_ok_and(|n| n > 0) && id.bytes().all(|b| b.is_ascii_digit())
        } else {
            super::is_full_sha(&id)
        };
        if !valid {
            return super::failed(if github {
                "an issue number is required"
            } else {
                "a full issue ID is required"
            });
        }
        if !all.contains(&id) {
            sentences.push(if github {
                format!("Resolves #{id}.")
            } else {
                format!("Resolves issue {id}.")
            });
            all.push(id);
        }
    }
    if sentences.is_empty() {
        return Ok(body.to_string());
    }
    if body.trim().is_empty() {
        Ok(sentences.join(" "))
    } else {
        Ok(format!("{}\n\n{}", body.trim_end(), sentences.join(" ")))
    }
}
