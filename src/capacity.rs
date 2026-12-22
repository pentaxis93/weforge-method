//! The city's capacity table and readings.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use crate::supervisor_api::{Readiness, city_ready, skip_for_start};

pub mod assign;
pub mod burn;
pub mod card;
pub mod harness;
pub mod machine;
pub mod meter;
pub mod models;
pub mod pipeline;
pub mod queue;
pub mod readers;
pub mod readings;
pub mod routes;
pub mod table;

pub type Env = HashMap<OsString, OsString>;

#[derive(Debug, clap::Subcommand)]
pub enum Command {
    Meter,
    Card {
        #[arg(long)]
        json: bool,
    },
    Route {
        #[command(subcommand)]
        command: routes::Command,
    },
    Models,
}

pub struct Args {
    pub city: Option<PathBuf>,
    pub command: Command,
}

/// The explicit city takes precedence over the caller's environment.
pub fn city(args_city: Option<&Path>, env: &Env) -> Result<PathBuf, String> {
    args_city
        .map(Path::to_path_buf)
        .or_else(|| env.get(&OsString::from("GC_CITY")).map(PathBuf::from))
        .ok_or_else(|| "set --city or GC_CITY".to_owned())
}

/// Refuse unusable input before mutation, then dispatch the selected entry.
pub fn run(args: Args, env: &Env) -> i32 {
    let result = city(args.city.as_deref(), env)
        .and_then(|city| table::load(&city).map(|table| (city, table)));
    let (city, table) = match result {
        Ok(table) => table,
        Err(error) => {
            eprintln!("capacity: {error}");
            return 2;
        }
    };
    for warning in &table.warnings {
        eprintln!("capacity: warning: {warning}");
    }
    match args.command {
        Command::Meter => {
            if city_ready(&city, env) == Readiness::NotYet {
                return skip_for_start("capacity meter", env);
            }
            meter::meter(&table, &city, env)
        }
        Command::Route { command } => routes::run(&table, &city, env, command),
        Command::Card { json } => card::run(&table, &city, env, json),
        Command::Models => models::run(&table, &city, env),
    }
}
