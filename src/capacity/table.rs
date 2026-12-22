//! The city's models, roles and persistence settings.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;
use toml::Spanned;

use crate::policy;

/// Claude Code's suffix on a model id that asks for the long context window.
/// Its own record of what ran names the model without it.
const LONG_WINDOW: &str = "[1m]";

/// A model id without the long window's suffix.
pub fn base_id(id: &str) -> &str {
    id.strip_suffix(LONG_WINDOW).unwrap_or(id)
}

/// Whether two ids name one model: they differ at most by the long window's
/// suffix.
pub fn same_model(one: &str, other: &str) -> bool {
    base_id(one) == base_id(other)
}

/// Model classes in ascending capacity order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Class {
    Lightweight,
    Middleweight,
    Heavyweight,
    Premium,
}

#[derive(Debug, Deserialize)]
pub struct Provider {
    pub reader: String,
    /// The Unix socket of a `credit-ledger` reader's gate.
    #[serde(default)]
    pub socket: Option<PathBuf>,
    /// What the card calls the provider where its name is not enough.
    #[serde(default)]
    pub label: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ModelName {
    pub id: String,
    pub name: String,
    /// The class's effort for this provider. Required in the new shape and
    /// ignored in today's, so that a city can write its efforts before its
    /// kinds.
    #[serde(default)]
    pub effort: Option<String>,
}

/// A model resolved to its provider and class in the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Model {
    pub id: String,
    pub name: String,
    pub provider: String,
    pub class: Class,
}

#[derive(Debug, Deserialize)]
pub struct Group {
    pub roles: Vec<String>,
    pub min: Class,
    pub max: Class,
    pub formula: String,
    pub default: String,
    pub standing: Vec<String>,
    pub effort: BTreeMap<String, String>,
}

/// The city-wide settings of a table in the new shape.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    /// `"standard"` or `"fast"`.
    pub speed: String,
    /// `"none"`, or the highest tier a second model may take.
    pub second: String,
}

/// What a table says of one kind of work. A tier and a reason the table
/// leaves out take the pack's default; the tie, roles and formula come from
/// the table alone.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindEntry {
    pub tier: Option<Class>,
    pub why: Option<String>,
    /// The provider the kind is tied to.
    pub provider: Option<String>,
    #[serde(default)]
    pub roles: Vec<String>,
    pub formula: Option<String>,
}

/// What a session starts on before a kind gives it a model, apart from the
/// research tier, which stays every provider's floor for the agents a session
/// starts. A table that leaves it out, or leaves a provider out of it, starts
/// such a session at the research tier.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Launch {
    /// The provider an agent starts on where the table neither lists it in a
    /// kind nor names it below, in place of the city's own provider.
    pub provider: Option<String>,
    /// Each provider's launch default: what its own agent, a hand's template
    /// and an agent no kind lists start on.
    #[serde(default)]
    pub providers: BTreeMap<String, LaunchRoute>,
    /// The agents no kind lists that start somewhere other than their
    /// provider's launch default, each by a role as a kind lists one.
    #[serde(default)]
    pub agents: BTreeMap<String, LaunchRoute>,
}

/// One launch route: a tier, the provider it is on where the entry names one,
/// and an effort in place of the class's own.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LaunchRoute {
    /// Only an agent's route names a provider; a provider's is its own.
    pub provider: Option<String>,
    pub tier: Class,
    pub effort: Option<String>,
}

/// The shape a table takes: today's groups, or the policy's kinds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Groups,
    Policy,
}

/// A meter that is part of another meter's capacity, not capacity beside it,
/// with the one use the city puts it to.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Within {
    pub within: String,
    #[serde(rename = "use")]
    pub purpose: Option<String>,
}

/// The city's table. A key the program does not read, such as the `builds`
/// count a table kept before the card read the machine, is ignored.
#[derive(Debug, Deserialize)]
pub struct Table {
    pub dir: PathBuf,
    pub target: u32,
    pub ahead: u32,
    pub behind: u32,
    pub stale_hours: u64,
    pub mayor_provider: String,
    pub brainstorm_cost: u32,
    /// The retired `gated` key, read only to carry an older table.
    #[serde(default)]
    gated: Option<String>,
    /// Meters declared part of another, by meter name.
    #[serde(default)]
    pub meters: BTreeMap<String, Within>,
    /// What the table's reading asks the city to change; nothing is refused.
    #[serde(skip)]
    pub warnings: Vec<String>,
    pub providers: BTreeMap<String, Provider>,
    pub classes: BTreeMap<Class, BTreeMap<String, ModelName>>,
    /// Today's groups of roles; empty in the new shape.
    #[serde(default)]
    pub groups: BTreeMap<String, Group>,
    /// The new shape's city-wide settings; its presence marks the shape.
    #[serde(default)]
    pub policy: Option<Policy>,
    /// The kinds the table sets, by name; a kind it leaves out takes the
    /// pack's default.
    #[serde(default)]
    pub kinds: BTreeMap<String, KindEntry>,
    /// What a session starts on before a kind gives it a model.
    #[serde(default)]
    pub launch: Launch,
}

