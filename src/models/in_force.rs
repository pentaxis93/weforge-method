//! The lines Gas City starts sessions from, written from the table into the file
//! in force, which `city.toml` includes. The file is replaced only once Gas
//! City, reading it in a shadow of the city, runs every agent as written, so a
//! refused table or result leaves the last good lines standing.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::os::unix::fs::{DirBuilderExt, symlink};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::capacity::routes::atomic;
use crate::clock::Utc;
use crate::policy::program::soft_reload;
use crate::process::run_bounded;
use crate::scratch_city::{Env, copy_env};

use super::for_now::{Moves, Request};
use super::hold::{self, Holds};
use super::table::{Runs, Table};
use super::{notices, readings};

/// The first line of the file in force says which program wrote it.
const HEADER: &str = "# weforge-models refresh writes this file; city.toml includes it.";
/// Where the city may include a file in force: this program's, and the old
/// one's until that program goes.
const IN_FORCE: [&str; 2] = [
    ".gc/weforge-models/in-force.toml",
    ".gc/weforge-capacity/routes.toml",
];

#[derive(Debug, Default, clap::Args)]
pub struct Options {
    /// Read the table and load its lines, and write nothing.
    #[arg(long)]
    pub check: bool,
    /// The table to read, in place of the city's `models.toml`.
    #[arg(long, value_name = "FILE")]
    pub table: Option<PathBuf>,
    /// Print each agent whose harness, model or effort differs from what
    /// this city runs now.
    #[arg(long, value_name = "CITY")]
    pub against: Option<PathBuf>,
}

/// The file in force of `city`. Gas City does not watch what lies under `.gc`.
pub fn path(city: &Path) -> PathBuf {
    city.join(".gc/weforge-models/in-force.toml")
}

/// The included file's writer is the change-over switch, even when the new
/// path still holds a copy of the old fragment.
pub fn active(city: &Path) -> Result<bool, String> {
    if !path(city).exists() {
        return Ok(false);
    }
    let includes = include(&city_toml(city)?);
    match included_fragment(city, &includes)? {
        Some((_, file)) => {
            Ok(optional_text(&file)?.is_some_and(|text| text.lines().next() == Some(HEADER)))
        }
        None => Ok(false),
    }
}

/// Write the city's lines from its table and have Gas City take them in.
pub fn refresh(city: &Path, env: &Env, options: &Options) -> Result<(), String> {
    change(city, env, options, None)
}

/// Give the pin's scratch city the lines of the next pack for its checks.
/// The caller restores the returned city.toml before committing the new pin.
pub(crate) fn stage_next(city: &Path, next: &Path, env: &Env) -> Result<String, String> {
    let original = install_next(city, next, env)?;
    let plan = next_plan(city, next, env)?;
    fs::write(path(next), plan.candidate).map_err(|error| error.to_string())?;
    Ok(original)
}

/// Get the candidate imports into the scratch copy, even on a cold cache.
pub(crate) fn install_next(city: &Path, next: &Path, env: &Env) -> Result<String, String> {
    let config_file = next.join("city.toml");
    let original = fs::read_to_string(&config_file).map_err(|error| error.to_string())?;
    let mut config: toml::Table = original
        .parse()
        .map_err(|error: toml::de::Error| error.to_string())?;
    let candidate = path(next);
    let dir = candidate.parent().unwrap();
    fs::create_dir_all(dir).map_err(|error| error.to_string())?;
    let mut includes = include(&config);
    let index = models_include(next, &includes, &path(city))?;
    includes[index] = candidate.display().to_string().into();
    config.insert("include".into(), includes.into());
    let contents = toml::to_string(&config).map_err(|error| error.to_string())?;
    // Until import install rewrites packs.lock, Gas City's listing is of the
    // old pack. Provider lines alone load while the import changes.
    let table = Table::read(&next.join("models.toml"))?;
    let (providers, settings) = providers(&table)?;
    fs::write(&candidate, provider_lines(&providers, &settings)?)
        .map_err(|error| error.to_string())?;
    fs::write(&config_file, contents).map_err(|error| error.to_string())?;
    ask_gc(next, env, &["import", "install"], Duration::from_secs(300))?;
    Ok(original)
}

/// Keep the refresh order from putting back retired roles between the reload
/// and the pin's move. The caller refreshes again once the checkout has moved.
pub(crate) fn move_to(
    city: &Path,
    next: &Path,
    env: &Env,
    move_checkout: impl FnOnce() -> Result<(), crate::hand::Stop>,
) -> Result<Result<(), crate::hand::Stop>, String> {
    let file = path(city);
    let _lock = lock(file.parent().unwrap())?;
    let plan = next_plan(city, next, env)?;
    write_transition(city, env, &file, &plan)?;
    let moved = move_checkout();
    if let Err(crate::hand::Stop::Failed(reason) | crate::hand::Stop::Refused(reason)) = &moved
        && plan.transition != plan.previous
    {
        // A checkout failure may leave an uncommitted table that refresh
        // cannot read. Reload the exact prior fragment under the same lock.
        write_lines(city, env, &file, Some(&plan.transition), &plan.previous)
            .map_err(|error| format!("{reason}; could not restore the model lines: {error}"))?;
    }
    Ok(moved)
}

