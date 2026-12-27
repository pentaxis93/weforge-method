//! The issue shape shared by forge adapters and the factory's fixed words.
use serde::Serialize;
use serde_json::Value;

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
