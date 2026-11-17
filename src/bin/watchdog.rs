//! Reach the operator when the Mayor cannot act.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::watchdog;

#[derive(Parser)]
#[command(
    name = "weforge-watchdog",
    version = weforge_method::version::commit_and_version(),
    about = "Reach the operator when the Mayor cannot act."
)]
struct Cli {
    /// The city; defaults to GC_CITY
    #[arg(long)]
    city: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let mut env: std::collections::HashMap<_, _> = std::env::vars_os().collect();
    if let Some(city) = cli.city {
        env.insert("GC_CITY".into(), city.into_os_string());
    }
    ExitCode::from(u8::try_from(watchdog::run(&env)).unwrap_or(1))
}
