//! The `weforge-policy` program: read and act on the city's model policy.

use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::Deserialize;

use crate::capacity::routes;
use crate::capacity::table::{self, Shape, Table};
use crate::capacity::{self, Env};
use crate::clock::Utc;
use crate::process::{CommandError, Output, run_bounded};

use super::check;
use super::fragment::{self, Providers};
use super::record;
use super::resolve::{self, resolve};
use super::shadow;
use super::{KINDS, ambiguous_roles, is_hand_template, matches_role, privileged, tier_name};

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
    /// Print the provider with the most left to take work of a kind now, of
    /// another family than its authors'.
    Room {
        /// A kind of work.
        kind: String,
        /// A family that wrote the work, by its account: claude, codex or
        /// gemini. May be given more than once.
        #[arg(long = "author", required = true)]
        authors: Vec<String>,
    },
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
        if matches!(args.command, Command::Run { .. } | Command::Room { .. }) {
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
        Command::Room { kind, authors } => {
            match super::room::room(&table, &city, env, &kind, &authors) {
                Ok(line) => {
                    println!("{line}");
                    0
                }
                Err(error) => {
                    eprintln!("policy: {error}");
                    1
                }
            }
        }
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
    // The configuration's providers say which agents are Gas City's own for a
    // provider; where gc cannot show it, none is taken for one.
    let providers = listing.as_ref().ok().and_then(|_| {
        let workspace = resolve::city_provider(city).ok()?;
        let config = gc(city, env, &["config", "show", "--json"]).ok()?;
        Providers::from_config(&workspace, &config.stdout).ok()
    });
    if let Err(error) = show_launch(table, city, providers.as_ref()) {
        eprintln!("policy: {error}");
        return 1;
    }
    match listing {
        Ok(names) => {
            for name in names
                .iter()
                .map(|name| rig_removed(name))
                .filter(|name| unlisted(table, name))
            {
                println!(
                    "unlisted: {name} {}",
                    unlisted_runs(table, providers.as_ref(), name)
                );
            }
        }
        Err(reason) => println!("agents: gc cannot list the agents, so none is checked: {reason}"),
    }
    0
}

/// The provider of Gas City's agent for a provider the table names no model
/// on: the fragment gives such an agent no entry, so it keeps that provider's
/// own defaults.
fn unpoliced<'a>(table: &Table, providers: Option<&Providers>, name: &'a str) -> Option<&'a str> {
    providers
        .and_then(|providers| fragment::provider_agent(table, providers, name))
        .filter(|provider| fragment::policed(table, provider).is_ok_and(|policed| !policed))
}

/// Print where a session starts before a kind gives it a model: the
/// provider an agent no kind lists starts on, each provider's launch default
/// and each agent's launch route, where the table writes `[launch]`.
fn show_launch(table: &Table, city: &Path, providers: Option<&Providers>) -> Result<(), String> {
    let launch = &table.launch;
    if launch.provider.is_none() && launch.providers.is_empty() && launch.agents.is_empty() {
        return Ok(());
    }
    // The city's own provider is read only where the table names none.
    let tie = table
        .kinds
        .get("research")
        .and_then(|entry| entry.provider.as_ref());
    let provider = match launch.provider.as_ref().or(tie) {
        Some(provider) => provider.clone(),
        None => resolve::launch_provider(table, &resolve::city_provider(city)?),
    };
    println!("launch provider {provider}");
    for name in table.providers.keys() {
        if fragment::policed(table, name)? {
            let start = resolve::launch_default(table, name)?;
            println!(
                "launch {name} {} {} {}",
                tier_name(start.tier),
                start.model,
                start.effort
            );
        }
    }
    for role in launch.agents.keys() {
        // Gas City's agent for a provider keeps that provider, as `apply`
        // refuses a route for one the table does not name.
        if providers.is_some_and(|providers| providers.names.contains(role)) {
            return Err(format!(
                "[launch.agents] names {role}, Gas City's agent for provider {role}, which \
                 starts on that provider's launch default"
            ));
        }
        // A hand's template keeps its own provider.
        let on = if is_hand_template(role) {
            super::hand_base(role)
        } else {
            &provider
        };
        if let Some(start) = resolve::launch_route(table, role, on) {
            let start = start?;
            println!(
                "launch {role} {} {} {} {}",
                start.provider,
                tier_name(start.tier),
                start.model,
                start.effort
            );
        }
    }
    Ok(())
}