struct Next {
    previous: String,
    transition: String,
    candidate: String,
}

fn next_plan(city: &Path, next: &Path, env: &Env) -> Result<Next, String> {
    let file = path(city);
    models_include(city, &include(&city_toml(city)?), &file)?;
    models_include(next, &include(&city_toml(next)?), &file)?;
    let previous =
        fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
    if previous.lines().next() != Some(HEADER) {
        return Err("weforge-models has not written the file in force".into());
    }
    let dir = file.parent().unwrap();
    let table = Table::read(&next.join("models.toml"))?;
    let (providers, settings) = providers(&table)?;
    let bare = load(next, env, Some(&provider_lines(&providers, &settings)?))?;
    let rigs: BTreeSet<_> = bare
        .listed
        .iter()
        .map(|agent| agent.dir.as_str())
        .chain([""])
        .collect();
    let mut moves = Moves::read(dir)?;
    moves.expire(Utc::now(env).map_err(|error| error.to_string())?);
    moves.remove_departed_rigs(&rigs);
    moves.check(&table, &rigs)?;
    let limits = read_holds(&previous)?.limits;
    let (choices, holds) = choose(&bare, &table, &moves, limits)?;
    let (candidate, _) = checked_lines(next, env, &table, &providers, &settings, &choices, &holds)?;
    let transition = omit_retired(&previous, &bare.listed)?;
    if transition != previous {
        load(city, env, Some(&transition))?;
    }
    load(next, env, Some(&transition))?;
    Ok(Next {
        previous,
        transition,
        candidate,
    })
}

fn models_include(city: &Path, includes: &[toml::Value], live: &Path) -> Result<usize, String> {
    match included_fragment(city, includes)? {
        Some((index, file)) if file == live || file == path(city) => Ok(index),
        _ => Err(format!(
            "{} must include the models fragment as its one file in force",
            city.display()
        )),
    }
}

