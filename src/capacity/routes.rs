//! Persistent role routes and the proofs that permit a swap.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::os::fd::AsRawFd;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::Env;
use super::harness::{self, Harness};
use super::table::{Class, Model, Shape, Table, same_model};
use crate::clock::Utc;
use crate::policy::fragment::{self as policy_fragment, Providers};
use crate::process;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Show,
    /// Choose the providers a part's rig, or the city's upkeep, runs on.
    Assign {
        /// A part, or `city`.
        target: String,
        #[arg(long)]
        implement: Option<String>,
        #[arg(long)]
        review: Option<String>,
        /// The provider the city's upkeep runs on; with `city` alone.
        #[arg(long)]
        upkeep: Option<String>,
        /// `<kind>=<up|down>`, one class off the kind's tier.
        #[arg(long = "move")]
        moves: Vec<String>,
        #[arg(long)]
        reason: Option<String>,
    },
    Set {
        subject: String,
        model: String,
        #[arg(long)]
        reason: String,
        #[arg(long)]
        rig: Option<String>,
    },
    Prove {
        #[arg(long)]
        rig: String,
        #[arg(required = true)]
        pairs: Vec<String>,
    },
    #[command(group(clap::ArgGroup::new("evidence").required(true).args(["merge", "run", "proposal"])))]
    Proved {
        task: String,
        #[arg(long)]
        merge: Option<String>,
        #[arg(long)]
        run: Option<String>,
        #[arg(long)]
        proposal: Option<String>,
    },
    Failed {
        task: String,
        #[arg(long)]
        reason: String,
    },
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    #[serde(default)]
    pub city: BTreeMap<String, String>,
    #[serde(default)]
    pub roles: BTreeMap<String, String>,
    #[serde(default)]
    pub rigs: BTreeMap<String, Rig>,
    #[serde(default)]
    pub proofs: BTreeMap<String, Proof>,
    /// In the new shape: the providers each rig, or `city`, was assigned.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub assignments: BTreeMap<String, Assignment>,
}

/// What `route assign` left standing for a rig, or for the city: the provider
/// each convoy kind runs on, the part it was assigned for, and when.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub implement: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub upkeep: Option<String>,
    #[serde(default)]
    pub part: String,
    #[serde(default)]
    pub at: String,
    /// The one-tier moves the Mayor made for the kinds when assigning, which
    /// the fragment applies to the kind's tier. Absent where none was made,
    /// so an assignment without a move is written as before.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub moves: BTreeMap<String, crate::policy::resolve::Move>,
}

impl Assignment {
    /// The provider the assignment gives `kind`, where it gives one.
    pub fn provider_of(&self, kind: &str) -> Option<&str> {
        match kind {
            "implement" => self.implement.as_deref(),
            "review" => self.review.as_deref(),
            "upkeep" => self.upkeep.as_deref(),
            _ => None,
        }
    }
}

/// The convoy's kinds, which a proof and an assignment name.
pub const CONVOY_KINDS: [&str; 3] = ["implement", "review", "upkeep"];

/// The kind a proof's pair name stands for in the new shape: the name of a
/// kind, or `janitor`, which a proof of today's shape names for upkeep.
pub fn kind_of_name(name: &str) -> Option<&'static str> {
    if name == "janitor" {
        return Some("upkeep");
    }
    crate::policy::KINDS
        .iter()
        .copied()
        .find(|kind| *kind == name)
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rig {
    #[serde(default)]
    pub groups: BTreeMap<String, String>,
    #[serde(default)]
    pub roles: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Proof {
    pub rig: String,
    pub pairs: BTreeMap<String, String>,
}

/// Missing state uses the table's defaults; a damaged state is never discarded.
pub fn load(dir: &Path) -> Result<State, String> {
    match fs::read_to_string(dir.join("routes.json")) {
        Ok(text) => serde_json::from_str(&text).map_err(|_| "invalid routes state".into()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(State::default()),
        Err(_) => Err("cannot read routes state".into()),
    }
}

fn quote(text: &str) -> String {
    toml::Value::String(text.to_owned()).to_string()
}

/// Render defaults, city roles, rig overrides, then the temporary proof entries.
/// Callers must validate persisted state against the current table before use.
pub fn render(table: &Table, state: &State) -> String {
    let mut text = "# weforge-capacity route writes this file; city.toml includes it.\n".to_owned();
    let mut entry = |group: &str, role: &str, id: &str, rig: Option<&str>, proof: Option<&str>| {
        let Some(model) = table.model(id) else { return };
        let Some(effort) = table.groups[group].effort.get(&model.provider) else {
            return;
        };
        text.push_str(&format!(
            "\n# {}{}\n[[patches.agent]]\n",
            proof
                .map(|task| format!("proof {} ", quote(task)))
                .unwrap_or_default(),
            quote(group)
        ));
        if let Some(rig) = rig {
            text.push_str(&format!("rig = {}\n", quote(rig)));
        }
        text.push_str(&format!(
            "name = {}\nprovider = {}\noption_defaults = {{ model = {}, effort = {} }}\n",
            quote(role),
            quote(&model.provider),
            quote(&model.id),
            quote(effort)
        ));
    };
    for (name, group) in &table.groups {
        let model = state.city.get(name).unwrap_or(&group.default);
        for role in &group.roles {
            entry(name, role, model, Some("*"), None);
        }
    }
    for (role, model) in &state.roles {
        if let Some(group) = table.group_of_role(role) {
            entry(group, role, model, Some("*"), None);
        }
    }
    for (rig, routes) in &state.rigs {
        for (name, model) in &routes.groups {
            for role in &table.groups[name].roles {
                entry(name, role, model, Some(rig), None);
            }
        }
        for (role, model) in &routes.roles {
            if let Some(group) = table.group_of_role(role) {
                entry(group, role, model, Some(rig), None);
            }
        }
    }
    for (task, proof) in &state.proofs {
        for (name, model) in &proof.pairs {
            // The task is named beside every proof table so an abandoned entry
            // can be tied back to the warning without consulting another file.
            // The janitor's city proof targets what its group entry targets.
            for role in &table.groups[name].roles {
                entry(
                    name,
                    role,
                    model,
                    Some(if proof.rig == "city" { "*" } else { &proof.rig }),
                    Some(task),
                );
            }
        }
    }
    text
}

fn metadata<'a>(row: &'a Value, key: &str) -> Option<&'a str> {
    row.get("metadata")?.get(key)?.as_str()
}

fn created(row: &Value) -> Option<Utc> {
    Utc::parse(row.get("created_at")?.as_str()?).ok()
}

fn merge_id(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

/// A pair's standing: its newest passing proof and what differs from it now.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Standing {
    /// That proof's merge; None for the janitor's city run and for a proof
    /// at a proposal.
    pub merge: Option<String>,
    /// The proposal that proof passed at, whole; None for a merge or a run.
    pub proposal: Option<String>,
    /// What differs from that proof, in words; empty when the pair is proven.
    pub due: Vec<String>,
    /// Whether that proof recorded its harness.
    pub recorded: bool,
}