/// What an agent no kind lists runs: its launch route, on its own provider
/// where it is Gas City's agent for one, else that provider's own defaults.
/// A table without `[launch]` starts it at the research tier.
pub(super) fn unlisted_runs(table: &Table, providers: Option<&Providers>, name: &str) -> String {
    let launch = &table.launch;
    match unpoliced(table, providers, name) {
        Some(provider) => {
            format!(
                "keeps Gas City's defaults, as capacity.toml gives {provider} no launch route \
                 and no model at the research tier"
            )
        }
        None if launch.provider.is_none()
            && launch.providers.is_empty()
            && launch.agents.is_empty() =>
        {
            "runs at the research tier".to_owned()
        }
        None => "starts on its launch route".to_owned(),
    }
}

/// Whether no kind lists the agent, and it is not the hand's.
pub(super) fn unlisted(table: &Table, name: &str) -> bool {
    !is_hand_template(name)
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
    gc_command(city, env, args).map_err(|error| error.to_string())
}

/// How long `apply` waits for gc to read the city. On a loaded host `gc
/// config show` has taken close to two minutes, and an `apply` that gives up
/// first writes nothing or puts its fragment back, so it waits as a reload
/// does; `show` and `check` keep the shorter bound a pack check needs.
const APPLY_READ: Duration = Duration::from_secs(300);

/// `gc` for `apply`, bounded by [`APPLY_READ`].
pub(super) fn gc_apply(city: &Path, env: &Env, args: &[&str]) -> Result<Output, String> {
    gc_bounded(city, env, args, APPLY_READ).map_err(|error| error.to_string())
}

/// `gc`, with its failure as the command's, so that its status and words can
/// be told apart.
fn gc_command(city: &Path, env: &Env, args: &[&str]) -> Result<Output, CommandError> {
    gc_bounded(city, env, args, Duration::from_secs(35))
}

fn gc_bounded(
    city: &Path,
    env: &Env,
    args: &[&str],
    bound: Duration,
) -> Result<Output, CommandError> {
    let mut full: Vec<OsString> = vec!["--city".into(), city.as_os_str().into()];
    full.extend(args.iter().map(OsString::from));
    run_bounded(OsStr::new("gc"), &full, city, env, &[], None, bound)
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
    read_city_with(city, env, gc)
}

/// [`read_city`] with `apply`'s longer bound.
pub(super) fn read_city_for_apply(city: &Path, env: &Env) -> Result<(String, String), String> {
    read_city_with(city, env, gc_apply)
}

fn read_city_with(
    city: &Path,
    env: &Env,
    gc: fn(&Path, &Env, &[&str]) -> Result<Output, String>,
) -> Result<(String, String), String> {
    let config = gc(city, env, &["config", "show", "--json"])
        .map_err(|error| format!("gc cannot show the configuration: {error}"))?;
    let listed = gc(city, env, &["agent", "list", "--json"])
        .map_err(|error| format!("gc cannot list the agents: {error}"))?;
    Ok((config.stdout, listed.stdout))
}

