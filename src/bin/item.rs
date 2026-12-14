use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{ArgGroup, Parser, Subcommand, value_parser};
use weforge_method::item::{
    ItemError,
    acts::{Acts, Capture, Change, SetDown},
    backup,
    bead::Party,
    load, status,
    store::Store,
};

#[derive(Parser)]
#[command(
    name = "weforge-item",
    version = weforge_method::version::commit_and_version(),
    about = "Keep the liaison's items in their own store.",
    disable_help_subcommand = true
)]
struct Cli {
    /// City path, otherwise GC_CITY.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
    #[command(subcommand)]
    act: Act,
}

#[derive(Subcommand)]
enum Act {
    /// Make the liaison's store.
    Init,
    /// Queue a new item.
    Capture {
        #[arg(long)]
        title: String,
        #[arg(long, value_enum)]
        to: Party,
        #[arg(long, value_parser = value_parser!(u8).range(0..=4))]
        priority: Option<u8>,
        #[arg(long)]
        due: Option<String>,
        #[arg(long, value_name = "POINTER")]
        points: Vec<String>,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        private: bool,
        #[arg(long)]
        line: Option<String>,
    },
    /// Put an item in hand and open its record.
    TakeUp { id: String },
    /// Add to an item's record.
    Note {
        id: String,
        #[arg(long)]
        key: Option<String>,
        #[arg(long)]
        arrived: bool,
        #[arg(required_unless_present = "arrived")]
        text: Option<String>,
    },
    /// Change an item's fields.
    Change {
        id: String,
        #[arg(long, value_name = "POINTER")]
        add: Vec<String>,
        #[arg(long, value_name = "POINTER")]
        remove: Vec<String>,
        #[arg(long, value_parser = value_parser!(u8).range(0..=4))]
        priority: Option<u8>,
        #[arg(long)]
        due: Option<String>,
        #[arg(long, conflicts_with = "due")]
        no_due: bool,
        #[arg(long, value_enum)]
        to: Option<Party>,
        #[arg(long)]
        requeue: bool,
    },
    /// Put an item back in the queue or mark it waiting.
    #[command(group(ArgGroup::new("destination").required(true).args(["queued", "waiting_on", "waiting"])))]
    SetDown {
        id: String,
        #[arg(long)]
        queued: bool,
        #[arg(long)]
        waiting_on: Option<String>,
        #[arg(long)]
        waiting: bool,
        #[arg(long)]
        line: Option<String>,
    },
    /// Close an item.
    Close {
        id: String,
        #[arg(long)]
        reason: Option<String>,
    },
    /// List open items.
    List,
    /// Return items left in hand to the queue and list open items.
    Start,
    /// Check whether an item is in hand.
    Boundary,
    /// Print the liaison's prompt status.
    Status,
    /// Record the start hook's session information.
    Session,
    /// Back up the liaison's store.
    Backup,
}

fn run(cli: Cli, env: &HashMap<OsString, OsString>) -> Result<(), ItemError> {
    let hook = matches!(cli.act, Act::Status | Act::Session);
    if hook
        && env.get(OsStr::new("GC_ALIAS")).map(OsString::as_os_str) != Some(OsStr::new("liaison"))
    {
        return Ok(());
    }
    let city = cli
        .city
        .or_else(|| {
            env.get(OsStr::new("GC_CITY"))
                .filter(|value| !value.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| ItemError::Usage("give --city or set GC_CITY".into()))
        .and_then(|city| {
            std::path::absolute(city)
                .map_err(|error| ItemError::Failed(format!("city path: {error}")))
        });
    let city = match city {
        Ok(city) => city,
        Err(_) if hook => return Ok(()),
        Err(error) => return Err(error),
    };
    let store = Store::at(&city);
    let acts = Acts::new(&store, &city, env);

    match cli.act {
        Act::Init => {
            store.init(&city, env)?;
            println!("store: {}", store.root().display());
            Ok(())
        }
        Act::Status => {
            if let Some(line) = status::line(&city, env) {
                let _ = writeln!(io::stdout().lock(), "{line}");
            }
            Ok(())
        }
        Act::Session => {
            if store.exists() {
                load::record_session(&store, env, io::stdin().lock());
            }
            Ok(())
        }
        Act::Backup => {
            println!("backup: {}", backup::run(&store, &city, env)?);
            Ok(())
        }
        Act::Boundary => acts.boundary(),
        _ if !store.exists() => Err(ItemError::NoStore),
        Act::Capture {
            title,
            to,
            priority,
            due,
            points,
            key,
            private,
            line,
        } => {
            let item = acts.capture(Capture {
                title: &title,
                party: to,
                priority,
                due: due.as_deref(),
                points: &points,
                key: key.as_deref(),
                private,
                line: line.as_deref(),
            })?;
            let suffix = if item.existing { " existing" } else { "" };
            println!("item: {}{suffix}", item.id);
            Ok(())
        }
        Act::TakeUp { id } => {
            let until = Instant::now() + Duration::from_secs(20);
            weforge_method::process::end_by(until);
            println!("{}", acts.take_up(&id, until)?);
            Ok(())
        }
        Act::SetDown {
            id,
            waiting_on,
            waiting,
            line,
            ..
        } => {
            let destination = match (waiting_on.as_deref(), waiting) {
                (Some(pointer), _) => SetDown::WaitingOn(pointer),
                (None, true) => SetDown::Waiting,
                (None, false) => SetDown::Queued,
            };
            println!("{}", acts.set_down(&id, destination, line.as_deref())?);
            Ok(())
        }
        Act::Note {
            id,
            key,
            arrived,
            text,
        } => {
            acts.note(&id, key.as_deref(), arrived, text.as_deref())?;
            println!("noted: {id}");
            Ok(())
        }
        Act::Change {
            id,
            add,
            remove,
            priority,
            due,
            no_due,
            to,
            requeue,
        } => {
            acts.change(
                &id,
                Change {
                    add: &add,
                    remove: &remove,
                    priority,
                    due: due.as_deref(),
                    no_due,
                    to,
                    requeue,
                },
            )?;
            println!("changed: {id}");
            Ok(())
        }
        Act::Close { id, reason } => {
            acts.close(&id, reason.as_deref())?;
            println!("closed: {id}");
            Ok(())
        }
        Act::List => {
            println!("{}", acts.list()?);
            Ok(())
        }
        Act::Start => {
            println!("{}", acts.start()?);
            Ok(())
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli, &std::env::vars_os().collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(error.exit_code())
        }
    }
}