/// Every pair a passing proof names, by its newest such proof. No audit and
/// no pin is read: a pin move alone marks no pair.
pub fn standing(
    table: &Table,
    proofs: &[Value],
    harness: &BTreeMap<String, Harness>,
) -> BTreeMap<(String, String), Standing> {
    let mut pairs = BTreeMap::new();
    let mut newest = BTreeMap::new();
    for proof in proofs {
        if proof["status"] != "closed"
            || !has_label(proof, "route-proof")
            || metadata(proof, "weforge.capacity.proof.result") != Some("proved")
        {
            continue;
        }
        let Some(at) = created(proof) else { continue };
        let record =
            harness::parse(metadata(proof, "weforge.capacity.proof.harness").unwrap_or_default());
        let listed = metadata(proof, "weforge.capacity.proof.pairs").unwrap_or_default();
        for token in listed.split_whitespace() {
            let Some((name, id_effort)) = token.split_once('=') else {
                continue;
            };
            let Some((id, effort)) = id_effort.rsplit_once('@') else {
                continue;
            };
            // A proof keeps the form of the id the table had when it was
            // opened.
            let Some(model) = table.model_named(id) else {
                continue;
            };
            // Today's shape reads a pair as its group's, at the group's effort
            // and within its range; the new shape reads it as its kind's, at
            // the effort of the model's class, and the kind decides what may
            // take it in `usable`.
            let (name, current_effort, in_range, janitor) = match table.shape() {
                Shape::Groups => {
                    let Some(group) = table.groups.get(name) else {
                        continue;
                    };
                    let Some(effort) = group.effort.get(&model.provider) else {
                        continue;
                    };
                    (
                        name,
                        effort.as_str(),
                        model.class >= group.min && model.class <= group.max,
                        name == "janitor",
                    )
                }
                Shape::Policy => {
                    let Some(kind) = kind_of_name(name) else {
                        continue;
                    };
                    let Some(effort) =
                        crate::policy::resolve::model_at(table, model.class, &model.provider)
                            .and_then(|named| named.effort.as_deref())
                    else {
                        continue;
                    };
                    (kind, effort, true, kind == "upkeep")
                }
            };
            let merge = metadata(proof, "weforge.capacity.proof.merge").filter(|m| merge_id(m));
            let proposal =
                metadata(proof, "weforge.capacity.proof.proposal").filter(|p| !p.trim().is_empty());
            let run = janitor
                && metadata(proof, "weforge.capacity.proof.rig") == Some("city")
                && listed.split_whitespace().count() == 1
                && metadata(proof, "weforge.capacity.proof.run")
                    .is_some_and(|s| !s.trim().is_empty());
            if merge.is_none() && proposal.is_none() && !run {
                continue;
            }
            let key = (name.to_owned(), model.id.clone());
            if in_range && newest.get(&key).is_none_or(|old| at > *old) {
                let mut due = Vec::new();
                if effort != current_effort {
                    due.push(format!("effort {effort} to {current_effort}"));
                }
                let recorded = record.get(&model.provider);
                if let (Some(old), Some(current)) = (recorded, harness.get(&model.provider)) {
                    if old.command != current.command {
                        due.push(format!(
                            "{} harness {} to {}",
                            model.provider, old.command, current.command
                        ));
                    }
                    if old.version != current.version {
                        due.push(format!(
                            "{} version {} to {}",
                            model.provider, old.version, current.version
                        ));
                    }
                }
                pairs.insert(
                    key.clone(),
                    Standing {
                        merge: merge.map(str::to_owned),
                        proposal: proposal.filter(|_| merge.is_none()).map(str::to_owned),
                        due,
                        recorded: recorded.is_some(),
                    },
                );
                newest.insert(key, at);
            }
        }
    }
    pairs
}

/// Whether a model may take a kind, by the proofs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Usable {
    /// A passing proof holds, and nothing differs from it.
    Proven,
    /// A passing proof holds and something differs from it, in words.
    Due(Vec<String>),
    /// No passing proof names the pair.
    Unproven,
}

/// The one place the route tool, the assignment and the card ask whether a
/// model may take a kind: the pair's standing, as [`standing`] read it.
pub fn usable(
    table: &Table,
    standing: &BTreeMap<(String, String), Standing>,
    kind: &str,
    model: &str,
) -> Usable {
    if table.model(model).is_none() {
        return Usable::Unproven;
    }
    verdict(standing.get(&(kind.to_owned(), model.to_owned())))
}

/// A pair's standing as one of the three answers.
fn verdict(standing: Option<&Standing>) -> Usable {
    match standing {
        None => Usable::Unproven,
        Some(proof) if proof.due.is_empty() => Usable::Proven,
        Some(proof) => Usable::Due(proof.due.clone()),
    }
}

/// What a pair's proof says of it, in the words `show` prints: the verdict
/// the caller got, and the standing's evidence for the words around it.
fn describe(verdict: &Usable, standing: Option<&Standing>) -> String {
    let (Some(proof), Usable::Proven | Usable::Due(_)) = (standing, verdict) else {
        return "unproven".into();
    };
    let since = match (&proof.merge, &proof.proposal) {
        (Some(merge), _) => merge[..12].to_owned(),
        (None, Some(proposal)) => format!("proposal {proposal}"),
        (None, None) => "run".to_owned(),
    };
    if let Usable::Due(due) = verdict {
        format!("smoke test due: {}, since {since}", due.join(", "))
    } else {
        let note = if proof.recorded {
            ""
        } else {
            " (harness not recorded)"
        };
        format!("proven by {since}{note}")
    }
}

fn has_label(row: &Value, label: &str) -> bool {
    row["labels"]
        .as_array()
        .is_some_and(|labels| labels.iter().any(|v| v.as_str() == Some(label)))
}

fn class_name(class: Class) -> &'static str {
    match class {
        Class::Lightweight => "lightweight",
        Class::Middleweight => "middleweight",
        Class::Heavyweight => "heavyweight",
        Class::Premium => "premium",
    }
}

/// The human route listing; the card can use the same proof and state facts.
pub fn show(
    table: &Table,
    state: &State,
    proofs: &[Value],
    harness: &BTreeMap<String, Harness>,
    warnings: &[String],
) -> String {
    let standing = standing(table, proofs, harness);
    if table.shape() == Shape::Policy {
        return show_kinds(table, state, proofs, &standing, warnings);
    }
    let mut text = String::new();
    for (name, group) in &table.groups {
        let id = state.city.get(name).unwrap_or(&group.default);
        let Some(model) = table.model(id) else {
            continue;
        };
        text.push_str(&format!(
            "{name}  {id}@{} ({})  range {}..{}\n",
            group.effort[&model.provider],
            model.name,
            class_name(group.min),
            class_name(group.max)
        ));
        for models in table
            .classes
            .range(group.min..=group.max)
            .map(|(_, models)| models)
        {
            for model in models.values() {
                let id = &model.id;
                let resolved = table.model(id).expect("table model");
                let pair = standing.get(&(name.clone(), id.clone()));
                let proof = describe(&verdict(pair), pair);
                text.push_str(&format!(
                    "  {id}@{}  {proof}\n",
                    group.effort[&resolved.provider]
                ));
            }
        }
        for (role, id) in &state.roles {
            if group.roles.contains(role) {
                text.push_str(&format!("  {role}: {id} (set)\n"));
            }
        }
        for (rig, routes) in &state.rigs {
            if let Some(id) = routes.groups.get(name) {
                text.push_str(&format!("  in {rig}: {id} (set)\n"));
            }
            for (role, id) in &routes.roles {
                if group.roles.contains(role) {
                    text.push_str(&format!("  in {rig}: {id} (set, {role})\n"));
                }
            }
        }
        for proof in state.proofs.values() {
            if let Some(id) = proof.pairs.get(name) {
                text.push_str(&format!("  in {}: {id} (proof)\n", proof.rig));
            }
        }
    }
    for (task, proof) in &state.proofs {
        if proofs
            .iter()
            .any(|p| p["id"].as_str() == Some(task) && p["status"] == "closed")
        {
            text.push_str(&format!(
                "warning: proof {task} is closed and its entries remain in {}\n",
                proof.rig
            ));
        }
    }
    for warning in warnings {
        text.push_str(&format!("warning: {warning}\n"));
    }
    text
}