/// The table read again for the byte offsets of what a refusal names.
#[derive(Deserialize)]
struct Spans {
    #[serde(default)]
    classes: BTreeMap<Class, BTreeMap<String, Spanned<EffortSpan>>>,
    /// Present even when empty: a table that says `groups = {}` is in
    /// today's shape.
    groups: Option<BTreeMap<Spanned<String>, toml::Value>>,
    #[serde(default)]
    policy: Option<PolicySpan>,
    #[serde(default)]
    kinds: BTreeMap<Spanned<String>, KindSpan>,
    launch: Option<LaunchSpan>,
}

#[derive(Deserialize)]
struct LaunchSpan {
    provider: Option<Spanned<String>>,
    #[serde(default)]
    providers: BTreeMap<Spanned<String>, Spanned<RouteSpan>>,
    #[serde(default)]
    agents: BTreeMap<Spanned<String>, Spanned<RouteSpan>>,
}

#[derive(Deserialize)]
struct RouteSpan {
    provider: Option<Spanned<String>>,
    tier: Spanned<Class>,
    effort: Option<Spanned<String>>,
}

#[derive(Deserialize)]
struct EffortSpan {
    id: Option<String>,
    effort: Option<Spanned<String>>,
}

#[derive(Deserialize)]
struct PolicySpan {
    speed: Option<Spanned<String>>,
    second: Option<Spanned<String>>,
}

#[derive(Deserialize)]
struct KindSpan {
    tier: Option<Spanned<Class>>,
    provider: Option<Spanned<String>>,
    #[serde(default)]
    roles: Vec<Spanned<String>>,
}

