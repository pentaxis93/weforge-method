//! The routes fragment of a table in the new shape: what every session of a
//! provider is given at its start, and one entry for each agent the live
//! listing shows, each at its kind's tier.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::capacity::routes::{self, State};
use crate::capacity::table::{Shape, Table};

use super::resolve::{Move, Resolved, resolve_with};
use super::{HAND, SHORT_NAMES, codex_policy_settings, matches_role, quote, tier_name};

/// The pack's provider for a hand, which Gas City lists a hand's session on.
pub(super) const HAND_PROVIDER: &str = "hand";

/// The provider the hand's agent is written on: the `hand` provider's base,
/// whose launcher starts a hand in Claude Code.
pub(super) const HAND_BASE: &str = "claude";

/// The providers whose sections the fragment writes, and so declares: Gas
/// City 1.5.1 merges an included file's provider into one `city.toml`
/// declares field by field and drops its `option_defaults`, so the fragment
/// declares these itself and `city.toml` gives its own settings for them as
/// `[[patches.providers]]`, which apply after the files are merged.
pub const DECLARED: [&str; 2] = ["claude", "codex"];

/// The providers of `table` that the fragment declares.
pub fn declared(table: &Table) -> Vec<&'static str> {
    DECLARED
        .into_iter()
        .filter(|name| table.providers.contains_key(*name))
        .collect()
}

/// A provider the fragment gives a floor that the configuration Gas City
/// resolved does not give it, so that an agent the fragment does not name
/// starts on the configuration's model and effort instead. `none` stands for
/// a value the configuration lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gap {
    pub provider: String,
    pub floor: (String, String),
    pub given: (String, String),
}

/// Each provider section of `fragment` (its text) whose `option_defaults`
/// the configuration (`gc config show --json`) does not give its provider.
/// A fragment or a configuration that cannot be parsed has none.
pub fn floor_gaps(fragment: &str, config: &str) -> Vec<Gap> {
    let (Ok(fragment), Ok(config)) = (
        toml::from_str::<toml::Table>(fragment),
        serde_json::from_str::<Value>(config),
    ) else {
        return Vec::new();
    };
    let sections = fragment.get("providers").and_then(toml::Value::as_table);
    let mut gaps = Vec::new();
    for (name, section) in sections.into_iter().flatten() {
        let Some(floor) = section
            .get("option_defaults")
            .and_then(toml::Value::as_table)
        else {
            continue;
        };
        let given = config
            .pointer(&format!("/config/Providers/{name}/OptionDefaults"))
            .and_then(Value::as_object);
        let pair = |read: &dyn Fn(&str) -> Option<String>| {
            let value = |key: &str| read(key).unwrap_or_else(|| "none".to_owned());
            (value("model"), value("effort"))
        };
        let floor = pair(&|key| floor.get(key)?.as_str().map(str::to_owned));
        let given = pair(&|key| given?.get(key)?.as_str().map(str::to_owned));
        if floor != given {
            gaps.push(Gap {
                provider: name.clone(),
                floor,
                given,
            });
        }
    }
    gaps
}

/// The resolved configuration, as the fragment reads it: the city's own
/// provider and the providers the configuration has. An entry naming a
/// provider is written only for one the configuration has or the fragment
/// declares, since a patch naming an absent provider is an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Providers {
    /// The provider `[workspace] provider` names, which Gas City gives an
    /// agent that names none.
    pub workspace: String,
    /// The configuration's providers, by name.
    pub names: BTreeSet<String>,
}

impl Providers {
    pub fn new<'a>(workspace: &str, names: impl IntoIterator<Item = &'a str>) -> Self {
        Self {
            workspace: workspace.to_owned(),
            names: names.into_iter().map(str::to_owned).collect(),
        }
    }

    /// Read the providers from `gc config show --json`, whose
    /// `.config.Providers` is a map keyed by the provider's name.
    pub fn from_config(workspace: &str, json: &str) -> Result<Self, String> {
        let value: Value = serde_json::from_str(json)
            .map_err(|error| format!("gc config show --json is not JSON: {error}"))?;
        let providers = value
            .get("config")
            .and_then(|config| config.get("Providers"))
            .and_then(Value::as_object)
            .ok_or("gc config show --json holds no .config.Providers")?;
        Ok(Self::new(workspace, providers.keys().map(String::as_str)))
    }

    /// These providers and those the fragment for `table` declares.
    fn declaring(&self, table: &Table) -> Self {
        let mut names = self.names.clone();
        names.extend(declared(table).into_iter().map(str::to_owned));
        Self {
            workspace: self.workspace.clone(),
            names,
        }
    }
}

