//! The routes fragment for a city's table: what every session of a
//! provider is given at its start, and one entry for each agent the live
//! listing shows, each at its kind's tier.

use std::collections::BTreeSet;

use serde_json::{Value, json};

use crate::capacity::routes::{self, State};
use crate::capacity::table::Table;

use super::resolve::{
    Move, Resolved, Start, launch_default, launch_provider, launch_route, resolve_with,
};
use super::{
    SHORT_NAMES, carries_effort, codex_policy_args, hand_base, is_control_dispatcher,
    is_hand_template, matches_role, quote, tier_name,
};

/// The pack's provider for a hand, which Gas City lists a hand's session on.
pub(super) const HAND_PROVIDER: &str = "hand";
pub(super) const CODEX_HAND_PROVIDER: &str = "hand-codex";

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

/// An agent of the configuration whose provider cannot run its model: the
/// table names the model under another provider than the harness the agent's
/// provider rests on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mismatch {
    /// The agent, as `<rig>/<name>` or, at the city, `<name>`.
    pub agent: String,
    pub provider: String,
    /// The builtin the provider rests on, through its bases.
    pub harness: String,
    pub model: String,
    /// The provider the table names the model under.
    pub owner: String,
}

impl std::fmt::Display for Mismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} would start provider {} ({}) on model {}, which the table names under {}",
            self.agent, self.provider, self.harness, self.model, self.owner
        )
    }
}