/// Write the fragment and reload. A fragment that names an agent the
/// configuration has since lost stops every command that loads the city, so
/// then the configuration and the agents are read from a shadow of the city
/// without the fragment's agent entries, and the whole written once. Where
/// `city.toml` declares a
/// provider the fragment declares, the fragment is written and loaded and the
/// command fails, since Gas City keeps that declaration's model and effort
/// over the floor. The soft reload is waited for as long as gc waits, and
/// asked for again while another reload holds it back or it outlasts gc's
/// wait. The `applied` line is written whatever the reload does, saying
/// whether one was answered; where none was, the command fails.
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
    let path = routes::fragment_path(city, &dir);
    let workspace = resolve::city_provider(city)?;
    let declares = declares(table, city, &path)?;
    let mut mended = false;
    let read = match read_city_for_apply(city, env) {
        Ok(read) => read,
        Err(error) if error.contains(LACKS) => {
            // Every command that loads the city fails on the stale entry,
            // `gc config show` as `gc agent list` does, and Gas City loads
            // any fragment written that loads at its next tick. So the
            // configuration and the agents are read from a shadow of the
            // city that includes the provider sections alone in place of the
            // fragment, and the fragment is written once, whole.
            let bare = fragment::render(table, &state, &[], &Providers::new(&workspace, []))?;
            mended = true;
            shadow::read(city, &path, &bare, env).map_err(|shadow_error| {
                format!("{error}; {shadow_error}; the fragment is not written")
            })?
        }
        Err(error) => return Err(error),
    };
    let Rendered {
        whole,
        providers,
        listing,
    } = render(table, &state, &workspace, &read)?;
    let held = fragment::applied(table, &state, &listing, &providers)?;
    let starts = fragment::starts(table, &providers)?;
    // The fragment as it stood, the stale one in a mend, which goes back
    // where the whole does not load, so that the city is left as it was.
    let previous = fs::read(&path).ok();
    routes::atomic(&path, whole.as_bytes())?;
    // A fragment whose text did not change changes what no session starts
    // on, so it opens no window.
    let written = (previous.as_deref() != Some(whole.as_bytes()))
        .then(|| Utc::now(env))
        .transpose()
        .map_err(|error| error.to_string())?;
    println!("wrote: {}", path.display());
    // The configuration Gas City resolves from the written files is what an
    // unnamed agent starts on, whatever gave it, so it is read at once, before
    // the reload that can fail or overrun its bound, and the city's own files
    // name the likely cause of a floor it lacks.
    let loaded = match gc_apply(city, env, &["config", "show", "--json"]) {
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
    // An agent left on a model its provider cannot run would fail at its
    // next start, so such a fragment is never loaded: the one the city last
    // loaded goes back, and nothing is reloaded.
    let mismatched = fragment::mismatches(table, &loaded);
    if !mismatched.is_empty() {
        for mismatch in &mismatched {
            eprintln!("policy: {mismatch}");
        }
        match &previous {
            Some(previous) => routes::atomic(&path, previous)?,
            None => fs::remove_file(&path)
                .map_err(|error| format!("cannot remove {}: {error}", path.display()))?,
        }
        return Err(format!(
            "{} agent(s) would start on a model their provider cannot run, so the fragment \
             the city last loaded is restored and nothing is reloaded; give each its provider \
             and model in the table, or remove the city's patch that sets one without the other",
            mismatched.len()
        ));
    }
    let lost = floor_lost(&whole, &loaded, &declares);
    for lost in &lost {
        eprintln!("policy: {lost}");
    }
    if mended {
        println!("mended: the fragment named an agent the configuration lacks");
    }
    // Gas City's watch on its files ignores everything under a `.gc`
    // directory (`cmd/gc/controller.go`, `shouldIgnoreConfigWatchEvent`),
    // where the table's directory and its fragment are, so only a reload
    // loads the fragment, and apply waits for one as long as gc does.
    let reload = soft_reload(city, env);
    match &reload {
        Ok((output, _)) => {
            println!("reloaded: soft");
            for warning in routes::drift_warnings(&output.stderr) {
                println!("{warning}");
            }
        }
        Err(error) => eprintln!("policy: gc reload --soft was not answered: {error}"),
    }
    let loaded = reload.is_ok();
    let now = match &reload {
        Ok((_, answered)) => *answered,
        Err(_) => Utc::now(env).map_err(|error| error.to_string())?,
    };
    // The audit holds a session to the line of the policy that stood at its
    // start. A session `gc session new` starts, a hand's among them, reads
    // the fragment from the files once it is written, and one the controller
    // starts reads it once a reload loads it, at a time no one outside the
    // controller sees, before the reload's answer. So the line is written
    // whatever the reload does, with the time the fragment was written and
    // whether a reload was answered, and the audit holds no session that
    // started between the write and that answer, or after a write no answer
    // followed, to either policy. A line that cannot be written is an error,
    // never a policy written that the audit has no record of.
    record::applied(&dir, held, starts, written, loaded, now).map_err(|error| {
        format!("the fragment is written and the audit's record of it cannot be: {error}")
    })?;
    println!("recorded: applied");
    let unlisted_names: BTreeSet<&str> = listing
        .iter()
        .map(|name| rig_removed(name))
        .filter(|name| unlisted(table, name))
        .collect();
    for name in unlisted_names {
        match unpoliced(table, Some(&providers), name) {
            Some(_) => println!(
                "unlisted: {name} {}",
                unlisted_runs(table, Some(&providers), name)
            ),
            None => println!("unlisted: {name}"),
        }
    }
    if let Err(error) = reload {
        return Err(format!(
            "the fragment is written and recorded, and no reload loaded it: the controller \
             starts sessions on it at its next reload, and the audit reads none started \
             until apply or a route command records a reload answered; run apply again: \
             {error}"
        ));
    }
    if lost.is_empty() {
        Ok(())
    } else {
        Err("the fragment is loaded and the providers' launch defaults are not in force".into())
    }
}

/// How long gc is asked to wait for a soft reload to finish, which is its own
/// default (`cmd/gc/cmd_reload.go`).
const RELOAD_WAIT: &str = "5m";

/// The bound on one ask for a soft reload: gc's wait, the two minutes and ten
/// seconds gc gives the controller to take the request on top of it
/// (`reloadControlReadTimeout`), and a margin. A soft reload's answer comes at
/// the end of the controller's tick, which can take minutes on a slow store,
/// so the bound is gc's own and never shorter.
const RELOAD_BOUND: Duration = Duration::from_secs(300 + 130 + 20);

