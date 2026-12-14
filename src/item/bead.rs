use std::fmt;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use serde_json::Value;

use super::{ItemError, store::Store};
use crate::clock::Utc;

pub(super) const POINTS: &str = "weforge.item.points";
pub(super) const KEY: &str = "weforge.item.key";
pub(super) const APPLIED: &str = "weforge.item.applied";
pub(super) const TAKEN_AT: &str = "weforge.item.taken_at";
pub(super) const WAITING_ON: &str = "weforge.item.waiting_on";
pub(super) const SINCE: &str = "weforge.item.since";
pub(super) const LAST_COMMENT: &str = "weforge.item.last_comment";
pub(super) const CALL_BOUND: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, Debug, Eq, PartialEq, clap::ValueEnum)]
pub enum Party {
    Operator,
    Liaison,
}

impl Party {
    pub fn label(self) -> &'static str {
        match self {
            Self::Operator => "to:operator",
            Self::Liaison => "to:liaison",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum State {
    Queued,
    InHand,
    Waiting,
    Closed,
}

impl State {
    pub fn status(self) -> &'static str {
        match self {
            Self::Queued => "open",
            Self::InHand => "in_progress",
            Self::Waiting => "blocked",
            Self::Closed => "closed",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Pointer {
    Bead(String),
    Mail(String),
    File {
        path: String,
        digest: Option<String>,
    },
    Patch(String),
    Change(String),
    Session(String),
}

impl FromStr for Pointer {
    type Err = ItemError;

    fn from_str(text: &str) -> Result<Self, ItemError> {
        let refuse =
            || ItemError::Refused("give a pointer with its kind and exact identity".into());
        let (kind, identity) = text.split_once(':').ok_or_else(refuse)?;
        if kind == "file" {
            let (path, digest) = match identity.rsplit_once('@') {
                Some((path, digest)) if is_sha256(digest) => {
                    (path, Some(digest.to_ascii_lowercase()))
                }
                _ => (identity, None),
            };
            if !Path::new(path).is_absolute() || path.contains('\0') {
                return Err(ItemError::Refused(
                    "give an absolute path for a file pointer".into(),
                ));
            }
            return Ok(Self::File {
                path: path.into(),
                digest,
            });
        }
        if !valid_identity(identity) {
            return Err(refuse());
        }
        let identity = identity.to_owned();
        match kind {
            "bead" => Ok(Self::Bead(identity)),
            "mail" => Ok(Self::Mail(identity)),
            "patch" => Ok(Self::Patch(identity)),
            "change" => Ok(Self::Change(identity)),
            "session" => Ok(Self::Session(identity)),
            _ => Err(refuse()),
        }
    }
}

impl fmt::Display for Pointer {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bead(id) => write!(out, "bead:{id}"),
            Self::Mail(id) => write!(out, "mail:{id}"),
            Self::File { path, digest } => {
                write!(out, "file:{path}")?;
                if let Some(digest) = digest {
                    write!(out, "@{digest}")?;
                }
                Ok(())
            }
            Self::Patch(id) => write!(out, "patch:{id}"),
            Self::Change(slug) => write!(out, "change:{slug}"),
            Self::Session(name) => write!(out, "session:{name}"),
        }
    }
}

pub(super) fn valid_identity(text: &str) -> bool {
    !text.is_empty()
        && !text.starts_with('-')
        && !text
            .chars()
            .any(|character| character.is_whitespace() || character.is_control())
}

pub(super) fn is_sha256(text: &str) -> bool {
    text.len() == 64 && text.bytes().all(|byte| byte.is_ascii_hexdigit())
}

#[derive(Debug)]
pub struct Item {
    pub id: String,
    pub title: String,
    pub party: Party,
    pub private: bool,
    pub priority: u8,
    pub due: Option<Utc>,
    pub points: Vec<Pointer>,
    pub key: Option<String>,
    pub applied: Vec<String>,
    pub taken_at: Option<Utc>,
    pub waiting_on: Option<String>,
    pub since: Option<Utc>,
    pub created_at: Utc,
    pub state: State,
    pub(super) last_comment: Option<String>,
}

impl Item {
    pub fn read(store: &Store, env: &super::Env, id: &str) -> Result<Self, ItemError> {
        if !valid_identity(id) {
            return Err(ItemError::Refused("give the item's exact id".into()));
        }
        let answer = store
            .bd(env, &["show", id, "--json"], CALL_BOUND)
            .map_err(ItemError::Failed)?;
        if answer[0]["id"].as_str() != Some(id) {
            return Err(ItemError::Refused("give the item's exact id".into()));
        }
        Self::from_bead(&answer[0])
    }

    pub fn from_bead(bead: &Value) -> Result<Self, ItemError> {
        let invalid = |field: &str| ItemError::Failed(format!("could not read item field {field}"));
        let required = |field: &str| bead[field].as_str().ok_or_else(|| invalid(field));
        let labels = bead["labels"].as_array().ok_or_else(|| invalid("labels"))?;
        let has = |label: &str| labels.iter().any(|value| value.as_str() == Some(label));
        let party = match (has(Party::Operator.label()), has(Party::Liaison.label())) {
            (true, false) => Party::Operator,
            (false, true) => Party::Liaison,
            _ => return Err(invalid("party")),
        };
        let priority = bead["priority"]
            .as_u64()
            .and_then(|priority| u8::try_from(priority).ok())
            .filter(|&priority| priority <= 4)
            .ok_or_else(|| invalid("priority"))?;
        let state = match required("status")? {
            "open" => State::Queued,
            "in_progress" => State::InHand,
            "blocked" => State::Waiting,
            "closed" => State::Closed,
            _ => return Err(invalid("status")),
        };
        let metadata = &bead["metadata"];
        let points = string_array(&metadata[POINTS], POINTS)?
            .into_iter()
            .map(|point| point.parse().map_err(|_| invalid(POINTS)))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            id: required("id")?.to_owned(),
            title: required("title")?.to_owned(),
            party,
            private: has("private"),
            priority,
            due: read_time(&bead["due_at"], "due_at")?,
            points,
            key: optional_text(&metadata[KEY], KEY)?,
            applied: string_array(&metadata[APPLIED], APPLIED)?,
            taken_at: read_time(&metadata[TAKEN_AT], TAKEN_AT)?,
            waiting_on: optional_text(&metadata[WAITING_ON], WAITING_ON)?,
            since: read_time(&metadata[SINCE], SINCE)?,
            created_at: Utc::parse(required("created_at")?).map_err(|_| invalid("created_at"))?,
            state,
            last_comment: optional_text(&metadata[LAST_COMMENT], LAST_COMMENT)?,
        })
    }
}

fn optional_text(value: &Value, field: &str) -> Result<Option<String>, ItemError> {
    if value.is_null() {
        return Ok(None);
    }
    value
        .as_str()
        .map(|text| Some(text.to_owned()))
        .ok_or_else(|| ItemError::Failed(format!("could not read item field {field}")))
}

fn read_time(value: &Value, field: &str) -> Result<Option<Utc>, ItemError> {
    optional_text(value, field)?
        .map(|text| {
            Utc::parse(&text)
                .map_err(|_| ItemError::Failed(format!("could not read item field {field}")))
        })
        .transpose()
}

fn string_array(value: &Value, field: &str) -> Result<Vec<String>, ItemError> {
    let invalid = || ItemError::Failed(format!("could not read item field {field}"));
    if value.is_null() {
        return Ok(Vec::new());
    }
    value
        .as_array()
        .ok_or_else(invalid)?
        .iter()
        .map(|entry| entry.as_str().map(str::to_owned).ok_or_else(invalid))
        .collect()
}
