//! Read and steer the city's capacity.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::capacity::{self, Args, Command, Env};

#[derive(Parser)]
#[command(
    name = "weforge-capacity",
    version = weforge_method::version::commit_and_version(),
    about = "Read and steer the city's capacity."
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
    ExitCode::from(capacity::run(
        Args {
            city: cli.city,
            command: cli.command,
        },
        &env,
    ) as u8)
}
