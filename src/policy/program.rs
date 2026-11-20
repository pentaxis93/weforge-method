//! The `weforge-policy` program's forms: `show` and `resolve`.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::capacity::table::{self, Shape, Table};
use crate::capacity::{self, Env};
use crate::process::run_bounded;

use super::resolve::{self, resolve};
use super::{HAND, KINDS, tier_name};

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Print the table as resolved, and name each agent no kind lists.
    Show,
    /// Print one kind's provider, model and effort.
    Resolve {
        /// A kind of work.
        kind: String,
        /// The provider of the session the work runs in, which an agent
        /// keeps whatever its kind's tie.
        #[arg(long)]
        provider: Option<String>,
    },
}

pub struct Args {
    pub city: Option<PathBuf>,
    pub command: Command,
}

/// Read the table, then run the form. A table that cannot be read exits 2, a
/// refused resolution 1.
pub fn run(args: Args, env: &Env) -> i32 {
    let result = capacity::city(args.city.as_deref(), env)
        .and_then(|city| table::load(&city).map(|table| (city, table)));
    let (city, table) = match result {
        Ok(read) => read,
        Err(error) => {
            eprintln!("policy: {error}");
            return 2;
        }
    };
    for warning in &table.warnings {
        eprintln!("policy: warning: {warning}");
    }
    if table.shape() == Shape::Groups {
        println!("the city has no policy yet: capacity.toml is in today's shape");
        return 0;
    }
    match args.command {
        Command::Show => show(&table, &city, env),
        Command::Resolve { kind, provider } => {
            match resolve(&table, &city, &kind, provider.as_deref(), None) {
                Ok(resolved) => {
                    println!(
                        "{} {} {} {} {}",
                        resolved.kind,
                        tier_name(resolved.tier),
                        resolved.provider,
                        resolved.model,
                        resolved.effort
                    );
                    0
                }
                Err(error) => {
                    eprintln!("policy: {error}");
                    1
                }
            }
        }
    }
}

fn show(table: &Table, city: &Path, env: &Env) -> i32 {
    for kind in KINDS {
        let (tier, is_default, why) = match resolve::tier_of(table, kind) {
            Ok(read) => read,
            Err(error) => {
                eprintln!("policy: {error}");
                return 1;
            }
        };
        let entry = table.kinds.get(kind);
        let tie = entry
            .and_then(|entry| entry.provider.as_deref())
            .unwrap_or("none");
        let roles = entry
            .filter(|entry| !entry.roles.is_empty())
            .map_or_else(|| "none".to_owned(), |entry| entry.roles.join(","));
        let formula = entry
            .and_then(|entry| entry.formula.as_deref())
            .unwrap_or("none");
        println!(
            "{kind} {} {} tie={tie} roles={roles} formula={formula}",
            tier_name(tier),
            if is_default { "default" } else { "table" },
        );
        println!("  why: {why}");
        for provider in table.providers.keys() {
            match resolve::model_at(table, tier, provider) {
                Some(model) => println!(
                    "  {provider} {} {}",
                    model.id,
                    model.effort.as_deref().unwrap_or("none")
                ),
                None => println!("  {provider} none"),
            }
        }
    }
    if let Some(policy) = &table.policy {
        println!("speed {}", policy.speed);
        println!("second {}", policy.second);
    }
    match agents(city, env) {
        Ok(names) => {
            for name in names.iter().filter(|name| unlisted(table, name)) {
                println!("unlisted: {name} runs at the research tier");
            }
        }
        Err(reason) => println!("agents: gc cannot list the agents, so none is checked: {reason}"),
    }
    0
}

/// Whether no kind lists the agent, and it is not the hand's.
fn unlisted(table: &Table, name: &str) -> bool {
    name != HAND
        && !table
            .kinds
            .values()
            .flat_map(|entry| &entry.roles)
            .any(|role| matches_role(role, name))
}

/// A role matches an agent whose name, rig removed, is the role, or is the role
/// once its binding is removed too: `dog` matches `bd.dog`.
fn matches_role(role: &str, name: &str) -> bool {
    role == name || name.split_once('.').is_some_and(|(_, rest)| rest == role)
}

#[derive(Deserialize)]
struct Listing {
    agents: Vec<Agent>,
}

#[derive(Deserialize)]
struct Agent {
    qualified_name: String,
}

/// The agents of the city's configuration by name with the rig removed, from
/// `gc agent list --json`.
fn agents(city: &Path, env: &Env) -> Result<Vec<String>, String> {
    let args: Vec<OsString> = vec![
        "--city".into(),
        city.as_os_str().into(),
        "agent".into(),
        "list".into(),
        "--json".into(),
    ];
    let output = run_bounded(
        OsStr::new("gc"),
        &args,
        city,
        env,
        &[],
        None,
        Duration::from_secs(35),
    )
    .map_err(|error| error.to_string())?;
    let listing: Listing = serde_json::from_str(&output.stdout)
        .map_err(|error| format!("its answer is not the agents' listing: {error}"))?;
    Ok(listing
        .agents
        .into_iter()
        .map(|agent| match agent.qualified_name.split_once('/') {
            Some((_, name)) => name.to_owned(),
            None => agent.qualified_name,
        })
        .collect())
}