/// One `[[patches.agent]]` entry of the fragment, in the order it is written:
/// the agents it reaches and what it gives them. A later entry that reaches
/// an agent stands over an earlier one.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Patch {
    /// None for a city-scoped agent, `*` for every rig, else the rig's name.
    rig: Option<String>,
    /// The agent's name, with its rig removed for a rig-scoped agent.
    name: String,
    provider: String,
    model: String,
    effort: String,
}

impl Patch {
    fn reaches(&self, qualified: &str) -> bool {
        match (qualified.split_once('/'), &self.rig) {
            (Some((rig, name)), Some(patched)) => {
                (patched == "*" || patched == rig) && self.name == name
            }
            (None, None) => self.name == qualified,
            _ => false,
        }
    }
}

/// The fragment for `table`.
///
/// In a table of today's shape this is what the route tool renders from its
/// state alone. In the new shape it is the header, the provider sections, and
/// one entry for each agent in `agents` (qualified names, as the live listing
/// gives them), each at its kind's tier. A kind that cannot be resolved is an
/// error: the fragment names no agent at a model it was not given.
pub fn render(
    table: &Table,
    state: &State,
    agents: &[String],
    providers: &Providers,
) -> Result<String, String> {
    if table.shape() == Shape::Groups {
        return Ok(routes::render(table, state));
    }
    build(table, state, agents, providers).map(|(text, _)| text)
}

fn build(
    table: &Table,
    state: &State,
    agents: &[String],
    providers: &Providers,
) -> Result<(String, Vec<Patch>), String> {
    let mut text = "# weforge-policy apply writes this file; city.toml includes it.\n".to_owned();
    let mut patches = Vec::new();
    let providers = &providers.declaring(table);
    sections(table, providers, &mut text)?;
    entries(table, providers, agents, &mut text, &mut patches)?;
    assigned(table, state, providers, agents, &mut text, &mut patches)?;
    proved(table, state, providers, agents, &mut text, &mut patches)?;
    Ok((text, patches))
}

/// What each agent of the listing runs at once the fragment for `table` is
/// loaded, as the `applied` line of the resolver's file holds it: the
/// agent's qualified name, its provider, model and effort after every
/// entry of the fragment that reaches it, the standing assignment and the
/// open proofs over the kind's tier, in the order the fragment writes them.
/// A table of today's shape has none.
pub fn applied(
    table: &Table,
    state: &State,
    agents: &[String],
    providers: &Providers,
) -> Result<Vec<Value>, String> {
    if table.shape() == Shape::Groups {
        return Ok(Vec::new());
    }
    let (_, patches) = build(table, state, agents, providers)?;
    Ok(agents
        .iter()
        .filter_map(|qualified| {
            let last = patches
                .iter()
                .rev()
                .find(|patch| patch.reaches(qualified))?;
            Some(json!({
                "agent": qualified, "provider": last.provider,
                "model": last.model, "effort": last.effort,
            }))
        })
        .collect())
}

fn resolve(
    table: &Table,
    providers: &Providers,
    kind: &str,
    provider: Option<&str>,
    moved: Option<Move>,
) -> Result<Resolved, String> {
    resolve_with(
        table,
        || Ok(providers.workspace.clone()),
        kind,
        provider,
        moved,
    )
}

