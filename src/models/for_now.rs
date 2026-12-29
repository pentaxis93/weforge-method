//! A temporary move of one kind, either across the city or in one rig.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::table::{Runs, Shift, Table};
use crate::capacity::routes::atomic;
use crate::clock::Utc;

#[derive(Debug, clap::Args)]
pub struct Request {
    kind: String,
    #[arg(long)]
    rig: Option<String>,
    #[arg(long, required_unless_present_any = ["tier", "end"])]
    on: Option<String>,
    #[arg(long)]
    tier: Option<Shift>,
    #[arg(long, required_unless_present = "end", value_name = "YYYY-MM-DD")]
    until: Option<String>,
    #[arg(long, required_unless_present = "end")]
    reason: Option<String>,
    #[arg(long, conflicts_with_all = ["on", "tier", "until", "reason"])]
    end: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Move {
    pub kind: String,
    pub rig: Option<String>,
    on: Option<String>,
    tier: Option<Shift>,
    since: Utc,
    until: Utc,
    reason: String,
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Moves {
    #[serde(default, rename = "move")]
    pub entries: Vec<Move>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub builders: BTreeMap<String, BuildMakers>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub(super) struct BuildMakers {
    workflow: String,
    makers: BTreeSet<String>,
}

impl Moves {
    /// Remember each maker that has implemented while a build is still open.
    /// A review can move to another account with room, including during a build.
    pub fn check_build(
        &mut self,
        before: &Self,
        table: &Table,
        rig: &str,
        rows: &[serde_json::Value],
        both_expired: bool,
    ) -> Result<(), String> {
        let Some(build) = rows
            .iter()
            .find(|row| crate::work::pipeline::build_workflow(row))
        else {
            self.builders.remove(rig);
            return Ok(());
        };
        let workflow = build["id"]
            .as_str()
            .ok_or("a running build has no workflow ID")?;
        let [prior, _] = before.makers(table, rig)?;
        let [implement, review] = self.makers(table, rig)?;
        let implement = implement.to_owned();
        let review = review.to_owned();
        let mut makers = self
            .builders
            .remove(rig)
            .filter(|known| known.workflow == workflow)
            .unwrap_or_else(|| BuildMakers {
                workflow: workflow.into(),
                makers: BTreeSet::new(),
            });
        makers.makers.insert(prior.to_owned());
        if makers.makers.contains(&review) && !both_expired {
            return Err(format!(
                "{rig}: a running build has implementation from {review}; it needs another maker to review"
            ));
        }
        if prior != implement || makers.makers.len() > 1 {
            makers.makers.insert(implement);
            self.builders.insert(rig.into(), makers);
        }
        Ok(())
    }
}

impl Moves {
    pub fn read(dir: &Path) -> Result<Self, String> {
        let file = dir.join("for-now.toml");
        match fs::read_to_string(&file) {
            Ok(text) => {
                toml::from_str(&text).map_err(|error| format!("{}: {error}", file.display()))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(format!("{}: {error}", file.display())),
        }
    }

    pub fn write(&self, dir: &Path) -> Result<(), String> {
        let text =
            toml::to_string(self).map_err(|error| format!("cannot write for-now.toml: {error}"))?;
        atomic(&dir.join("for-now.toml"), text.as_bytes())
    }

    pub fn expire(&mut self, now: Utc) -> bool {
        let count = self.entries.len();
        self.entries.retain(|entry| entry.until > now);
        self.entries.len() != count
    }

    pub fn remove_departed_rigs(&mut self, rigs: &BTreeSet<&str>) -> bool {
        let before = (self.entries.len(), self.builders.len());
        self.entries
            .retain(|entry| entry.rig.as_deref().is_none_or(|rig| rigs.contains(rig)));
        self.builders.retain(|rig, _| rigs.contains(rig.as_str()));
        before != (self.entries.len(), self.builders.len())
    }

    pub fn apply(&mut self, request: &Request, now: Utc) -> Result<(), String> {
        self.entries
            .retain(|entry| entry.kind != request.kind || entry.rig != request.rig);
        if !request.end {
            let date = request.until.as_deref().unwrap_or_default();
            let until = Utc::parse(&format!("{date}T00:00:00Z"))
                .map_err(|_| "--until needs a date (YYYY-MM-DD)".to_owned())?;
            if until <= now {
                return Err("--until must be a future date in UTC".into());
            }
            let reason = request.reason.as_deref().unwrap_or_default().trim();
            if reason.is_empty() || reason.chars().any(char::is_control) {
                return Err("--reason needs a reason on one line".into());
            }
            self.entries.push(Move {
                kind: request.kind.clone(),
                rig: request.rig.clone(),
                on: request.on.clone(),
                tier: request.tier,
                since: now,
                until,
                reason: reason.into(),
            });
        }
        Ok(())
    }

    fn selected(&self, kind: &str, rig: &str) -> Option<&Move> {
        self.entries
            .iter()
            .find(|entry| entry.kind == kind && entry.rig.as_deref() == Some(rig))
            .or_else(|| {
                self.entries
                    .iter()
                    .find(|entry| entry.kind == kind && entry.rig.is_none())
            })
    }

    pub fn reason_for(&self, kind: &str, rig: &str, harness: &str) -> Option<&str> {
        self.selected(kind, rig)
            .filter(|entry| entry.tier.is_some() || entry.on.as_deref() == Some(harness))
            .map(|entry| entry.reason.as_str())
    }

    pub fn shift(&self, kind: &str, rig: &str) -> Option<Shift> {
        self.selected(kind, rig).and_then(|entry| entry.tier)
    }

    pub fn account<'a>(
        &'a self,
        table: &'a Table,
        kind: &str,
        rig: &str,
    ) -> Result<Option<&'a str>, String> {
        Ok(self
            .selected(kind, rig)
            .and_then(|entry| entry.on.as_deref())
            .or(table.kind_account(kind)?))
    }

    pub fn makers<'a>(&'a self, table: &'a Table, rig: &str) -> Result<[&'a str; 2], String> {
        let required = |kind| {
            self.account(table, kind, rig)?
                .ok_or_else(|| format!("{kind} needs an account"))
        };
        Ok([required("implement")?, required("review")?])
    }

    pub fn kind(&self, table: &Table, kind: &str, rig: &str, own: &str) -> Result<Runs, String> {
        table.kind(
            kind,
            own,
            self.account(table, kind, rig)?,
            self.shift(kind, rig),
        )
    }

    pub fn check(&self, table: &Table, rigs: &BTreeSet<&str>) -> Result<(), String> {
        let mut keys = BTreeSet::new();
        for entry in &self.entries {
            if !keys.insert((&entry.kind, &entry.rig)) {
                return Err(format!("two moves for {} in the same scope", entry.kind));
            }
            if entry.reason.trim().is_empty()
                || entry.reason.chars().any(char::is_control)
                || (entry.on.is_none() && entry.tier.is_none())
                || entry.since >= entry.until
            {
                return Err(format!("{} has an invalid temporary move", entry.kind));
            }
            if let Some(on) = &entry.on {
                table.kind(&entry.kind, on, Some(on), entry.tier)?;
            } else if let Some(own) = table.kind_account(&entry.kind)? {
                table.kind(&entry.kind, own, None, entry.tier)?;
            } else if !table
                .harnesses()
                .any(|own| table.kind(&entry.kind, own, None, entry.tier).is_ok())
            {
                return Err(format!(
                    "no account offers {} at the moved tier",
                    entry.kind
                ));
            }
        }
        for rig in rigs {
            let implement = self.kind(table, "implement", rig, "")?;
            let review = self.kind(table, "review", rig, "")?;
            if implement.harness == review.harness {
                let scope = if rig.is_empty() { "city" } else { rig };
                return Err(format!(
                    "{scope}: implement and review have one maker ({})",
                    implement.harness
                ));
            }
        }
        Ok(())
    }
}

impl Request {
    pub(super) fn ending(&self) -> bool {
        self.end
    }

    pub(super) fn scope(&self) -> (&str, Option<&str>) {
        (&self.kind, self.rig.as_deref())
    }
}

impl std::fmt::Display for Move {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.kind)?;
        if let Some(rig) = &self.rig {
            write!(f, " in {rig}")?;
        }
        if let Some(on) = &self.on {
            write!(f, " → {on}")?;
        }
        if let Some(tier) = &self.tier {
            let word = match tier {
                Shift::Up => "up",
                Shift::Down => "down",
            };
            write!(f, " {word} one tier")?;
        }
        write!(
            f,
            " until {}, since {}: {}",
            self.until.brief(),
            self.since.brief(),
            self.reason
        )
    }
}
