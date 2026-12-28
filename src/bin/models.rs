//! What the city's accounts have left.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::models::look;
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
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env: Env = std::env::vars_os().collect();
    let city = cli
        .city
        .or_else(|| env.get(std::ffi::OsStr::new("GC_CITY")).map(PathBuf::from));
    ExitCode::from(look::run(city.as_deref(), &env, cli.json) as u8)
}
