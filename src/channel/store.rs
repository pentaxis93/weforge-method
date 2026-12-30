//! The escalation beads in the city's store, reached with `bd` as the bridge
//! reaches it: run in the city's directory with the caller's environment and
//! `BEADS_DIR` set to the city's own.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::fmt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

use crate::clock::Utc;
use crate::process::{CommandError, run_bounded};

/// How long one `bd` call may take.
pub(crate) const CALL_TIMEOUT: Duration = Duration::from_secs(30);

/// The statuses in which an escalation is still open.
const OPEN: &str = "open,in_progress,blocked";

/// Why the store could not be read or written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// `bd` could not run, failed, or ran out of time.
    Bd(CommandError),
    /// `bd` answered in a form this program does not read, or was asked for
    /// something it cannot say.
    Unreadable(String),
    /// The caller's deadline left too little time for the call, so `bd` was
    /// not run.
    OutOfTime,
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StoreError::Bd(error) => error.fmt(f),
            StoreError::Unreadable(why) => f.write_str(why),
            StoreError::OutOfTime => f.write_str(super::RAN_OUT),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<CommandError> for StoreError {
    fn from(error: CommandError) -> StoreError {
        StoreError::Bd(error)
    }
}

fn unreadable(why: impl Into<String>) -> StoreError {
    StoreError::Unreadable(why.into())
}

/// An escalation bead as `bd` lists it.
#[derive(Debug, Clone, PartialEq)]
pub struct Bead {
    pub id: String,
    pub title: String,
    pub status: String,
    pub labels: Vec<String>,
    pub metadata: Map<String, Value>,
    pub description: String,
    pub closed_at: Option<Utc>,
    pub close_reason: Option<String>,
    /// The bead's due date; `Err` holds one that is not a time, which is no
    /// ground to refuse the row.
    pub due_at: Option<Result<Utc, String>>,
}

