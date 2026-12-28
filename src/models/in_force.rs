//! The lines Gas City starts sessions from, written from the table into the file
//! in force, which `city.toml` includes. The file is replaced only once Gas
//! City, reading it in a shadow of the city, runs every agent as written, so a
//! refused table or result leaves the last good lines standing.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::harness;
use crate::process::{CommandError, Output, run_bounded};
use crate::scratch_city::{Env, copy_env};

use super::table::{Runs, Table};

/// The first line of the file in force says which program wrote it.
const HEADER: &str = "# weforge-models refresh writes this file; city.toml includes it.";
/// The old program's first line, to be dropped with that program.
const OLD_HEADER: &str = "# weforge-policy apply writes this file; city.toml includes it.";

#[derive(Debug, Default, clap::Args)]
pub struct Options {
    /// Read the table and load its lines, and write nothing.
    #[arg(long)]
    pub check: bool,
    /// The table to read, in place of the city's `models.toml`.
    #[arg(long, value_name = "FILE")]
    pub table: Option<PathBuf>,
    /// Print each agent whose provider, model or effort differs from what
    /// this city runs now.
    #[arg(long, value_name = "CITY")]
    pub against: Option<PathBuf>,
    /// Leave out every agent that this city, the one about to be moved to,
    /// no longer has.
    #[arg(long, value_name = "CITY")]
    pub next: Option<PathBuf>,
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
    let table_path = options.table.clone();
    let table = Table::read(&table_path.unwrap_or_else(|| city.join("models.toml")))?;

    // The agents are asked for with the provider lines alone in force, so that
    // a city that a line now stops from loading can still be mended.
    let providers = providers(&table)?;
    let mut bare = load(city, env, Some(&render(&providers, Vec::new())?))?;
    if let Some(next) = &options.next {
        let next = load(next, env, Some(&render(&providers, Vec::new())?))?;
        let kept: BTreeSet<_> = next
            .listed
            .iter()
            .map(|agent| &agent.qualified_name)
            .collect();
        bare.listed
            .retain(|agent| kept.contains(&agent.qualified_name));
    }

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

    let mut expected = Agents::new();
    for (agent, runs) in &choices {
        expected.entry(agent.key()).or_default().push(runs.clone());
    }
    expected.values_mut().for_each(|runs| runs.sort());
    let loaded = load(city, env, Some(&text))?;
    let wrong = loaded.wrong(&table, providers.keys(), &expected)?;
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
        let new = dir.join("in-force.toml.new");
        fs::write(&owed, "")
            .and_then(|()| fs::write(&new, &text))
            .and_then(|()| fs::rename(&new, &file))
            .map_err(|error| format!("cannot write {}: {error}", file.display()))?;
        println!("wrote: {}", file.display());
    }
    if owed.exists() {
        reload(city, env).map_err(|error| {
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
        .filter(|name| harness::named(name).is_some_and(|harness| harness.provider_section))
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
        agents: &Agents,
    ) -> Result<Vec<String>, String> {
        let resolved = self.config.resolved();
        let line = |who: String, written: &[Runs], given: &[Runs]| {
            (written != given).then(|| {
                let (written, given) = (show(written), show(given));
                format!("{who}: written {written}, Gas City gives it {given}")
            })
        };
        let mut wrong: Vec<String> = agents
            .iter()
            .filter_map(|(key, runs)| {
                let given = resolved.get(key).map_or(&[][..], Vec::as_slice);
                line(self.names(key), runs, given)
            })
            .collect();
        for name in providers {
            let written = [table.start(name)?];
            let given = [self.config.runs(name, None)];
            wrong.extend(line(format!("provider {name}"), &written, &given));
        }
        Ok(wrong)
    }

    fn names(&self, key: &Key) -> String {
        let names: Vec<&str> = self
            .listed
            .iter()
            .filter(|agent| agent.key() == *key)
            .map(|agent| agent.qualified_name.as_str())
            .collect();
        names.join(" and ")
    }
}

/// An agent's rig and bare name, by which both of Gas City's answers know it.
/// A bound agent and a bare one can share it.
type Key = (String, String);
type Agents = BTreeMap<Key, Vec<Runs>>;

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
                .push(self.runs(provider, agent.option_defaults.as_ref()));
        }
        agents.values_mut().for_each(|runs| runs.sort());
        agents
    }
}

fn show(runs: &[Runs]) -> String {
    let one = |runs: &Runs| {
        if runs.provider.is_empty() {
            return "no harness".to_owned();
        }
        let part = |part: &Option<String>| {
            part.as_deref()
                .map_or_else(String::new, |p| format!(" {p}"))
        };
        format!(
            "{}{}{}",
            runs.provider,
            part(&runs.model),
            part(&runs.effort)
        )
    };
    runs.iter().map(one).collect::<Vec<_>>().join(" and ")
}

