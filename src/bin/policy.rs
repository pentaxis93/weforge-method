//! Resolve a kind's model, launch a harness and admit or record hook events.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::capacity::Env;
use weforge_method::policy::program::{self, Args, Command};

#[derive(Parser)]
#[command(
    name = "weforge-policy",
    version = weforge_method::version::commit_and_version(),
    about = "Resolve which model a kind of work runs on."
)]
struct Cli {
    /// The city, when GC_CITY does not name it.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env: Env = std::env::vars_os().collect();
    ExitCode::from(program::run(
        Args {
            city: cli.city,
            command: cli.command,
        },
        &env,
    ) as u8)
}