fn omit_retired(previous: &str, agents: &[Listed]) -> Result<String, String> {
    let mut current: toml::Table = previous
        .parse()
        .map_err(|error: toml::de::Error| error.to_string())?;
    let entries = current
        .get_mut("patches")
        .and_then(toml::Value::as_table_mut)
        .and_then(|patches| patches.get_mut("agent"))
        .and_then(toml::Value::as_array_mut)
        .ok_or("the models fragment has no agent patch array")?;
    let count = entries.len();
    entries.retain(|entry| {
        let name = entry.get("name").and_then(toml::Value::as_str);
        let rig = entry.get("rig").and_then(toml::Value::as_str).unwrap_or("");
        agents.iter().any(|agent| {
            (rig == "*" || rig == agent.dir)
                && (name == Some(agent.role()) || name == Some(agent.name.as_str()))
        })
    });
    if entries.len() == count {
        return Ok(previous.to_owned());
    }
    let header = previous
        .lines()
        .take_while(|line| line.starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let text = toml::to_string(&current).map_err(|error| error.to_string())?;
    Ok(format!("{header}\n\n{text}"))
}

fn write_transition(city: &Path, env: &Env, file: &Path, plan: &Next) -> Result<(), String> {
    if let Err(error) = write_lines(city, env, file, Some(&plan.previous), &plan.transition) {
        if plan.previous != plan.transition {
            atomic(file, plan.previous.as_bytes()).map_err(|restore| {
                format!("{error}; cannot restore the previous lines: {restore}")
            })?;
        }
        return Err(error);
    }
    Ok(())
}

/// Change the move under the same lock that applies it.
pub fn for_now(city: &Path, env: &Env, request: &Request) -> Result<(), String> {
    change(city, env, &Options::default(), Some(request))
}

fn change(
    city: &Path,
    env: &Env,
    options: &Options,
    request: Option<&Request>,
) -> Result<(), String> {
    // Whole, since `gc` takes a bare name for the city registered under it.
    let city = &fs::canonicalize(city)
        .map_err(|error| format!("cannot find the city {}: {error}", city.display()))?;
    let file = path(city);
    let dir = file.parent().expect("the file is in a directory");
    let _lock = (!options.check).then(|| lock(dir)).transpose()?;
    let table = Table::read(
        &options
            .table
            .clone()
            .unwrap_or_else(|| city.join("models.toml")),
    )?;
    let included = include(&city_toml(city)?);
    if !options.check
        && !included_fragment(city, &included)?.is_some_and(|(_, included)| included == file)
    {
        return Err(format!(
            "city.toml does not include {} as its one file in force, so nothing is written",
            file.display()
        ));
    }
    let prev_lines = optional_text(&file)?;
    let mut holds = prev_lines
        .as_deref()
        .map(read_holds)
        .transpose()?
        .unwrap_or_default()
        .limits;
    let now = Utc::now(env).map_err(|error| error.to_string())?;
    let before = Moves::read(dir)?;
    let mut moves = before.clone();
    let expired = moves.expire(now);

    // Ask with provider lines alone, so a failed load or a stale agent line
    // cannot stop the city's configuration from being mended.
    let (providers, settings) = providers(&table)?;
    let bare = load(city, env, Some(&provider_lines(&providers, &settings)?))?;
    let rigs: BTreeSet<_> = bare
        .listed
        .iter()
        .map(|agent| agent.dir.as_str())
        .chain([""])
        .collect();
    let departed = moves.remove_departed_rigs(&rigs);
    if let Some(request) = request {
        let (kind, rig) = request.scope();
        table.kind_account(kind)?;
        if let Some(rig) = rig
            && (rig.is_empty() || !rigs.contains(rig))
        {
            return Err(format!("{rig} is no rig of this city"));
        }
        moves.apply(request, now)?;
    }
    moves.check(&table, &rigs)?;

    let answers = if options.check {
        Vec::new()
    } else {
        readings::ask(env)
    };
    hold::update(&mut holds, &answers, now);
    if let Some(request) = request {
        let (kind, scope) = request.scope();
        let applies = |rig: &&str| {
            scope.map_or_else(
                || {
                    !moves
                        .entries
                        .iter()
                        .any(|entry| entry.kind == kind && entry.rig.as_deref() == Some(*rig))
                },
                |scope| scope == *rig,
            )
        };
        for rig in rigs.iter().filter(|rig| applies(rig)) {
            let Some(account) = moves.account(&table, kind, rig)? else {
                continue;
            };
            let will = moves.kind(&table, kind, rig, account)?;
            if request.ending()
                && before.kind(&table, kind, rig, account).ok().as_ref() == Some(&will)
            {
                continue;
            }
            if let Some(reason) = hold::blocked(&holds, &will) {
                let free: Vec<_> = answers
                    .iter()
                    .filter_map(|(harness, answer)| {
                        let shift = moves.shift(kind, rig);
                        let run = table
                            .kind(kind, harness.name, Some(harness.name), shift)
                            .ok()?;
                        let account = answer.as_ref().ok()?;
                        hold::room(harness.name, account, run.model.as_deref(), now)
                            .is_some_and(|room| room > 0)
                            .then_some(harness.name)
                    })
                    .collect();
                let free = if free.is_empty() {
                    "none confirmed".into()
                } else {
                    free.join(", ")
                };
                return Err(format!(
                    "{} is held ({reason}). Accounts with room: {free}",
                    will.harness
                ));
            }
        }
    }

    if !options.check
        && (expired
            || request.is_some_and(|request| matches!(request.scope().0, "implement" | "review")))
    {
        for rig in rigs.iter().filter(|rig| !rig.is_empty()) {
            let [old_implement, old_review] = before.makers(&table, rig)?;
            let [implement, review] = moves.makers(&table, rig)?;
            if old_implement != implement || old_review != review {
                let rows = build_rows(city, env, rig)?;
                let both_expired =
                    request.is_none() && old_implement != implement && old_review != review;
                moves.check_build(&before, &table, rig, &rows, both_expired)?;
            }
        }
    }

    let (choices, holds) = choose(&bare, &table, &moves, holds)?;
    let (text, loaded) = checked_lines(city, env, &table, &providers, &settings, &choices, &holds)?;

    if let Some(against) = &options.against {
        print_differences(&load(against, env, None)?, &loaded);
    }
    if options.check {
        notices::warn(&table, &notices::offers(env));
        println!("checked: {} agents run as written", choices.len());
        return Ok(());
    }

    if expired || departed || request.is_some() {
        moves.write(dir)?;
    }

    write_lines(city, env, &file, prev_lines.as_deref(), &text)?;
    let (snapshot, recorded) = readings::record(city, answers, now);
    notices::send(
        dir,
        holds.roles,
        notices::offers(env),
        &snapshot,
        |key, subject, body| {
            let args = [
                "mail",
                "send",
                "mayor",
                "--dedup",
                key,
                "--from",
                crate::ORDER_MAIL_SENDER,
                "-s",
                subject,
                "-m",
                body,
            ];
            ask_gc(city, env, &args, Duration::from_secs(30)).map(|_| ())
        },
    )?;
    recorded.map_err(|error| format!("cannot record the accounts: {error}"))
}

fn write_lines(
    city: &Path,
    env: &Env,
    file: &Path,
    previous: Option<&str>,
    text: &str,
) -> Result<(), String> {
    let dir = file.parent().expect("the file is in a directory");
    // Owed from before the file is replaced until a reload is answered, so
    // that the next refresh asks again after one that was not.
    let owed = dir.join("reload-owed");
    if previous == Some(text) {
        println!("unchanged: {}", file.display());
    } else {
        fs::write(&owed, "")
            .map_err(|error| format!("cannot write {}: {error}", owed.display()))?;
        atomic(file, text.as_bytes())?;
        println!("wrote: {}", file.display());
    }
    if owed.exists() {
        soft_reload(city, &copy_env(env)).map_err(|error| {
            format!("Gas City answered no soft reload, and the next refresh asks again: {error}")
        })?;
        fs::remove_file(&owed)
            .map_err(|error| format!("cannot remove {}: {error}", owed.display()))?;
        println!("reloaded: soft");
    }
    Ok(())
}

fn choose<'a>(
    bare: &'a Loaded,
    table: &Table,
    moves: &Moves,
    holds: Holds,
) -> Result<(Vec<Choice<'a>>, HeldInForce), String> {
    let scripted = bare.config.resolved();
    let mut choices = Vec::new();
    let mut held = notices::Held::new();
    for agent in &bare.listed {
        // The control dispatcher runs no model, and Gas City keeps it alive
        // only while it names no provider.
        if agent.name == "control-dispatcher" {
            continue;
        }
        let own = bare.config.provider_of(&agent.provider);
        let harness = bare.config.harness(own);
        let runs = match table.role_kind(agent.role()) {
            Some(kind) => moves.kind(table, kind, &agent.dir, harness)?,
            None => table.agent(agent.role(), own, harness)?,
        };
        if agent.standing()
            && !crate::harness::named(&runs.harness).is_some_and(|harness| harness.phone_reachable)
        {
            return Err(format!(
                "{} needs a harness the operator can reach from their phone",
                agent.qualified_name
            ));
        }
        let uses_model = scripted
            .get(&agent.key())
            .is_some_and(|runs| runs.iter().any(|run| !run.harness.is_empty()));
        let mut suspended = false;
        if uses_model
            && agent.holdable()
            && let Some(reason) = hold::blocked(&holds, &runs)
        {
            suspended = true;
            if !agent.suspended {
                held.entry(runs.harness.clone())
                    .or_default()
                    .insert(agent.qualified_name.clone(), reason.to_owned());
            }
        }
        choices.push(Choice {
            agent,
            runs,
            suspended,
        });
    }
    let held = HeldInForce {
        limits: holds,
        roles: held,
    };
    Ok((choices, held))
}

