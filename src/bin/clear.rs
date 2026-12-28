//! Clear away a piece of work as it ends.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{ArgGroup, Parser};
use weforge_method::clear::{Args, Word, run};

#[derive(Parser)]
#[command(
    name = "weforge-clear",
    version = weforge_method::version::commit_and_version(),
    about = "Clear away a piece of work as it ends, and name what is left.",
    // The unit adds to the words it was given: the later of two holds.
    args_override_self = true,
    group(ArgGroup::new("ending").args(["done", "set_down", "given_up"]))
)]
struct Cli {
    /// A bead, or a hand's alias. A hand leaves it out and means itself.
    piece: Option<String>,
    /// The work is finished.
    #[arg(long, value_name = "WHAT WAS DONE")]
    done: Option<String>,
    /// It stops here and is not finished.
    #[arg(long, value_name = "WHY")]
    set_down: Option<String>,
    /// It will never land.
    #[arg(long, value_name = "WHY")]
    given_up: Option<String>,
    /// The proposal the work went through.
    #[arg(long, value_name = "ID")]
    proposal: Option<String>,
    /// The session that is to end, when it is not the caller's.
    #[arg(long, value_name = "ID")]
    session: Option<String>,
    /// The city, when GC_CITY does not name it.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
    #[arg(long, hide = true)]
    unit: bool,
    #[arg(long, hide = true)]
    lost: bool,
    #[arg(long, hide = true, value_name = "PATH")]
    scratch: Option<PathBuf>,
    #[arg(long, hide = true, value_name = "ALIAS")]
    by: Option<String>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let ending = [
        (Word::Done, cli.done),
        (Word::SetDown, cli.set_down),
        (Word::GivenUp, cli.given_up),
    ]
    .into_iter()
    .find_map(|(word, why)| Some((word, why?)));
    let args = Args {
        piece: cli.piece,
        ending,
        proposal: cli.proposal,
        session: cli.session,
        city: cli.city,
        unit: cli.unit,
        lost: cli.lost,
        scratch: cli.scratch,
        by: cli.by,
        words: std::env::args_os().skip(1).collect(),
    };
    ExitCode::from(run(args, &std::env::vars_os().collect::<HashMap<_, _>>()))
}
