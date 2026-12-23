//! Record what a bead waits for: a proposal its owner has to answer, or other
//! beads.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{ArgGroup, Parser, Subcommand};
use weforge_method::wait::{
    AnswerArgs, Args, On, OnArgs, OrderArgs, run, run_answer, run_check, run_on, run_order,
};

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
    /// Write one form of the wait's record: a proposal and a head, what the
    /// bead waits for, or whom its hand waits on.
    #[command(group = ArgGroup::new("form").required(true).args(["proposal", "waits", "for_none", "on", "off"]))]
    Record {
        /// The bead the work belongs to: a part, or the phase bead of a plan.
        bead: String,
        /// The proposal's identifier, as the forge contract gives it.
        #[arg(long, value_name = "ID", requires = "head")]
        proposal: Option<String>,
        /// A full commit the factory has put on the proposal.
        #[arg(long, value_name = "COMMIT", requires = "proposal", conflicts_with_all = ["waits", "for_none", "on", "off"])]
        head: Option<String>,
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
        /// A checkout of the repository that stays; the main checkout of the
        /// repository the working directory is in, by default.
        #[arg(long, value_name = "PATH", conflicts_with_all = ["waits", "for_none", "on", "off"])]
        repo: Option<PathBuf>,
        /// The city whose store holds the bead, when the working directory's
        /// `gc bd` does not reach it.
        #[arg(long, value_name = "PATH")]
        city: Option<PathBuf>,
    },
    /// Write the factory's answer on a bead's waiting proposal, and only then
    /// the entries it covers.
    Answer {
        /// The bead that holds the wait's record.
        bead: String,
        /// The answer, written on the proposal as it stands.
        #[arg(long, value_name = "FILE")]
        body_file: PathBuf,
        /// The entries the answer covers, each `<kind>:<id>@<version>`.
        #[arg(long, value_name = "KEY", required = true, value_delimiter = ',')]
        entries: Vec<String>,
        /// The city whose stores hold the bead, when GC_CITY does not name it.
        #[arg(long, value_name = "PATH")]
        city: Option<PathBuf>,
    },
    /// Say what keeps a waiting proposal from being watched or its owner's
    /// word from being read: the doctor's check `waits-watchable`.
    Check {
        /// The city whose stores and settings are read.
        #[arg(long, value_name = "PATH")]
        city: PathBuf,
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
            bead,
            proposal,
            head,
            waits,
            repo,
            city,
            ..
        } => match (proposal, head) {
            (Some(proposal), Some(head)) => run(
                Args {
                    bead,
                    proposal,
                    head,
                    repo,
                    city,
                },
                &env,
            ),
            // The group and `requires` leave the order's forms alone here.
            _ => run_order(OrderArgs { bead, waits, city }, &env),
        },
        Verb::Answer {
            bead,
            body_file,
            entries,
            city,
        } => run_answer(
            AnswerArgs {
                bead,
                body_file,
                entries,
                city,
            },
            &env,
        ),
        Verb::Check { city } => run_check(&city, &env),
    };
    ExitCode::from(status as u8)
}