fn print_differences(now: &Loaded, new: &Loaded) {
    let (was, will) = (now.config.resolved(), new.config.resolved());
    let keys: BTreeSet<&Key> = was.keys().chain(will.keys()).collect();
    let count = |agents: &Agents, key: &Key| agents.get(key).map_or(1, Vec::len);
    let (mut differ, mut all) = (0, 0);
    for key in keys {
        let side = |agents: &Agents| agents.get(key).map_or("absent".to_owned(), |r| show(r));
        all += count(&will, key);
        if was.get(key) != will.get(key) {
            differ += count(&will, key);
            let names = match new.names(key) {
                names if names.is_empty() => now.names(key),
                names => names,
            };
            println!("{names}: {} -> {}", side(&was), side(&will));
        }
    }
    println!("{differ} of {all} agents differ");
}

/// What Gas City says of `city`, or, given `lines`, of its shadow with them as
/// the file in force.
fn load(city: &Path, env: &Env, lines: Option<&str>) -> Result<Loaded, String> {
    let shadow = lines.map(|lines| Shadow::make(city, lines)).transpose()?;
    let city = shadow.as_ref().map_or(city, |shadow| &shadow.0);
    let ask = |args: &[&str]| {
        gc(city, env, args, Duration::from_secs(300))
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

/// `gc` on `city`, which it is told by `--city` alone, so that a run on a copy
/// of a city reaches no other.
fn gc(city: &Path, env: &Env, args: &[&str], bound: Duration) -> Result<Output, CommandError> {
    let mut full: Vec<OsString> = vec!["--city".into(), city.into()];
    full.extend(args.iter().map(OsString::from));
    run_bounded("gc".as_ref(), &full, city, &copy_env(env), &[], None, bound)
}

/// `gc reload --soft`, which no session restarts for, asked again while another
/// reload holds it back or it outlasts gc's own wait.
fn reload(city: &Path, env: &Env) -> Result<(), CommandError> {
    let deadline = Instant::now() + Duration::from_secs(600);
    loop {
        // gc's wait, and on top the time it gives the controller to take the
        // request.
        let args = ["reload", "--soft", "--timeout", "5m"];
        let Err(error) = gc(city, env, &args, Duration::from_secs(450)) else {
            return Ok(());
        };
        let busy = error
            .output
            .contains("another reload is already in progress")
            || error
                .output
                .contains("Reload did not finish before timeout")
            || (error.status == -1 && error.output.starts_with("timed out"));
        if !busy || Instant::now() >= deadline {
            return Err(error);
        }
        thread::sleep(Duration::from_secs(3));
    }
}

/// A directory of links beside the city's, so that every name relative to the
/// city or its parent reaches the same file, with a `city.toml` of its own
/// whose file in force is the given lines. Dropping it removes it.
struct Shadow(PathBuf);

impl Shadow {
    fn make(city: &Path, lines: &str) -> Result<Self, String> {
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
        let lines_name = "models-candidate.toml";
        let mut include: Vec<toml::Value> = config
            .get("include")
            .and_then(toml::Value::as_array)
            .cloned()
            .unwrap_or_default();
        include.retain(|file| !file.as_str().is_some_and(|file| in_force(&city.join(file))));
        include.push(lines_name.into());
        config.insert("include".into(), include.into());
        let config = toml::to_string(&config).map_err(|error| failed(error.to_string()))?;

        fs::create_dir(&shadow).map_err(io)?;
        let shadow = Self(shadow);
        for entry in fs::read_dir(&city).map_err(io)? {
            let name = entry.map_err(io)?.file_name();
            if name != "city.toml" {
                symlink(city.join(&name), shadow.0.join(&name)).map_err(io)?;
            }
        }
        fs::write(shadow.0.join("city.toml"), config).map_err(io)?;
        fs::write(shadow.0.join(lines_name), lines).map_err(io)?;
        Ok(shadow)
    }
}

impl Drop for Shadow {
    fn drop(&mut self) {
        // This removes a link and never what it reaches.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Whether an included file is a file in force, of this program or the old one.
fn in_force(file: &Path) -> bool {
    match fs::read_to_string(file) {
        Ok(text) => text
            .lines()
            .next()
            .is_some_and(|first| first == HEADER || first == OLD_HEADER),
        // Not yet written.
        Err(_) => file.ends_with("weforge-models/in-force.toml"),
    }
}
