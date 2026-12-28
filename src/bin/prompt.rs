//! Show the sessions that wait on a prompt, and answer one.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::prompt::{Prompt, run};

#[derive(Parser)]
#[command(
    name = "weforge-prompt",
    version = weforge_method::version::commit_and_version(),
    about = "The sessions that wait on a prompt, and the answer to one."
)]
struct Cli {
    #[command(subcommand)]
    command: Prompt,
    /// The city, when GC_CITY does not name it.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    ExitCode::from(run(cli.command, cli.city, &env) as u8)
}
