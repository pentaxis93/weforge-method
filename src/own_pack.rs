//! The public serving record for a person's own pack.

use crate::{capacity, clock::Utc, process};
use std::path::Path;
use std::time::Duration;

mod check;
pub mod hooks;
pub mod state;

pub type Env = capacity::Env;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Check,
    Strategy {
        #[command(subcommand)]
        command: Strategy,
    },
}

#[derive(Debug, clap::Subcommand)]
pub enum Strategy {
    Owed {
        #[arg(long, value_name = "SLUG")]
        feature: Option<String>,
        #[arg(long)]
        json: bool,
    },
    Served {
        #[arg(long, value_name = "TIME")]
        through: Option<String>,
        #[arg(value_name = "KEY")]
        keys: Vec<String>,
        #[arg(long = "pass", value_name = "KEY", num_args = 1..)]
        pass: Vec<String>,
    },
    Start {
        #[arg(long, value_name = "TIME")]
        since: Option<String>,
        #[arg(long, requires = "reason")]
        again: bool,
        #[arg(long, requires = "again", value_name = "TEXT")]
        reason: Option<String>,
    },
}

struct Error {
    code: i32,
    message: String,
}

impl Error {
    fn read(message: impl Into<String>) -> Self {
        Self {
            code: 1,
            message: message.into(),
        }
    }
    fn refuse(message: impl Into<String>) -> Self {
        Self {
            code: 2,
            message: message.into(),
        }
    }
}

struct Context<'a> {
    city: &'a Path,
    env: &'a Env,
}

impl Context<'_> {
    fn call(&self, args: &[&str]) -> Result<String, Error> {
        let mut full = vec!["--city".into(), self.city.as_os_str().to_owned()];
        full.extend(args.iter().map(Into::into));
        process::run_bounded(
            "gc".as_ref(),
            &full,
            self.city,
            self.env,
            &[],
            None,
            Duration::from_secs(20),
        )
        .map(|output| output.stdout)
        .map_err(|_| Error::read("could not read or write the city's scope"))
    }

    fn list(&self, args: &[&str]) -> Result<Vec<serde_json::Value>, Error> {
        let text = self.call(args)?;
        let rows: Vec<serde_json::Value> = serde_json::from_str(&text)
            .map_err(|_| Error::read("could not read the city's scope"))?;
        if rows.iter().any(|row| !row.is_object()) {
            return Err(Error::read("could not read the city's scope"));
        }
        Ok(rows)
    }

    fn reason_names_store_id(&self, reason: &str) -> Result<bool, Error> {
        let listing = crate::rigs::listing_or(self.city, || {
            let text = self.call(&["rig", "list", "--json"])?;
            serde_json::from_str::<serde_json::Value>(&text)
                .map_err(|_| Error::read("could not read the city's store prefixes"))
        })?;
        let rigs = listing["rigs"]
            .as_array()
            .filter(|rigs| !rigs.is_empty())
            .ok_or_else(|| Error::read("could not read the city's store prefixes"))?;
        let prefixes = rigs
            .iter()
            .map(|rig| {
                rig["prefix"]
                    .as_str()
                    .filter(|prefix| !prefix.trim().is_empty())
                    .map(regex::escape)
                    .ok_or_else(|| Error::read("could not read the city's store prefixes"))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let ids = regex::Regex::new(&format!(
            r"\b(?:{})-[a-z0-9]+(?:\.[0-9]+)*\b",
            prefixes.join("|")
        ))
        .map_err(|_| Error::read("could not read the city's store prefixes"))?;
        Ok(ids.is_match(reason))
    }
}

pub fn run(city: Option<&Path>, command: Command, env: &Env) -> i32 {
    match command {
        Command::Check => check::run(city, env),
        Command::Strategy { command } => strategy(city, command, env),
    }
}

fn strategy(city: Option<&Path>, command: Strategy, env: &Env) -> i32 {
    let result = capacity::city(city, env)
        .map_err(Error::refuse)
        .and_then(|city| {
            let ctx = Context { city: &city, env };
            match command {
                Strategy::Owed { feature, json } => owed(&ctx, feature.as_deref(), json),
                Strategy::Served {
                    through,
                    keys,
                    pass,
                } => served(&ctx, through.as_deref(), &keys, &pass),
                Strategy::Start {
                    since,
                    again,
                    reason,
                } => start(&ctx, since.as_deref(), again, reason.as_deref()),
            }
        });
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("strategy: {}", error.message);
            error.code
        }
    }
}

