//! Measure what the city spends on coordinating its own work.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::benchmark::counts::{Args, run};
use weforge_method::benchmark::reading::{self, Starter};
use weforge_method::benchmark::session;
use weforge_method::benchmark::watch;
use weforge_method::close::find_city;

#[derive(Parser)]
#[command(
    name = "weforge-benchmark",
    version = weforge_method::version::commit_and_version(),
    about = "Measure what the city spends on coordinating its own work."
)]
struct Cli {
    #[command(subcommand)]
    verb: Verb,
}

#[derive(Subcommand)]
enum Verb {
    /// Count the config loads of the measured gc commands, one line each:
    /// `<what> <n>`, or `<what> unknown` for a command that wrote no load line.
    Counts {
        /// The city whose commands are run.
        #[arg(long, value_name = "DIR")]
        city: PathBuf,
        /// The bead `gc bd show` reads.
        #[arg(long, value_name = "BEAD")]
        bead: String,
        /// Also run the hook pair once under the benchmark's session and count
        /// the bd processes each hook's tree starts, as `hook-mail-check-bd`
        /// and `hook-nudge-drain-bd`; needs `session create` made first.
        #[arg(long)]
        hook: bool,
        /// Also count the supervisor's bd children over this many patrol
        /// intervals of the city, as `supervisor-bd` and
        /// `supervisor-bd-per-tick`; for a scratch city whose ticks finish
        /// within their patrol.
        #[arg(long, value_name = "N")]
        ticks: Option<u32>,
    },
    /// Time the set measures under normal load, judge them against the figures
    /// and keep the result, one file a reading, never overwritten.
    Reading {
        /// The city whose measures are read; else `GC_CITY`.
        #[arg(long, value_name = "DIR")]
        city: Option<PathBuf>,
        /// How long the run lasts at least, in minutes; 60 or more.
        #[arg(long, value_name = "MINUTES", default_value_t = 60)]
        minutes: u64,
        /// Take the quiet run: the Mayor and the liaison alive and no worker or
        /// hand holding claimed work. It gives the no-collapse medians.
        #[arg(long)]
        quiet: bool,
        /// Who started the run, as the result records it.
        #[arg(long, value_enum, default_value = "person")]
        by: By,
    },
    /// Read the controller's trace and the event log's tail, and tell the Mayor
    /// when the tick or the hooks have slowed, and when they have recovered.
    Watch {
        /// The city whose files are read; else `GC_CITY`.
        #[arg(long, value_name = "DIR")]
        city: Option<PathBuf>,
        /// Run as the order does: only where `WEFORGE_BENCHMARK` is `on`, and
        /// with the trigger after the watch, which starts a reading where one is
        /// due.
        #[arg(long)]
        order: bool,
    },
    /// The benchmark's session, the identity a reading runs under.
    Session {
        #[command(subcommand)]
        action: SessionAction,
    },
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum By {
    Person,
    Order,
}

#[derive(Subcommand)]
enum SessionAction {
    /// Make the session's bead once in the city's store and keep its ID; with
    /// the ID kept, make nothing and check the bead is still there.
    Create {
        /// The city whose store holds the bead.
        #[arg(long, value_name = "DIR")]
        city: PathBuf,
    },
    /// Print the variables a hook pair runs under, one `NAME=value` a line.
    Env {
        /// The city whose session is read.
        #[arg(long, value_name = "DIR")]
        city: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let status = match cli.verb {
        Verb::Counts {
            city,
            bead,
            hook,
            ticks,
        } => run(
            Args {
                city,
                bead,
                hook,
                ticks,
            },
            &env,
        ),
        Verb::Reading {
            city,
            minutes,
            quiet,
            by,
        } => match find_city(city, &env) {
            Ok(city) => reading::run(
                reading::Args {
                    city,
                    minutes,
                    quiet,
                    by: match by {
                        By::Person => Starter::Person,
                        By::Order => Starter::Order,
                    },
                },
                &env,
            ),
            Err(error) => {
                eprintln!("reading: {error}");
                2
            }
        },
        Verb::Watch { city, order } => match find_city(city, &env) {
            Ok(city) => watch::run(watch::Args { city, order }, &env),
            Err(error) => {
                eprintln!("watch: {error}");
                2
            }
        },
        Verb::Session { action } => {
            let (city, action) = match action {
                SessionAction::Create { city } => (city, session::Action::Create),
                SessionAction::Env { city } => (city, session::Action::Env),
            };
            session::run(session::Args { city, action }, &env)
        }
    };
    ExitCode::from(status as u8)
}
