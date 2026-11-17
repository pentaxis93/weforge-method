//! Start a hand in a change's worktree.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::hand::{Args, run};

#[derive(Parser)]
#[command(
    name = "weforge-hand",
    version = weforge_method::version::commit_and_version(),
    about = "Make a change's worktree and start the hand session in it."
)]
struct Cli {
    /// A rig's name, or `city` for a part no rig can take.
    target: String,
    /// The change's slug.
    slug: String,
    /// The repository to make the worktree in; required with `city`, refused with a rig.
    #[arg(long, value_name = "PATH")]
    repo: Option<PathBuf>,
    /// The city, when GC_CITY does not name it.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
    /// Create the session without attaching to it.
    #[arg(long)]
    no_attach: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let status = run(
        Args {
            target: cli.target,
            slug: cli.slug,
            repo: cli.repo,
            city: cli.city,
            no_attach: cli.no_attach,
        },
        &env,
    );
    ExitCode::from(status as u8)
}