impl Bead {
    /// Read one row of `bd list --json` or `bd show --json`.
    pub fn from_json(row: &Value) -> Result<Bead, StoreError> {
        let text = |key: &str| row.get(key).and_then(Value::as_str);
        let required = |key: &str| {
            text(key)
                .map(str::to_string)
                .ok_or_else(|| unreadable(format!("a bead row has no {key}: {row}")))
        };
        let labels = row
            .get("labels")
            .and_then(Value::as_array)
            .map(|labels| {
                labels
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let closed_at = match text("closed_at") {
            Some(time) => {
                Some(Utc::parse(time).map_err(|error| unreadable(format!("closed_at: {error}")))?)
            }
            None => None,
        };
        let due_at = lenient_time(row, "due_at");
        Ok(Bead {
            id: required("id")?,
            title: required("title")?,
            status: required("status")?,
            labels,
            metadata: row
                .get("metadata")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            description: text("description").unwrap_or_default().to_string(),
            closed_at,
            close_reason: text("close_reason").map(str::to_string),
            due_at,
        })
    }

    /// When the bead's proposal lapses: its due date, which may have been
    /// moved since it was made, else the record's `lapses_at`. `Err` holds a
    /// due date that is not a time: there is then no lapse to go by.
    pub fn lapse(&self, recorded: Option<Utc>) -> Result<Option<Utc>, &str> {
        match &self.due_at {
            None => Ok(recorded),
            Some(Ok(due)) => Ok(Some(*due)),
            Some(Err(written)) => Err(written),
        }
    }

    /// A metadata value as text: a string as it is, and a boolean or a number
    /// (bd types what looks like one) as it is written.
    pub fn meta_text(&self, key: &str) -> Option<String> {
        meta_text(&self.metadata, key)
    }

    /// A metadata value as a boolean: bd stores `false` as a boolean, and a
    /// string `true` or `false` is read the same.
    pub fn meta_bool(&self, key: &str) -> Option<bool> {
        match self.metadata.get(key)? {
            Value::Bool(value) => Some(*value),
            Value::String(text) => match text.as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => None,
            },
            _ => None,
        }
    }

    /// A metadata value as a time; none when it is absent or not a time.
    pub fn meta_time(&self, key: &str) -> Option<Utc> {
        match self.metadata.get(key)? {
            Value::String(text) => Utc::parse(text).ok(),
            _ => None,
        }
    }
}

fn meta_text(metadata: &Map<String, Value>, key: &str) -> Option<String> {
    match metadata.get(key)? {
        Value::String(text) => Some(text.clone()),
        Value::Bool(value) => Some(value.to_string()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

/// The row's time at `key`: none when the row has none, and `Err` holding one
/// that is not a time.
fn lenient_time(row: &Value, key: &str) -> Option<Result<Utc, String>> {
    let written = row.get(key).filter(|written| !written.is_null())?;
    Some(
        written
            .as_str()
            .and_then(|time| Utc::parse(time).ok())
            .ok_or_else(|| {
                written
                    .as_str()
                    .map_or_else(|| written.to_string(), str::to_string)
            }),
    )
}

/// An escalation as the reading of what was asked takes it: nothing that is
/// absent or does not read refuses the row.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub status: String,
    pub metadata: Map<String, Value>,
    pub created_at: Option<Result<Utc, String>>,
    pub closed_at: Option<Result<Utc, String>>,
}

impl Row {
    fn from_json(row: &Value) -> Row {
        Row {
            status: row
                .get("status")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string(),
            metadata: row
                .get("metadata")
                .and_then(Value::as_object)
                .cloned()
                .unwrap_or_default(),
            created_at: lenient_time(row, "created_at"),
            closed_at: lenient_time(row, "closed_at"),
        }
    }

    /// A metadata value as text, as [`Bead::meta_text`] reads one.
    pub fn meta_text(&self, key: &str) -> Option<String> {
        meta_text(&self.metadata, key)
    }
}

/// A comment on a bead: its ID, who wrote it (the writer's `BEADS_ACTOR`),
/// what, when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comment {
    pub id: String,
    pub author: String,
    pub text: String,
    pub created_at: Utc,
}

impl Comment {
    /// Read one row of `bd comments --json`.
    pub fn from_json(row: &Value) -> Result<Comment, StoreError> {
        let text = |key: &str| row.get(key).and_then(Value::as_str);
        let created_at = text("created_at")
            .ok_or_else(|| unreadable(format!("a comment row has no created_at: {row}")))?;
        Ok(Comment {
            id: text("id")
                .ok_or_else(|| unreadable(format!("a comment row has no id: {row}")))?
                .to_string(),
            author: text("author").unwrap_or_default().to_string(),
            text: text("text")
                .ok_or_else(|| unreadable(format!("a comment row has no text: {row}")))?
                .to_string(),
            created_at: Utc::parse(created_at)
                .map_err(|error| unreadable(format!("created_at: {error}")))?,
        })
    }
}

/// The city's store.
#[derive(Debug, Clone)]
pub struct Store {
    city: PathBuf,
    env: HashMap<OsString, OsString>,
    /// When the caller's time ends, and the least a call needs before then.
    deadline: Option<(Instant, Duration)>,
}

impl Store {
    /// The store of the city at `city`, reached with `env` (the caller's own,
    /// `BEADS_ACTOR` included) and the city's `BEADS_DIR`.
    pub fn new(city: &Path, env: &HashMap<OsString, OsString>) -> Store {
        let mut env = env.clone();
        env.insert("BEADS_DIR".into(), city.join(".beads").into());
        Store {
            city: city.to_path_buf(),
            env,
            deadline: None,
        }
    }

    /// This store, with every call held to what is left before `deadline`: a
    /// call is bounded by it, and is not started when less than `floor` is
    /// left.
    pub fn within(mut self, deadline: Instant, floor: Duration) -> Store {
        self.deadline = Some((deadline, floor));
        self
    }

    /// `bd <args> --json`, its answer parsed; an empty answer is `null`.
    fn bd(&self, args: &[&str]) -> Result<Value, StoreError> {
        let mut bound = CALL_TIMEOUT;
        if let Some((deadline, floor)) = self.deadline {
            let left = deadline.saturating_duration_since(Instant::now());
            if left < floor {
                return Err(StoreError::OutOfTime);
            }
            bound = bound.min(left);
        }
        let mut all: Vec<OsString> = args.iter().map(OsString::from).collect();
        all.push("--json".into());
        let output = run_bounded(
            OsStr::new("bd"),
            &all,
            &self.city,
            &self.env,
            &[],
            None,
            bound,
        )?;
        if output.stdout.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&output.stdout)
            .map_err(|error| unreadable(format!("bd {} answered no JSON: {error}", args[0])))
    }

    /// The rows of `bd list <args>`.
    fn rows(&self, args: &[&str]) -> Result<Vec<Value>, StoreError> {
        let mut all = vec!["list"];
        all.extend_from_slice(args);
        match self.bd(&all)? {
            Value::Array(rows) => Ok(rows),
            Value::Null => Ok(Vec::new()),
            other => Err(unreadable(format!("bd list answered a non-list: {other}"))),
        }
    }

    /// `bd list <args>`: every row, as beads.
    fn list(&self, args: &[&str]) -> Result<Vec<Bead>, StoreError> {
        self.rows(args)?.iter().map(Bead::from_json).collect()
    }

    /// Every escalation, open and closed, however much of each row reads.
    pub fn every_escalation(&self) -> Result<Vec<Row>, StoreError> {
        let rows = self.rows(&["--label", "escalation", "--all", "-n", "0"])?;
        Ok(rows.iter().map(Row::from_json).collect())
    }

    /// The open escalation with this slug whose title is `title`, if any: a
    /// repeated call is the same proposal.
    pub fn find_open(&self, slug: &str, title: &str) -> Result<Option<Bead>, StoreError> {
        let beads = self.list(&[
            "--label",
            "escalation",
            "--label",
            slug,
            "--status",
            OPEN,
            "-n",
            "0",
        ])?;
        Ok(beads.into_iter().find(|bead| bead.title == title))
    }

    /// Create the escalation bead and return its ID: a task labelled
    /// `escalation` and the slug, at `priority`, due at `due` where given.
    pub fn create(
        &self,
        title: &str,
        slug: &str,
        priority: u32,
        description: &str,
        due: Option<Utc>,
    ) -> Result<String, StoreError> {
        let priority = priority.to_string();
        let due = due.map(|due| due.to_string());
        let mut args = vec![
            "create",
            "--title",
            title,
            "--type",
            "task",
            "--labels",
            "escalation",
            "--labels",
            slug,
            "--priority",
            &priority,
            "--description",
            description,
        ];
        if let Some(due) = &due {
            args.extend(["--due", due]);
        }
        let created = self.bd(&args)?;
        let row = match &created {
            Value::Array(rows) => rows.first().unwrap_or(&Value::Null),
            other => other,
        };
        row.get("id")
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| unreadable(format!("bd create answered no ID: {created}")))
    }