/// The listing of the new shape: each convoy kind with its tier, each
/// provider's model at it and the model's standing, each assignment and each
/// open proof.
fn show_kinds(
    table: &Table,
    state: &State,
    proofs: &[Value],
    standing: &BTreeMap<(String, String), Standing>,
    warnings: &[String],
) -> String {
    let mut text = String::new();
    for kind in CONVOY_KINDS {
        let Ok((tier, _, _)) = crate::policy::resolve::tier_of(table, kind) else {
            continue;
        };
        text.push_str(&format!("{kind}  {}\n", crate::policy::tier_name(tier)));
        for provider in table.providers.keys() {
            let Some(named) = crate::policy::resolve::model_at(table, tier, provider) else {
                continue;
            };
            let effort = named.effort.as_deref().unwrap_or("none");
            let key = (kind.to_owned(), named.id.clone());
            text.push_str(&format!(
                "  {}@{effort}  {}\n",
                named.id,
                describe(
                    &usable(table, standing, kind, &named.id),
                    standing.get(&key)
                )
            ));
        }
        for (scope, assignment) in &state.assignments {
            let Some(provider) = assignment.provider_of(kind) else {
                continue;
            };
            let tier = match assignment.moves.get(kind) {
                Some(direction) => {
                    match crate::policy::resolve::step(table, kind, tier, provider, *direction) {
                        Ok(moved) => moved,
                        Err(_) => continue,
                    }
                }
                None => tier,
            };
            let Some(named) = crate::policy::resolve::model_at(table, tier, provider) else {
                continue;
            };
            text.push_str(&format!(
                "  in {scope}: {}@{} (assigned)\n",
                named.id,
                named.effort.as_deref().unwrap_or("none")
            ));
        }
        for proof in state.proofs.values() {
            if let Some(id) = proof.pairs.get(kind) {
                text.push_str(&format!("  in {}: {id} (proof)\n", proof.rig));
            }
        }
    }
    for (task, proof) in &state.proofs {
        if proofs
            .iter()
            .any(|p| p["id"].as_str() == Some(task) && p["status"] == "closed")
        {
            text.push_str(&format!(
                "warning: proof {task} is closed and its entries remain in {}\n",
                proof.rig
            ));
        }
    }
    for warning in warnings {
        text.push_str(&format!("warning: {warning}\n"));
    }
    text
}

fn group_model(table: &Table, subject: &str, id: &str) -> Result<(String, Model), String> {
    let name = if table.groups.contains_key(subject) {
        subject
    } else {
        table
            .group_of_role(subject)
            .ok_or_else(|| format!("unknown group or role {subject}"))?
    };
    let group = &table.groups[name];
    let model = table
        .model(id)
        .ok_or_else(|| format!("unknown model {id}"))?;
    if model.class < group.min || model.class > group.max {
        return Err(format!("{id} is outside {name}'s range"));
    }
    if !group.effort.contains_key(&model.provider) {
        return Err(format!("{name} has no effort for {}", model.provider));
    }
    Ok((name.into(), model))
}

fn override_model(city: &Path, provider: &str) -> Result<Option<String>, String> {
    let text = fs::read_to_string(city.join("city.toml")).map_err(|_| "cannot read city.toml")?;
    let config: toml::Value = toml::from_str(&text).map_err(|_| "cannot parse city.toml")?;
    let command = config
        .get("providers")
        .and_then(|p| p.get(provider))
        .and_then(|p| p.get("resume_command"))
        .and_then(toml::Value::as_str)
        .unwrap_or_default();
    let words: Vec<_> = command
        .split_whitespace()
        .map(|s| s.trim_matches(['\'', '"']))
        .collect();
    let pinned = words.iter().enumerate().find_map(|(i, w)| {
        if *w == "--model" {
            words.get(i + 1).copied()
        } else {
            w.strip_prefix("--model=")
                .map(|s| s.trim_matches(['\'', '"']))
        }
    });
    Ok(pinned.map(str::to_owned))
}

fn override_check(city: &Path, model: &Model) -> Result<(), String> {
    if let Some(pinned) = override_model(city, &model.provider)?
        && !same_model(&pinned, &model.id)
    {
        return Err(format!(
            "{}'s command override names --model {pinned}; cannot run {}",
            model.provider, model.id
        ));
    }
    Ok(())
}

fn nonempty(value: &str, name: &str) -> Result<(), String> {
    if value.trim().is_empty() {
        Err(format!("{name} must not be empty"))
    } else {
        Ok(())
    }
}

// Use resolved identities: the TOML config dump omits import binding names.
// Wildcard city swaps need a match somewhere; rig swaps and city proofs need
// each exact target that render will publish, including every role in a group.
fn validate_targets(
    table: &Table,
    agents: &[Value],
    subjects: &[&str],
    rig: Option<&str>,
    city_proof: bool,
) -> Result<(), String> {
    for subject in subjects {
        let roles: Vec<&str> = if let Some(group) = table.groups.get(*subject) {
            group.roles.iter().map(String::as_str).collect()
        } else {
            vec![*subject]
        };
        for role in roles {
            let target = rig.map(|rig| format!("{rig}/{role}"));
            if !agents.iter().any(|agent| {
                let identity = agent["qualified_name"].as_str().unwrap_or_default();
                if let Some(target) = &target {
                    identity == target
                } else if city_proof {
                    identity == role
                } else {
                    identity.rsplit('/').next() == Some(role)
                }
            }) {
                return Err(format!(
                    "route target {} is absent from the resolved city configuration",
                    target.as_deref().unwrap_or(role)
                ));
            }
        }
    }
    Ok(())
}

fn proof_pairs(
    table: &Table,
    city: &Path,
    rig: &str,
    pairs: &[String],
) -> Result<BTreeMap<String, String>, String> {
    nonempty(rig, "rig")?;
    let mut resolved = BTreeMap::new();
    for pair in pairs {
        let (group, id) = pair.split_once('=').ok_or("use group=model for a proof")?;
        if !table.groups.contains_key(group) {
            return Err(format!("unknown group {group}"));
        }
        let (_, model) = group_model(table, group, id)?;
        override_check(city, &model)?;
        if resolved.insert(group.into(), id.into()).is_some() {
            return Err(format!("duplicate proof group {group}"));
        }
    }
    if resolved.is_empty() {
        return Err("a proof needs a pair".into());
    }
    if rig == "city" && (resolved.len() != 1 || !resolved.contains_key("janitor")) {
        return Err("only the janitor has a city proof".into());
    }
    Ok(resolved)
}