/// Read the table at the city's root.
pub fn load(city: &Path) -> Result<Table, String> {
    let path = city.join("capacity.toml");
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut table: Table = toml::from_str(&text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    // A table written before meters could be declared within another names
    // its one such meter `gated`. A scoped meter of a provider in the table is
    // read as within that provider's meter, with no use, so that the meter and
    // card keep working until the city rewrites it; any other is dropped.
    if let Some(meter) = table.gated.take() {
        let provider = provider_of(&meter).to_owned();
        if meter.contains(':') && table.providers.contains_key(&provider) {
            table.warnings.push(format!(
                "{} names `gated`, which is retired: replace it with a \
                 [meters.\"{meter}\"] table holding within = \"{provider}\" \
                 and use = \"<its use>\"",
                path.display()
            ));
            table.meters.entry(meter).or_insert(Within {
                within: provider,
                purpose: None,
            });
        } else {
            table.warnings.push(format!(
                "{} names `gated`, which is retired and is not read: remove it",
                path.display()
            ));
        }
    }
    for (meter, part) in &table.meters {
        if !table.providers.contains_key(provider_of(&part.within)) {
            return Err(format!(
                "meter {meter} is within {}, a meter of no provider in the table",
                part.within
            ));
        }
        if provider_of(meter) != provider_of(&part.within) {
            return Err(format!(
                "meter {meter} is within {}, another provider's meter",
                part.within
            ));
        }
        if table.meters.contains_key(&part.within) {
            return Err(format!(
                "meter {meter} is within {}, which is itself declared within a meter",
                part.within
            ));
        }
    }
    for (name, provider) in &table.providers {
        if !matches!(
            provider.reader.as_str(),
            "claude-oauth-usage" | "codex-session-files" | "agy-usage" | "credit-ledger" | "none"
        ) {
            return Err(format!(
                "unknown reader for provider {name}: {}",
                provider.reader
            ));
        }
        if provider.reader == "credit-ledger" && provider.socket.is_none() {
            return Err(format!(
                "provider {name}: the credit-ledger reader needs a socket"
            ));
        }
    }
    check_shape(&table, &text, &path)?;
    for (name, group) in &table.groups {
        if group.min > group.max {
            return Err(format!("group {name} has a reversed class range"));
        }
        for id in std::iter::once(&group.default).chain(&group.standing) {
            let model = table
                .model(id)
                .ok_or_else(|| format!("group {name} names unknown model {id}"))?;
            if model.class < group.min || model.class > group.max {
                return Err(format!(
                    "group {name} model {id} is outside its class range"
                ));
            }
        }
    }
    Ok(table)
}

/// Refuse a table that is in neither shape, or in the new shape and cannot be
/// read whole, with the line at fault: `capacity.toml:<line>: <what>`.
fn check_shape(table: &Table, text: &str, path: &Path) -> Result<(), String> {
    let spans: Spans = toml::from_str(text)
        .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
    let at = |offset: usize, what: String| {
        let line = text[..offset].matches('\n').count() + 1;
        Err(format!("{}:{line}: {what}", path.display()))
    };
    let first = |starts: Vec<usize>| starts.into_iter().min();

    let has_policy = table.policy.is_some();
    if let Some(groups) = &spans.groups
        && (has_policy || !table.kinds.is_empty())
    {
        // An empty `groups = {}` has no key to name: name the line that
        // writes it, which a comment that mentions groups may precede.
        let keys = groups.keys().map(|key| key.span().start);
        return at(
            keys.min().unwrap_or_else(|| groups_line(text)),
            "groups cannot stand beside [policy] or [kinds.*]".into(),
        );
    }
    if !has_policy && !table.kinds.is_empty() {
        let start = first(spans.kinds.keys().map(|key| key.span().start).collect());
        return at(
            start.unwrap_or(0),
            "[kinds.*] needs [policy], which marks the table's new shape".into(),
        );
    }
    if spans.launch.is_some() && !has_policy {
        return at(
            header_line(text, "launch"),
            "[launch] needs [policy], which marks the table's new shape".into(),
        );
    }
    if !has_policy && spans.groups.is_none() {
        return at(
            0,
            "the table has neither [groups.*] nor [policy]: it is in no shape".into(),
        );
    }
    if !has_policy {
        return Ok(());
    }

    for (class, providers) in &spans.classes {
        for (provider, entry) in providers {
            match &entry.get_ref().effort {
                None => {
                    return at(
                        entry.span().start,
                        format!("class {class:?} for {provider} names no effort"),
                    );
                }
                Some(effort) if !policy::EFFORTS.contains(&effort.get_ref().as_str()) => {
                    return at(
                        effort.span().start,
                        format!(
                            "effort {:?} is not one of {}",
                            effort.get_ref(),
                            policy::EFFORTS.join(", ")
                        ),
                    );
                }
                Some(effort) => {
                    // A slug that names its effort is run at that effort,
                    // whatever the class says.
                    let id = entry.get_ref().id.as_deref().unwrap_or_default();
                    if policy::carries_effort(id)
                        && !id.ends_with(&format!("-{}", effort.get_ref()))
                    {
                        return at(
                            effort.span().start,
                            format!(
                                "class {class:?} for {provider} names effort {:?}, and its model {id} names another",
                                effort.get_ref()
                            ),
                        );
                    }
                }
            }
        }
    }

    if let Some(settings) = &spans.policy {
        if let Some(speed) = &settings.speed
            && !matches!(speed.get_ref().as_str(), "standard" | "fast")
        {
            return at(
                speed.span().start,
                format!("speed {:?} is not standard or fast", speed.get_ref()),
            );
        }
        if let Some(second) = &settings.second {
            let value = second.get_ref().as_str();
            if value != "none" && !policy::TIERS.iter().any(|&(_, name)| name == value) {
                return at(
                    second.span().start,
                    format!("second {value:?} is not none or a tier"),
                );
            }
        }
    }

    let holds = |class: Class, provider: &str| {
        table
            .classes
            .get(&class)
            .is_some_and(|models| models.contains_key(provider))
    };
    let mut listed: Vec<(usize, &str, &str)> = Vec::new();
    for (name, kind) in &spans.kinds {
        let kind_name = name.get_ref().as_str();
        if !policy::KINDS.contains(&kind_name) {
            return at(
                name.span().start,
                format!(
                    "kind {kind_name:?} is not one of {}",
                    policy::KINDS.join(", ")
                ),
            );
        }
        let tier = kind
            .tier
            .as_ref()
            .map(|tier| (tier.span().start, *tier.get_ref()));
        if let Some((start, class)) = tier
            && !table
                .providers
                .keys()
                .any(|provider| holds(class, provider))
        {
            return at(
                start,
                format!(
                    "kind {kind_name} takes the {class:?} tier, which no provider holds a model for"
                ),
            );
        }
        if let Some(tie) = &kind.provider {
            let provider = tie.get_ref();
            if !table.providers.contains_key(provider) {
                return at(
                    tie.span().start,
                    format!(
                        "kind {kind_name} is tied to {provider}, a provider the table does not name"
                    ),
                );
            }
            // A kind the table gives no tier takes the pack's default.
            let class = tier
                .map(|(_, class)| class)
                .or_else(|| policy::default_of(kind_name).map(|default| default.tier));
            if let Some(class) = class
                && !holds(class, provider)
            {
                return at(
                    tie.span().start,
                    format!(
                        "kind {kind_name} is tied to {provider}, which has no model at the {class:?} tier"
                    ),
                );
            }
        }
        for role in &kind.roles {
            listed.push((role.span().start, kind_name, role.get_ref()));
        }
    }
    listed.sort();
    let mut seen: BTreeMap<&str, &str> = BTreeMap::new();
    for (start, kind, role) in listed {
        if policy::matches_role(role, policy::HAND) {
            return at(
                start,
                format!("kind {kind} lists the hand's agent {role}: a hand's kind is its charge's"),
            );
        }
        match seen.insert(role, kind) {
            Some(other) if other != kind => {
                return at(
                    start,
                    format!("role {role} is listed by kind {other} and by kind {kind}"),
                );
            }
            _ => {}
        }
    }
    match &spans.launch {
        Some(launch) => check_launch(table, launch, &seen, &at),
        None => Ok(()),
    }
}

/// Refuse a `[launch]` the renderer could not write whole: a provider the
/// table does not name, a tier with no model on its provider, an effort off
/// the list, a provider's route that names a provider, and an agent a kind
/// lists or a hand's template given a provider of its own.
fn check_launch(
    table: &Table,
    launch: &LaunchSpan,
    listed: &BTreeMap<&str, &str>,
    at: &dyn Fn(usize, String) -> Result<(), String>,
) -> Result<(), String> {
    let named = |provider: &Spanned<String>, what: &str| {
        if table.providers.contains_key(provider.get_ref()) {
            Ok(())
        } else {
            at(
                provider.span().start,
                format!(
                    "{what} names {}, a provider the table does not name",
                    provider.get_ref()
                ),
            )
        }
    };
    let effort = |route: &RouteSpan, provider: Option<&str>| match &route.effort {
        Some(effort) if !policy::EFFORTS.contains(&effort.get_ref().as_str()) => at(
            effort.span().start,
            format!(
                "effort {:?} is not one of {}",
                effort.get_ref(),
                policy::EFFORTS.join(", ")
            ),
        ),
        Some(effort) => {
            let model = provider.and_then(|provider| {
                policy::resolve::model_at(table, *route.tier.get_ref(), provider)
            });
            match model {
                Some(model) if policy::carries_effort(&model.id) => at(
                    effort.span().start,
                    format!(
                        "effort {:?} cannot be given to {}, whose id names its effort",
                        effort.get_ref(),
                        model.id
                    ),
                ),
                _ => Ok(()),
            }
        }
        None => Ok(()),
    };
    let holds = |route: &RouteSpan, provider: &str, what: &str| {
        let class = *route.tier.get_ref();
        if policy::resolve::model_at(table, class, provider).is_some() {
            Ok(())
        } else {
            at(
                route.tier.span().start,
                format!("{what} takes the {class:?} tier, which has no model on {provider}"),
            )
        }
    };
    for (provider, route) in &launch.providers {
        named(provider, "[launch.providers]")?;
        let what = format!("the launch route of {}", provider.get_ref());
        if let Some(own) = &route.get_ref().provider {
            return at(
                own.span().start,
                format!("{what} names a provider; a provider's route is on itself"),
            );
        }
        holds(route.get_ref(), provider.get_ref(), &what)?;
        effort(route.get_ref(), Some(provider.get_ref()))?;
    }
    // Where an agent's route names no provider it is on the launch provider:
    // `[launch] provider`, else the research kind's tie. The city's own
    // provider, the last resort, is not the table's to know, so a route on it
    // is checked when the fragment is rendered.
    let research_tie = table
        .kinds
        .get("research")
        .and_then(|entry| entry.provider.as_deref());
    if let Some(provider) = &launch.provider {
        named(provider, "[launch] provider")?;
        let name = provider.get_ref().as_str();
        let starts = launch.providers.keys().any(|key| key.get_ref() == name)
            || policy::resolve::tier_of(table, "research")
                .is_ok_and(|(tier, _, _)| policy::resolve::model_at(table, tier, name).is_some());
        if !starts {
            return at(
                provider.span().start,
                format!(
                    "[launch] provider names {name}, which has neither a launch route nor a \
                     model at the research tier"
                ),
            );
        }
    }
    let overlap = |a: &str, b: &str| policy::matches_role(a, b) || policy::matches_role(b, a);
    let keys: Vec<&str> = launch
        .agents
        .keys()
        .map(|key| key.get_ref().as_str())
        .collect();
    for (role, route) in &launch.agents {
        let name = role.get_ref().as_str();
        let what = format!("the launch route of {name}");
        if let Some((listed_role, kind)) = listed.iter().find(|(listed, _)| overlap(listed, name)) {
            return at(
                role.span().start,
                format!("{name} matches role {listed_role} of kind {kind}, which gives its route"),
            );
        }
        if let Some(other) = keys
            .iter()
            .find(|other| **other != name && overlap(other, name))
        {
            return at(
                role.span().start,
                format!("{name} and {other} in [launch.agents] can name one agent"),
            );
        }
        if table.providers.contains_key(name) {
            return at(
                role.span().start,
                format!(
                    "{name} is Gas City's agent for a provider, which starts on its \
                     [launch.providers] route"
                ),
            );
        }
        let on = if let Some(provider) = &route.get_ref().provider {
            if policy::is_hand_template(name) {
                return at(
                    provider.span().start,
                    format!("{what} names a provider; a hand's template keeps its own"),
                );
            }
            named(provider, &what)?;
            Some(provider.get_ref().as_str())
        } else if policy::is_hand_template(name) {
            Some(policy::hand_base(name))
        } else {
            launch
                .provider
                .as_ref()
                .map(|provider| provider.get_ref().as_str())
                .or(research_tie)
        };
        if let Some(provider) = on {
            holds(route.get_ref(), provider, &what)?;
        }
        effort(route.get_ref(), on)?;
    }
    Ok(())
}

/// The offset of the first line that writes `groups` or a `[groups.*]` table.
fn groups_line(text: &str) -> usize {
    header_line(text, "groups")
}

/// The offset of the first line that writes `key` or a `[key.*]` table.
fn header_line(text: &str, key: &str) -> usize {
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        if line.trim_start().trim_start_matches('[').starts_with(key) {
            return offset;
        }
        offset += line.len();
    }
    0
}

