//! Publish each scope to its own hub, and push only the named scopes to their forge.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::bridge;

#[derive(Parser)]
#[command(
    name = "weforge-bridge",
    version = weforge_method::version::commit_and_version(),
    about = "Publish each scope to its own hub, and push only the named scopes to their forge."
)]
struct Cli {
    /// The city; defaults to GC_CITY
    #[arg(long)]
    city: Option<PathBuf>,
    #[arg(long, default_value = "~/.local/share/weforge/beads/hubs")]
    hubs: PathBuf,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect();
    let status = bridge::run(cli.city, &cli.hubs, &env);
    ExitCode::from(u8::try_from(status).unwrap_or(1))
}