fn start(
    ctx: &Context<'_>,
    since: Option<&str>,
    again: bool,
    reason: Option<&str>,
) -> Result<(), Error> {
    let now = Utc::now(ctx.env).map_err(|error| Error::refuse(error.to_string()))?;
    let at = since
        .map(Utc::parse)
        .transpose()
        .map_err(|error| Error::refuse(error.to_string()))?
        .unwrap_or(now);
    if at > now {
        return Err(Error::refuse("--since must not be later than now"));
    }
    if let Some(reason) = reason {
        if reason.trim().is_empty() {
            return Err(Error::refuse("--again requires a reason"));
        }
        if regex::Regex::new(r"(?i)\b[a-z][a-z0-9+.-]*://|\bwww\.")
            .unwrap()
            .is_match(reason)
        {
            return Err(Error::refuse("reason must not name a URL"));
        }
        if ctx.reason_names_store_id(reason)? {
            return Err(Error::refuse("reason must not name a store ID"));
        }
    }
    let record = state::find(ctx)?;
    if let Some(record) = &record
        && !again
    {
        return Err(Error::refuse(match &record.closed_at {
            Some(closed) => format!("record closed at {closed}; use --again --reason <text>"),
            None => format!("record already begun {}", record.state.begun),
        }));
    }
    if again && record.is_none() {
        return Err(Error::refuse("no strategy record to begin again"));
    }
    let rows = ctx.list(&["bd", "list", "--all", "--json", "-n", "0"])?;
    let at = at.to_string();
    let mut state = state::State::new(&at, &rows)?;
    // Snapshot fields describe the moment they were read even with an earlier start.
    for change in state.changes.values_mut() {
        change.at = now.to_string();
    }
    state.check_bound()?;
    let id = match record {
        Some(record) => {
            state.write(ctx, &record.id, again, record.closed_at.is_some())?;
            record.id
        }
        None => {
            let metadata = state.metadata()?;
            let created = ctx.call(&[
                "bd",
                "create",
                "--title",
                "weforge: the record of what the operator's strategy tool has been served",
                "--type",
                "task",
                "--priority",
                "2",
                "--label",
                "strategy",
                "--metadata",
                &metadata,
                "--json",
            ])?;
            let created: serde_json::Value = serde_json::from_str(&created)
                .map_err(|_| Error::read("could not read the created strategy bead"))?;
            let row = created
                .as_array()
                .and_then(|rows| rows.first())
                .unwrap_or(&created);
            let id = row["id"]
                .as_str()
                .filter(|id| !id.is_empty())
                .ok_or_else(|| Error::read("created strategy bead has no id"))?;
            id.to_owned()
        }
    };
    if let Some(reason) = reason {
        ctx.call(&[
            "bd",
            "comments",
            "add",
            &id,
            &format!("begun again at {at}: {reason}"),
        ])?;
    }
    println!("record: begun {at}");
    Ok(())
}