/// A meter's provider: its name before the first `:`, or the whole name.
pub fn provider_of(meter: &str) -> &str {
    meter
        .split_once(':')
        .map_or(meter, |(provider, _)| provider)
}

impl Table {
    /// Resolve persistence against the city, preserving absolute paths.
    pub fn dir(&self, city: &Path) -> PathBuf {
        city.join(&self.dir)
    }

    /// The model the table holds under exactly this id.
    pub fn model(&self, id: &str) -> Option<Model> {
        self.find_model(|held| held == id)
    }

    /// The model an id names where the table need not have written it: a
    /// harness's record, a setting or the configuration may hold either form
    /// of an id, with the long window's suffix or without. The table's own
    /// form is taken first. The model returned carries the table's id.
    pub fn model_named(&self, id: &str) -> Option<Model> {
        self.model(id)
            .or_else(|| self.find_model(|held| same_model(held, id)))
    }

    fn find_model(&self, holds: impl Fn(&str) -> bool) -> Option<Model> {
        self.classes.iter().find_map(|(&class, providers)| {
            providers.iter().find_map(|(provider, model)| {
                holds(&model.id).then(|| Model {
                    id: model.id.clone(),
                    name: model.name.clone(),
                    provider: provider.clone(),
                    class,
                })
            })
        })
    }

    /// Whether a class names a model of `provider`. A provider with none, as
    /// Gemini, whose capacity is the operator's first, is a meter the card
    /// shows and nothing else: no route reaches it, so it has no harness to
    /// prove pairs on and no room for the city's work.
    pub fn has_models(&self, provider: &str) -> bool {
        self.classes
            .values()
            .any(|models| models.contains_key(provider))
    }

    /// The shape the table is in: the new shape is marked by `[policy]`.
    pub fn shape(&self) -> Shape {
        if self.policy.is_some() {
            Shape::Policy
        } else {
            Shape::Groups
        }
    }

    pub fn group_of_role(&self, role: &str) -> Option<&str> {
        self.groups.iter().find_map(|(name, group)| {
            group
                .roles
                .iter()
                .any(|value| value == role)
                .then_some(name.as_str())
        })
    }
}
