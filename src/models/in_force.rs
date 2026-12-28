//! The lines Gas City starts sessions from, written from the table into the file
//! in force, which `city.toml` includes. The file is replaced only once Gas
//! City, reading it in a shadow of the city, runs every agent as written, so a
//! refused table or result leaves the last good lines standing.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::io::ErrorKind;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::capacity::routes::atomic;
use crate::policy::fragment::DECLARED;
use crate::policy::program::soft_reload;
use crate::process::run_bounded;
use crate::scratch_city::{Env, copy_env};

use super::table::{Runs, Table};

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

/// Write the city's lines from its table and have Gas City take them in.
pub fn refresh(city: &Path, env: &Env, options: &Options) -> Result<(), String> {
    // Whole, since `gc` takes a bare name for the city registered under it.
    let city = &fs::canonicalize(city)
        .map_err(|error| format!("cannot find the city {}: {error}", city.display()))?;
    let file = path(city);
    let dir = file.parent().expect("the file is in a directory");
    let _lock = (!options.check).then(|| lock(dir)).transpose()?;
    let table = options.table.clone();
    let table = Table::read(&table.unwrap_or_else(|| city.join("models.toml")))?;
    let included = include(&city_toml(city)?);
    let in_force_now = included.iter().filter_map(|name| in_force(city, name));
    if !options.check && !in_force_now.eq([file.clone()]) {
        return Err(format!(
            "city.toml does not include {} as its one file in force, so nothing is written",
            file.display()
        ));
    }

    // The agents are asked for with the provider lines alone in force, so that
    // a city that a line now stops from loading can still be mended.
    let providers = providers(&table)?;
    let bare = load(city, env, Some(&render(&providers, Vec::new())?))?;

    let mut choices = Vec::new();
    for agent in &bare.listed {
        // The control dispatcher runs no model, and Gas City keeps it alive
        // only while it names no provider.
        if agent.name == "control-dispatcher" {
            continue;
        }
        let own = bare.config.provider_of(&agent.provider);
        let runs = table.agent(agent.role(), own, bare.config.harness(own))?;
        choices.push((agent, runs));
    }
    let text = render(&providers, patches(&choices))?;
    let loaded = load(city, env, Some(&text))?;
    let wrong = loaded.wrong(&table, providers.keys(), &choices)?;
    if !wrong.is_empty() {
        return Err(format!(
            "Gas City does not run these as written, so the file stays as it was:\n{}",
            wrong.join("\n")
        ));
    }

    if let Some(against) = &options.against {
        print_differences(&load(against, env, None)?, &loaded);
    }
    if options.check {
        println!("checked: {} agents run as written", choices.len());
        return Ok(());
    }

    // Owed from before the file is replaced until a reload is answered, so
    // that the next refresh asks again after one that was not.
    let owed = dir.join("reload-owed");
    if fs::read_to_string(&file).ok().as_deref() == Some(&text) {
        println!("unchanged: {}", file.display());
    } else {
        fs::write(&owed, "")
            .map_err(|error| format!("cannot write {}: {error}", owed.display()))?;
        atomic(&file, text.as_bytes())?;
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

/// Held while the file is worked out and written, so that two never write at once.
fn lock(dir: &Path) -> Result<File, String> {
    fs::create_dir_all(dir)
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
}

#[derive(Serialize)]
struct Patches {
    agent: Vec<Patch>,
}

#[derive(Serialize)]
struct Patch {
    #[serde(skip_serializing_if = "Option::is_none")]
    rig: Option<String>,
    name: String,
    provider: String,
    option_defaults: Defaults,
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
fn providers(table: &Table) -> Result<BTreeMap<String, Provider>, String> {
    table
        .harnesses()
        .filter(|name| DECLARED.contains(name))
        .map(|name| {
            let provider = Provider {
                base: format!("builtin:{name}"),
                option_defaults: (&table.start(name)?).into(),
            };
            Ok((name.to_owned(), provider))
        })
        .collect()
}

/// One line for a role that is alike in every rig and at the city, or a line
/// for each where they differ.
fn patches(choices: &[(&Listed, Runs)]) -> Vec<Patch> {
    // Gas City takes a line's bare name for every binding's agent of that name
    // too, so the bare names go first and a bound agent's own line stands.
    let mut roles: BTreeMap<(bool, &str), Vec<(&str, &Runs)>> = BTreeMap::new();
    for (agent, runs) in choices {
        let role = agent.role();
        roles
            .entry((role.contains('.'), role))
            .or_default()
            .push((&agent.dir, runs));
    }
    let mut patches = Vec::new();
    for ((_, role), agents) in roles {
        let patch = |rig: Option<&str>, runs: &Runs| Patch {
            rig: rig.map(str::to_owned),
            name: role.to_owned(),
            provider: runs.provider.clone(),
            option_defaults: runs.into(),
        };
        let alike = agents.iter().all(|(_, runs)| *runs == agents[0].1);
        if alike {
            patches.push(patch(Some("*"), agents[0].1));
        } else {
            for (dir, runs) in agents {
                patches.push(patch((!dir.is_empty()).then_some(dir), runs));
            }
        }
    }
    patches
}

fn render(providers: &BTreeMap<String, Provider>, agent: Vec<Patch>) -> Result<String, String> {
    let lines = Lines {
        providers,
        patches: Patches { agent },
    };
    let text = toml::to_string(&lines).map_err(|error| format!("cannot write lines: {error}"))?;
    Ok(format!("{HEADER}\n\n{text}"))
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
        written: &[(&Listed, Runs)],
    ) -> Result<Vec<String>, String> {
        let resolved = self.config.resolved();
        // `own` lets an agent's own command, which names no harness, stand.
        let line = |who: &str, written: &Runs, given: Option<&BTreeSet<Runs>>, own: bool| {
            let stands = |runs: &Runs| runs == written || (own && runs.harness.is_empty());
            let as_written = given.is_some_and(|given| given.iter().all(stands));
            let given = show(given);
            (!as_written).then(|| format!("{who}: written {written}, Gas City gives it {given}"))
        };
        let mut wrong: Vec<String> = written
            .iter()
            .filter_map(|(agent, runs)| {
                // A scripted worker runs its command whatever its line says. A
                // role the table names has to run as the table says.
                let own = !table.lists(agent.role());
                let given = resolved.get(&agent.key());
                line(&agent.qualified_name, runs, given, own)
            })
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
}

impl Listed {
    fn key(&self) -> Key {
        (self.dir.clone(), self.name.clone())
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
    let ask = |args: &[&str]| {
        let mut full: Vec<OsString> = vec!["--city".into(), (&shadow.path).into()];
        full.extend(args.iter().map(OsString::from));
        let bound = Duration::from_secs(300);
        let env = copy_env(env);
        run_bounded("gc".as_ref(), &full, &shadow.path, &env, &[], None, bound)
            .map_err(|error| format!("gc {}: {error}", args.join(" ")))
    };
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
        let at = include
            .iter()
            .enumerate()
            .find_map(|(at, file)| Some((at, in_force(&city, file)?)));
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
