//! `models.toml`, the city's table of which model does which work. It is the
//! operator's. A table that cannot be read whole, or that breaks a rule here,
//! is refused.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::harness;
use crate::policy::EFFORTS;

/// The tiers, lightest first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Lightweight,
    Middleweight,
    Heavyweight,
    Premium,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Shift {
    Up,
    Down,
}

impl Tier {
    fn moved(self, shift: Option<Shift>) -> Result<Self, String> {
        use Tier::*;
        match (self, shift) {
            (tier, None) => Ok(tier),
            (Lightweight, Some(Shift::Up)) | (Heavyweight, Some(Shift::Down)) => Ok(Middleweight),
            (Middleweight, Some(Shift::Up)) | (Premium, Some(Shift::Down)) => Ok(Heavyweight),
            (Heavyweight, Some(Shift::Up)) => Ok(Premium),
            (Middleweight, Some(Shift::Down)) => Ok(Lightweight),
            (Premium, Some(Shift::Up)) | (Lightweight, Some(Shift::Down)) => {
                Err(format!("cannot move a {self:?} kind one tier {shift:?}"))
            }
        }
    }
}

/// The provider an agent runs on, the harness that provider rests on, and its
/// model and effort. A model whose name carries its effort has none beside it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Runs {
    pub provider: String,
    pub harness: String,
    pub model: Option<String>,
    pub effort: Option<String>,
}

impl fmt::Display for Runs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.provider)?;
        if !self.harness.is_empty() && self.harness != self.provider {
            write!(f, " on {}", self.harness)?;
        }
        for part in [&self.model, &self.effort].into_iter().flatten() {
            write!(f, " {part}")?;
        }
        Ok(())
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Table {
    /// For every model that takes one.
    effort: String,
    /// Each harness's model at each tier.
    models: BTreeMap<String, BTreeMap<Tier, String>>,
    start: Start,
    kinds: BTreeMap<String, Kind>,
}

/// What an agent that no kind lists starts on.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Start {
    tier: Tier,
    on: String,
    /// A harness whose agents start at another effort than the table's.
    #[serde(default)]
    effort: BTreeMap<String, String>,
}

/// A kind of work.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kind {
    tier: Tier,
    /// The harness, where the kind does not run on its session's own.
    on: Option<String>,
    /// The agents that do this work, by their names without a rig.
    #[serde(default)]
    roles: Vec<String>,
    why: String,
}

impl Table {
    pub fn read(path: &Path) -> Result<Self, String> {
        let refused = |error: String| format!("{} is refused: {error}", path.display());
        let text = fs::read_to_string(path).map_err(|error| refused(error.to_string()))?;
        let table: Self = toml::from_str(&text).map_err(|error| refused(error.to_string()))?;
        table.check().map_err(refused)?;
        Ok(table)
    }

    /// What `[start]` says for `harness`: the line of its provider, and of an
    /// agent no kind lists that runs there.
    pub fn start(&self, harness: &str) -> Result<Runs, String> {
        let effort = self.start.effort.get(harness).unwrap_or(&self.effort);
        self.runs(harness, harness, self.start.tier, effort)
    }

    pub(super) fn role_kind(&self, role: &str) -> Option<&str> {
        self.kinds
            .iter()
            .find(|(_, kind)| kind.roles.iter().any(|listed| listed == role))
            .map(|(name, _)| name.as_str())
    }

    pub(super) fn roles(&self) -> impl Iterator<Item = &str> {
        self.kinds
            .values()
            .flat_map(|kind| kind.roles.iter().map(String::as_str))
    }

    pub(super) fn models(&self, harness: &str) -> impl Iterator<Item = &str> {
        self.models
            .get(harness)
            .into_iter()
            .flat_map(|tiers| tiers.values().map(String::as_str))
    }

    /// If this harness has no model at the research tier, use its table
    /// start. An unnamed subagent still has a binding from the table.
    pub(crate) fn subagent_default(&self, harness: &str) -> Result<Runs, String> {
        self.kind("research", harness, Some(harness), None)
            .or_else(|_| self.start(harness))
    }

    pub(crate) fn kinds(&self) -> impl Iterator<Item = (&str, &str)> {
        self.kinds
            .iter()
            .map(|(name, kind)| (name.as_str(), kind.why.as_str()))
    }

    pub(crate) fn model_at(&self, harness: &str, tier: Tier) -> Option<&str> {
        self.models.get(harness)?.get(&tier).map(String::as_str)
    }

    /// Whether a kind names `role`.
    pub fn lists(&self, role: &str) -> bool {
        self.role_kind(role).is_some()
    }