fn validate_state(table: &Table, state: &State) -> Result<(), String> {
    for (name, group) in &table.groups {
        for models in table
            .classes
            .range(group.min..=group.max)
            .map(|(_, models)| models)
        {
            for model in models.values() {
                group_model(table, name, &model.id)?;
            }
        }
    }
    for (group, id) in &state.city {
        if !table.groups.contains_key(group) {
            return Err(format!("unknown state group {group}"));
        }
        group_model(table, group, id)?;
    }
    for (role, id) in &state.roles {
        if table.group_of_role(role).is_none() {
            return Err(format!("unknown state role {role}"));
        }
        group_model(table, role, id)?;
    }
    for routes in state.rigs.values() {
        for (group, id) in &routes.groups {
            if !table.groups.contains_key(group) {
                return Err(format!("unknown state group {group}"));
            }
            group_model(table, group, id)?;
        }
        for (role, id) in &routes.roles {
            if table.group_of_role(role).is_none() {
                return Err(format!("unknown state role {role}"));
            }
            group_model(table, role, id)?;
        }
    }
    for proof in state.proofs.values() {
        nonempty(&proof.rig, "proof rig")?;
        if proof.rig == "city" && (proof.pairs.len() != 1 || !proof.pairs.contains_key("janitor")) {
            return Err("only the janitor has a city proof".into());
        }
        if proof.pairs.is_empty() {
            return Err("empty proof in state".into());
        }
        for (group, id) in &proof.pairs {
            if !table.groups.contains_key(group) {
                return Err(format!("unknown proof group {group}"));
            }
            group_model(table, group, id)?;
        }
    }
    Ok(())
}

// State is replaced by rename. A reader can take a snapshot without
// creating the directory or lock file, even before the first write.
fn writer_lock(command: &Command, dir: &Path) -> Result<Option<File>, String> {
    match command {
        Command::Show => Ok(None),
        _ => lock(dir).map(Some),
    }
}

pub(crate) fn lock(dir: &Path) -> Result<File, String> {
    lock_named(dir, "routes")
}

/// How [`lock_named`]'s error ends where another held the lock for its whole
/// wait, which is no fault of the lock.
pub(crate) const HELD: &str = "lock was not available in 30 seconds";

/// Take the exclusive lock `<name>.lock` in `dir`, creating `dir` if need be,
/// and wait up to 30 seconds for it. The messages carry the name, so each
/// record keeps its own lock and says which one failed.
pub(crate) fn lock_named(dir: &Path, name: &str) -> Result<File, String> {
    DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .map_err(|_| format!("cannot create {name} directory"))?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join(format!("{name}.lock")))
        .map_err(|_| format!("cannot open {name} lock"))?;
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        // SAFETY: file owns the live descriptor until the transaction returns.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0 {
            return Ok(file);
        }
        let error = io::Error::last_os_error();
        if !matches!(
            error.kind(),
            io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
        ) {
            return Err(format!("cannot lock {name}"));
        }
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(format!("{name} {HELD}"));
        }
        thread::sleep(Duration::from_millis(50).min(left));
    }
}

pub(crate) fn atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let staged = path.with_extension("tmp");
    let result = (|| {
        let mut file = File::create(&staged)?;
        file.write_all(bytes)?;
        file.flush()?;
        fs::rename(&staged, path)
    })();
    if result.is_err() {
        let _ = fs::remove_file(&staged);
    }
    result.map_err(|error: io::Error| format!("cannot write {}: {error}", path.display()))
}

/// The fragment `city.toml` includes: the one place its path is decided. A city
/// made from the template includes `routes.toml` at its root, which `gc init
/// --from` can copy, since it never copies `.gc/`. A city whose `city.toml`
/// does not include that file has its fragment in the table's directory.
pub(crate) fn fragment_path(city: &Path, dir: &Path) -> PathBuf {
    let rooted = city.join(FRAGMENT);
    let included = fs::read_to_string(city.join("city.toml"))
        .ok()
        .and_then(|text| toml::from_str::<toml::Table>(&text).ok())
        .and_then(|config| config.get("include")?.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(toml::Value::as_str)
        .any(|name| crate::policy::resolve::names_fragment(city, name, &rooted));
    if included { rooted } else { dir.join(FRAGMENT) }
}

/// The fragment's file name.
const FRAGMENT: &str = "routes.toml";

/// What the new shape's fragment is rendered from beside the state: the
/// agents the live listing shows and the providers the configuration has.
pub(super) struct Ctx {
    pub(super) agents: Vec<String>,
    pub(super) providers: Providers,
}

/// Write the fragment where its text changed: whether it did.
fn fragment(table: &Table, state: &State, city: &Path, ctx: Option<&Ctx>) -> Result<bool, String> {
    let rendered = match ctx {
        Some(ctx) => policy_fragment::render(table, state, &ctx.agents, &ctx.providers)?,
        None => render(table, state),
    };
    let path = fragment_path(city, &table.dir(city));
    if fs::read_to_string(&path).ok().as_deref() == Some(rendered.as_str()) {
        return Ok(false);
    }
    atomic(&path, rendered.as_bytes())?;
    Ok(true)
}

/// Save the state and the fragment: whether the fragment's text changed.
pub(super) fn save(
    table: &Table,
    state: &State,
    city: &Path,
    ctx: Option<&Ctx>,
) -> Result<bool, String> {
    let bytes = serde_json::to_vec(state).map_err(|_| "cannot serialize routes state")?;
    atomic(&table.dir(city).join("routes.json"), &bytes)?;
    fragment(table, state, city, ctx)
}

/// The warnings a soft reload's standard error earns: the sessions it could
/// not keep.
pub(crate) fn drift_warnings(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .filter_map(|line| {
            let (_, rest) = line.split_once("soft reload: failed to accept config drift")?;
            let sessions = rest
                .split_once("session(s) (")
                .and_then(|(_, r)| r.split_once(')').map(|(s, _)| s))
                .unwrap_or_else(|| rest.trim());
            Some(format!(
                "warning: the reload could not keep {sessions}; they may drain"
            ))
        })
        .collect()
}

pub(super) struct Gc<'a> {
    pub(super) city: &'a Path,
    pub(super) env: &'a Env,
    pub(super) failed: bool,
}

