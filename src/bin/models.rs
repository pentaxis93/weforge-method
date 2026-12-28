//! What the city's accounts have left, and the lines that say which model
//! does which work.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::models::{in_force, look};
use weforge_method::process::Env;

#[derive(Parser)]
#[command(
    name = "weforge-models",
    version = weforge_method::version::commit_and_version(),
    about = "Show what each account has left, and the city's work."
)]
struct Cli {
    /// The city, when GC_CITY does not name it.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
    /// Print the same as JSON.
    #[arg(long)]
    json: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Write the lines Gas City starts sessions from out of the city's table.
    Refresh(in_force::Options),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env: Env = std::env::vars_os().collect();
    let city = cli
        .city
        .or_else(|| env.get(std::ffi::OsStr::new("GC_CITY")).map(PathBuf::from));
    let Some(Command::Refresh(options)) = cli.command else {
        return ExitCode::from(look::run(city.as_deref(), &env, cli.json) as u8);
    };
    let refreshed = city
        .ok_or_else(|| "set --city or GC_CITY".to_owned())
        .and_then(|city| in_force::refresh(&city, &env, &options));
    match refreshed {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("models: {error}");
            ExitCode::FAILURE
        }
    }
}
