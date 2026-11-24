//! The resolver: for a kind of work, which provider, model and effort.

use std::fs;
use std::path::Path;

use crate::capacity::table::{Class, ModelName, Shape, Table};

use super::{KINDS, TIERS, default_of, short_name, tier_name};

/// A move of one tier, up or down, from a kind's tier.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Move {
    Up,
    Down,
}

/// What a kind of work resolves to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub kind: String,
    /// The tier the work runs at: the kind's own, or the one a move reached.
    pub tier: Class,
    /// Whether the kind's tier is the pack's default and not the table's.
    pub tier_is_default: bool,
    pub why: String,
    /// The provider the kind is tied to, where the table ties it.
    pub tie: Option<String>,
    pub provider: String,
    /// The model's id.
    pub model: String,
    pub name: String,
    pub effort: String,
    /// The Claude short name of the resolved class.
    pub short: &'static str,
}

/// The kind's tier, whether it is the pack's default, and its reason: the
/// table's where the table sets them, else the pack's.
pub fn tier_of(table: &Table, kind: &str) -> Result<(Class, bool, String), String> {
    let default = default_of(kind).ok_or_else(|| {
        format!(
            "{kind:?} is not a kind of work; the kinds are {}",
            KINDS.join(", ")
        )
    })?;
    let entry = table.kinds.get(kind);
    let tier = entry.and_then(|entry| entry.tier);
    let why = entry.and_then(|entry| entry.why.clone());
    Ok((
        tier.unwrap_or(default.tier),
        tier.is_none(),
        why.unwrap_or_else(|| default.why.clone()),
    ))
}

/// The model the table holds for a provider at a class.
pub fn model_at<'a>(table: &'a Table, class: Class, provider: &str) -> Option<&'a ModelName> {
    table.classes.get(&class)?.get(provider)
}

/// The city's own provider: the one `city.toml`'s `[workspace] provider`
/// names, which is the one Gas City gives an agent that names none.
pub fn city_provider(city: &Path) -> Result<String, String> {
    let path = city.join("city.toml");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let config: toml::Table = toml::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    config
        .get("workspace")
        .and_then(|workspace| workspace.get("provider"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{} names no [workspace] provider", path.display()))
}

/// Resolve `kind` to a provider, a model and an effort.
///
/// The provider is the caller's where it gives one (an agent runs on its
/// session's provider, whatever the kind's tie), else the kind's tie, else the
/// city's own. `moved` takes the kind to the next class up or down from its
/// tier that holds a model for that provider, and refuses where none does.
pub fn resolve(
    table: &Table,
    city: &Path,
    kind: &str,
    provider: Option<&str>,
    moved: Option<Move>,
) -> Result<Resolved, String> {
    resolve_with(table, || city_provider(city), kind, provider, moved)
}

/// [`resolve`] where the city's own provider comes from `own` and is asked
/// for only when the kind has no tie and the caller names no provider. The
/// fragment resolves from the configuration `gc config show` gave, which
/// already holds the workspace's provider.
pub fn resolve_with(
    table: &Table,
    own: impl FnOnce() -> Result<String, String>,
    kind: &str,
    provider: Option<&str>,
    moved: Option<Move>,
) -> Result<Resolved, String> {
    if table.shape() != Shape::Policy {
        return Err("the city has no policy yet: capacity.toml is in today's shape".into());
    }
    let (tier, tier_is_default, why) = tier_of(table, kind)?;
    let tie = table
        .kinds
        .get(kind)
        .and_then(|entry| entry.provider.clone());
    let provider = match (provider, &tie) {
        (Some(provider), _) => provider.to_owned(),
        (None, Some(tie)) => tie.clone(),
        (None, None) => own()?,
    };
    let class = match moved {
        None => tier,
        Some(direction) => step(table, kind, tier, &provider, direction)?,
    };
    let model = model_at(table, class, &provider).ok_or_else(|| {
        format!(
            "kind {kind} takes the {} tier, which has no model on {provider}",
            tier_name(class)
        )
    })?;
    let effort = model.effort.clone().ok_or_else(|| {
        format!(
            "the {} class for {provider} names no effort",
            tier_name(class)
        )
    })?;
    Ok(Resolved {
        kind: kind.to_owned(),
        tier: class,
        tier_is_default,
        why,
        tie,
        provider,
        model: model.id.clone(),
        name: model.name.clone(),
        effort,
        short: short_name(class),
    })
}

/// The next class up or down from `tier` that holds a model on `provider`.
/// The class a move takes `kind` to from `tier` on `provider`.
pub fn step(
    table: &Table,
    kind: &str,
    tier: Class,
    provider: &str,
    direction: Move,
) -> Result<Class, String> {
    let holds = |class: Class| model_at(table, class, provider).is_some();
    let found = match direction {
        Move::Up => TIERS
            .iter()
            .map(|&(class, _)| class)
            .find(|&class| class > tier && holds(class)),
        Move::Down => TIERS
            .iter()
            .rev()
            .map(|&(class, _)| class)
            .find(|&class| class < tier && holds(class)),
    };
    found.ok_or_else(|| {
        let (way, side) = match direction {
            Move::Up => ("up", "above"),
            Move::Down => ("down", "below"),
        };
        format!(
            "kind {kind} at the {} tier cannot move {way} on {provider}: no class {side} it holds a model there",
            tier_name(tier)
        )
    })
}