fn checked_lines(
    city: &Path,
    env: &Env,
    table: &Table,
    providers: &BTreeMap<String, Provider>,
    settings: &[ProviderArgs],
    choices: &[Choice<'_>],
    holds: &HeldInForce,
) -> Result<(String, Loaded), String> {
    let text = render(providers, settings, patches(choices), holds)?;
    let loaded = load(city, env, Some(&text))?;
    let wrong = loaded.wrong(table, providers.keys(), choices)?;
    if !wrong.is_empty() {
        return Err(format!(
            "Gas City does not run these as written, so the file stays as it was:\n{}",
            wrong.join("\n")
        ));
    }

    Ok((text, loaded))
}

fn optional_text(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

/// A comment in the same file as the suspensions, so both survive one write.
const HOLD_LINE: &str = "# Subscription holds: ";

#[derive(Default, Deserialize, Serialize)]
struct HeldInForce {
    limits: Holds,
    roles: notices::Held,
}

fn read_holds(text: &str) -> Result<HeldInForce, String> {
    text.lines()
        .find_map(|line| line.strip_prefix(HOLD_LINE))
        .map_or_else(
            || Ok(HeldInForce::default()),
            |line| {
                serde_json::from_str(line)
                    .map_err(|error| format!("cannot read the holds in force: {error}"))
            },
        )
}

fn build_rows(city: &Path, env: &Env, rig: &str) -> Result<Vec<Value>, String> {
    let args = [
        "bd", "--rig", rig, "list", "--all", "--brief", "--json", "-n", "0",
    ];
    let bound = Duration::from_secs(30);
    let env = copy_env(env);
    let rows = match crate::rigs::bd_direct(city, &env, &args, bound) {
        Some(answer) => answer?,
        None => serde_json::from_str(&ask_gc(city, &env, &args, bound)?.stdout)
            .map_err(|error| format!("{rig}: cannot read the builds: {error}"))?,
    };
    match rows {
        Value::Array(rows) if rows.iter().all(Value::is_object) => Ok(rows),
        _ => Err(format!("{rig}: cannot read the builds")),
    }
}

/// Held while the file is worked out and written, so that two never write at once.
fn lock(dir: &Path) -> Result<File, String> {
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(dir)
        .and_then(|()| File::create(dir.join("lock")))
        .and_then(|file| file.lock().map(|()| file))
        .map_err(|error| format!("cannot lock {}: {error}", dir.display()))
}

#[derive(Serialize)]
struct Lines<'a> {
    providers: &'a BTreeMap<String, Provider>,
    patches: Patches,
}

#[derive(Serialize)]
struct Provider {
    base: String,
    option_defaults: Defaults,
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    env: BTreeMap<&'static str, String>,
}

#[derive(Clone, Serialize)]
struct ProviderArgs {
    name: String,
    args_append: Vec<String>,
}

#[derive(Serialize)]
struct Patches {
    agent: Vec<Patch>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    providers: Vec<ProviderArgs>,
}

#[derive(Serialize)]
struct Patch {
    #[serde(skip_serializing_if = "Option::is_none")]
    rig: Option<String>,
    name: String,
    provider: String,
    option_defaults: Defaults,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    suspended: bool,
}

#[derive(Serialize)]
struct Defaults {
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    effort: Option<String>,
}

impl From<&Runs> for Defaults {
    fn from(runs: &Runs) -> Self {
        Self {
            model: runs.model.clone(),
            effort: runs.effort.clone(),
        }
    }
}

/// The lines of the providers the file declares.
fn providers(table: &Table) -> Result<(BTreeMap<String, Provider>, Vec<ProviderArgs>), String> {
    let mut providers = BTreeMap::new();
    let mut patches = Vec::new();
    for name in table.harnesses() {
        let harness =
            crate::harness::named(name).expect("a validated table only names known harnesses");
        let settings = (harness.session)(table)?;
        if name != "antigravity" {
            providers.insert(
                name.into(),
                Provider {
                    base: format!("builtin:{name}"),
                    option_defaults: (&table.start(name)?).into(),
                    env: settings.env,
                },
            );
        }
        if !settings.args.is_empty() {
            patches.push(ProviderArgs {
                name: name.into(),
                args_append: settings.args,
            });
        }
    }
    Ok((providers, patches))
}

/// One line for a role that is alike in every rig and at the city, or a line
/// for each where they differ.
struct Choice<'a> {
    agent: &'a Listed,
    runs: Runs,
    suspended: bool,
}