impl Gc<'_> {
    pub(super) fn call(&mut self, args: &[&str]) -> Option<process::Output> {
        let mut full = vec![OsString::from("--city"), self.city.as_os_str().to_owned()];
        full.extend(args.iter().map(OsString::from));
        match process::run_bounded(
            "gc".as_ref(),
            &full,
            self.city,
            self.env,
            &[],
            None,
            Duration::from_secs(60),
        ) {
            Ok(output) => Some(output),
            Err(_) => {
                self.failed = true;
                eprintln!(
                    "route: gc {} failed",
                    args.first().copied().unwrap_or("command")
                );
                None
            }
        }
    }
    pub(super) fn json(&mut self, args: &[&str]) -> Option<Value> {
        let output = self.call(args)?;
        match serde_json::from_str(&output.stdout) {
            Ok(value) => Some(value),
            Err(_) => {
                self.failed = true;
                eprintln!("route: invalid gc reply");
                None
            }
        }
    }
    pub(super) fn list(&mut self, label: &str) -> Option<Vec<Value>> {
        let value = self.json(&["bd", "list", "--label", label, "--all", "--json", "-n", "0"])?;
        if let Some(rows) = value.as_array()
            && rows.iter().all(Value::is_object)
        {
            Some(rows.clone())
        } else {
            self.failed = true;
            eprintln!("route: invalid gc listing");
            None
        }
    }
    /// Reload softly, as `policy apply` does: when the reload was answered,
    /// or none where it was not done.
    pub(super) fn reload(&mut self) -> Option<Utc> {
        let (output, asked) = match crate::policy::program::soft_reload(self.city, self.env) {
            Ok(done) => done,
            Err(error) => {
                self.failed = true;
                eprintln!("route: gc reload failed: {error}");
                return None;
            }
        };
        println!("reloaded: soft");
        for warning in drift_warnings(&output.stderr) {
            println!("{warning}");
        }
        Some(asked)
    }

    /// Reload after the fragment was written from `state` at `written`, where
    /// its text changed, and
    /// in a city of the policy's shape record what each agent now runs as an
    /// `applied` line, which the audit holds later sessions to, as `policy
    /// apply` records it: whatever the reload does, saying whether one was
    /// answered. A reload not answered, or a line that cannot be written,
    /// fails the command.
    pub(super) fn reload_applied(
        &mut self,
        table: &Table,
        state: &State,
        dir: &Path,
        ctx: Option<&Ctx>,
        written: Option<Utc>,
    ) {
        let answered = self.reload();
        let Some(ctx) = ctx.filter(|_| table.shape() != Shape::Groups) else {
            return;
        };
        let recorded = policy_fragment::applied(table, state, &ctx.agents, &ctx.providers)
            .and_then(|held| {
                let starts = policy_fragment::starts(table, &ctx.providers)?;
                let now = match answered {
                    Some(answered) => answered,
                    None => Utc::now(self.env).map_err(|error| error.to_string())?,
                };
                crate::policy::record::applied(dir, held, starts, written, answered.is_some(), now)
                    .map_err(|error| error.to_string())
            });
        if let Err(error) = recorded {
            self.failed = true;
            eprintln!(
                "route: the fragment is written and the audit's record of it cannot be: {error}"
            );
        }
    }
    fn record(&mut self, subject: &str, model: &str, rig: Option<&str>, reason: &str) {
        let Some(rows) = self.json(&[
            "bd", "list", "--label", "capacity", "--status", "open", "--json", "-n", "0",
        ]) else {
            return;
        };
        let Some(rows) = rows.as_array() else {
            self.failed = true;
            return;
        };
        let id = if let Some(id) = rows.iter().find_map(|r| r["id"].as_str()) {
            Some(id.to_owned())
        } else {
            self.json(&[
                "bd",
                "create",
                "--title",
                "weforge: the city's capacity, and the record of its route swaps",
                "--type",
                "task",
                "--priority",
                "2",
                "--label",
                "capacity",
                "--json",
            ])
            .and_then(created_id)
        };
        let Some(id) = id else {
            self.failed = true;
            return;
        };
        let scope = rig.map(|r| format!(" in {r}")).unwrap_or_default();
        let comment = format!("route set {subject} {model}{scope}: {reason}");
        if self
            .call(&["bd", "comments", "add", &id, &comment])
            .is_some()
        {
            println!("recorded: capacity {id}");
        }
    }
}

fn created_id(value: Value) -> Option<String> {
    let row = if let Some(rows) = value.as_array() {
        rows.first()?
    } else {
        &value
    };
    row["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// The pins a route proof records: a city of the factory's names them by the
/// factory its link names, and a city that imports its packs by `pack.toml`.
fn pins(city: &Path) -> Result<String, String> {
    let factory = city.join("factory");
    if fs::symlink_metadata(&factory).is_ok() {
        let release = crate::upgrade::release(&factory)
            .map_err(|_| "cannot read the factory's release.toml")?;
        let mut pins = Vec::new();
        for (key, label) in [
            ("revision", "weforge-method"),
            ("gascity_packs", "gascity-packs"),
        ] {
            let pin = release
                .get(key)
                .and_then(toml::Value::as_str)
                .filter(|pin| pin.len() >= 12 && pin.bytes().all(|b| b.is_ascii_hexdigit()))
                .ok_or_else(|| format!("invalid pin for {label}"))?;
            pins.push(format!("{label}:{}", &pin[..12]));
        }
        return Ok(pins.join(" "));
    }
    let text = fs::read_to_string(city.join("pack.toml")).map_err(|_| "cannot read pack.toml")?;
    let pack: toml::Value = toml::from_str(&text).map_err(|_| "cannot parse pack.toml")?;
    let mut pins = Vec::new();
    for (name, label) in [
        ("weforge-method", "weforge-method"),
        ("gc", "gascity-packs"),
    ] {
        let version = pack
            .get("imports")
            .and_then(|v| v.get(name))
            .and_then(|v| v.get("version"))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| format!("missing pin for {name}"))?;
        // Gas City writes a commit pin as "sha:<hex>"; bare hex is read too.
        let version = version.strip_prefix("sha:").unwrap_or(version);
        if version.len() < 12 || !version.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!("invalid pin for {name}"));
        }
        pins.push(format!("{label}:{}", &version[..12]));
    }
    Ok(pins.join(" "))
}

/// Keep the lock from the state read through publication, reload and recording.
pub fn run(table: &Table, city: &Path, env: &Env, command: Command) -> i32 {
    if table.shape() == Shape::Policy {
        return match execute_kinds(table, city, env, command) {
            Ok(failed) => i32::from(failed),
            Err(error) => {
                println!("refused: {error}");
                2
            }
        };
    }
    eprintln!("route: the city has no policy yet: capacity.toml is in today's shape");
    match execute(table, city, env, command) {
        Ok(failed) => i32::from(failed),
        Err(error) => {
            println!("refused: {error}");
            2
        }
    }
}