fn owed(ctx: &Context<'_>, change: Option<&str>, json: bool) -> Result<(), Error> {
    // Whole-change inspection reports the standing record too, while the
    // derivation ignores its cursor and done entries for that form.
    let record = state::find(ctx)?;
    if change.is_none()
        && record
            .as_ref()
            .is_none_or(|record| record.closed_at.is_some())
    {
        if json {
            let through = Utc::now(ctx.env).map_err(|error| Error::refuse(error.to_string()))?;
            println!(
                "{}",
                serde_json::json!({
                    "begun":record.as_ref().map(|r| &r.state.begun),
                    "before":record.as_ref().map(|r| &r.state.before),
                    "through":through.to_string(), "owed":[]
                })
            );
        } else if let Some(closed) = record.as_ref().and_then(|r| r.closed_at.as_deref()) {
            println!(
                "record: closed at {closed}; begin it again with gc weforge-method strategy start --again --reason <why>"
            );
        } else {
            println!(
                "record: not begun; the Mayor begins it with gc weforge-method strategy start"
            );
        }
        return Ok(());
    }
    let through = Utc::now(ctx.env)
        .map_err(|error| Error::refuse(error.to_string()))?
        .to_string();
    let snapshot = Snapshot::read(ctx, record.as_ref(), change, &[])?;
    let owed = snapshot.hooks(ctx, record.as_ref(), change, &through)?;
    if json {
        println!(
            "{}",
            serde_json::json!({
                "begun":record.as_ref().map(|r| &r.state.begun),
                "before":record.as_ref().map(|r| &r.state.before),
                "through":through,"owed":owed
            })
        );
    } else {
        if let Some(closed) = record
            .as_ref()
            .and_then(|record| record.closed_at.as_deref())
        {
            println!(
                "record: closed at {closed}; begin it again with gc weforge-method strategy start --again --reason <why>"
            );
        } else if let Some(record) = &record {
            println!(
                "record: begun {}, done before {}",
                record.state.begun, record.state.before
            );
        } else {
            println!(
                "record: not begun; the Mayor begins it with gc weforge-method strategy start"
            );
        }
        for hook in owed {
            println!(
                "{}: {} {} {}",
                if hook.candidate { "candidate" } else { "owed" },
                hook.key,
                hook.at.as_deref().unwrap_or("-"),
                hook.what
            );
        }
        println!("through: {through}");
    }
    Ok(())
}

/// One planning snapshot supplies both the hooks and the pipeline being recorded.
struct Snapshot {
    stores: capacity::pipeline::Stores,
    mail: Vec<serde_json::Value>,
    comments: std::collections::BTreeMap<String, Vec<serde_json::Value>>,
    pipeline: std::collections::BTreeMap<String, String>,
}

impl Snapshot {
    fn read(
        ctx: &Context<'_>,
        record: Option<&state::Standing>,
        change: Option<&str>,
        named_changes: &[&str],
    ) -> Result<Self, Error> {
        let (stores, unreadable) = capacity::pipeline::read(ctx.city, ctx.env);
        if let Some(scope) = unreadable
            .iter()
            .find(|scope| matches!(scope.as_str(), "the city" | "rigs"))
        {
            return Err(Error::read(format!("could not read {scope} scope")));
        }
        let mail = ctx.list(&[
            "bd",
            "list",
            "--all",
            "--include-ephemeral",
            "--type",
            "message",
            "--json",
            "-n",
            "0",
        ])?;
        let mut comments = std::collections::BTreeMap::new();
        for epic in &stores.city {
            let Some(slug) = capacity::pipeline::change_epic_slug(epic, &stores.city) else {
                continue;
            };
            if change.is_some_and(|wanted| wanted != slug)
                || epic["comment_count"].as_u64().unwrap_or(0) == 0
            {
                continue;
            }
            let current = named_changes.contains(&slug)
                || epic["status"] != "closed"
                || change.is_some()
                || record.is_some_and(|record| {
                    hooks::text(epic, "closed_at")
                        .and_then(|at| Utc::parse(at).ok())
                        .is_some_and(|at| {
                            Utc::parse(&record.state.before).is_ok_and(|before| at >= before)
                        })
                });
            if current {
                let id = hooks::text(epic, "id")
                    .ok_or_else(|| Error::read("could not read the city's scope: feature id"))?;
                comments.insert(id.to_owned(), ctx.list(&["bd", "comments", id, "--json"])?);
            }
        }
        // The standing bead's comments hold the charge records of the hands
        // that served the tool, which outlive the charge's metadata.
        if let Some(record) = record {
            let commented = stores.city.iter().any(|row| {
                hooks::text(row, "id") == Some(record.id.as_str())
                    && row["comment_count"].as_u64().unwrap_or(0) > 0
            });
            if commented {
                comments.insert(
                    record.id.clone(),
                    ctx.list(&["bd", "comments", &record.id, "--json"])?,
                );
            }
        }
        let pipeline = capacity::pipeline::pipeline(&stores, &|_| Ok(None));
        if !pipeline.unreadable.is_empty() {
            return Err(Error::read("could not read the city's pipeline"));
        }
        let pipeline = pipeline
            .lines
            .into_iter()
            .map(|line| (line.slug, line.stage.name().to_owned()))
            .collect();
        Ok(Self {
            stores,
            mail,
            comments,
            pipeline,
        })
    }

