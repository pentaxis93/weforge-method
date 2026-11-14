//! Tell the Mayor when work stops.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::wake::{Args, Command, run};

#[derive(Parser)]
#[command(
    name = "weforge-wake",
    version = weforge_method::version::COMMIT,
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
    Closed,
    Crashed,
    Sweep,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let command = match cli.command {
        Wake::Closed => Command::Closed,
        Wake::Crashed => Command::Crashed,
        Wake::Sweep => Command::Sweep,
    };
    ExitCode::from(run(
        Args {
            command,
            city: cli.city,
        },
        &env,
    ) as u8)
}
