//! The `weforge-policy` program: read and act on the city's model policy.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::Deserialize;

use crate::capacity::routes;
use crate::capacity::table::{self, Shape, Table};
use crate::capacity::{self, Env};
use crate::clock::Utc;
use crate::process::{Output, run_bounded};

use super::check;
use super::fragment::{self, Providers};
use super::record;
use super::resolve::{self, resolve};
use super::{HAND, KINDS, ambiguous_roles, matches_role, privileged, tier_name};

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    /// Read a harness hook event from stdin and admit or audit it.
    Admit,
    /// Start another harness at the named kind's model and effort.
    Run {
        kind: String,
        #[arg(long)]
        provider: String,
        #[arg(last = true, allow_hyphen_values = true)]
        arguments: Vec<OsString>,
    },
    /// Move the next agent of a kind one tier, valid for ten minutes.
    Move {
        kind: String,
        #[arg(value_enum)]
        direction: resolve::Move,
        #[arg(long)]
        reason: String,
    },
    /// Print the table as resolved, and name each agent no kind lists.
    Show,
    /// Write the routes fragment from the table and the live listing of
    /// agents, then reload.
    Apply,
    /// Report what the table, the configuration and the fragment disagree
    /// on: exit 0 at level, 1 for a warning, 2 for a failure.
    Check,
    /// Read the city's sessions and the harnesses' records of what ran, and
    /// report what nothing let through.
    Audit {
        /// How far back to read, such as 90m, 12h or 2d.
        #[arg(long, default_value = "1d", value_name = "DURATION")]
        since: String,
        /// Mail the Mayor once for each finding not mailed before.
        #[arg(long)]
        mail: bool,
    },
    /// List the moves made, how the work of each ended, and a count by kind
    /// and direction.
    Moves,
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
/// refused resolution 1. Hook admission has its own silent, fail-open loader.
pub fn run(args: Args, env: &Env) -> i32 {
    if let Command::Admit = args.command {
        return super::admit::run(args.city, env);
    }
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
    if let Command::Check = args.command {
        let found = check::check(&table, &city, env);
        print!("{}", found.report());
        return found.code();
    }
    if table.shape() == Shape::Groups {
        if matches!(args.command, Command::Run { .. }) {
            eprintln!("the city has no policy yet: capacity.toml is in today's shape");
            return 2;
        }
        println!("the city has no policy yet: capacity.toml is in today's shape");
        return 0;
    }
    match args.command {
        Command::Admit => unreachable!("admit has its own fail-open table loading"),
        Command::Run {
            kind,
            provider,
            arguments,
        } => match super::run::run(&table, &city, env, &kind, &provider, &arguments) {
            Ok(()) => 0,
            Err(error) => {
                eprintln!("policy: {error}");
                1
            }
        },
        Command::Move {
            kind,
            direction,
            reason,
        } => match make_move(&table, &city, env, &kind, direction, &reason) {
            Ok(()) => {
                let way = match direction {
                    resolve::Move::Up => "up",
                    resolve::Move::Down => "down",
                };
                println!("moved: {kind} {way} for the next agent, within ten minutes");
                0
            }
            Err(error) => {
                eprintln!("policy: {error}");
                1
            }
        },
        Command::Show => show(&table, &city, env),
        Command::Audit { since, mail } => {
            let audited = super::audit::parse_since(&since)
                .and_then(|since| super::audit::run(&table, &city, env, since));
            match audited {
                Ok(report) => {
                    print!("{}", report.text());
                    if !mail {
                        return 0;
                    }
                    let sent = Utc::now(env)
                        .map_err(|error| error.to_string())
                        .and_then(|now| super::audit::mail(&table, &city, env, &report, now));
                    match sent {
                        Ok(_) => 0,
                        Err(error) => {
                            eprintln!("policy: {error}");
                            1
                        }
                    }
                }
                Err(error) => {
                    eprintln!("policy: {error}");
                    1
                }
            }
        }
        Command::Moves => {
            let listed = Utc::now(env)
                .map_err(|error| error.to_string())
                .and_then(|now| record::moves(&table.dir(&city), &city, env, now));
            match listed {
                Ok(text) => {
                    print!("{text}");
                    0
                }
                Err(error) => {
                    eprintln!("policy: {error}");
                    1
                }
            }
        }
        Command::Apply => apply(&table, &city, env),
        Command::Check => unreachable!("check is answered before the shape is read"),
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

fn make_move(
    table: &Table,
    city: &Path,
    env: &Env,
    kind: &str,
    direction: resolve::Move,
    reason: &str,
) -> Result<(), String> {
    if !privileged(env) {
        return Err("only the Mayor or a person at a terminal may make a move".into());
    }
    if reason.trim().is_empty() {
        return Err("a move needs a non-empty reason".into());
    }
    let provider = match env.get(OsStr::new("GC_PROVIDER")) {
        Some(provider) => provider
            .to_str()
            .filter(|name| !name.is_empty())
            .ok_or("GC_PROVIDER must name the caller's provider")?
            .to_owned(),
        None => resolve::city_provider(city)?,
    };
    resolve(table, city, kind, Some(&provider), Some(direction))?;
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    record::make(&table.dir(city), kind, direction, reason, &provider, now)
        .map_err(|error| format!("cannot record the move: {error}"))?;
    Ok(())
}

fn show(table: &Table, city: &Path, env: &Env) -> i32 {
    // A role that matches two agents of one scope is refused before anything
    // is printed.
    let listing = agents(city, env);
    if let Ok(qualified) = &listing {
        let ambiguous = ambiguous_roles(table, qualified);
        if !ambiguous.is_empty() {
            for ambiguity in &ambiguous {
                eprintln!("policy: {ambiguity}");
            }
            return 1;
        }
    }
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
    match listing {
        Ok(names) => {
            for name in names
                .iter()
                .map(|name| rig_removed(name))
                .filter(|name| unlisted(table, name))
            {
                println!("unlisted: {name} runs at the research tier");
            }
        }
        Err(reason) => println!("agents: gc cannot list the agents, so none is checked: {reason}"),
    }
    0
}

/// Whether no kind lists the agent, and it is not the hand's.
pub(super) fn unlisted(table: &Table, name: &str) -> bool {
    name != HAND
        && !table
            .kinds
            .values()
            .flat_map(|entry| &entry.roles)
            .any(|role| matches_role(role, name))
}

#[derive(Deserialize)]
struct Listing {
    agents: Vec<Agent>,
}

#[derive(Deserialize)]
struct Agent {
    qualified_name: String,
}

/// An agent's name with its rig removed.
pub(super) fn rig_removed(qualified: &str) -> &str {
    qualified
        .split_once('/')
        .map_or(qualified, |(_, name)| name)
}

/// Run `gc --city <city> <args>` and return what it printed.
pub(super) fn gc(city: &Path, env: &Env, args: &[&str]) -> Result<Output, String> {
    let mut full: Vec<OsString> = vec!["--city".into(), city.as_os_str().into()];
    full.extend(args.iter().map(OsString::from));
    run_bounded(
        OsStr::new("gc"),
        &full,
        city,
        env,
        &[],
        None,
        Duration::from_secs(35),
    )
    .map_err(|error| error.to_string())
}

pub(super) fn parse_listing(stdout: &str) -> Result<Vec<String>, String> {
    let listing: Listing = serde_json::from_str(stdout)
        .map_err(|error| format!("its answer is not the agents' listing: {error}"))?;
    Ok(listing
        .agents
        .into_iter()
        .map(|agent| agent.qualified_name)
        .collect())
}

/// The agents of the city's configuration by qualified name, from
/// `gc agent list --json`.
fn agents(city: &Path, env: &Env) -> Result<Vec<String>, String> {
    parse_listing(&gc(city, env, &["agent", "list", "--json"])?.stdout)
}

/// What `gc` says of an agent a patch names and the configuration lacks.
pub(super) const LACKS: &str = "not found in merged config";

/// What `apply` reads of the city: `gc config show --json` and
/// `gc agent list --json`, as their output.
pub(super) fn read_city(city: &Path, env: &Env) -> Result<(String, String), String> {
    let config = gc(city, env, &["config", "show", "--json"])
        .map_err(|error| format!("gc cannot show the configuration: {error}"))?;
    let listed = gc(city, env, &["agent", "list", "--json"])
        .map_err(|error| format!("gc cannot list the agents: {error}"))?;
    Ok((config.stdout, listed.stdout))
}

/// Write the fragment and reload. A fragment that names an agent the
/// configuration has since lost stops every command that loads the city, so
/// then the provider sections alone are written first, the configuration and
/// the agents read again, and the whole written. Where `city.toml` declares a
/// provider the fragment declares, the fragment is written and loaded and the
/// command fails, since Gas City keeps that declaration's model and effort
/// over the floor.
fn apply(table: &Table, city: &Path, env: &Env) -> i32 {
    match apply_fragment(table, city, env) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("policy: {error}");
            1
        }
    }
}

