//! Metadata on the one standing strategy bead.

use super::{Context, Error};
use crate::clock::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

const PREFIX: &str = "weforge.strategy.";
const MAX_METADATA: usize = 100_000;

/// A timed record served or passed over since `before`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Done {
    pub key: String,
    pub at: String,
    #[serde(rename = "as")]
    pub disposition: Disposition,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Disposition {
    Served,
    Passed,
}

/// A change epic's fields at its last recorded serving.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change {
    pub status: String,
    pub priority: u64,
    pub blocks: Vec<String>,
    pub at: String,
}

/// Public record state; no tool content belongs in these values.
#[derive(Debug, Clone)]
pub struct State {
    pub begun: String,
    pub before: String,
    pub done: Vec<Done>,
    pub pipeline: Option<BTreeMap<String, String>>,
    pub changes: BTreeMap<String, Change>,
}

fn bad(key: &str) -> Error {
    Error::refuse(format!("unreadable state: {PREFIX}{key}"))
}

fn time(text: &str, key: &str) -> Result<Utc, Error> {
    Utc::parse(text).map_err(|_| bad(key))
}

impl State {
    fn read(row: &Value) -> Result<Self, Error> {
        let metadata = &row["metadata"];
        let value = |key: &str| {
            metadata
                .get(format!("{PREFIX}{key}"))
                .and_then(Value::as_str)
                .ok_or_else(|| bad(key))
        };
        let begun = value("begun")?.to_owned();
        let before = value("before")?.to_owned();
        let begun_at = time(&begun, "begun")?;
        let before_at = time(&before, "before")?;
        if before_at < begun_at {
            return Err(bad("before"));
        }
        let done: Vec<Done> = serde_json::from_str(value("done")?).map_err(|_| bad("done"))?;
        for entry in &done {
            if entry.key.is_empty()
                || entry.key.starts_with("city:position:")
                || time(&entry.at, "done")? < before_at
            {
                return Err(bad("done"));
            }
        }
        let pipeline = match metadata.get(format!("{PREFIX}pipeline")) {
            None => None,
            Some(value) => Some(
                serde_json::from_str::<BTreeMap<String, String>>(
                    value.as_str().ok_or_else(|| bad("pipeline"))?,
                )
                .map_err(|_| bad("pipeline"))?,
            ),
        };
        let changes: BTreeMap<String, Change> =
            serde_json::from_str(value("changes")?).map_err(|_| bad("changes"))?;
        for (slug, change) in &changes {
            if slug.is_empty() || change.status.is_empty() || change.priority > 4 {
                return Err(bad("changes"));
            }
            time(&change.at, "changes")?;
        }
        Ok(Self {
            begun,
            before,
            done,
            pipeline,
            changes,
        })
    }

    pub(super) fn new(now: &str, rows: &[Value]) -> Result<Self, Error> {
        Ok(Self {
            begun: now.into(),
            before: now.into(),
            done: vec![],
            pipeline: None,
            changes: changes(rows, now)?,
        })
    }

    fn values(&self) -> Result<Vec<(&'static str, String)>, Error> {
        let mut values = vec![
            ("begun", self.begun.clone()),
            ("before", self.before.clone()),
            (
                "done",
                serde_json::to_string(&self.done).map_err(|_| bad("done"))?,
            ),
            (
                "changes",
                serde_json::to_string(&self.changes).map_err(|_| bad("changes"))?,
            ),
        ];
        if let Some(pipeline) = &self.pipeline {
            values.push((
                "pipeline",
                serde_json::to_string(pipeline).map_err(|_| bad("pipeline"))?,
            ));
        }
        let metadata: BTreeMap<_, _> = values
            .iter()
            .map(|(key, value)| (format!("{PREFIX}{key}"), value))
            .collect();
        let bytes = serde_json::to_vec(&metadata)
            .map_err(|_| Error::refuse("could not encode strategy state"))?
            .len();
        if bytes > MAX_METADATA {
            return Err(Error::refuse(format!(
                "state exceeds 100 KB with {} entries in done",
                self.done.len()
            )));
        }
        Ok(values)
    }

    pub(super) fn check_bound(&self) -> Result<(), Error> {
        self.values().map(|_| ())
    }

    pub(super) fn metadata(&self) -> Result<String, Error> {
        let metadata: BTreeMap<_, _> = self
            .values()?
            .into_iter()
            .map(|(key, value)| (format!("{PREFIX}{key}"), value))
            .collect();
        serde_json::to_string(&metadata)
            .map_err(|_| Error::refuse("could not encode strategy state"))
    }

