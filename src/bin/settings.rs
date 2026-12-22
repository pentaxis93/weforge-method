//! `weforge-settings`: what the city's settings file says.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::settings;

#[derive(Parser)]
#[command(
    name = "weforge-settings",
    version = weforge_method::version::commit_and_version(),
    about = "Read the city's weforge.toml."
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// The city, when GC_CITY or GC_CITY_PATH does not name it
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Command {
    /// Say whether the file is valid: exit 0 when it is or is absent, 1 when
    /// it is not, naming each error.
    Check,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let variable = |name: &str| {
        std::env::var_os(name)
            .filter(|value: &OsString| !value.is_empty())
            .map(PathBuf::from)
    };
    let Some(city) = cli
        .city
        .or_else(|| variable("GC_CITY"))
        .or_else(|| variable("GC_CITY_PATH"))
    else {
        eprintln!("weforge-settings: no city: give --city or set GC_CITY");
        return ExitCode::from(2);
    };
    match cli.command {
        Command::Check => check(&city),
    }
}

fn check(city: &std::path::Path) -> ExitCode {
    match settings::load(city) {
        Ok(_) => ExitCode::SUCCESS,
        Err(error) => {
            for why in &error.errors {
                println!("{}: {why}", error.path.display());
            }
            ExitCode::FAILURE
        }
    }
}
