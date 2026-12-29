//! What the city's accounts have left, and the lines that say which model
//! does which work.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::models::{for_now, in_force, look, run};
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
    /// Move one kind of work until a date, or end its move early.
    ForNow(for_now::Request),
    /// Start a print run on the kind's model and verify its answer.
    Run(run::Request),
    #[command(hide = true)]
    Guard,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env: Env = std::env::vars_os().collect();
    let city = cli
        .city
        .or_else(|| env.get(std::ffi::OsStr::new("GC_CITY")).map(PathBuf::from));
    let Some(command) = cli.command else {
        return ExitCode::from(look::run(city.as_deref(), &env, cli.json) as u8);
    };
    let valid = match &command {
        Command::Run(request) => request.validate(),
        _ => Ok(()),
    };
    let refreshed = valid.and_then(|()| {
        if let Command::Guard = command {
            return weforge_method::harness::guard_print();
        }
        let city = city.ok_or_else(|| "set --city or GC_CITY".to_owned())?;
        match command {
            Command::Refresh(options) => in_force::refresh(&city, &env, &options),
            Command::ForNow(request) => in_force::for_now(&city, &env, &request),
            Command::Run(request) => run::run(&city, &env, &request),
            Command::Guard => unreachable!(),
        }
    });
    match refreshed {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("models: {error}");
            ExitCode::FAILURE
        }
    }
}