/// Each agent of the configuration (`gc config show --json`) whose model,
/// after its provider's defaults through every base and its own, is one the
/// table names under another provider than the builtin its provider rests
/// on. Such an agent cannot start, as when a city's patch leaves an agent on
/// Codex and the fragment gives it a Claude model. A model the table does not
/// name is not judged. A configuration that cannot be parsed has none.
pub fn mismatches(table: &Table, config: &str) -> Vec<Mismatch> {
    let Ok(value) = serde_json::from_str::<Value>(config) else {
        return Vec::new();
    };
    let Some(config) = value.get("config") else {
        return Vec::new();
    };
    let empty = serde_json::Map::new();
    let specs = config
        .get("Providers")
        .and_then(Value::as_object)
        .unwrap_or(&empty);
    let workspace = config
        .pointer("/Workspace/Provider")
        .and_then(Value::as_str)
        .unwrap_or_default();
    // The builtin a provider rests on and its defaults, its bases' first.
    let resolve = |provider: &str| -> (String, serde_json::Map<String, Value>) {
        let mut chain = Vec::new();
        let mut name = provider.to_owned();
        let harness = loop {
            if chain.contains(&name) || chain.len() > 16 {
                break name;
            }
            chain.push(name.clone());
            let base = specs
                .get(&name)
                .and_then(|spec| spec.get("Base"))
                .and_then(Value::as_str)
                .unwrap_or_default();
            if let Some(builtin) = base.strip_prefix("builtin:") {
                break builtin.to_owned();
            }
            if base.is_empty() {
                break name;
            }
            // A base the configuration does not list is a builtin named
            // without its prefix.
            if !specs.contains_key(base) {
                break base.to_owned();
            }
            name = base.to_owned();
        };
        let mut defaults = serde_json::Map::new();
        for name in chain.iter().rev() {
            let own = specs
                .get(name)
                .and_then(|spec| spec.get("OptionDefaults"))
                .and_then(Value::as_object);
            for (key, value) in own.into_iter().flatten() {
                defaults.insert(key.clone(), value.clone());
            }
        }
        (harness, defaults)
    };
    let agents = config.get("Agents").and_then(Value::as_array);
    let mut found = Vec::new();
    for agent in agents.into_iter().flatten() {
        let field = |key: &str| agent.get(key).and_then(Value::as_str).unwrap_or_default();
        if is_control_dispatcher(field("Name")) {
            continue;
        }
        let provider = match field("Provider") {
            "" => workspace,
            named => named,
        };
        let (harness, mut defaults) = resolve(provider);
        let own = agent.get("OptionDefaults").and_then(Value::as_object);
        for (key, value) in own.into_iter().flatten() {
            defaults.insert(key.clone(), value.clone());
        }
        let Some(model) = defaults.get("model").and_then(Value::as_str) else {
            continue;
        };
        let Some(named) = table.model_named(model) else {
            continue;
        };
        if named.provider != harness {
            let name = match field("Dir") {
                "" => field("Name").to_owned(),
                dir => format!("{dir}/{}", field("Name")),
            };
            found.push(Mismatch {
                agent: name,
                provider: provider.to_owned(),
                harness,
                model: model.to_owned(),
                owner: named.provider,
            });
        }
    }
    found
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

/// The fragment for `table`: the header, the provider sections, and one entry
/// for each agent in `agents` (qualified names, as the live listing gives
/// them) that runs a model, each at its kind's tier. A kind that cannot be
/// resolved is an error: the fragment names no agent at a model it was not
/// given.
pub fn render(
    table: &Table,
    state: &State,
    agents: &[String],
    providers: &Providers,
) -> Result<String, String> {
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
    let agents: Vec<String> = agents
        .iter()
        .filter(|agent| !is_control_dispatcher(agent))
        .cloned()
        .collect();
    sections(table, providers, &mut text)?;
    entries(table, providers, &agents, &mut text, &mut patches)?;
    assigned(table, state, providers, &agents, &mut text, &mut patches)?;
    proved(table, state, providers, &agents, &mut text, &mut patches)?;
    Ok((text, patches))
}

/// What each agent of the listing runs at once the fragment for `table` is
/// loaded, as the `applied` line of the resolver's file holds it: the
/// agent's qualified name, its provider, model and effort after every
/// entry of the fragment that reaches it, the standing assignment and the
/// open proofs over the kind's tier, in the order the fragment writes them.
pub fn applied(
    table: &Table,
    state: &State,
    agents: &[String],
    providers: &Providers,
) -> Result<Vec<Value>, String> {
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

/// Whether an agent of one of `kinds`, in `rig` or at the city where `rig` is
/// `None`, runs on `provider` once the fragment for `state` is loaded.
pub fn runs_on(
    table: &Table,
    state: &State,
    agents: &[String],
    providers: &Providers,
    rig: Option<&str>,
    kinds: &[&str],
    provider: &str,
) -> Result<bool, String> {
    let (_, patches) = build(table, state, agents, providers)?;
    let providers = providers.declaring(table);
    Ok(kinds
        .iter()
        .flat_map(|kind| agents_of(table, &providers, agents, kind, rig))
        .any(|name| {
            let qualified = rig.map_or_else(|| name.to_owned(), |rig| format!("{rig}/{name}"));
            let last = patches.iter().rev().find(|patch| patch.reaches(&qualified));
            last.is_some_and(|patch| patch.provider == provider)
        }))
}

/// Each provider's research floor, which the agents its sessions start are
/// held to, and its launch default, which an agent the `applied` line does
/// not name starts on: `{"floors": {provider: {model, effort}}, "launch":
/// {...}}`, for each provider of the configuration or the fragment that the
/// table names a model on.
pub fn starts(table: &Table, providers: &Providers) -> Result<Value, String> {
    let providers = providers.declaring(table);
    let mut floors = serde_json::Map::new();
    let mut launch = serde_json::Map::new();
    for name in &providers.names {
        if !table.providers.contains_key(name) || !policed(table, name)? {
            continue;
        }
        if let Ok(floor) = resolve(table, &providers, "research", Some(name), None) {
            floors.insert(
                name.clone(),
                json!({"model": floor.model, "effort": floor.effort}),
            );
        }
        let start = launch_default(table, name)?;
        launch.insert(
            name.clone(),
            json!({"model": start.model, "effort": start.effort}),
        );
    }
    Ok(json!({"floors": floors, "launch": launch}))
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
    let policy = &table.policy;
    let mut patches = String::new();
    for name in declared(table) {
        let floor = resolve(table, providers, "research", Some(name), None)?;
        let start = super::resolve::launch_default(table, name)?;
        match name {
            "claude" => {
                text.push_str(&format!(
                    "\n[providers.claude]\nbase = \"builtin:claude\"\n{}\n\n[providers.claude.env]\n",
                    option_defaults(&start.model, &start.effort)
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
                    "\n[providers.codex]\nbase = \"builtin:codex\"\n{}\n",
                    option_defaults(&start.model, &start.effort)
                ));
                let args: Vec<String> = codex_policy_args(policy, &floor)
                    .iter()
                    .map(|arg| quote(arg))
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
/// Every entry names its provider beside its model, so that no file Gas City
/// merges first can leave an agent on a model its provider cannot run.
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
        let Some(Route {
            label,
            start,
            written,
        }) = route_of(table, providers, name)?
        else {
            continue;
        };
        text.push_str(&format!(
            "\n# {label} {}\n[[patches.agent]]\n",
            tier_name(start.tier)
        ));
        if in_rig || shared(agents, name) {
            text.push_str("rig = \"*\"\n");
        }
        text.push_str(&format!("name = {}\n", quote(name)));
        if let Some(provider) = &written {
            text.push_str(&format!("provider = {}\n", quote(provider)));
        }
        text.push_str(&option_defaults(&start.model, &start.effort));
        text.push('\n');
        patches.push(Patch {
            rig: in_rig.then(|| "*".to_owned()),
            name: name.to_owned(),
            provider: start.provider,
            model: start.model,
            effort: start.effort,
        });
    }
    Ok(())
}

/// Whether a city agent `name` shares its name with an agent a pack binds, as
/// a city's own Mayor does with the pack's. Gas City applies a city patch of a
/// bare name to the first agent so named, and a pack's agents come first, so
/// only a patch of every rig reaches the city's own.
fn shared(agents: &[String], name: &str) -> bool {
    !name.contains('.')
        && agents.iter().any(|other| {
            !other.contains('/') && other.rsplit_once('.').is_some_and(|(_, bare)| bare == name)
        })
}

/// What the fragment gives one agent.
struct Route {
    /// The label of its entry: its kind, or `launch`.
    label: &'static str,
    start: Start,
    /// The provider its entry names.
    written: Option<String>,
}

/// What the fragment gives an agent, named with its rig removed: a label for
/// its entry, where it starts, and the provider the entry names, which is a
/// hand template's own and else the start's. None where it gets no entry.
///
/// A hand takes its kind from its charge, so its template starts on its
/// provider's launch default until the launcher applies the kind. Gas City's
/// agent for a provider keeps that provider, at its launch default, and has
/// no entry where the table names no model it could start on. A role a kind
/// lists runs at the kind's tier. An agent no kind lists starts on its route
/// in `[launch.agents]`, else on the launch provider's launch default.
fn route_of(table: &Table, providers: &Providers, name: &str) -> Result<Option<Route>, String> {
    if super::new_hand_template(name) {
        return Ok(None);
    }
    if is_hand_template(name) {
        let base = hand_base(name);
        if !policed(table, base)? {
            return Ok(None);
        }
        let start = match launch_route(table, name, base) {
            Some(start) => start?,
            None => launch_default(table, base)?,
        };
        let own = if base == "codex" {
            CODEX_HAND_PROVIDER
        } else {
            HAND_PROVIDER
        };
        // The pack declares the hand's providers; a configuration without
        // them, as an older pack's, names none rather than one it lacks.
        let written = providers.names.contains(own).then(|| own.to_owned());
        return Ok(Some(Route {
            label: "launch",
            start,
            written,
        }));
    }
    if let Some(provider) = provider_agent(table, providers, name) {
        // Gas City's agent for a provider keeps that provider, so a route of
        // its own in `[launch.agents]` cannot be written; the table refuses
        // one for a provider it names, and this one for a provider only the
        // configuration has.
        if launch_route(table, name, provider).is_some() {
            return Err(format!(
                "[launch.agents] names {name}, Gas City's agent for provider {provider}, \
                 which starts on that provider's launch default"
            ));
        }
        if !policed(table, provider)? {
            return Ok(None);
        }
        let start = launch_default(table, provider)?;
        let written = Some(start.provider.clone());
        return Ok(Some(Route {
            label: "launch",
            start,
            written,
        }));
    }
    let kind = kind_of(table, name);
    if table
        .kinds
        .get(kind)
        .is_some_and(|entry| entry.roles.iter().any(|role| matches_role(role, name)))
    {
        let resolved = resolve(table, providers, kind, None, None)?;
        let start = Start {
            provider: resolved.provider,
            tier: resolved.tier,
            model: resolved.model,
            effort: resolved.effort,
        };
        let written = Some(start.provider.clone());
        return Ok(Some(Route {
            label: kind_label(kind),
            start,
            written,
        }));
    }
    let provider = launch_provider(table, &providers.workspace);
    let start = match launch_route(table, name, &provider) {
        Some(start) => start?,
        None => launch_default(table, &provider)?,
    };
    let written = Some(start.provider.clone());
    Ok(Some(Route {
        label: "launch",
        start,
        written,
    }))
}

/// A kind's name as the `'static` label of its entry.
fn kind_label(kind: &str) -> &'static str {
    super::KINDS
        .iter()
        .find(|known| **known == kind)
        .copied()
        .unwrap_or("research")
}

/// An entry's `option_defaults`: the model, and the effort unless the
/// model's id carries its own, which Antigravity refuses `--effort` beside.
fn option_defaults(model: &str, effort: &str) -> String {
    if carries_effort(model) {
        format!("option_defaults = {{ model = {} }}", quote(model))
    } else {
        format!(
            "option_defaults = {{ model = {}, effort = {} }}",
            quote(model),
            quote(effort)
        )
    }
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
            !is_hand_template(name)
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

/// Whether the table names a model `provider`'s sessions could start on: a
/// launch route of its own, or one at the research tier.
pub fn policed(table: &Table, provider: &str) -> Result<bool, String> {
    if table.launch.providers.contains_key(provider) {
        return Ok(true);
    }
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
        "name = {}\nprovider = {}\n{}\n",
        quote(&patch.name),
        quote(&patch.provider),
        option_defaults(&patch.model, &patch.effort)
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
                        effort: model.effort.clone(),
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
