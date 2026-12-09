//! Check a city's proposed move without performing it.

use clap::{Parser, Subcommand};
use std::path::PathBuf;
use std::process::ExitCode;
use weforge_method::city_move::{check, observe::Inspection};

#[derive(Parser)]
#[command(
    name = "weforge-city-move",
    version = weforge_method::version::commit_and_version(),
    about = "Plan a city's move without changing anything"
)]
struct Cli {
    #[command(subcommand)]
    command: Verb,
}

#[derive(Subcommand)]
enum Verb {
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
    let Cli {
        command: Verb::Check { city, to, commit },
    } = Cli::parse();
    let locations = match Inspection::from_environment() {
        Ok(locations) => locations,
        Err(reason) => {
            eprintln!("{reason}");
            return ExitCode::from(2);
        }
    };
    ExitCode::from(check(
        &city,
        &to,
        commit.as_deref(),
        &locations,
        &mut std::io::stdout().lock(),
        &mut std::io::stderr().lock(),
    ))
}
