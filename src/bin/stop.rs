//! Stop a build whole.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::stop::{Args, run};

#[derive(Parser)]
#[command(
    name = "weforge-stop",
    version = weforge_method::version::commit_and_version(),
    about = "Close a build with its publish helper and item workflows, and release its tasks."
)]
struct Cli {
    /// The build's root bead.
    build_root: String,
    /// The rig whose store holds the build, when the root ID's prefix does not name it.
    #[arg(long, value_name = "RIG")]
    rig: Option<String>,
    /// The city, when GC_CITY does not name it.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let status = run(
        Args {
            build_root: cli.build_root,
            rig: cli.rig,
            city: cli.city,
        },
        &env,
    );
    ExitCode::from(status as u8)
}
