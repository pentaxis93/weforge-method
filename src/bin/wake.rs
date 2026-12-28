//! Tell the Mayor when work stops.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::wake::{Args, Command, run, run_lost};

#[derive(Parser)]
#[command(
    name = "weforge-wake",
    version = weforge_method::version::commit_and_version(),
    about = "Tell the Mayor when work stops."
)]
struct Cli {
    #[command(subcommand)]
    command: Wake,
    /// The city, when GC_CITY does not name it.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Wake {
    Closed {
        /// Only say whether there is a close to report: exit 0 when there
        /// is, or when the check failed, and 1 when there is not.
        #[arg(long)]
        due: bool,
    },
    Sweep,
    /// Run `gc doctor`'s checks that bear on the watch, and the finished-build
    /// wake's cursor, and mail the Mayor for each that fails.
    Doctor,
    /// List the mail no session will take and the waits that name nothing.
    Lost {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let (command, due) = match cli.command {
        Wake::Closed { due } => (Command::Closed, due),
        Wake::Sweep => (Command::Sweep, false),
        Wake::Doctor => (Command::Doctor, false),
        Wake::Lost { json } => return ExitCode::from(run_lost(json, cli.city, &env) as u8),
    };
    ExitCode::from(run(
        Args {
            command,
            city: cli.city,
            due,
        },
        &env,
    ) as u8)
}