fn execute(table: &Table, city: &Path, env: &Env, command: Command) -> Result<bool, String> {
    if matches!(command, Command::Assign { .. }) {
        return Err("route assign needs a table of the new shape; the city's is in today's".into());
    }
    // Local refusals precede any mutation. External proof checks require the
    // fragment to exist first, because gc loads it on every call.
    match &command {
        Command::Set {
            subject,
            model,
            reason,
            rig,
        } => {
            nonempty(reason, "reason")?;
            if let Some(rig) = rig {
                nonempty(rig, "rig")?;
            }
            let (_, model) = group_model(table, subject, model)?;
            override_check(city, &model)?;
        }
        Command::Prove { rig, pairs } => {
            proof_pairs(table, city, rig, pairs)?;
            pins(city)?;
        }
        Command::Proved { .. } | Command::Failed { .. } => finish_arguments(&command)?,
        Command::Show | Command::Assign { .. } => {}
    }
    let (harness, harness_warnings) = harness::current(table, city, env);
    if let Command::Prove { rig, pairs } = &command {
        for id in proof_pairs(table, city, rig, pairs)?.values() {
            let provider = &table.model(id).expect("validated model").provider;
            if !harness.contains_key(provider) {
                return Err(format!("cannot read {provider}'s harness version"));
            }
        }
    }
    let dir = table.dir(city);
    let _lock = writer_lock(&command, &dir)?;
    let mut state = load(&dir)?;
    validate_state(table, &state)?;
    if let Command::Proved {
        task,
        merge,
        run,
        proposal,
    } = &command
    {
        let proof = state
            .proofs
            .get(task)
            .ok_or("proof has no entries in the routes state")?;
        let janitor =
            proof.rig == "city" && proof.pairs.len() == 1 && proof.pairs.contains_key("janitor");
        if janitor != run.is_some() || (merge.is_none() && run.is_none() && proposal.is_none()) {
            return Err(
                "only the janitor's city proof ends on --run; other proofs require --merge or --proposal"
                    .into(),
            );
        }
    }
    if let Command::Failed { task, .. } = &command
        && !state.proofs.contains_key(task)
    {
        return Err("proof has no entries in the routes state".into());
    }
    if !matches!(command, Command::Show) {
        fragment(table, &state, city, None)?;
    }
    let mut gc = Gc {
        city,
        env,
        failed: false,
    };
    let targets = match &command {
        Command::Set { subject, rig, .. } => Some((vec![subject.as_str()], rig.as_deref(), false)),
        Command::Prove { rig, pairs } => Some((
            pairs
                .iter()
                .map(|pair| pair.split_once('=').expect("validated pair").0)
                .collect(),
            (rig != "city").then_some(rig.as_str()),
            rig == "city",
        )),
        _ => None,
    };
    if let Some((subjects, rig, city_proof)) = targets {
        let Some(listing) = gc.json(&["agent", "list", "--json"]) else {
            return Ok(true);
        };
        let Some(agents) = listing["agents"].as_array().filter(|agents| {
            agents.iter().all(|agent| {
                agent["qualified_name"]
                    .as_str()
                    .is_some_and(|name| !name.is_empty())
            })
        }) else {
            eprintln!("route: invalid gc agent listing");
            return Ok(true);
        };
        validate_targets(table, agents, &subjects, rig, city_proof)?;
    }
    let Some(mut proofs) = gc.list("route-proof") else {
        return Ok(true);
    };
    match command {
        Command::Show | Command::Assign { .. } => {}
        Command::Set {
            subject,
            model,
            reason,
            rig,
        } => {
            let (group, resolved) = group_model(table, &subject, &model)?;
            let standing = standing(table, &proofs, &harness);
            let rig_name =
                rig.as_deref()
                    .unwrap_or(if group == "janitor" { "city" } else { "<rig>" });
            let Some(proof) = standing.get(&(group.clone(), model.clone())) else {
                return Err(format!(
                    "{group}={model} is unproven; run route prove --rig {rig_name} {group}={model}"
                ));
            };
            if !proof.due.is_empty() {
                return Err(format!(
                    "{group}={model} is due a smoke test ({}); run route prove --rig {rig_name} {group}={model}",
                    proof.due.join(", ")
                ));
            }
            if let Some(rig) = &rig {
                let routes = state.rigs.entry(rig.clone()).or_default();
                if table.groups.contains_key(&subject) {
                    routes.groups.insert(subject.clone(), model.clone());
                } else {
                    routes.roles.insert(subject.clone(), model.clone());
                }
            } else if table.groups.contains_key(&subject) {
                state.city.insert(subject.clone(), model.clone());
            } else {
                state.roles.insert(subject.clone(), model.clone());
            }
            save(table, &state, city, None)?;
            println!(
                "set: {subject} {model}@{} for {}",
                table.groups[&group].effort[&resolved.provider],
                rig.as_deref().unwrap_or("the city")
            );
            gc.reload();
            gc.record(&subject, &model, rig.as_deref(), &reason);
        }
        Command::Prove { rig, pairs } => {
            let pairs = proof_pairs(table, city, &rig, &pairs)?;
            if open_proof(
                &mut gc, table, city, &harness, &mut state, &dir, None, &proofs, &rig, pairs,
            )? {
                return Ok(true);
            }
        }
        Command::Proved {
            task,
            merge,
            run,
            proposal,
        } => {
            let evidence = if let Some(merge) = merge {
                ("merge", merge)
            } else if let Some(proposal) = proposal {
                ("proposal", proposal)
            } else {
                ("run", run.expect("validated run"))
            };
            let finished = finish(
                &mut gc,
                table,
                &mut state,
                city,
                &task,
                Some((evidence.0, &evidence.1)),
                None,
                None,
            )?;
            if finished && let Some(row) = proofs.iter_mut().find(|p| p["id"] == task) {
                row["status"] = "closed".into();
                row["metadata"]["weforge.capacity.proof.result"] = "proved".into();
                row["metadata"][format!("weforge.capacity.proof.{}", evidence.0)] =
                    evidence.1.into();
            }
        }
        Command::Failed { task, reason } => {
            let finished = finish(
                &mut gc,
                table,
                &mut state,
                city,
                &task,
                None,
                Some(&reason),
                None,
            )?;
            if finished && let Some(row) = proofs.iter_mut().find(|p| p["id"] == task) {
                row["status"] = "closed".into();
                row["metadata"]["weforge.capacity.proof.result"] = "failed".into();
            }
        }
    }
    print!(
        "{}",
        show(table, &state, &proofs, &harness, &harness_warnings)
    );
    Ok(gc.failed)
}

/// The effort a proof's pair runs at: the group's for the provider in today's
/// shape, the effort of the model's class in the new.
fn proof_effort(table: &Table, name: &str, model: &Model) -> String {
    match table.shape() {
        Shape::Groups => table.groups[name].effort[&model.provider].clone(),
        Shape::Policy => crate::policy::resolve::model_at(table, model.class, &model.provider)
            .and_then(|named| named.effort.clone())
            .expect("validated effort"),
    }
}

/// The formula a proof's pair is slung with.
fn proof_formula(table: &Table, name: &str) -> Result<String, String> {
    match table.shape() {
        Shape::Groups => Ok(table.groups[name].formula.clone()),
        Shape::Policy => table
            .kinds
            .get(name)
            .and_then(|entry| entry.formula.clone())
            .ok_or_else(|| format!("the table names no formula for {name}")),
    }
}