    fn hooks(
        &self,
        ctx: &Context<'_>,
        record: Option<&state::Standing>,
        change: Option<&str>,
        through: &str,
    ) -> Result<Vec<hooks::Hook>, Error> {
        hooks::derive(
            &hooks::Facts {
                stores: &self.stores,
                mail: &self.mail,
                comments: &self.comments,
                pipeline: &self.pipeline,
                state: record.map(|r| &r.state),
                standing_id: record.map(|r| r.id.as_str()),
                change,
                through,
            },
            &|value| digest(ctx, value),
        )
        .map_err(|message| {
            if message == "unknown feature slug" {
                Error::refuse(message)
            } else {
                Error::read(message)
            }
        })
    }
}

fn digest(ctx: &Context<'_>, value: &str) -> Result<String, String> {
    let output = process::run_bounded(
        "sha256sum".as_ref(),
        &[],
        ctx.city,
        ctx.env,
        &[],
        Some(value.as_bytes()),
        Duration::from_secs(20),
    )
    .map_err(|_| "could not read the city's scope: digest failed".to_owned())?;
    let digest = output.stdout.split_whitespace().next().unwrap_or("");
    if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("could not read the city's scope: invalid digest".into());
    }
    Ok(digest[..12].to_ascii_lowercase())
}