/// What every session of a provider is given at its start, in the section
/// that declares the provider on Gas City's own.
fn sections(table: &Table, providers: &Providers, text: &mut String) -> Result<(), String> {
    let policy = table.policy.as_ref().expect("a table of the new shape");
    let mut patches = String::new();
    for name in declared(table) {
        let floor = resolve(table, providers, "research", Some(name), None)?;
        match name {
            "claude" => {
                text.push_str(&format!(
                    "\n[providers.claude]\nbase = \"builtin:claude\"\noption_defaults = {{ model = {}, effort = {} }}\n\n[providers.claude.env]\n",
                    quote(&floor.model),
                    quote(&floor.effort)
                ));
                let mut env = vec![
                    ("CLAUDE_CODE_SUBAGENT_MODEL".to_owned(), floor.model.clone()),
                    (
                        "CLAUDE_CODE_SUBAGENT_EFFORT".to_owned(),
                        floor.effort.clone(),
                    ),
                ];
                for (class, short) in SHORT_NAMES {
                    if let Some(model) = super::resolve::model_at(table, class, name) {
                        env.push((
                            format!("ANTHROPIC_DEFAULT_{}_MODEL", short.to_uppercase()),
                            model.id.clone(),
                        ));
                    }
                }
                if policy.speed == "standard" {
                    env.push(("CLAUDE_CODE_DISABLE_FAST_MODE".to_owned(), "1".to_owned()));
                }
                if policy.second == "none" {
                    env.push((
                        "CLAUDE_CODE_DISABLE_ADVISOR_TOOL".to_owned(),
                        "1".to_owned(),
                    ));
                }
                for (key, value) in env {
                    text.push_str(&format!("{key} = {}\n", quote(&value)));
                }
            }
            "codex" => {
                text.push_str(&format!(
                    "\n[providers.codex]\nbase = \"builtin:codex\"\noption_defaults = {{ model = {}, effort = {} }}\n",
                    quote(&floor.model),
                    quote(&floor.effort)
                ));
                let mut args = vec![
                    format!("agents.default_subagent_model={}", floor.model),
                    format!("agents.default_subagent_reasoning_effort={}", floor.effort),
                ];
                if policy.speed == "standard" {
                    args.push("features.fast_mode=false".to_owned());
                }
                args.extend(codex_policy_settings());
                let args: Vec<String> = std::iter::once(quote("--dangerously-bypass-hook-trust"))
                    .chain(args.iter().flat_map(|arg| [quote("-c"), quote(arg)]))
                    .collect();
                patches.push_str(&format!(
                    "\n[[patches.providers]]\nname = \"codex\"\nargs_append = [{}]\n",
                    args.join(", ")
                ));
            }
            _ => {}
        }
    }
    text.push_str(&patches);
    Ok(())
}

/// One entry for each agent: a city-scoped agent by its qualified name, a
/// rig-scoped agent once, for every rig, by its name with the rig removed.
fn entries(
    table: &Table,
    providers: &Providers,
    agents: &[String],
    text: &mut String,
    patches: &mut Vec<Patch>,
) -> Result<(), String> {
    let keys: BTreeSet<(bool, &str)> = agents
        .iter()
        .map(|qualified| match qualified.split_once('/') {
            Some((_, name)) => (true, name),
            None => (false, qualified.as_str()),
        })
        .collect();
    for (in_rig, name) in keys {
        let (kind, resolved) = if name == HAND {
            // A hand's kind is its charge's, so its agent runs at the
            // research tier and names no provider, which keeps the pack's
            // `hand` provider and its launcher.
            (
                "research",
                resolve(table, providers, "research", Some(HAND_BASE), None)?,
            )
        } else if let Some(provider) = provider_agent(table, providers, name) {
            // Gas City's agent for a provider runs that provider at the
            // research tier; one the table names no model on keeps Gas City's
            // own, and no entry is written for it.
            if !policed(table, provider)? {
                continue;
            }
            (
                "research",
                resolve(table, providers, "research", Some(provider), None)?,
            )
        } else {
            let kind = kind_of(table, name);
            (kind, resolve(table, providers, kind, None, None)?)
        };
        text.push_str(&format!(
            "\n# {kind} {}\n[[patches.agent]]\n",
            tier_name(resolved.tier)
        ));
        if in_rig {
            text.push_str("rig = \"*\"\n");
        }
        text.push_str(&format!("name = {}\n", quote(name)));
        if name != HAND {
            text.push_str(&format!("provider = {}\n", quote(&resolved.provider)));
        }
        text.push_str(&format!(
            "option_defaults = {{ model = {}, effort = {} }}\n",
            quote(&resolved.model),
            quote(&resolved.effort)
        ));
        patches.push(Patch {
            rig: in_rig.then(|| "*".to_owned()),
            name: name.to_owned(),
            provider: resolved.provider,
            model: resolved.model,
            effort: resolved.effort,
        });
    }
    Ok(())
}

/// The agents the listing shows that run `kind`, by name with the rig
/// removed: those of the rig named, or the city's when `rig` is `None`. A
/// provider's own agent is never one, as it keeps its provider.
fn agents_of<'a>(
    table: &Table,
    providers: &Providers,
    agents: &'a [String],
    kind: &str,
    rig: Option<&str>,
) -> BTreeSet<&'a str> {
    agents
        .iter()
        .filter_map(|qualified| match (qualified.split_once('/'), rig) {
            (Some((agent_rig, name)), Some(wanted)) => (agent_rig == wanted).then_some(name),
            (None, None) => Some(qualified.as_str()),
            _ => None,
        })
        .filter(|name| {
            *name != HAND
                && provider_agent(table, providers, name).is_none()
                && kind_of(table, name) == kind
        })
        .collect()
}