/// Open a proof's task, record its entries and reload. Whether gc failed.
#[allow(clippy::too_many_arguments)]
fn open_proof(
    gc: &mut Gc<'_>,
    table: &Table,
    city: &Path,
    harness: &BTreeMap<String, Harness>,
    state: &mut State,
    dir: &Path,
    ctx: Option<&Ctx>,
    proofs: &[Value],
    rig: &str,
    pairs: BTreeMap<String, String>,
) -> Result<bool, String> {
    if state.proofs.values().any(|p| p.rig == rig)
        || proofs.iter().any(|p| {
            p["status"] != "closed" && metadata(p, "weforge.capacity.proof.rig") == Some(rig)
        })
    {
        return Err(format!("{rig} has a proof open or proof entries remaining"));
    }
    let pins = pins(city)?;
    let providers: std::collections::BTreeSet<_> = pairs
        .values()
        .map(|id| table.model(id).expect("validated model").provider)
        .collect();
    let recorded = providers
        .iter()
        .map(|provider| harness::token(provider, &harness[provider]))
        .collect::<Vec<_>>()
        .join(" ");
    let formulas = pairs
        .keys()
        .map(|g| proof_formula(table, g))
        .collect::<Result<std::collections::BTreeSet<_>, _>>()?;
    if formulas.len() != 1 {
        return Err("a proof's groups must use one formula".into());
    }
    let formula = formulas.first().expect("nonempty pairs").clone();
    let listed = pairs
        .iter()
        .map(|(g, m)| {
            let model = table.model(m).expect("validated model");
            format!("{g}={m}@{}", proof_effort(table, g, &model))
        })
        .collect::<Vec<_>>()
        .join(" ");
    let mut description = format!(
        "Route proof in {rig}. Formula: {formula}. Pairs: {listed}. Pins: {pins}. Harness: {recorded}. Nothing else is slung in {rig} while this proof is open."
    );
    if pairs
        .values()
        .any(|id| table.model(id).is_some_and(|m| m.provider == "codex"))
    {
        let model = table
            .model(
                pairs
                    .values()
                    .find(|id| table.model(id).is_some_and(|m| m.provider == "codex"))
                    .expect("Codex pair"),
            )
            .expect("validated model");
        if override_model(city, "codex")?.is_some() {
            description.push_str(&format!(
                " While Codex's command override stands, a resumed session runs {} at high.",
                model.name
            ));
        }
    }
    let metadata=json!({"weforge.capacity.proof.rig":rig,"weforge.capacity.proof.pairs":listed,"weforge.capacity.proof.formula":formula,"weforge.capacity.proof.pins":pins,"weforge.capacity.proof.harness":recorded}).to_string();
    let title = format!("weforge: route proof of {listed} in {rig}");
    let id = gc
        .json(&[
            "bd",
            "create",
            "--title",
            &title,
            "--type",
            "task",
            "--priority",
            "1",
            "--label",
            "route-proof",
            "--description",
            &description,
            "--metadata",
            &metadata,
            "--json",
        ])
        .and_then(created_id);
    let Some(id) = id else { return Ok(true) };
    state.proofs.insert(
        id.clone(),
        Proof {
            rig: rig.to_owned(),
            pairs,
        },
    );
    let changed = save(table, state, city, ctx)?;
    let written = changed
        .then(|| Utc::now(gc.env))
        .transpose()
        .map_err(|error| error.to_string())?;
    println!("opened: route-proof {id}");
    gc.reload_applied(table, state, dir, ctx, written);
    println!("sling: {formula} in {rig}, alone, until the proof ends");
    Ok(false)
}

/// The refusals that need no store: what `proved` and `failed` are given.
fn finish_arguments(command: &Command) -> Result<(), String> {
    match command {
        Command::Proved {
            merge,
            run,
            proposal,
            task,
        } => {
            nonempty(task, "task")?;
            if let Some(merge) = merge
                && !merge_id(merge)
            {
                return Err("merge must be 40 hex characters".into());
            }
            if let Some(run) = run {
                nonempty(run, "run")?;
            }
            if let Some(proposal) = proposal {
                nonempty(proposal, "proposal")?;
            }
        }
        Command::Failed { task, reason } => {
            nonempty(task, "task")?;
            nonempty(reason, "reason")?;
        }
        _ => {}
    }
    Ok(())
}

/// Read a state of today's shape in the new: the entries that name groups are
/// dropped, and a proof's janitor is upkeep's. Returns how many were dropped.
pub(super) fn read_in_kinds(state: &mut State) -> Result<usize, String> {
    let dropped = state.city.len()
        + state.roles.len()
        + state
            .rigs
            .values()
            .map(|rig| rig.groups.len() + rig.roles.len())
            .sum::<usize>();
    state.city.clear();
    state.roles.clear();
    state.rigs.clear();
    for proof in state.proofs.values_mut() {
        let mut pairs = BTreeMap::new();
        for (name, id) in std::mem::take(&mut proof.pairs) {
            let kind = kind_of_name(&name).ok_or_else(|| format!("unknown proof kind {name}"))?;
            pairs.insert(kind.to_owned(), id);
        }
        proof.pairs = pairs;
    }
    Ok(dropped)
}

/// A proof's pairs in the new shape: convoy kinds, each given a model that
/// the table names, at its class's effort.
fn proof_pairs_kinds(
    table: &Table,
    city: &Path,
    rig: &str,
    pairs: &[String],
) -> Result<BTreeMap<String, String>, String> {
    nonempty(rig, "rig")?;
    let mut resolved = BTreeMap::new();
    for pair in pairs {
        let (kind, id) = pair.split_once('=').ok_or("use kind=model for a proof")?;
        let kind = kind_of_name(kind)
            .filter(|kind| CONVOY_KINDS.contains(kind))
            .ok_or_else(|| {
                format!(
                    "{kind} is not a convoy kind; a proof names {}",
                    CONVOY_KINDS.join(", ")
                )
            })?;
        let model = table
            .model(id)
            .ok_or_else(|| format!("unknown model {id}"))?;
        if crate::policy::resolve::model_at(table, model.class, &model.provider)
            .and_then(|named| named.effort.as_ref())
            .is_none()
        {
            return Err(format!(
                "{id}'s class names no effort for {}",
                model.provider
            ));
        }
        override_check(city, &model)?;
        if resolved.insert(kind.to_owned(), id.to_owned()).is_some() {
            return Err(format!("duplicate proof kind {kind}"));
        }
    }
    if resolved.is_empty() {
        return Err("a proof needs a pair".into());
    }
    if rig == "city" && (resolved.len() != 1 || !resolved.contains_key("upkeep")) {
        return Err("only upkeep has a city proof".into());
    }
    Ok(resolved)
}

/// What `policy apply` reads of the city, for the fragment: the agents the
/// live listing shows and the providers the configuration has. None where gc
/// failed, which `gc` has noted.
pub(super) fn kinds_context(
    gc: &mut Gc<'_>,
    table: &Table,
    city: &Path,
) -> Result<Option<Ctx>, String> {
    let workspace = crate::policy::resolve::city_provider(city)?;
    let Some(config) = gc.call(&["config", "show", "--json"]) else {
        return Ok(None);
    };
    let Some(listing) = gc.json(&["agent", "list", "--json"]) else {
        return Ok(None);
    };
    let Some(agents) = listing["agents"].as_array().filter(|agents| {
        agents.iter().all(|agent| {
            agent["qualified_name"]
                .as_str()
                .is_some_and(|name| !name.is_empty())
        })
    }) else {
        gc.failed = true;
        eprintln!("route: invalid gc agent listing");
        return Ok(None);
    };
    let agents: Vec<String> = agents
        .iter()
        .filter_map(|agent| agent["qualified_name"].as_str().map(str::to_owned))
        .collect();
    let ambiguous = crate::policy::ambiguous_roles(table, &agents);
    if let Some(ambiguity) = ambiguous.first() {
        return Err(ambiguity.to_string());
    }
    let providers = Providers::from_config(&workspace, &config.stdout)?;
    Ok(Some(Ctx { agents, providers }))
}

/// Every kind a proof names has an agent in the rig, or in the city, to give
/// its entries to.
pub(super) fn validate_kind_targets<K: AsRef<str>>(
    table: &Table,
    agents: &[String],
    rig: &str,
    kinds: &[K],
) -> Result<(), String> {
    for kind in kinds {
        let kind = kind.as_ref();
        let roles = table
            .kinds
            .get(kind)
            .map(|entry| entry.roles.as_slice())
            .unwrap_or_default();
        let held = agents.iter().any(|qualified| {
            let (scope, name) = match qualified.split_once('/') {
                Some((scope, name)) => (Some(scope), name),
                None => (None, qualified.as_str()),
            };
            let in_scope = if rig == "city" {
                scope.is_none()
            } else {
                scope == Some(rig)
            };
            in_scope
                && roles
                    .iter()
                    .any(|role| crate::policy::matches_role(role, name))
        });
        if !held {
            return Err(format!(
                "route target {kind} is absent from {rig} in the resolved city configuration"
            ));
        }
    }
    Ok(())
}

