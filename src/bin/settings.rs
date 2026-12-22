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
    /// Print each autonomy setting and the file they are read from: exit 1,
    /// with every setting off, when the file is invalid.
    Autonomy,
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
        Command::Autonomy => autonomy(&city),
        Command::Check => check(&city),
    }
}

/// The settings in the table's order, then the file.
fn autonomy(city: &std::path::Path) -> ExitCode {
    let read = settings::load(city);
    let table = read
        .as_ref()
        .map(|settings| settings.autonomy.clone())
        .unwrap_or_default();
    println!(
        "merge: {}",
        if table.merge {
            "on"
        } else {
            "off (the operator merges each proposal)"
        }
    );
    println!(
        "proposal_deadline: {}",
        table
            .proposal_deadline
            .as_ref()
            .map_or("off (every proposal waits for the operator)", |deadline| {
                deadline.text.as_str()
            })
    );
    if table.publish_stores.is_empty() {
        println!("publish_stores: off (no store is published)");
    } else {
        println!("publish_stores: {}", table.publish_stores.join(", "));
    }
    match read {
        Ok(_) => {
            let file = city.join(settings::FILE);
            if file.exists() {
                println!("file: {}", file.display());
            } else {
                println!("file: none");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            println!("error: {error}");
            ExitCode::FAILURE
        }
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
