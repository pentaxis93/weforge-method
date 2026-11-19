//! Keep the public record of strategy servings.

use clap::Parser;
use std::path::PathBuf;
use std::process::ExitCode;
use weforge_method::own_pack::{self, Command};

#[derive(Parser)]
#[command(name = "weforge-own-pack", version = weforge_method::version::commit_and_version())]
struct Cli {
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    ExitCode::from(own_pack::run(
        cli.city.as_deref(),
        cli.command,
        &std::env::vars_os().collect(),
    ) as u8)
}