    /// Resolve a kind from the table, with at most one tier step. A kind
    /// without an account takes the caller's harness.
    pub fn kind(
        &self,
        name: &str,
        own: &str,
        on: Option<&str>,
        shift: Option<Shift>,
    ) -> Result<Runs, String> {
        let kind = self
            .kinds
            .get(name)
            .ok_or_else(|| format!("{name} is no kind in the table"))?;
        let harness = on.or(kind.on.as_deref()).unwrap_or(own);
        self.runs(harness, harness, kind.tier.moved(shift)?, &self.effort)
    }

    pub(super) fn kind_account(&self, name: &str) -> Result<Option<&str>, String> {
        self.kinds
            .get(name)
            .map(|kind| kind.on.as_deref())
            .ok_or_else(|| format!("{name} is no kind in the table"))
    }

    /// What the agent `role`, its name without its rig, runs on. `provider` is
    /// the one the city gives it apart from the table, and `harness` the one
    /// that provider rests on.
    pub fn agent(&self, role: &str, provider: &str, harness: &str) -> Result<Runs, String> {
        if let Some(kind) = self.role_kind(role) {
            return self.kind(kind, harness, None, None);
        }
        // A provider that wraps a harness, as a hand's does, starts the
        // session's program, so it stays. Gas City's own agent for a harness
        // keeps its harness. Every other agent goes where `[start]` says.
        if provider != harness && harness::named(harness).is_some() {
            Ok(Runs {
                provider: provider.to_owned(),
                ..self.start(harness)?
            })
        } else if harness::named(role).is_some() {
            self.start(role)
        } else {
            self.start(&self.start.on)
        }
    }

    fn runs(
        &self,
        provider: &str,
        harness: &str,
        tier: Tier,
        effort: &str,
    ) -> Result<Runs, String> {
        let model = self
            .models
            .get(harness)
            .and_then(|models| models.get(&tier))
            .ok_or_else(|| {
                let tier = format!("{tier:?}").to_lowercase();
                format!("[models.{harness}] names no {tier} model")
            })?;
        let in_model = harness::named(harness).is_some_and(|harness| harness.effort_in_model);
        Ok(Runs {
            provider: provider.to_owned(),
            harness: harness.to_owned(),
            model: Some(model.clone()),
            effort: (!in_model).then(|| effort.to_owned()),
        })
    }

    /// The harnesses the table names models for.
    pub fn harnesses(&self) -> impl Iterator<Item = &str> {
        self.models.keys().map(String::as_str)
    }

    fn check(&self) -> Result<(), String> {
        let named = self
            .harnesses()
            .chain([self.start.on.as_str()])
            .chain(self.start.effort.keys().map(String::as_str))
            .chain(self.kinds.values().filter_map(|kind| kind.on.as_deref()));
        for name in named {
            if harness::named(name).is_none() {
                return Err(format!("{name} is no harness"));
            }
        }
        for (harness, models) in &self.models {
            if models.values().any(|model| model.trim().is_empty()) {
                return Err(format!("[models.{harness}] gives an empty model"));
            }
            if harness == "antigravity"
                && models.values().any(|model| !model.starts_with("gemini-"))
            {
                return Err(
                    "[models.antigravity] takes Gemini models from the Gemini allowance".into(),
                );
            }
        }
        for effort in self.start.effort.values().chain([&self.effort]) {
            if !EFFORTS.contains(&effort.as_str()) {
                return Err(format!("{effort} is no effort; use one of {EFFORTS:?}"));
            }
        }
        self.start(&self.start.on)?;
        for harness in self.harnesses() {
            self.start(harness)?;
        }
        let mut listed = BTreeSet::new();
        for (name, kind) in &self.kinds {
            if kind.why.trim().is_empty() {
                return Err(format!("[kinds.{name}] gives no reason in why"));
            }
            match &kind.on {
                Some(on) => {
                    self.runs(on, on, kind.tier, &self.effort)?;
                }
                None if kind.roles.is_empty() => {}
                None => return Err(format!("[kinds.{name}] lists roles and needs on")),
            }
            if let Some(role) = kind.roles.iter().find(|role| !listed.insert(*role)) {
                return Err(format!("{role} is listed twice"));
            }
        }
        let maker = |name: &str| {
            self.kinds
                .get(name)
                .and_then(|kind| kind.on.as_deref())
                .ok_or_else(|| format!("[kinds.{name}] needs on"))
        };
        if maker("implement")? == maker("review")? {
            return Err("implement and review have one maker, and another maker reviews".into());
        }
        Ok(())
    }
}