fn apply_fragment(table: &Table, city: &Path, env: &Env) -> Result<(), String> {
    let dir = table.dir(city);
    let _lock = routes::lock(&dir)?;
    let state = routes::load(&dir)?;
    let path = routes::fragment_path(&dir);
    let workspace = resolve::city_provider(city)?;
    let declares = resolve::city_declares(city, &path)?;
    let orphaned = orphaned_patches(table, city, &path, &declares)?;
    if !orphaned.is_empty() {
        return Err(format!(
            "the city's files patch provider {}, which the fragment declares only while \
             capacity.toml names its models, so the city would not load; name its models \
             in the table or remove the patch; the fragment is not written",
            orphaned.join(" and ")
        ));
    }
    let mut mended = false;
    let (config, listed) = match read_city(city, env) {
        Ok(read) => read,
        Err(error) if error.contains(LACKS) => {
            // Every command that loads the city fails on the stale entry,
            // `gc config show` as `gc agent list` does, so the fragment is
            // first written with its provider sections alone, which loads:
            // it names no agent, and it declares the providers that
            // `city.toml`'s provider patches name.
            // Kept, so that the fragment can go back as it stood; a mend that
            // could not put it back is not begun.
            let stale = fs::read(&path)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
            let bare = fragment::render(table, &state, &[], &Providers::new(&workspace, []))?;
            routes::atomic(&path, bare.as_bytes())?;
            mended = true;
            match read_city(city, env) {
                Ok(read) => read,
                Err(error) => {
                    // The provider sections do not load either, from a cause
                    // the files read here do not show, so the fragment goes
                    // back as it stood.
                    routes::atomic(&path, &stale)?;
                    return Err(format!(
                        "{error} (the provider sections alone do not load either, so the \
                         fragment is put back as it stood)"
                    ));
                }
            }
        }
        Err(error) => return Err(error),
    };
    let providers = Providers::from_config(&workspace, &config)?;
    let listing = parse_listing(&listed)?;
    let ambiguous = ambiguous_roles(table, &listing);
    if !ambiguous.is_empty() {
        for ambiguity in &ambiguous {
            eprintln!("policy: {ambiguity}");
        }
        return Err("the fragment is not written".into());
    }
    let whole = fragment::render(table, &state, &listing, &providers)?;
    let held = fragment::applied(table, &state, &listing, &providers)?;
    // The text the city last loaded: the fragment as it stood, or, in a
    // mend, its provider sections alone.
    let previous = fs::read(&path).ok();
    routes::atomic(&path, whole.as_bytes())?;
    println!("wrote: {}", path.display());
    // The configuration Gas City resolves from the written files is what an
    // unnamed agent starts on, whatever gave it, so it is read at once, before
    // the reload that can fail or overrun its bound, and the city's own files
    // name the likely cause of a floor it lacks.
    let loaded = match gc(city, env, &["config", "show", "--json"]) {
        Ok(loaded) => loaded.stdout,
        Err(error) => {
            // A city that no longer loads, from a cause the files read here
            // do not show, such as a remote include's patch of a provider the
            // fragment no longer declares, goes back to the text it loaded.
            if let Some(previous) = &previous {
                routes::atomic(&path, previous)?;
            }
            return Err(format!(
                "gc cannot show the configuration with the fragment written, so the fragment \
                 the city last loaded is restored and nothing is reloaded: {error}"
            ));
        }
    };
    let lost: Vec<String> = fragment::floor_gaps(&whole, &loaded)
        .into_iter()
        .map(|gap| {
            eprintln!(
                "policy: the configuration gives provider {} model {} and effort {}, not the \
                 fragment's floor of model {} and effort {}, so an agent the fragment does \
                 not name starts there: {}",
                gap.provider,
                gap.given.0,
                gap.given.1,
                gap.floor.0,
                gap.floor.1,
                floor_cause(&gap.provider, &declares)
            );
            gap.provider
        })
        .collect();
    if mended {
        println!("mended: the fragment named an agent the configuration lacks");
    }
    let reload = gc(city, env, &["reload", "--soft"])
        .map_err(|error| format!("the fragment is written and gc cannot reload: {error}"))?;
    println!("reloaded: soft");
    for warning in routes::drift_warnings(&reload.stderr) {
        println!("{warning}");
    }
    // The audit holds a session to the line of the policy that stood at its
    // start, so the line is written once the reload is done and it stands. A
    // line that cannot be written is an error, never a policy said to be
    // applied that the audit has no record of.
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    record::applied(&dir, held, now).map_err(|error| {
        format!("the fragment is loaded and the audit's record of it cannot be written: {error}")
    })?;
    println!("recorded: applied");
    let unlisted_names: BTreeSet<&str> = listing
        .iter()
        .map(|name| rig_removed(name))
        .filter(|name| unlisted(table, name))
        .collect();
    for name in unlisted_names {
        println!("unlisted: {name}");
    }
    if lost.is_empty() {
        Ok(())
    } else {
        Err("the fragment is loaded and the providers' floor is not in force".into())
    }
}

