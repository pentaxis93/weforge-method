//! Rearrange an approved plan's part into beads and build inputs.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::derive::{Args, run};

#[derive(Parser)]
#[command(
    name = "weforge-derive",
    version = weforge_method::version::commit_and_version(),
    about = "Make a part's beads and build inputs from its approved plan."
)]
struct Cli {
    /// The approved plan, whose Spec line names its specification.
    plan: PathBuf,
    /// The part number in the plan.
    #[arg(long, value_name = "N")]
    part: u32,
    /// The city, when GC_CITY does not name it.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
    /// Render the inputs and preview store changes through upstream's dry run.
    #[arg(long)]
    dry_run: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    ExitCode::from(run(
        Args {
            plan: cli.plan,
            part: cli.part,
            city: cli.city,
            dry_run: cli.dry_run,
        },
        &env,
    ) as u8)
}