fn patches(choices: &[Choice<'_>]) -> Vec<Patch> {
    // A bare wildcard also patches bound agents of that name. Avoid applying
    // its suspension to one of them whose own line would leave it running.
    let mut roles: BTreeMap<(bool, &str), Vec<&Choice<'_>>> = BTreeMap::new();
    for choice in choices {
        let role = choice.agent.role();
        roles
            .entry((role.contains('.'), role))
            .or_default()
            .push(choice);
    }
    let mut patches = Vec::new();
    for ((bound, role), agents) in roles {
        let patch = |rig: Option<&str>, choice: &Choice<'_>| Patch {
            rig: rig.map(str::to_owned),
            name: role.to_owned(),
            provider: choice.runs.provider.clone(),
            option_defaults: (&choice.runs).into(),
            suspended: choice.suspended,
        };
        let first = agents[0];
        let alike = agents
            .iter()
            .all(|choice| choice.runs == first.runs && choice.suspended == first.suspended);
        let spills = !bound
            && first.suspended
            && choices
                .iter()
                .any(|choice| choice.agent.name == role && !choice.suspended);
        if alike && !spills {
            patches.push(patch(Some("*"), first));
        } else {
            for choice in agents {
                let dir = choice.agent.dir.as_str();
                patches.push(patch((!dir.is_empty()).then_some(dir), choice));
            }
        }
    }
    patches
}

fn provider_lines(
    providers: &BTreeMap<String, Provider>,
    settings: &[ProviderArgs],
) -> Result<String, String> {
    render(providers, settings, Vec::new(), &HeldInForce::default())
}

fn render(
    providers: &BTreeMap<String, Provider>,
    settings: &[ProviderArgs],
    agent: Vec<Patch>,
    holds: &HeldInForce,
) -> Result<String, String> {
    let lines = Lines {
        providers,
        patches: Patches {
            agent,
            providers: settings.to_vec(),
        },
    };
    let text = toml::to_string(&lines).map_err(|error| format!("cannot write lines: {error}"))?;
    let limits =
        serde_json::to_string(holds).map_err(|error| format!("cannot write holds: {error}"))?;
    Ok(format!("{HEADER}\n{HOLD_LINE}{limits}\n\n{text}"))
}

/// What Gas City says of a city.
struct Loaded {
    listed: Vec<Listed>,
    config: Config,
}