    /// Set each `(key, value)` on the bead; bd types a value that reads as a
    /// boolean or a number.
    pub fn set_metadata(&self, id: &str, pairs: &[(&str, &str)]) -> Result<(), StoreError> {
        if pairs.is_empty() {
            return Ok(());
        }
        let mut settings = Vec::with_capacity(pairs.len());
        for (key, value) in pairs {
            if key.is_empty() || key.contains('=') {
                return Err(unreadable(format!("not a metadata key: {key:?}")));
            }
            settings.push(format!("{key}={value}"));
        }
        let mut args = vec!["update", id];
        for setting in &settings {
            args.push("--set-metadata");
            args.push(setting);
        }
        self.bd(&args).map(|_| ())
    }

    /// Remove each key from the bead's metadata.
    pub fn unset_metadata(&self, id: &str, keys: &[&str]) -> Result<(), StoreError> {
        if keys.is_empty() {
            return Ok(());
        }
        let mut args = vec!["update", id];
        for key in keys {
            args.push("--unset-metadata");
            args.push(key);
        }
        self.bd(&args).map(|_| ())
    }

    /// Every open escalation.
    pub fn open_escalations(&self) -> Result<Vec<Bead>, StoreError> {
        self.list(&["--label", "escalation", "--status", OPEN, "-n", "0"])
    }

    /// Every escalation closed at or after `since`. bd's `--closed-after` is
    /// exclusive, so it is asked a second earlier and the rows are held to
    /// `since`.
    pub fn closed_escalations_since(&self, since: Utc) -> Result<Vec<Bead>, StoreError> {
        let after = Utc(since.0.saturating_sub(1)).to_string();
        let beads = self.list(&[
            "--label",
            "escalation",
            "--status",
            "closed",
            "--closed-after",
            &after,
            "-n",
            "0",
        ])?;
        Ok(beads
            .into_iter()
            .filter(|bead| bead.closed_at.is_some_and(|closed| closed >= since))
            .collect())
    }

    /// The bead's comments, oldest first as bd lists them.
    pub fn comments(&self, id: &str) -> Result<Vec<Comment>, StoreError> {
        match self.bd(&["comments", id])? {
            Value::Array(rows) => rows.iter().map(Comment::from_json).collect(),
            Value::Null => Ok(Vec::new()),
            other => Err(unreadable(format!(
                "bd comments answered a non-list: {other}"
            ))),
        }
    }

    /// The priority of the change's epic: the one open epic labelled `slug`
    /// that has no parent. None when there is none or there are several.
    pub fn epic_priority(&self, slug: &str) -> Result<Option<u32>, StoreError> {
        let rows = self.rows(&[
            "--label",
            slug,
            "--type",
            "epic",
            "--no-parent",
            "--status",
            OPEN,
            "-n",
            "0",
        ])?;
        match rows.as_slice() {
            [only] => Ok(only
                .get("priority")
                .and_then(Value::as_u64)
                .and_then(|priority| u32::try_from(priority).ok())),
            _ => Ok(None),
        }
    }
}
