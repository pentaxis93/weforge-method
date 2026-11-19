//! Strategy hooks derived from complete planning snapshots, without store reads.

use super::state::State;
use crate::{
    capacity::pipeline::{Stores, change_epic_slug},
    clock::Utc,
};
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize)]
pub struct Hook {
    pub key: String,
    pub target: String,
    pub hook: String,
    pub record: String,
    pub at: Option<String>,
    pub what: String,
    pub candidate: bool,
    /// Only an epic-owned course change refreshes the epic snapshot.
    #[serde(skip)]
    pub(super) epic_record: bool,
}

impl Hook {
    fn with_epic_record(mut self) -> Self {
        self.epic_record = true;
        self
    }

    fn new(
        target: &str,
        hook: &str,
        record: &str,
        at: Option<&str>,
        what: &str,
    ) -> Result<Self, String> {
        let at = at
            .map(|time| {
                Utc::parse(time)
                    .map(|at| at.to_string())
                    .map_err(|_| "could not read the city's scope: record time".to_owned())
            })
            .transpose()?;
        Ok(Self {
            key: format!("{target}:{hook}:{record}"),
            target: target.into(),
            hook: hook.into(),
            record: record.into(),
            at,
            what: what.split_whitespace().collect::<Vec<_>>().join(" "),
            candidate: matches!(hook, "decision" | "course-changed"),
            epic_record: false,
        })
    }
}

pub fn text<'a>(row: &'a Value, field: &str) -> Option<&'a str> {
    row[field].as_str().filter(|value| !value.is_empty())
}

fn required<'a>(row: &'a Value, field: &str) -> Result<&'a str, String> {
    text(row, field).ok_or_else(|| format!("could not read the city's scope: record {field}"))
}

fn labels(row: &Value) -> impl Iterator<Item = &str> {
    row["labels"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
}

fn parent(row: &Value) -> Option<&str> {
    text(row, "parent").or_else(|| {
        row["dependencies"].as_array()?.iter().find_map(|edge| {
            (edge["type"] == "parent-child"
                && (edge.get("issue_id").is_none() || edge["issue_id"] == row["id"]))
                .then(|| text(edge, "depends_on_id"))
                .flatten()
        })
    })
}

fn phases<'a>(epic: &Value, rows: &'a [Value]) -> Vec<&'a Value> {
    rows.iter()
        .filter(|row| {
            parent(row) == text(epic, "id") && labels(row).any(|label| label.starts_with("phase:"))
        })
        .collect()
}

fn blocks<'a>(row: &'a Value, epics: &BTreeMap<&str, &Value>) -> Vec<(&'a Value, String)> {
    row["dependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|edge| {
            edge["type"] == "blocks"
                && (edge.get("issue_id").is_none() || edge["issue_id"] == row["id"])
        })
        .filter_map(|edge| {
            epics
                .iter()
                .find(|(_, epic)| epic["id"] == edge["depends_on_id"])
                .map(|(slug, _)| (edge, (*slug).to_owned()))
        })
        .collect()
}

/// Supplied facts for one read. The digest seam hashes canonical JSON; tests
/// can supply it without launching a process. This module performs no IO.
pub struct Facts<'a> {
    pub stores: &'a Stores,
    pub mail: &'a [Value],
    pub comments: &'a BTreeMap<String, Vec<Value>>,
    pub pipeline: &'a BTreeMap<String, String>,
    pub state: Option<&'a State>,
    pub standing_id: Option<&'a str>,
    pub change: Option<&'a str>,
    pub through: &'a str,
}