    pub(super) fn write(
        &self,
        ctx: &Context<'_>,
        id: &str,
        again: bool,
        reopen: bool,
    ) -> Result<(), Error> {
        let values = self.values()?;
        let mut args = vec!["bd".to_owned(), "update".into(), id.into()];
        for (key, value) in values {
            args.extend(["--set-metadata".into(), format!("{PREFIX}{key}={value}")]);
        }
        if again && self.pipeline.is_none() {
            args.extend(["--unset-metadata".into(), format!("{PREFIX}pipeline")]);
        }
        if reopen {
            args.extend(["--status".into(), "open".into()]);
        }
        ctx.call(&args.iter().map(String::as_str).collect::<Vec<_>>())?;
        Ok(())
    }
}

pub(super) struct Standing {
    pub id: String,
    pub state: State,
    pub closed_at: Option<String>,
}

/// Find the single record not closed, or the most recently closed one. A hand
/// charged with a serving claims the standing bead, which leaves it in progress
/// and still the record.
pub(super) fn find(ctx: &Context<'_>) -> Result<Option<Standing>, Error> {
    let open = ctx.list(&[
        "bd",
        "list",
        "--label",
        "strategy",
        "--status",
        "open,in_progress",
        "--json",
        "-n",
        "0",
    ])?;
    if open.len() > 1 {
        return Err(Error::refuse(format!(
            "{} open strategy beads; expected one",
            open.len()
        )));
    }
    let (row, closed) = if let Some(row) = open.into_iter().next() {
        (Some(row), false)
    } else {
        let closed = ctx.list(&[
            "bd", "list", "--label", "strategy", "--status", "closed", "--json", "-n", "0",
        ])?;
        (
            closed
                .into_iter()
                .max_by(|a, b| a["closed_at"].as_str().cmp(&b["closed_at"].as_str())),
            true,
        )
    };
    row.map(|row| {
        let id = row["id"]
            .as_str()
            .filter(|id| !id.is_empty())
            .ok_or_else(|| Error::refuse("strategy bead has no id"))?
            .to_owned();
        let state = State::read(&row)?;
        let closed_at = if closed {
            let at = row["closed_at"]
                .as_str()
                .ok_or_else(|| Error::refuse("closed strategy bead has no closed_at"))?;
            time(at, "closed_at")?;
            Some(at.to_owned())
        } else {
            None
        };
        Ok(Standing {
            id,
            state,
            closed_at,
        })
    })
    .transpose()
}

fn parent(row: &Value) -> Option<&str> {
    row["parent"]
        .as_str()
        .filter(|value| !value.is_empty())
        .or_else(|| {
            row["dependencies"].as_array()?.iter().find_map(|dep| {
                if dep["type"] == "parent-child"
                    && (dep.get("issue_id").is_none() || dep["issue_id"] == row["id"])
                {
                    dep["depends_on_id"].as_str()
                } else {
                    None
                }
            })
        })
}

fn slug(row: &Value) -> Option<&str> {
    let mut labels = row["labels"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .filter(|label| !label.is_empty() && !label.contains(':'));
    let slug = labels.next()?;
    if labels.next().is_none() {
        Some(slug)
    } else {
        None
    }
}

fn changes(rows: &[Value], now: &str) -> Result<BTreeMap<String, Change>, Error> {
    // Task 1.3 exposes the card's shared predicate. This task reads only city rows.
    let epics: BTreeMap<_, _> = rows
        .iter()
        .filter(|row| {
            row["issue_type"] == "epic"
                && parent(row).is_none()
                && rows.iter().any(|child| {
                    parent(child) == row["id"].as_str()
                        && child["labels"].as_array().is_some_and(|labels| {
                            labels.iter().any(|label| {
                                label
                                    .as_str()
                                    .is_some_and(|label| label.starts_with("phase:"))
                            })
                        })
                })
        })
        .filter_map(|row| slug(row).map(|slug| (slug, row)))
        .collect();
    epics
        .iter()
        .map(|(slug, row)| {
            let status = row["status"]
                .as_str()
                .filter(|status| !status.is_empty())
                .ok_or_else(|| Error::read("could not read the city's scope: change status"))?;
            let priority = row["priority"]
                .as_u64()
                .filter(|priority| *priority <= 4)
                .ok_or_else(|| Error::read("could not read the city's scope: change priority"))?;
            let mut blocks: Vec<String> = row["dependencies"]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|dep| {
                    dep["type"] == "blocks"
                        && (dep.get("issue_id").is_none() || dep["issue_id"] == row["id"])
                })
                .filter_map(|dep| {
                    epics
                        .iter()
                        .find(|(_, target)| target["id"] == dep["depends_on_id"])
                        .map(|(slug, _)| (*slug).to_owned())
                })
                .collect();
            blocks.sort();
            blocks.dedup();
            Ok((
                (*slug).to_owned(),
                Change {
                    status: status.into(),
                    priority,
                    blocks,
                    at: now.into(),
                },
            ))
        })
        .collect()
}
