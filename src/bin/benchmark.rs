//! Measure what the city spends on coordinating its own work.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::benchmark::counts::{Args, run};

#[derive(Parser)]
#[command(
    name = "weforge-benchmark",
    version = weforge_method::version::commit_and_version(),
    about = "Measure what the city spends on coordinating its own work."
)]
struct Cli {
    #[command(subcommand)]
    verb: Verb,
}

#[derive(Subcommand)]
enum Verb {
    /// Count the config loads of the measured gc commands, one line each:
    /// `<what> <n>`, or `<what> unknown` for a command that wrote no load line.
    Counts {
        /// The city whose commands are run.
        #[arg(long, value_name = "DIR")]
        city: PathBuf,
        /// The bead `gc bd show` reads.
        #[arg(long, value_name = "BEAD")]
        bead: String,
        /// Also count the bd processes each hook's tree starts (not built yet: refused).
        #[arg(long)]
        hook: bool,
        /// Also count the supervisor's bd children over this many patrol
        /// intervals of the city, as `supervisor-bd` and
        /// `supervisor-bd-per-tick`; for a scratch city whose ticks finish
        /// within their patrol.
        #[arg(long, value_name = "N")]
        ticks: Option<u32>,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let status = match cli.verb {
        Verb::Counts {
            city,
            bead,
            hook,
            ticks,
        } => run(
            Args {
                city,
                bead,
                hook,
                ticks,
            },
            &env,
        ),
    };
    ExitCode::from(status as u8)
}