pub fn derive(
    facts: &Facts<'_>,
    digest: &dyn Fn(&str) -> Result<String, String>,
) -> Result<Vec<Hook>, String> {
    let rows = &facts.stores.city;
    let epics: BTreeMap<_, _> = rows
        .iter()
        .filter_map(|row| change_epic_slug(row, rows).map(|slug| (slug, row)))
        .collect();
    if facts.change.is_some_and(|slug| !epics.contains_key(slug)) {
        return Err("unknown change slug".into());
    }
    let mut hooks = Vec::new();
    for (slug, epic) in &epics {
        if facts.change.is_some_and(|wanted| wanted != *slug) {
            continue;
        }
        let id = required(epic, "id")?;
        hooks.push(Hook::new(
            slug,
            "change-opened",
            id,
            Some(required(epic, "created_at")?),
            "epic made",
        )?);
        let phases = phases(epic, rows);
        for phase in &phases {
            if phase["status"] != "closed" {
                continue;
            }
            for (label, hook, what) in [
                ("phase:brainstorm", "spec-approved", "brainstorm closed"),
                ("phase:plan", "plan-approved", "plan closed"),
            ] {
                if labels(phase).any(|value| value == label) {
                    hooks.push(Hook::new(
                        slug,
                        hook,
                        required(phase, "id")?,
                        Some(required(phase, "closed_at")?),
                        what,
                    )?);
                }
            }
        }
        if epic["status"] == "closed" {
            let finished = phases.iter().all(|phase| phase["status"] == "closed");
            hooks.push(
                Hook::new(
                    slug,
                    if finished {
                        "change-closed"
                    } else {
                        "course-changed"
                    },
                    id,
                    Some(required(epic, "closed_at")?),
                    if finished {
                        "epic closed"
                    } else {
                        "epic closed unfinished"
                    },
                )?
                .with_epic_record(),
            );
        }
        if let Some(comments) = facts.comments.get(id) {
            for comment in comments {
                let id = text(comment, "id")
                    .map(str::to_owned)
                    .or_else(|| comment["id"].as_u64().map(|id| id.to_string()))
                    .ok_or("could not read the city's scope: comment id")?;
                hooks.push(Hook::new(
                    slug,
                    "decision",
                    &id,
                    Some(required(comment, "created_at")?),
                    &format!(
                        "comment by {}",
                        text(comment, "author").unwrap_or("unknown")
                    ),
                )?);
            }
        }
        let dependencies = blocks(epic, &epics);
        let mut current: Vec<_> = dependencies.iter().map(|(_, slug)| slug.clone()).collect();
        current.sort();
        current.dedup();
        let status = required(epic, "status")?;
        let priority = epic["priority"]
            .as_u64()
            .filter(|p| *p <= 4)
            .ok_or("could not read the city's scope: change priority")?;
        let fields =
            serde_json::json!({"status":status,"priority":priority,"blocks":current}).to_string();
        if facts.change.is_some() {
            hooks.push(
                Hook::new(
                    slug,
                    "course-changed",
                    &digest(&fields)?,
                    Some(required(epic, "updated_at")?),
                    "epic fields",
                )?
                .with_epic_record(),
            );
        } else if let Some(previous) = facts.state.and_then(|state| state.changes.get(*slug)) {
            let removed = previous.blocks.iter().any(|slug| !current.contains(slug));
            let added: Vec<_> = dependencies
                .iter()
                .filter(|(_, slug)| !previous.blocks.contains(slug))
                .collect();
            let fields_changed = (status == "deferred" && previous.status != status)
                || previous.priority != priority;
            if removed || !added.is_empty() || fields_changed {
                let mut times = Vec::new();
                if fields_changed {
                    times.push(required(epic, "updated_at")?);
                }
                for (edge, _) in added {
                    times.push(required(edge, "created_at")?);
                }
                for time in &times {
                    Utc::parse(time)
                        .map_err(|_| "could not read the city's scope: dependency time")?;
                }
                let at = if removed {
                    None
                } else {
                    times.into_iter().max()
                };
                hooks.push(
                    Hook::new(
                        slug,
                        "course-changed",
                        &digest(&fields)?,
                        at,
                        "epic fields changed",
                    )?
                    .with_epic_record(),
                );
            }
        }
    }
    for proposal in rows
        .iter()
        .filter(|row| text(&row["metadata"], "weforge.escalation.proposal").is_some())
    {
        let target = labels(proposal)
            .find(|label| epics.contains_key(label))
            .unwrap_or("city");
        if facts.change.is_some_and(|slug| slug != target) {
            continue;
        }
        hooks.push(Hook::new(
            target,
            "course-changed",
            required(proposal, "id")?,
            Some(required(proposal, "created_at")?),
            "proposal opened",
        )?);
        if proposal["status"] == "closed" {
            hooks.push(Hook::new(
                target,
                "decision",
                required(proposal, "id")?,
                Some(required(proposal, "closed_at")?),
                "proposal closed",
            )?);
        }
    }
    // A hand charged on the standing bead served the tool, and the Mayor
    // records its serving. Its charge's record stays on the bead after the
    // close of the hand removes the charge's metadata.
    let served_tool: BTreeSet<&str> = facts
        .standing_id
        .and_then(|id| facts.comments.get(id))
        .into_iter()
        .flatten()
        .filter_map(|comment| text(comment, "text"))
        .filter_map(|body| body.lines().next()?.strip_prefix("Charge for "))
        .map(str::trim)
        .collect();
    for mail in facts.mail {
        if mail["assignee"] != "mayor" {
            continue;
        }
        let Some(alias) = text(&mail["metadata"], "from") else {
            continue;
        };
        let name = alias.rsplit('/').next().unwrap_or(alias);
        let Some(name) = name
            .strip_prefix("weforge-method.")
            .filter(|name| !name.is_empty() && *name != "mayor")
        else {
            continue;
        };
        let charges: Vec<_> = rows
            .iter()
            .chain(facts.stores.rigs.iter().flat_map(|(_, rows)| rows))
            .filter(|row| row["metadata"]["weforge.charge.hand"] == alias)
            .collect();
        if served_tool.contains(alias)
            || charges.iter().any(|row| {
                text(row, "id") == facts.standing_id || labels(row).any(|label| label == "strategy")
            })
        {
            continue;
        }
        let charged = charges
            .iter()
            .find_map(|row| labels(row).find(|label| epics.contains_key(label)));
        let target = charged
            .or_else(|| {
                epics
                    .keys()
                    .copied()
                    .filter(|slug| {
                        name == *slug
                            || name
                                .strip_prefix(slug)
                                .is_some_and(|tail| tail.starts_with('-'))
                    })
                    .max_by_key(|slug| slug.len())
            })
            .unwrap_or("city");
        if facts.change.is_some_and(|slug| slug != target) {
            continue;
        }
        hooks.push(Hook::new(
            target,
            "decision",
            required(mail, "id")?,
            Some(required(mail, "created_at")?),
            &format!("mail from {alias}"),
        )?);
    }
    if facts.change.is_none()
        && facts
            .state
            .is_some_and(|state| state.pipeline.as_ref() != Some(facts.pipeline))
    {
        let serialized =
            serde_json::to_string(facts.pipeline).map_err(|_| "could not encode pipeline")?;
        let previous = facts.state.and_then(|state| state.pipeline.as_ref());
        let slugs: BTreeSet<_> = facts
            .pipeline
            .keys()
            .chain(previous.into_iter().flat_map(|map| map.keys()))
            .collect();
        let moved = slugs
            .iter()
            .filter(|slug| previous.and_then(|p| p.get(**slug)) != facts.pipeline.get(**slug))
            .count();
        hooks.push(Hook::new(
            "city",
            "position",
            &digest(&serialized)?,
            Some(facts.through),
            &format!("pipeline: {moved} lines moved"),
        )?);
    }
    if facts.change.is_none()
        && let Some(state) = facts.state
    {
        let before = Utc::parse(&state.before).map_err(|_| "unreadable state: before")?;
        hooks.retain(|hook| {
            hook.at
                .as_ref()
                .is_none_or(|at| Utc::parse(at).is_ok_and(|at| at >= before))
                && (hook.hook == "position" || !state.done.iter().any(|done| done.key == hook.key))
        });
    }
    hooks.sort_by(|a, b| {
        a.at.is_none()
            .cmp(&b.at.is_none())
            .then(a.at.cmp(&b.at))
            .then(a.key.cmp(&b.key))
    });
    let mut seen = BTreeSet::new();
    hooks.retain(|hook| seen.insert(hook.key.clone()));
    Ok(hooks)
}
