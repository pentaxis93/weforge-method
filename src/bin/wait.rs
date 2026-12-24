//! Record what a bead waits for: other beads, or whom the hand holding it waits
//! on.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{ArgGroup, Parser, Subcommand};
use weforge_method::wait::{On, OnArgs, OrderArgs, run_on, run_order};

#[derive(Parser)]
#[command(
    name = "weforge-wait",
    version = weforge_method::version::commit_and_version(),
    about = "Record on a bead what it waits for."
)]
struct Cli {
    #[command(subcommand)]
    verb: Verb,
}

#[derive(Subcommand)]
enum Verb {
    /// Write what the bead waits for, or whom its hand waits on.
    #[command(group = ArgGroup::new("form").required(true).args(["waits", "for_none", "on", "off"]))]
    Record {
        /// The bead the work belongs to: a part, or the phase bead of a plan.
        bead: String,
        /// A bead this one waits for, by its merge or its close. Every `--for`
        /// of a run is the whole order.
        #[arg(long = "for", value_name = "BEAD:merged|closed")]
        waits: Vec<String>,
        /// Record that the bead waits for no other.
        #[arg(long)]
        for_none: bool,
        /// Record that the hand holding the bead waits on its owner or on the
        /// liaison.
        #[arg(long, value_name = "owner|liaison", value_parser = On::parse)]
        on: Option<On>,
        /// Remove the record that the hand waits.
        #[arg(long)]
        off: bool,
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
            on,
            off,
            city,
            ..
        } if on.is_some() || off => run_on(OnArgs { bead, on, city }, &env),
        Verb::Record {
            bead, waits, city, ..
        } => run_order(OrderArgs { bead, waits, city }, &env),
    };
    ExitCode::from(status as u8)
}
