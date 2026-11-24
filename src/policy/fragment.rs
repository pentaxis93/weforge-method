//! The routes fragment of a table in the new shape: what every session of a
//! provider is given at its start, and one entry for each agent the live
//! listing shows, each at its kind's tier.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::capacity::routes::{self, State};
use crate::capacity::table::{Shape, Table};

use super::resolve::{Move, Resolved, resolve_with};
use super::{HAND, SHORT_NAMES, codex_policy_settings, matches_role, quote, tier_name};

/// The provider the hand's agent is written on: the `hand` provider's base,
/// whose launcher starts a hand in Claude Code.
const HAND_BASE: &str = "claude";

/// The resolved configuration, as the fragment reads it: the city's own
/// provider and the providers the configuration has. A provider section is
/// written only for a provider the configuration has, since a patch of an
/// absent provider is an error.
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
    let mut text = "# weforge-policy apply writes this file; city.toml includes it.\n".to_owned();
    sections(table, providers, &mut text)?;
    entries(table, providers, agents, &mut text)?;
    assigned(table, state, providers, agents, &mut text)?;
    proved(table, state, providers, agents, &mut text)?;
    Ok(text)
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

/// What every session of a provider is given at its start.
fn sections(table: &Table, providers: &Providers, text: &mut String) -> Result<(), String> {
    let policy = table.policy.as_ref().expect("a table of the new shape");
    let mut patches = String::new();
    for name in table.providers.keys() {
        if !providers.names.contains(name) {
            continue;
        }
        let floor = resolve(table, providers, "research", Some(name), None)?;
        match name.as_str() {
            "claude" => {
                text.push_str(&format!(
                    "\n[providers.claude]\noption_defaults = {{ model = {}, effort = {} }}\n\n[providers.claude.env]\n",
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
                    "\n[providers.codex]\noption_defaults = {{ model = {}, effort = {} }}\n",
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
    }
    Ok(())
}

/// The agents the listing shows that run `kind`, by name with the rig
/// removed: those of the rig named, or the city's when `rig` is `None`.
fn agents_of<'a>(
    table: &Table,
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
        .filter(|name| *name != HAND && kind_of(table, name) == kind)
        .collect()
}

/// One entry for an agent at a model the route tool chose, after the entries
/// the table's kinds gave.
fn entry(
    text: &mut String,
    label: &str,
    rig: Option<&str>,
    name: &str,
    provider: &str,
    model: &str,
    effort: &str,
) {
    text.push_str(&format!("\n# {label}\n[[patches.agent]]\n"));
    if let Some(rig) = rig {
        text.push_str(&format!("rig = {}\n", quote(rig)));
    }
    text.push_str(&format!(
        "name = {}\nprovider = {}\noption_defaults = {{ model = {}, effort = {} }}\n",
        quote(name),
        quote(provider),
        quote(model),
        quote(effort)
    ));
}

/// The entries of each rig's, and the city's, standing assignment: each convoy
/// kind's agents on the provider it was assigned, at the kind's tier. A
/// provider the configuration lacks is left out, since a patch of an absent
/// provider is an error.
fn assigned(
    table: &Table,
    state: &State,
    providers: &Providers,
    agents: &[String],
    text: &mut String,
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
            for name in agents_of(table, agents, kind, rig) {
                entry(
                    text,
                    &format!("assigned {scope} {kind} {}", tier_name(resolved.tier)),
                    rig,
                    name,
                    &resolved.provider,
                    &resolved.model,
                    &resolved.effort,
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
            for agent in agents_of(table, agents, kind, rig) {
                entry(
                    text,
                    &format!("proof {} {kind}", quote(task)),
                    rig,
                    agent,
                    &model.provider,
                    &model.id,
                    effort,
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
