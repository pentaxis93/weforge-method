//! Remove what a change's merged work left.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::close::{Args, Entry, hand, run};

#[derive(Parser)]
#[command(
    name = "weforge-close",
    version = weforge_method::version::commit_and_version(),
    about = "Remove what a feature's merged work left, and list what it leaves and why."
)]
struct Cli {
    /// The city, when GC_CITY does not name it.
    #[arg(long, value_name = "PATH", global = true)]
    city: Option<PathBuf>,
    #[command(subcommand)]
    entry: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Close a build: its convoy and, once merged, its part.
    Build {
        /// The build's root bead.
        build_root: String,
        /// The rig whose store holds the build, when the root ID's prefix does not name it.
        #[arg(long, value_name = "RIG")]
        rig: Option<String>,
        /// Give the build up on a recorded decision, merged or not.
        #[arg(long)]
        discard: bool,
    },
    /// Close a hand: its session, worktree and branches.
    Hand {
        /// A rig's name, or `city`.
        target: String,
        /// The feature's slug.
        slug: String,
        /// The repository, for `city`.
        #[arg(long, value_name = "PATH")]
        repo: Option<PathBuf>,
        /// A proposal that reads merged at a head holding the branch's tip, or is withdrawn by --discard.
        #[arg(long, value_name = "ID")]
        proposal: Option<String>,
        /// Remove the branches at any tip, on a recorded decision.
        #[arg(long)]
        discard: bool,
        /// The run a session's own close handed on, which mails the Mayor if it does not finish.
        #[arg(long, hide = true)]
        detached: bool,
    },
    /// Remove what no entry names.
    Sweep {
        /// Print what would be removed and change nothing.
        #[arg(long)]
        dry_run: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let entry = match cli.entry {
        Command::Build {
            build_root,
            rig,
            discard,
        } => Entry::Build {
            build_root,
            rig,
            discard,
        },
        Command::Hand {
            target,
            slug,
            repo,
            proposal,
            discard,
            detached,
        } => Entry::Hand(hand::Args {
            target,
            slug,
            repo,
            proposal,
            discard,
            detached,
        }),
        Command::Sweep { dry_run } => Entry::Sweep { dry_run },
    };
    let status = run(
        Args {
            city: cli.city,
            entry,
        },
        &env,
    );
    ExitCode::from(status as u8)
}