/// How long a reload is asked for again while another holds it back.
const RELOAD_LIMIT: Duration = Duration::from_secs(600);

/// How long to wait before asking again when another reload holds it back.
const RELOAD_PAUSE: Duration = Duration::from_secs(3);

/// What gc answers a reload asked for while another is running.
const IN_PROGRESS: &str = "another reload is already in progress";

/// What gc answers when its own wait for a reload ends first.
const NOT_FINISHED: &str = "Reload did not finish before timeout";

/// `gc reload --soft`, waited for as long as gc itself waits, and asked again
/// while another reload holds it back, or when gc's wait or this one's bound
/// ends first, since that reload goes on and the next ask is taken once it
/// is done, until one is answered or `RELOAD_LIMIT` passes. Returns gc's
/// output and the time its answer came: by then the controller has loaded
/// the configuration the answered ask found, since the tick that answers a
/// reload loads it first. Any other failure is returned at once.
pub(crate) fn soft_reload(city: &Path, env: &Env) -> Result<(Output, Utc), String> {
    let deadline = Instant::now() + RELOAD_LIMIT;
    loop {
        let error = match gc_bounded(
            city,
            env,
            &["reload", "--soft", "--timeout", RELOAD_WAIT],
            RELOAD_BOUND,
        ) {
            Ok(output) => {
                let answered = Utc::now(env).map_err(|error| error.to_string())?;
                return Ok((output, answered));
            }
            Err(error) => error,
        };
        let why = if error.output.contains(IN_PROGRESS) {
            "another reload is in progress"
        } else if error.output.contains(NOT_FINISHED)
            || (error.status == -1 && error.output.starts_with("timed out"))
        {
            "the reload did not finish within gc's wait"
        } else {
            return Err(error.to_string());
        };
        if Instant::now() + RELOAD_PAUSE >= deadline {
            return Err(format!(
                "{error}; no soft reload was answered in {}s of asking",
                RELOAD_LIMIT.as_secs()
            ));
        }
        eprintln!("policy: {why}, so the soft reload is asked for again");
        thread::sleep(RELOAD_PAUSE);
    }
}

/// The providers the city's own files declare, for a city whose files patch no
/// provider the fragment would not declare.
pub(super) fn declares(
    table: &Table,
    city: &Path,
    fragment_path: &Path,
) -> Result<Vec<resolve::Declared>, String> {
    let declares = resolve::city_declares(city, fragment_path)?;
    let orphaned = orphaned_patches(table, city, fragment_path, &declares)?;
    if orphaned.is_empty() {
        return Ok(declares);
    }
    Err(format!(
        "the city's files patch provider {}, which the fragment declares only while \
         capacity.toml names its models, so the city would not load; name its models \
         in the table or remove the patch; the fragment is not written",
        orphaned.join(" and ")
    ))
}

/// The whole fragment for a city, and what it was rendered from.
pub(super) struct Rendered {
    pub(super) whole: String,
    providers: Providers,
    listing: Vec<String>,
}

/// Render the whole fragment from what [`read_city_for_apply`] read.
pub(super) fn render(
    table: &Table,
    state: &routes::State,
    workspace: &str,
    (config, listed): &(String, String),
) -> Result<Rendered, String> {
    let providers = Providers::from_config(workspace, config)?;
    let listing = parse_listing(listed)?;
    let ambiguous = ambiguous_roles(table, &listing);
    if !ambiguous.is_empty() {
        let mut lines: Vec<String> = ambiguous.iter().map(ToString::to_string).collect();
        lines.push("the fragment is not written".to_owned());
        return Err(lines.join("\n"));
    }
    Ok(Rendered {
        whole: fragment::render(table, state, &listing, &providers)?,
        providers,
        listing,
    })
}

/// What the loaded configuration lacks of the launch defaults `whole` gives.
pub(super) fn floor_lost(whole: &str, loaded: &str, declares: &[resolve::Declared]) -> Vec<String> {
    fragment::floor_gaps(whole, loaded)
        .into_iter()
        .map(|gap| {
            format!(
                "the configuration gives provider {} model {} and effort {}, not the \
                 fragment's launch default of model {} and effort {}, so an agent the fragment does \
                 not name starts there: {}",
                gap.provider,
                gap.given.0,
                gap.given.1,
                gap.floor.0,
                gap.floor.1,
                floor_cause(&gap.provider, declares)
            )
        })
        .collect()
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
