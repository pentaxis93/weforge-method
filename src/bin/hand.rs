//! Start a hand in a change's worktree.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::hand::{Args, run};
use weforge_method::policy::resolve::Move;

#[derive(Parser)]
#[command(
    name = "weforge-hand",
    version = weforge_method::version::commit_and_version(),
    about = "Make a feature's worktree and start the hand session in it."
)]
struct Cli {
    /// A rig's name, or `city` for a part no rig can take.
    target: String,
    /// The feature's slug.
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
    /// The kind of work, where the hand's bead does not tell it.
    #[arg(long, value_name = "KIND")]
    kind: Option<String>,
    /// Move the kind's tier one up or down, as the Mayor does; needs --reason.
    #[arg(long = "move", value_name = "up|down", value_enum)]
    moved: Option<Way>,
    /// Why the tier is moved; written on the hand's bead.
    #[arg(long, value_name = "TEXT")]
    reason: Option<String>,
}

#[derive(Clone, Copy, clap::ValueEnum)]
enum Way {
    Up,
    Down,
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
            kind: cli.kind,
            moved: cli.moved.map(|way| match way {
                Way::Up => Move::Up,
                Way::Down => Move::Down,
            }),
            reason: cli.reason,
        },
        &env,
    );
    ExitCode::from(status as u8)
}
