//! Check, execute and return a journaled city move.

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;
use weforge_method::city_move::{check, observe::Inspection};

#[derive(Parser)]
#[command(
    name = "weforge-city-move",
    version = weforge_method::version::commit_and_version(),
    about = "Move a city with a reversible journal"
)]
struct Cli {
    #[command(subcommand)]
    command: Verb,
}

#[derive(Subcommand)]
enum Verb {
    /// Return a completed move to its earlier location.
    Back,
    /// Return an abandoned unfinished move, if no runner is alive.
    Recover,
    /// Stop, move and restart a city, returning completed steps after a failure.
    Run {
        #[arg(long)]
        city: PathBuf,
        #[arg(long)]
        to: String,
        #[arg(long)]
        commit: String,
    },
    /// Read the city and print every proposed step and reason to refuse.
    Check {
        #[arg(long)]
        city: PathBuf,
        #[arg(long)]
        to: String,
        #[arg(long)]
        commit: Option<String>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let locations = match Inspection::from_environment() {
        Ok(locations) => locations,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::from(2);
        }
    };
    let code = match cli.command {
        Verb::Back => weforge_method::city_move::run::back(
            &locations,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        ),
        Verb::Recover => weforge_method::city_move::run::recover(
            &locations,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        ),
        Verb::Check { city, to, commit } => check(
            &city,
            &to,
            commit.as_deref(),
            &locations,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        ),
        Verb::Run { city, to, commit } => weforge_method::city_move::run::run(
            &city,
            &to,
            &commit,
            &locations,
            &mut std::io::stdout().lock(),
            &mut std::io::stderr().lock(),
        ),
    };
    ExitCode::from(code)
}
