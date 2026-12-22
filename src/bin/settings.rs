//! `weforge-settings`: what the city's settings file says, and the doctor's
//! other checks of a city.

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::{Parser, Subcommand};
use weforge_method::{city_check, process, settings};

#[derive(Parser)]
#[command(
    name = "weforge-settings",
    version = weforge_method::version::commit_and_version(),
    about = "Read the city's weforge.toml, and what the doctor checks of a city."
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
    /// Name each line the city copied from the installed template that now
    /// differs from it, or a missing factory link: exit 0 with none, 1 with
    /// any, 2 when a file cannot be read.
    Remainder,
    /// Name each template the city and its own packs define that nothing
    /// calls: exit 0 with none, 1 with any, 2 when a file cannot be read.
    TemplateNames,
    /// Name each bead typed feature in the city's scope and each rig's: exit 0
    /// with none, 1 with any, 2 when there is none to name and a scope could
    /// not be listed.
    FeatureType,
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
        Command::Remainder => remainder(&city),
        Command::TemplateNames => template_names(&city),
        Command::FeatureType => feature_type(&city),
    }
}

/// The count of what was found, as `one` thing or `more`, then a line each.
fn found(lines: &[String], one: &str, more: &str) -> ExitCode {
    let count = lines.len();
    println!("{count} {}", if count == 1 { one } else { more });
    for line in lines {
        println!("{line}");
    }
    ExitCode::FAILURE
}

fn unread(why: &str) -> ExitCode {
    eprintln!("{why}");
    ExitCode::from(2)
}

fn remainder(city: &std::path::Path) -> ExitCode {
    match city_check::remainder(city) {
        Ok(None) => {
            println!("no factory link");
            ExitCode::FAILURE
        }
        Ok(Some(lines)) if lines.is_empty() => ExitCode::SUCCESS,
        Ok(Some(lines)) => found(
            &lines,
            "line differs from the installed template",
            "lines differ from the installed template",
        ),
        Err(why) => unread(&why),
    }
}

fn template_names(city: &std::path::Path) -> ExitCode {
    match city_check::template_names(city) {
        Ok(None) => {
            println!("no factory link: there is no installed prompt to compare with");
            ExitCode::SUCCESS
        }
        Ok(Some(names)) => {
            let status = if names.uncalled.is_empty() {
                ExitCode::SUCCESS
            } else {
                found(
                    &names.uncalled,
                    "template nothing calls",
                    "templates nothing calls",
                )
            };
            for line in &names.unread {
                println!("{line}");
            }
            status
        }
        Err(why) => unread(&why),
    }
}

fn feature_type(city: &std::path::Path) -> ExitCode {
    // Inside the minute `gc doctor` gives a check, so that a slow store is
    // named here as a scope not read.
    process::end_by(Instant::now() + Duration::from_secs(50));
    let env = std::env::vars_os().collect();
    match city_check::features(city, &env) {
        Ok(features) => {
            let status = if !features.found.is_empty() {
                let status = found(
                    &features.found,
                    "bead of type feature",
                    "beads of type feature",
                );
                println!(
                    "A feature's record is an epic; a bead of type feature is work the ready \
                     list hands out."
                );
                status
            } else if features.unread.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(2)
            };
            for line in &features.unread {
                println!("{line}");
            }
            status
        }
        Err(why) => unread(&why),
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
