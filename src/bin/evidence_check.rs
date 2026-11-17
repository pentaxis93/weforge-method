//! Check a file, or a publish iteration's recorded evidence, for store IDs,
//! and with a delivery tree for relative links that tree cannot resolve.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{ArgGroup, Parser};
use weforge_method::evidence::{self, Input};

#[derive(Parser)]
#[command(
    name = "weforge-evidence-check",
    version = weforge_method::version::commit_and_version(),
    about = "Check evidence for store IDs and unresolved links.",
    group(ArgGroup::new("input").required(true).args(["file", "bead"]))
)]
struct Cli {
    /// Evidence file to check.
    file: Option<PathBuf>,
    /// Publish iteration whose root records the evidence path.
    #[arg(long, value_name = "STEP")]
    bead: Option<String>,
    /// City path, otherwise GC_CITY.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
    /// Delivery tree from whose docs/evidence/ every relative link must resolve.
    #[arg(long, value_name = "PATH")]
    tree: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let input = match (cli.file, cli.bead) {
        (Some(file), None) => Input::File(file),
        (None, Some(bead)) => Input::Bead(bead),
        _ => unreachable!("clap requires exactly one input"),
    };
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    ExitCode::from(evidence::run(input, cli.city, cli.tree, &env) as u8)
}