fn served(
    ctx: &Context<'_>,
    through: Option<&str>,
    keys: &[String],
    pass: &[String],
) -> Result<(), Error> {
    use state::{Disposition, Done};
    use std::collections::{BTreeMap, BTreeSet};
    let now = Utc::now(ctx.env).map_err(|error| Error::refuse(error.to_string()))?;
    let through = through
        .map(Utc::parse)
        .transpose()
        .map_err(|error| Error::refuse(error.to_string()))?;
    if through.is_some_and(|at| at > now) {
        return Err(Error::refuse("--through must not be later than now"));
    }
    let mut record = state::find(ctx)?.ok_or_else(|| Error::refuse("record: not begun"))?;
    if let Some(closed) = &record.closed_at {
        return Err(Error::refuse(format!("record closed at {closed}")));
    }
    let targets: BTreeSet<_> = keys
        .iter()
        .chain(pass)
        .filter_map(|key| key.split_once(':').map(|(target, _)| target))
        .filter(|target| *target != "city")
        .collect();
    let named_changes: Vec<_> = targets.iter().copied().collect();
    let snapshot = Snapshot::read(ctx, Some(&record), None, &named_changes)?;
    let current = snapshot.hooks(ctx, Some(&record), None, &now.to_string())?;
    let mut available: BTreeMap<String, hooks::Hook> =
        current.iter().map(|h| (h.key.clone(), h.clone())).collect();
    // Whole-change keys can name records before the cursor, including epic fields.
    for target in targets {
        if !snapshot.stores.city.iter().any(|row| {
            capacity::pipeline::change_epic_slug(row, &snapshot.stores.city) == Some(target)
        }) {
            continue;
        }
        for hook in snapshot.hooks(ctx, Some(&record), Some(target), &now.to_string())? {
            available.entry(hook.key.clone()).or_insert(hook);
        }
    }
    let renamed = |list: &[String]| -> Vec<String> {
        list.iter().map(|key| state::current_key(key)).collect()
    };
    let (keys, pass) = (&renamed(keys), &renamed(pass));
    let requested: BTreeSet<_> = keys.iter().chain(pass).map(String::as_str).collect();
    let mut selected = BTreeMap::new();
    let mut output = Vec::new();
    for (list, passed) in [(keys, false), (pass, true)] {
        for key in list {
            if selected.contains_key(key) {
                continue;
            }
            let Some(hook) = available.get(key) else {
                output.push(format!("stale: {key}"));
                continue;
            };
            if passed && !hook.candidate {
                return Err(Error::refuse(format!("--pass requires a candidate: {key}")));
            }
            let before = Utc::parse(&record.state.before)
                .map_err(|error| Error::refuse(error.to_string()))?;
            if hook
                .at
                .as_deref()
                .and_then(|at| Utc::parse(at).ok())
                .is_some_and(|at| at < before)
                || record.state.done.iter().any(|done| done.key == *key)
            {
                output.push(format!("done: {key}"));
                continue;
            }
            selected.insert(key.clone(), (hook.clone(), passed));
        }
    }
    if let Some(through) = through {
        for hook in &current {
            if hook.candidate
                && !requested.contains(hook.key.as_str())
                && hook
                    .at
                    .as_deref()
                    .and_then(|at| Utc::parse(at).ok())
                    .is_some_and(|at| at < through)
            {
                selected.insert(hook.key.clone(), (hook.clone(), true));
            }
        }
    }
    let fields = state::changes(&snapshot.stores.city, &now.to_string())?;
    let mut changed = BTreeSet::new();
    let mut passed_count = 0;
    // Keep done entries in record order, independent of argument order.
    let mut selected: Vec<_> = selected.into_values().collect();
    selected.sort_by(|(a, _), (b, _)| {
        a.at.is_none()
            .cmp(&b.at.is_none())
            .then(a.at.cmp(&b.at))
            .then(a.key.cmp(&b.key))
    });
    for (hook, passed) in selected {
        if passed {
            passed_count += 1;
        } else {
            output.push(format!("served: {}", hook.key));
        }
        if hook.hook == "position" {
            record.state.pipeline = Some(snapshot.pipeline.clone());
        } else if let Some(at) = hook.at {
            record.state.done.push(Done {
                key: hook.key,
                at,
                disposition: if passed {
                    Disposition::Passed
                } else {
                    Disposition::Served
                },
            });
        }
        if hook.hook == "course-changed" && hook.epic_record {
            changed.insert(hook.target);
        }
    }
    for (slug, fields) in fields {
        if !record.state.changes.contains_key(&slug) || changed.contains(&slug) {
            record.state.changes.insert(slug, fields);
        }
    }
    let remaining = snapshot.hooks(ctx, Some(&record), None, &now.to_string())?;
    let oldest = remaining
        .iter()
        .filter_map(|hook| hook.at.as_deref())
        .filter_map(|at| Utc::parse(at).ok())
        .min()
        .or(through);
    if let Some(at) = oldest {
        let before =
            Utc::parse(&record.state.before).map_err(|error| Error::refuse(error.to_string()))?;
        record.state.before = at.max(before).to_string();
    }
    record
        .state
        .done
        .retain(|done| done.at >= record.state.before);
    record.state.write(ctx, &record.id, false, false)?;
    for line in output {
        println!("{line}");
    }
    println!("passed: {passed_count}");
    Ok(())
}
