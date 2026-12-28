//! Wake the Mayor or the liaison when something needs them.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::watch::{Command, run};

#[derive(Parser)]
#[command(
    name = "weforge-watch",
    version = weforge_method::version::commit_and_version(),
    about = "Wake the Mayor or the liaison when something needs them. With no command, one run."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Watch>,
    /// The city, when GC_CITY does not name it.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Watch {
    /// Show what stands.
    List {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// The start hook: print what is remembered for the session that starts.
    Session,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let command = match cli.command {
        None => Command::Run,
        Some(Watch::List { json }) => Command::List { json },
        Some(Watch::Session) => Command::Session,
    };
    ExitCode::from(run(command, cli.city, &env) as u8)
}
