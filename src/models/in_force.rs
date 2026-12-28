//! The lines Gas City starts sessions from, written from the table into the file
//! in force, which `city.toml` includes. The file is replaced only once Gas
//! City, reading it in a shadow of the city, runs every agent as written, so a
//! refused table or result leaves the last good lines standing.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::capacity::routes::atomic;
use crate::harness;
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
    let file = path(city);
    let dir = file.parent().expect("the file is in a directory");
    let _lock = (!options.check).then(|| lock(dir)).transpose()?;
    let table = options.table.clone();
    let table = Table::read(&table.unwrap_or_else(|| city.join("models.toml")))?;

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
        let line = |who: &str, written: &Runs, given: Option<&BTreeSet<Runs>>| {
            let as_written = given.is_some_and(|given| given.iter().eq([written]));
            let given = show(given);
            (!as_written).then(|| format!("{who}: written {written}, Gas City gives it {given}"))
        };
        let mut wrong: Vec<String> = written
            .iter()
            .filter_map(|(agent, runs)| {
                line(&agent.qualified_name, runs, resolved.get(&agent.key()))
            })
            .collect();
        for name in providers {
            let given = BTreeSet::from([self.config.runs(name, None)]);
            let who = format!("provider {name}");
            wrong.extend(line(&who, &table.start(name)?, Some(&given)));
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
    option_defaults: Option<BTreeMap<String, String>>,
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

    /// What a session of `provider` runs on, with an agent's own option
    /// defaults over the provider's.
    fn runs(&self, provider: &str, own: Option<&BTreeMap<String, String>>) -> Runs {
        let mut defaults = self.defaults(provider);
        defaults.extend(own.cloned().unwrap_or_default());
        let in_model =
            harness::named(self.harness(provider)).is_some_and(|harness| harness.effort_in_model);
        Runs {
            provider: provider.to_owned(),
            harness: self.harness(provider).to_owned(),
            model: defaults.remove("model"),
            effort: defaults.remove("effort").filter(|_| !in_model),
        }
    }

    /// A provider's option defaults, its bases' first.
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
            let named = agent.provider.as_deref().unwrap_or_default();
            // A dispatcher that names no provider starts no harness.
            let provider = match agent.name.as_str() {
                "control-dispatcher" => named,
                _ => self.provider_of(named),
            };
            let dir = agent.dir.clone().unwrap_or_default();
            agents
                .entry((dir, agent.name.clone()))
                .or_default()
                .insert(self.runs(provider, agent.option_defaults.as_ref()));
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
    let (was, will) = (now.config.resolved(), new.config.resolved());
    let agents: BTreeMap<&str, Key> = (now.listed.iter().chain(&new.listed))
        .map(|agent| (agent.qualified_name.as_str(), agent.key()))
        .collect();
    let mut differ = 0;
    for (name, key) in &agents {
        let (was, will) = (was.get(key), will.get(key));
        if was != will {
            differ += 1;
            println!("{name}: {} -> {}", show(was), show(will));
        }
    }
    println!("{differ} of {} agents differ", agents.len());
}

/// What Gas City says of `city`, with `lines`, where given, as its file in
/// force. It is asked in a shadow, so that the asking writes nothing into the
/// city, and by `--city` alone, so that it reaches no other.
fn load(city: &Path, env: &Env, lines: Option<&str>) -> Result<Loaded, String> {
    let shadow = Shadow::make(city, lines)?;
    let ask = |args: &[&str]| {
        let mut full: Vec<OsString> = vec!["--city".into(), (&shadow.0).into()];
        full.extend(args.iter().map(OsString::from));
        let bound = Duration::from_secs(300);
        let env = copy_env(env);
        run_bounded("gc".as_ref(), &full, &shadow.0, &env, &[], None, bound)
            .map_err(|error| format!("gc {}: {error}", args.join(" ")))
    };
    let read = |error: serde_json::Error| format!("cannot read gc's answer: {error}");
    let shown: Shown =
        serde_json::from_str(&ask(&["config", "show", "--json"])?.stdout).map_err(read)?;
    let listing: Listing =
        serde_json::from_str(&ask(&["agent", "list", "--json"])?.stdout).map_err(read)?;
    Ok(Loaded {
        listed: listing.agents,
        config: shown.config,
    })
}

/// A directory of links beside the city's, so that every name relative to the
/// city or its parent reaches the same file, with a `city.toml` of its own. It
/// has no `.gc`, where Gas City writes. Dropping it removes it.
struct Shadow(PathBuf);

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
        shadow.push(format!(".models-{}", std::process::id()));
        let shadow = city.with_file_name(shadow);

        let text = fs::read_to_string(city.join("city.toml")).map_err(io)?;
        let mut config: toml::Table = text
            .parse()
            .map_err(|error: toml::de::Error| failed(error.to_string()))?;
        let candidate = "models-candidate.toml";
        let mut include: Vec<toml::Value> = config
            .get("include")
            .and_then(toml::Value::as_array)
            .cloned()
            .unwrap_or_default();
        let in_force = |file: &toml::Value| {
            file.as_str()
                .filter(|file| IN_FORCE.iter().any(|path| file.ends_with(path)))
                .map(|file| city.join(file).display().to_string())
        };
        let at = include
            .iter()
            .enumerate()
            .find_map(|(at, file)| Some((at, in_force(file)?)));
        match (at, lines) {
            (Some((at, _)), Some(_)) => include[at] = candidate.into(),
            (Some((at, present)), None) => include[at] = present.into(),
            (None, Some(_)) => include.push(candidate.into()),
            (None, None) => {}
        }
        config.insert("include".into(), include.into());
        let config = toml::to_string(&config).map_err(|error| failed(error.to_string()))?;

        fs::create_dir(&shadow).map_err(io)?;
        let shadow = Self(shadow);
        for entry in fs::read_dir(&city).map_err(io)? {
            let name = entry.map_err(io)?.file_name();
            if name != "city.toml" && name != ".gc" {
                symlink(city.join(&name), shadow.0.join(&name)).map_err(io)?;
            }
        }
        fs::write(shadow.0.join("city.toml"), config).map_err(io)?;
        if let Some(lines) = lines {
            fs::write(shadow.0.join(candidate), lines).map_err(io)?;
        }
        Ok(shadow)
    }
}

impl Drop for Shadow {
    fn drop(&mut self) {
        // This removes a link and never what it reaches.
        let _ = fs::remove_dir_all(&self.0);
    }
}