impl Loaded {
    /// Each agent and written provider that Gas City runs on something else
    /// than was written. A provider is what an agent starts on that a new pack
    /// brings before the next refresh.
    fn wrong<'a>(
        &self,
        table: &Table,
        providers: impl Iterator<Item = &'a String>,
        written: &[Choice<'_>],
    ) -> Result<Vec<String>, String> {
        let resolved = self.config.resolved();
        // `own` lets an agent's own command, which names no harness, stand.
        let line = |who: &str, written: &Runs, given: Option<&BTreeSet<Runs>>, own: bool| {
            let stands = |runs: &Runs| runs == written || (own && runs.harness.is_empty());
            let as_written = given.is_some_and(|given| given.iter().all(stands));
            let given = show(given);
            (!as_written).then(|| format!("{who}: written {written}, Gas City gives it {given}"))
        };
        let suspended: BTreeMap<_, _> = self
            .listed
            .iter()
            .map(|agent| (&agent.qualified_name, agent.suspended))
            .collect();
        let mut wrong: Vec<String> = written
            .iter()
            .filter_map(
                |Choice {
                     agent,
                     runs,
                     suspended: held,
                 }| {
                    if suspended.get(&agent.qualified_name) != Some(&(agent.suspended || *held)) {
                        return Some(format!(
                            "{}: Gas City gives it the wrong suspension",
                            agent.qualified_name
                        ));
                    }
                    // A scripted worker runs its command whatever its line says. A
                    // role the table names has to run as the table says.
                    let own = !table.lists(agent.role());
                    let given = resolved.get(&agent.key());
                    line(&agent.qualified_name, runs, given, own)
                },
            )
            .collect();
        for name in providers {
            let own = self.config.defaults(name);
            let given = BTreeSet::from([self.config.runs(name, Some(&own))]);
            let who = format!("provider {name}");
            wrong.extend(line(&who, &table.start(name)?, Some(&given), false));
        }
        Ok(wrong)
    }
}

/// An agent's rig and bare name, all that `gc config show` says of who it is.
type Key = (String, String);
/// What Gas City runs under each name: one, or more where a bound agent and a
/// bare one share the name and differ. Every agent of the name is held to all
/// of it, so that neither can pass for the other.
type Agents = BTreeMap<Key, BTreeSet<Runs>>;

#[derive(Deserialize)]
struct Listing {
    agents: Vec<Listed>,
}

/// An agent of `gc agent list --json`.
#[derive(Deserialize)]
struct Listed {
    #[serde(default)]
    dir: String,
    name: String,
    qualified_name: String,
    #[serde(default)]
    provider: String,
    #[serde(default)]
    suspended: bool,
    pool: Option<Pool>,
}

#[derive(Deserialize)]
struct Pool {
    max: i32,
}

impl Listed {
    fn key(&self) -> Key {
        (self.dir.clone(), self.name.clone())
    }

    fn standing(&self) -> bool {
        matches!(self.name.as_str(), "mayor" | "liaison")
    }

    fn holdable(&self) -> bool {
        !self.standing()
            && self.name != "hand"
            && !self.name.starts_with("hand-")
            && self.pool.as_ref().is_none_or(|pool| pool.max != 0)
    }

    /// The name without the rig, as the table and a line give it.
    fn role(&self) -> &str {
        self.qualified_name
            .rsplit_once('/')
            .map_or(&self.qualified_name, |(_, name)| name)
    }
}

#[derive(Deserialize)]
struct Shown {
    config: Config,
    validation: Validation,
}

/// Gas City's own verdict, which it gives with status 0 either way.
#[derive(Deserialize)]
struct Validation {
    ok: bool,
    #[serde(default)]
    errors: Vec<String>,
}