/// Why the configuration does not give `provider` the fragment's floor, as
/// the city's own files show it: a file Gas City merges before the fragment
/// that declares the provider, whose `option_defaults` Gas City 1.5.1 keeps
/// over the fragment's, or else something the files read here do not show,
/// such as a provider patch with `_replace` or a remote include.
pub(super) fn floor_cause(provider: &str, declares: &[resolve::Declared]) -> String {
    match declares
        .iter()
        .find(|found| found.ahead && found.provider == provider)
    {
        Some(found) => format!(
            "{} declares [providers.{provider}], whose model and effort Gas City keeps over \
             the fragment's; give its settings for {provider} as a [[patches.providers]] \
             entry in city.toml with name = \"{provider}\"",
            found.file.display()
        ),
        None => format!(
            "a file or patch Gas City merges replaces the fragment's {provider}, such as a \
             provider patch with _replace or a remote include ahead of the fragment"
        ),
    }
}

/// The providers the city's own files patch that the fragment for `table`
/// would not declare and no other file of the city declares: the fragment declares
/// Claude and Codex only while the table names them, and Gas City stops
/// loading the city at a patch of a provider no file declares.
pub(super) fn orphaned_patches(
    table: &Table,
    city: &Path,
    fragment_path: &Path,
    declares: &[resolve::Declared],
) -> Result<Vec<String>, String> {
    let declared = fragment::declared(table);
    Ok(resolve::city_patches(city, fragment_path)?
        .into_iter()
        .filter(|name| fragment::DECLARED.contains(&name.as_str()))
        .filter(|name| !declared.contains(&name.as_str()))
        .filter(|name| !declares.iter().any(|found| &found.provider == name))
        .collect())
}
