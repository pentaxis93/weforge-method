//! The public serving record for a person's own pack.

use crate::{capacity, clock::Utc, process};
use std::path::Path;
use std::time::Duration;

pub mod state;

pub type Env = capacity::Env;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Strategy {
        #[command(subcommand)]
        command: Strategy,
    },
}

#[derive(Debug, clap::Subcommand)]
pub enum Strategy {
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
        let text = self.call(&["rig", "list", "--json"])?;
        let listing: serde_json::Value = serde_json::from_str(&text)
            .map_err(|_| Error::read("could not read the city's store prefixes"))?;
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
    let result = capacity::city(city, env)
        .map_err(Error::refuse)
        .and_then(|city| {
            let ctx = Context { city: &city, env };
            match command {
                Command::Strategy {
                    command:
                        Strategy::Start {
                            since,
                            again,
                            reason,
                        },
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