/// A proof's pairs name models whose providers the configuration must have: the
/// fragment writes a provider's entries only where the configuration holds it,
/// so a proof of an absent provider would open and never be applied.
fn validate_proof_providers(
    table: &Table,
    providers: &Providers,
    pairs: &BTreeMap<String, String>,
) -> Result<(), String> {
    for (kind, id) in pairs {
        let provider = &table.model(id).expect("validated model").provider;
        if !providers.names.contains(provider) {
            return Err(format!(
                "cannot prove {kind}={id}: provider {provider} is absent from the resolved city configuration"
            ));
        }
    }
    Ok(())
}

fn execute_kinds(table: &Table, city: &Path, env: &Env, command: Command) -> Result<bool, String> {
    if let Command::Assign {
        target,
        implement,
        review,
        upkeep,
        moves,
        reason,
    } = command
    {
        return super::assign::run(
            table,
            city,
            env,
            super::assign::Request {
                target,
                implement,
                review,
                upkeep,
                moves,
                reason,
            },
        );
    }
    let proving = match &command {
        Command::Set { .. } => {
            return Err(
                "the city's table names kinds, so route set is retired; route assign chooses the providers for a part"
                    .into(),
            );
        }
        Command::Prove { rig, pairs } => {
            let pairs = proof_pairs_kinds(table, city, rig, pairs)?;
            pins(city)?;
            Some(pairs)
        }
        Command::Proved { .. } | Command::Failed { .. } => {
            finish_arguments(&command)?;
            None
        }
        Command::Show | Command::Assign { .. } => None,
    };
    let (harness, harness_warnings) = harness::current(table, city, env);
    for id in proving.iter().flat_map(BTreeMap::values) {
        let provider = &table.model(id).expect("validated model").provider;
        if !harness.contains_key(provider) {
            return Err(format!("cannot read {provider}'s harness version"));
        }
    }
    let dir = table.dir(city);
    let _lock = writer_lock(&command, &dir)?;
    let mut state = load(&dir)?;
    let dropped = read_in_kinds(&mut state)?;
    if dropped > 0 {
        eprintln!(
            "route: dropped {dropped} routes entries that name groups; the first write leaves them out"
        );
    }
    if let Command::Proved {
        task,
        run,
        merge,
        proposal,
    } = &command
    {
        let proof = state
            .proofs
            .get(task)
            .ok_or("proof has no entries in the routes state")?;
        let janitor =
            proof.rig == "city" && proof.pairs.len() == 1 && proof.pairs.contains_key("upkeep");
        if janitor != run.is_some() || (merge.is_none() && run.is_none() && proposal.is_none()) {
            return Err(
                "only upkeep's city proof ends on --run; other proofs require --merge or --proposal"
                    .into(),
            );
        }
    }
    if let Command::Failed { task, .. } = &command
        && !state.proofs.contains_key(task)
    {
        return Err("proof has no entries in the routes state".into());
    }
    let mut gc = Gc {
        city,
        env,
        failed: false,
    };
    let ctx = if matches!(command, Command::Show) {
        None
    } else {
        let Some(ctx) = kinds_context(&mut gc, table, city)? else {
            return Ok(true);
        };
        if let (Command::Prove { rig, .. }, Some(pairs)) = (&command, &proving) {
            validate_kind_targets(table, &ctx.agents, rig, &pairs.keys().collect::<Vec<_>>())?;
            validate_proof_providers(table, &ctx.providers, pairs)?;
        }
        Some(ctx)
    };
    let Some(mut proofs) = gc.list("route-proof") else {
        return Ok(true);
    };
    match command {
        Command::Show | Command::Set { .. } | Command::Assign { .. } => {}
        Command::Prove { rig, .. } => {
            let pairs = proving.expect("validated pairs");
            if open_proof(
                &mut gc,
                table,
                city,
                &harness,
                &mut state,
                &dir,
                ctx.as_ref(),
                &proofs,
                &rig,
                pairs,
            )? {
                return Ok(true);
            }
        }
        Command::Proved {
            task,
            merge,
            run,
            proposal,
        } => {
            let evidence = if let Some(merge) = merge {
                ("merge", merge)
            } else if let Some(proposal) = proposal {
                ("proposal", proposal)
            } else {
                ("run", run.expect("validated run"))
            };
            let finished = finish(
                &mut gc,
                table,
                &mut state,
                city,
                &task,
                Some((evidence.0, &evidence.1)),
                None,
                ctx.as_ref(),
            )?;
            if finished && let Some(row) = proofs.iter_mut().find(|p| p["id"] == task) {
                row["status"] = "closed".into();
                row["metadata"]["weforge.capacity.proof.result"] = "proved".into();
                row["metadata"][format!("weforge.capacity.proof.{}", evidence.0)] =
                    evidence.1.into();
            }
        }
        Command::Failed { task, reason } => {
            let finished = finish(
                &mut gc,
                table,
                &mut state,
                city,
                &task,
                None,
                Some(&reason),
                ctx.as_ref(),
            )?;
            if finished && let Some(row) = proofs.iter_mut().find(|p| p["id"] == task) {
                row["status"] = "closed".into();
                row["metadata"]["weforge.capacity.proof.result"] = "failed".into();
            }
        }
    }
    print!(
        "{}",
        show(table, &state, &proofs, &harness, &harness_warnings)
    );
    Ok(gc.failed)
}

#[allow(clippy::too_many_arguments)]
fn finish(
    gc: &mut Gc<'_>,
    table: &Table,
    state: &mut State,
    city: &Path,
    task: &str,
    evidence: Option<(&str, &str)>,
    reason: Option<&str>,
    ctx: Option<&Ctx>,
) -> Result<bool, String> {
    let result = if evidence.is_some() {
        "proved"
    } else {
        "failed"
    };
    let mut args = vec![
        "bd".to_owned(),
        "update".into(),
        task.into(),
        "--set-metadata".into(),
        format!("weforge.capacity.proof.result={result}"),
    ];
    if let Some((kind, value)) = &evidence {
        args.extend([
            "--set-metadata".into(),
            format!("weforge.capacity.proof.{kind}={value}"),
        ]);
    }
    if gc
        .call(&args.iter().map(String::as_str).collect::<Vec<_>>())
        .is_none()
    {
        return Ok(false);
    }
    let reason = if let Some((kind, value)) = &evidence {
        format!("Proved by the {kind} {value}")
    } else {
        format!("Failed: {}", reason.unwrap_or_default())
    };
    if gc
        .call(&["bd", "close", task, "--reason", &reason])
        .is_none()
    {
        return Ok(false);
    }
    let proof = state
        .proofs
        .remove(task)
        .expect("proof was validated under the lock");
    let changed = save(table, state, city, ctx)?;
    let written = changed
        .then(|| Utc::now(gc.env))
        .transpose()
        .map_err(|error| error.to_string())?;
    println!("closed: route-proof {task} {result}");
    println!("removed: proof entries in {}", proof.rig);
    gc.reload_applied(table, state, &table.dir(city), ctx, written);
    Ok(true)
}