/// The provider whose own agent `name` is: Gas City adds an agent named for
/// each provider of the configuration, at the city and in every rig, unless
/// the city names one so itself (`internal/config/config.go`,
/// `InjectImplicitAgents`), so that `gc session new <rig>/codex` starts Codex.
/// It keeps that provider, where no kind lists it as a role.
pub fn provider_agent<'a>(table: &Table, providers: &Providers, name: &'a str) -> Option<&'a str> {
    (providers.names.contains(name)
        && !table
            .kinds
            .values()
            .flat_map(|entry| &entry.roles)
            .any(|role| matches_role(role, name)))
    .then_some(name)
}

/// Whether the table names a model on `provider` at the research tier, which
/// a provider's own agent runs at.
pub fn policed(table: &Table, provider: &str) -> Result<bool, String> {
    let (tier, _, _) = super::resolve::tier_of(table, "research")?;
    Ok(super::resolve::model_at(table, tier, provider).is_some())
}

/// One entry for an agent at a model the route tool chose, after the entries
/// the table's kinds gave.
fn entry(text: &mut String, patches: &mut Vec<Patch>, label: &str, patch: Patch) {
    text.push_str(&format!("\n# {label}\n[[patches.agent]]\n"));
    if let Some(rig) = &patch.rig {
        text.push_str(&format!("rig = {}\n", quote(rig)));
    }
    text.push_str(&format!(
        "name = {}\nprovider = {}\noption_defaults = {{ model = {}, effort = {} }}\n",
        quote(&patch.name),
        quote(&patch.provider),
        quote(&patch.model),
        quote(&patch.effort)
    ));
    patches.push(patch);
}

/// The entries of each rig's, and the city's, standing assignment: each convoy
/// kind's agents on the provider it was assigned, at the kind's tier. A
/// provider neither the configuration has nor the fragment declares is left
/// out, since a patch naming an absent provider is an error.
fn assigned(
    table: &Table,
    state: &State,
    providers: &Providers,
    agents: &[String],
    text: &mut String,
    patches: &mut Vec<Patch>,
) -> Result<(), String> {
    for (scope, assignment) in &state.assignments {
        for kind in routes::CONVOY_KINDS {
            let Some(provider) = assignment.provider_of(kind) else {
                continue;
            };
            if !providers.names.contains(provider) {
                continue;
            }
            let resolved = resolve(
                table,
                providers,
                kind,
                Some(provider),
                assignment.moves.get(kind).copied(),
            )?;
            let rig = (scope != "city").then_some(scope.as_str());
            for name in agents_of(table, providers, agents, kind, rig) {
                entry(
                    text,
                    patches,
                    &format!("assigned {scope} {kind} {}", tier_name(resolved.tier)),
                    Patch {
                        rig: rig.map(str::to_owned),
                        name: name.to_owned(),
                        provider: resolved.provider.clone(),
                        model: resolved.model.clone(),
                        effort: resolved.effort.clone(),
                    },
                );
            }
        }
    }
    Ok(())
}

/// The entries of each open proof: the kinds' agents at the proof's models, in
/// the proof's rig alone, or the city's for upkeep's.
fn proved(
    table: &Table,
    state: &State,
    providers: &Providers,
    agents: &[String],
    text: &mut String,
    patches: &mut Vec<Patch>,
) -> Result<(), String> {
    for (task, proof) in &state.proofs {
        for (name, id) in &proof.pairs {
            let Some(kind) = routes::kind_of_name(name) else {
                continue;
            };
            let Some(model) = table.model(id) else {
                continue;
            };
            if !providers.names.contains(&model.provider) {
                continue;
            }
            let effort = super::resolve::model_at(table, model.class, &model.provider)
                .and_then(|named| named.effort.as_deref())
                .ok_or_else(|| {
                    format!(
                        "the {} class for {} names no effort",
                        tier_name(model.class),
                        model.provider
                    )
                })?;
            let rig = (proof.rig != "city").then_some(proof.rig.as_str());
            for agent in agents_of(table, providers, agents, kind, rig) {
                entry(
                    text,
                    patches,
                    &format!("proof {} {kind}", quote(task)),
                    Patch {
                        rig: rig.map(str::to_owned),
                        name: agent.to_owned(),
                        provider: model.provider.clone(),
                        model: model.id.clone(),
                        effort: effort.to_owned(),
                    },
                );
            }
        }
    }
    Ok(())
}

/// The kind that lists a role matching the agent, else research.
fn kind_of<'a>(table: &'a Table, name: &str) -> &'a str {
    table
        .kinds
        .iter()
        .find(|(_, entry)| entry.roles.iter().any(|role| matches_role(role, name)))
        .map_or("research", |(kind, _)| kind.as_str())
}
