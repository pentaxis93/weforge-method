//! The city's capacity table and readings.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub mod readings;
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
        args: Vec<String>,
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

/// Refuse unusable input before mutation. Later tasks implement the entries.
pub fn run(args: Args, env: &Env) -> i32 {
    let result = city(args.city.as_deref(), env).and_then(|city| table::load(&city));
    if let Err(error) = result {
        eprintln!("capacity: {error}");
        return 2;
    }
    match args.command {
        Command::Meter | Command::Card { .. } | Command::Route { .. } | Command::Models => {
            println!("not yet");
            2
        }
    }
}
