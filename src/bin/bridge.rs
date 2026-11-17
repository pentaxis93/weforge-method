//! Publish each scope to its own hub, and push only the named scopes to their forge.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::bridge::{self, Args};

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
    /// Scopes to push to their forge; defaults to WEFORGE_BRIDGE_PUSH
    #[arg(long, num_args = 0.., value_name = "SCOPE")]
    push: Option<Vec<String>>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = bridge::current_env();
    let status = bridge::run(
        Args {
            city: cli.city,
            hubs: cli.hubs,
            push: cli.push,
        },
        &env,
    );
    ExitCode::from(u8::try_from(status).unwrap_or(1))
}