/// The part of `gc config show --json` that says what runs.
#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Config {
    agents: Vec<Configured>,
    providers: Option<BTreeMap<String, Spec>>,
    workspace: Workspace,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Workspace {
    provider: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Configured {
    dir: Option<String>,
    name: String,
    provider: Option<String>,
    start_command: Option<String>,
    option_defaults: Option<BTreeMap<String, String>>,
}

impl Configured {
    fn key(&self) -> Key {
        (self.dir.clone().unwrap_or_default(), self.name.clone())
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Spec {
    base: Option<String>,
    option_defaults: Option<BTreeMap<String, String>>,
}

impl Config {
    /// An agent that names no provider gets the workspace's.
    fn provider_of<'a>(&'a self, named: &'a str) -> &'a str {
        match named {
            "" => self.workspace.provider.as_deref().unwrap_or_default(),
            named => named,
        }
    }

    fn spec(&self, provider: &str) -> Option<&Spec> {
        self.providers.as_ref()?.get(provider)
    }

    /// The builtin a provider rests on, through its bases.
    fn harness<'a>(&'a self, provider: &'a str) -> &'a str {
        match self.spec(provider).and_then(|spec| spec.base.as_deref()) {
            Some(base) if !base.is_empty() => base
                .strip_prefix("builtin:")
                .unwrap_or_else(|| self.harness(base)),
            _ => provider,
        }
    }

    /// `provider` with `options`.
    fn runs(&self, provider: &str, options: Option<&BTreeMap<String, String>>) -> Runs {
        let option = |key| options.and_then(|options| options.get(key).cloned());
        Runs {
            provider: provider.to_owned(),
            harness: self.harness(provider).to_owned(),
            model: option("model"),
            effort: option("effort"),
        }
    }

    /// A provider's option defaults, its bases' first. The check after writing
    /// needs them too: an effort a provider gives still reaches an agent whose
    /// line gives none, as beside a model that carries its own.
    fn defaults(&self, provider: &str) -> BTreeMap<String, String> {
        let Some(spec) = self.spec(provider) else {
            return BTreeMap::new();
        };
        let mut defaults = match spec.base.as_deref() {
            Some(base) if !base.starts_with("builtin:") => self.defaults(base),
            _ => BTreeMap::new(),
        };
        defaults.extend(spec.option_defaults.clone().unwrap_or_default());
        defaults
    }

    /// What Gas City runs each agent on.
    fn resolved(&self) -> Agents {
        let mut agents = Agents::new();
        for agent in &self.agents {
            let provider = self.provider_of(agent.provider.as_deref().unwrap_or_default());
            let mut options = self.defaults(provider);
            options.extend(agent.option_defaults.clone().unwrap_or_default());
            let runs = match agent.start_command.as_deref() {
                // Gas City runs an agent's own command and reads no provider.
                Some(command) if !command.is_empty() => Runs {
                    provider: command.to_owned(),
                    harness: String::new(),
                    model: None,
                    effort: None,
                },
                _ => self.runs(provider, Some(&options)),
            };
            agents.entry(agent.key()).or_default().insert(runs);
        }
        agents
    }
}

fn show(runs: Option<&BTreeSet<Runs>>) -> String {
    let Some(runs) = runs else {
        return "absent".to_owned();
    };
    let each: Vec<String> = runs.iter().map(Runs::to_string).collect();
    each.join(" and ")
}

fn print_differences(now: &Loaded, new: &Loaded) {
    // By each agent's own name, so that one that is gone shows.
    let by_name = |loaded: &Loaded| -> BTreeMap<String, BTreeSet<Runs>> {
        let runs = loaded.config.resolved();
        let agents = loaded.listed.iter().filter_map(|agent| {
            let runs = runs.get(&agent.key())?;
            Some((agent.qualified_name.clone(), runs.clone()))
        });
        agents.collect()
    };
    let (was, will) = (by_name(now), by_name(new));
    let names: BTreeSet<&String> = was.keys().chain(will.keys()).collect();
    let mut differ = 0;
    for name in &names {
        let (was, will) = (was.get(*name), will.get(*name));
        // Two agents Gas City cannot tell apart show whenever they differ.
        if was != will || was.is_some_and(|was| was.len() > 1) {
            differ += 1;
            println!("{name}: {} -> {}", show(was), show(will));
        }
    }
    println!("{differ} of {} agents differ", names.len());
}

/// What Gas City says of `city`, with `lines`, where given, as its file in
/// force. It is asked in a shadow, so that the asking writes nothing into the
/// city, and by `--city` alone, so that it reaches no other.
fn load(city: &Path, env: &Env, lines: Option<&str>) -> Result<Loaded, String> {
    let shadow = Shadow::make(city, lines)?;
    let ask = |args: &[&str]| ask_gc(&shadow.path, env, args, Duration::from_secs(300));
    let read = |error: serde_json::Error| format!("cannot read gc's answer: {error}");
    let shown: Shown =
        serde_json::from_str(&ask(&["config", "show", "--json"])?.stdout).map_err(read)?;
    if !shown.validation.ok {
        let errors = shown.validation.errors.join("\n");
        return Err(format!("Gas City finds the city wrong:\n{errors}"));
    }
    let listing: Listing =
        serde_json::from_str(&ask(&["agent", "list", "--json"])?.stdout).map_err(read)?;
    Ok(Loaded {
        listed: listing.agents,
        config: shown.config,
    })
}

fn ask_gc(
    city: &Path,
    env: &Env,
    args: &[&str],
    bound: Duration,
) -> Result<crate::process::Output, String> {
    let mut full: Vec<OsString> = vec!["--city".into(), city.into()];
    full.extend(args.iter().map(OsString::from));
    let env = copy_env(env);
    run_bounded("gc".as_ref(), &full, city, &env, &[], None, bound)
        .map_err(|error| format!("gc {}: {error}", args[..args.len().min(2)].join(" ")))
}

pub(super) fn missing_roles(city: &Path, env: &Env, table: &Table) -> Result<Vec<String>, String> {
    let output = ask_gc(
        city,
        env,
        &["agent", "list", "--json"],
        Duration::from_secs(20),
    )?;
    let listing: Listing = serde_json::from_str(&output.stdout)
        .map_err(|_| "cannot read the city's agents".to_owned())?;
    let names: BTreeSet<_> = listing.agents.iter().map(Listed::role).collect();
    Ok(table
        .roles()
        .filter(|role| !names.contains(role))
        .map(str::to_owned)
        .collect())
}

pub(super) fn held_roles(city: &Path) -> BTreeMap<String, usize> {
    optional_text(&path(city))
        .ok()
        .flatten()
        .and_then(|text| read_holds(&text).ok())
        .unwrap_or_default()
        .roles
        .into_iter()
        .map(|(account, roles)| (account, roles.len()))
        .collect()
}

fn city_toml(city: &Path) -> Result<toml::Table, String> {
    let file = city.join("city.toml");
    let failed = |error: String| format!("cannot read {}: {error}", file.display());
    let text = fs::read_to_string(&file).map_err(|error| failed(error.to_string()))?;
    text.parse()
        .map_err(|error: toml::de::Error| failed(error.to_string()))
}

fn include(config: &toml::Table) -> Vec<toml::Value> {
    let include = config.get("include").and_then(toml::Value::as_array);
    include.cloned().unwrap_or_default()
}

/// The file in force an include names, this program's or the old one's.
fn in_force(city: &Path, include: &toml::Value) -> Option<PathBuf> {
    let name = include.as_str()?;
    let known = IN_FORCE.iter().any(|path| name.ends_with(path));
    known.then(|| city.join(name))
}

fn included_fragment(
    city: &Path,
    includes: &[toml::Value],
) -> Result<Option<(usize, PathBuf)>, String> {
    let mut files = includes
        .iter()
        .enumerate()
        .filter_map(|(index, name)| Some((index, in_force(city, name)?)));
    let file = files.next();
    if files.next().is_some() {
        return Err("city.toml includes more than one file in force".into());
    }
    Ok(file)
}

/// A directory of links beside the city's, so that every name relative to the
/// city or its parent reaches the same file, with a `city.toml` of its own.
/// Gas City writes under `.gc`, so it has its own, which links only the rigs'
/// bindings. A city has one shadow, held by a lock on its directory: dropping
/// it removes it, and what a killed run left the next one removes.
struct Shadow {
    path: PathBuf,
    _held: File,
}

impl Shadow {
    fn make(city: &Path, lines: Option<&str>) -> Result<Self, String> {
        let failed = |error: String| format!("cannot make a shadow of {}: {error}", city.display());
        let io = |error: std::io::Error| failed(error.to_string());
        let city = fs::canonicalize(city).map_err(io)?;
        let name = city
            .file_name()
            .ok_or_else(|| failed("it has no name".into()))?;
        let mut shadow = OsString::from(".");
        shadow.push(name);
        shadow.push(".models");
        let path = city.with_file_name(shadow);

        let mut config = city_toml(&city)?;
        let mut include = include(&config);
        let candidate = "models-candidate.toml";
        let at = included_fragment(&city, &include)?;
        match (at, lines) {
            (Some((at, _)), Some(_)) => include[at] = candidate.into(),
            (Some((at, present)), None) => include[at] = present.display().to_string().into(),
            (None, Some(_)) => include.push(candidate.into()),
            (None, None) => {}
        }
        config.insert("include".into(), include.into());
        let config = toml::to_string(&config).map_err(|error| failed(error.to_string()))?;

        let held = File::open(&city).map_err(io)?;
        held.lock().map_err(io)?;
        match fs::remove_dir_all(&path) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(io(error)),
            _ => {}
        }
        fs::create_dir(&path).map_err(io)?;
        let shadow = Self { path, _held: held };
        let at = |name: &str| shadow.path.join(name);
        fs::create_dir(at(".gc")).map_err(io)?;
        symlink(city.join(".gc/site.toml"), at(".gc/site.toml")).map_err(io)?;
        for entry in fs::read_dir(&city).map_err(io)? {
            let name = entry.map_err(io)?.file_name();
            // A name the shadow writes is never a link into the city.
            if name != "city.toml" && name != ".gc" && name != candidate {
                symlink(city.join(&name), shadow.path.join(&name)).map_err(io)?;
            }
        }
        fs::write(at("city.toml"), config).map_err(io)?;
        if let Some(lines) = lines {
            fs::write(at(candidate), lines).map_err(io)?;
        }
        Ok(shadow)
    }
}

impl Drop for Shadow {
    fn drop(&mut self) {
        // This removes a link and never what it reaches.
        let _ = fs::remove_dir_all(&self.path);
    }
}
