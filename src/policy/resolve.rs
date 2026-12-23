//! The resolver: for a kind of work, which provider, model and effort.

use std::fs;
use std::path::{Path, PathBuf};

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
    let (path, config) = city_toml(city)?;
    config
        .get("workspace")
        .and_then(|workspace| workspace.get("provider"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{} names no [workspace] provider", path.display()))
}

/// A provider that one of the city's own files declares: `city.toml`, or a
/// file it includes other than the routes fragment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declared {
    pub provider: String,
    pub file: PathBuf,
    /// Whether Gas City merges the file before the fragment, so that the
    /// fragment's declaration of the provider is merged into this one.
    pub ahead: bool,
}

/// Each provider the city's own files declare by a `[providers.<name>]`
/// table: `city.toml` and each file its `include` names other than
/// `fragment`.
pub fn city_declares(city: &Path, fragment: &Path) -> Result<Vec<Declared>, String> {
    Ok(city_files(city, fragment)?
        .iter()
        .flat_map(|(file, config, ahead)| {
            config
                .get("providers")
                .and_then(toml::Value::as_table)
                .into_iter()
                .flat_map(|providers| providers.keys())
                .map(|provider| Declared {
                    provider: provider.clone(),
                    file: file.clone(),
                    ahead: *ahead,
                })
        })
        .collect())
}

/// The providers the `[[patches.providers]]` entries of the city's own files
/// name, which Gas City gathers from `city.toml` and every file it includes:
/// those of `city.toml` and of each included file other than `fragment`.
pub fn city_patches(city: &Path, fragment: &Path) -> Result<Vec<String>, String> {
    Ok(city_files(city, fragment)?
        .iter()
        .flat_map(|(_, config, _)| {
            config
                .get("patches")
                .and_then(|patches| patches.get("providers"))
                .and_then(toml::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(|patch| patch.get("name")?.as_str().map(str::to_owned))
        })
        .collect())
}

/// `city.toml` and each file its `include` names other than `fragment`, a
/// relative name being relative to the city, each parsed and marked whether
/// Gas City merges it before the fragment. A file that cannot be read or
/// parsed is left out, since Gas City then reports it itself.
fn city_files(city: &Path, fragment: &Path) -> Result<Vec<(PathBuf, toml::Table, bool)>, String> {
    let (path, config) = city_toml(city)?;
    let includes: Vec<String> = config
        .get("include")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|name| name.as_str().map(str::to_owned))
        .collect();
    let mut files = vec![(path, config, true)];
    let mut ahead = true;
    for name in includes {
        if names_fragment(city, &name, fragment) {
            ahead = false;
            continue;
        }
        let file = city.join(name);
        let parsed = fs::read_to_string(&file)
            .ok()
            .and_then(|text| toml::from_str::<toml::Table>(&text).ok());
        if let Some(included) = parsed {
            files.push((file, included, ahead));
        }
    }
    Ok(files)
}

/// Whether `name`, an entry of `city.toml`'s `include`, relative to the city
/// where it is relative, names the routes fragment at `fragment`.
pub fn names_fragment(city: &Path, name: &str, fragment: &Path) -> bool {
    let canonical = |path: &Path| fs::canonicalize(path).unwrap_or_else(|_| path.to_owned());
    canonical(&city.join(name)) == canonical(fragment)
}

/// Whether `city.toml` of `city` includes any file.
pub fn includes_any(city: &Path) -> bool {
    city_toml(city).is_ok_and(|(_, config)| {
        config
            .get("include")
            .and_then(toml::Value::as_array)
            .is_some_and(|names| !names.is_empty())
    })
}

/// Whether `city.toml` of `city` includes the file at `fragment`.
pub fn includes(city: &Path, fragment: &Path) -> bool {
    city_toml(city).is_ok_and(|(_, config)| {
        config
            .get("include")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_str)
            .any(|name| names_fragment(city, name, fragment))
    })
}

fn city_toml(city: &Path) -> Result<(PathBuf, toml::Table), String> {
    let path = city.join("city.toml");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let config: toml::Table = toml::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    Ok((path, config))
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

/// What a session starts on before a kind gives it a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start {
    pub provider: String,
    pub tier: Class,
    pub model: String,
    pub effort: String,
}

/// The start at `class` on `provider`: the class's model, at `effort` where
/// one is given, else at the class's own.
fn start_at(
    table: &Table,
    provider: &str,
    class: Class,
    effort: Option<&str>,
) -> Result<Start, String> {
    let model = model_at(table, class, provider).ok_or_else(|| {
        format!(
            "the launch route takes the {} tier, which has no model on {provider}",
            tier_name(class)
        )
    })?;
    if let Some(effort) = effort
        && super::carries_effort(&model.id)
    {
        return Err(format!(
            "the launch route gives {} effort {effort}, and its id names its own",
            model.id
        ));
    }
    let effort = effort
        .map(str::to_owned)
        .or_else(|| model.effort.clone())
        .ok_or_else(|| {
            format!(
                "the {} class for {provider} names no effort",
                tier_name(class)
            )
        })?;
    Ok(Start {
        provider: provider.to_owned(),
        tier: class,
        model: model.id.clone(),
        effort,
    })
}

/// `provider`'s launch default: what its own agent, a hand's template on it
/// and an agent no kind lists start on. It is the table's
/// `[launch.providers]` route for the provider, else the research tier, so
/// that a table without `[launch]` starts them where it always did.
pub fn launch_default(table: &Table, provider: &str) -> Result<Start, String> {
    match table.launch.providers.get(provider) {
        Some(route) => start_at(table, provider, route.tier, route.effort.as_deref()),
        None => {
            let (tier, _, _) = tier_of(table, "research")?;
            start_at(table, provider, tier, None)
        }
    }
}

/// The provider an agent no kind lists starts on where the table does not
/// name one for it: `[launch] provider`, else the research kind's tie, else
/// the city's own.
pub fn launch_provider(table: &Table, own: &str) -> String {
    table
        .launch
        .provider
        .clone()
        .or_else(|| {
            table
                .kinds
                .get("research")
                .and_then(|entry| entry.provider.clone())
        })
        .unwrap_or_else(|| own.to_owned())
}

/// The launch route `[launch.agents]` gives an agent by one of its roles, on
/// `provider` where the route names none.
pub fn launch_route(table: &Table, name: &str, provider: &str) -> Option<Result<Start, String>> {
    let (_, route) = table
        .launch
        .agents
        .iter()
        .find(|(role, _)| super::matches_role(role, name))?;
    let provider = route.provider.as_deref().unwrap_or(provider);
    Some(start_at(
        table,
        provider,
        route.tier,
        route.effort.as_deref(),
    ))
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
