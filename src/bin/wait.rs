//! Record that a proposal waits for its owner.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::wait::{Args, run};

#[derive(Parser)]
#[command(
    name = "weforge-wait",
    version = weforge_method::version::commit_and_version(),
    about = "Record on a bead that a proposal waits for its owner."
)]
struct Cli {
    #[command(subcommand)]
    verb: Verb,
}

#[derive(Subcommand)]
enum Verb {
    /// Write the wait's record for a proposal, and add a head to it.
    Record {
        /// The bead the work belongs to: a part, or the phase bead of a plan.
        bead: String,
        /// The proposal's identifier, as the forge contract gives it.
        #[arg(long, value_name = "ID")]
        proposal: String,
        /// A full commit the factory has put on the proposal.
        #[arg(long, value_name = "COMMIT")]
        head: String,
        /// A checkout of the repository that stays; the main checkout of the
        /// repository the working directory is in, by default.
        #[arg(long, value_name = "PATH")]
        repo: Option<PathBuf>,
        /// The city whose store holds the bead, when the working directory's
        /// `gc bd` does not reach it.
        #[arg(long, value_name = "PATH")]
        city: Option<PathBuf>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let status = match cli.verb {
        Verb::Record {
            bead,
            proposal,
            head,
            repo,
            city,
        } => run(
            Args {
                bead,
                proposal,
                head,
                repo,
                city,
            },
            &env,
        ),
    };
    ExitCode::from(status as u8)
}
