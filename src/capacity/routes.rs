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
use super::table::{Class, Model, Shape, Table};
use crate::clock::Utc;
use crate::process;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Show,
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
            let Some(group) = table.groups.get(name) else {
                continue;
            };
            let Some(model) = table.model(id) else {
                continue;
            };
            let Some(current_effort) = group.effort.get(&model.provider) else {
                continue;
            };
            let merge = metadata(proof, "weforge.capacity.proof.merge").filter(|m| merge_id(m));
            let proposal =
                metadata(proof, "weforge.capacity.proof.proposal").filter(|p| !p.trim().is_empty());
            let run = name == "janitor"
                && metadata(proof, "weforge.capacity.proof.rig") == Some("city")
                && listed.split_whitespace().count() == 1
                && metadata(proof, "weforge.capacity.proof.run")
                    .is_some_and(|s| !s.trim().is_empty());
            if merge.is_none() && proposal.is_none() && !run {
                continue;
            }
            let key = (name.to_owned(), id.to_owned());
            if model.class >= group.min
                && model.class <= group.max
                && newest.get(&key).is_none_or(|old| at > *old)
            {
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
                let proof = match standing.get(&(name.clone(), id.clone())) {
                    Some(proof) => {
                        let since = match (&proof.merge, &proof.proposal) {
                            (Some(merge), _) => merge[..12].to_owned(),
                            (None, Some(proposal)) => format!("proposal {proposal}"),
                            (None, None) => "run".to_owned(),
                        };
                        if proof.due.is_empty() {
                            let note = if proof.recorded {
                                ""
                            } else {
                                " (harness not recorded)"
                            };
                            format!("proven by {since}{note}")
                        } else {
                            format!("smoke test due: {}, since {since}", proof.due.join(", "))
                        }
                    }
                    None => "unproven".into(),
                };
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
        && pinned != model.id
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

pub(crate) fn lock(dir: &Path) -> Result<File, String> {
    lock_named(dir, "routes")
}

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
            return Err(format!("{name} lock was not available in 30 seconds"));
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

/// The fragment `city.toml` includes: the one place its path is written.
pub(crate) fn fragment_path(dir: &Path) -> PathBuf {
    dir.join("routes.toml")
}

fn fragment(table: &Table, state: &State, dir: &Path) -> Result<(), String> {
    let rendered = render(table, state);
    let path = fragment_path(dir);
    if fs::read_to_string(&path).ok().as_deref() != Some(rendered.as_str()) {
        atomic(&path, rendered.as_bytes())?;
    }
    Ok(())
}

fn save(table: &Table, state: &State, dir: &Path) -> Result<(), String> {
    let bytes = serde_json::to_vec(state).map_err(|_| "cannot serialize routes state")?;
    atomic(&dir.join("routes.json"), &bytes)?;
    fragment(table, state, dir)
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

struct Gc<'a> {
    city: &'a Path,
    env: &'a Env,
    failed: bool,
}

impl Gc<'_> {
    fn call(&mut self, args: &[&str]) -> Option<process::Output> {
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
    fn json(&mut self, args: &[&str]) -> Option<Value> {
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
    fn list(&mut self, label: &str) -> Option<Vec<Value>> {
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
    fn reload(&mut self) {
        if let Some(output) = self.call(&["reload", "--soft"]) {
            println!("reloaded: soft");
            for warning in drift_warnings(&output.stderr) {
                println!("{warning}");
            }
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

fn pins(city: &Path) -> Result<String, String> {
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
    // A table of the new shape names kinds, which routes by group cannot
    // follow: every form is refused before anything is read or written.
    if table.shape() == Shape::Policy {
        println!("refused: the city's table names kinds, which this route tool does not read yet");
        return 2;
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
        Command::Show => {}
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
    let _lock = lock(&dir)?;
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
    fragment(table, &state, &dir)?;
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
        Command::Show => {}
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
            save(table, &state, &dir)?;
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
            if state.proofs.values().any(|p| p.rig == rig)
                || proofs.iter().any(|p| {
                    p["status"] != "closed"
                        && metadata(p, "weforge.capacity.proof.rig") == Some(&rig)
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
            let formulas: std::collections::BTreeSet<_> = pairs
                .keys()
                .map(|g| table.groups[g].formula.as_str())
                .collect();
            if formulas.len() != 1 {
                return Err("a proof's groups must use one formula".into());
            }
            let formula = *formulas.first().expect("nonempty pairs");
            let listed = pairs
                .iter()
                .map(|(g, m)| {
                    format!(
                        "{g}={m}@{}",
                        table.groups[g].effort[&table.model(m).expect("validated model").provider]
                    )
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
                    description.push_str(&format!(" While Codex's command override stands, a resumed session runs {} at high.",model.name));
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
                    rig: rig.clone(),
                    pairs,
                },
            );
            save(table, &state, &dir)?;
            println!("opened: route-proof {id}");
            gc.reload();
            println!("sling: {formula} in {rig}, alone, until the proof ends");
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
                &dir,
                &task,
                Some((evidence.0, &evidence.1)),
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
            let finished = finish(&mut gc, table, &mut state, &dir, &task, None, Some(&reason))?;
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

fn finish(
    gc: &mut Gc<'_>,
    table: &Table,
    state: &mut State,
    dir: &Path,
    task: &str,
    evidence: Option<(&str, &str)>,
    reason: Option<&str>,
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
    save(table, state, dir)?;
    println!("closed: route-proof {task} {result}");
    println!("removed: proof entries in {}", proof.rig);
    gc.reload();
    Ok(true)
}
