//! Start the hand of a Wheel entry when an entry is sealed or a close allows it.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::wheel_entry::run;

#[derive(Parser)]
#[command(
    name = "weforge-wheel-entry",
    version = weforge_method::version::commit_and_version(),
    about = "Start the hand of a Wheel entry when an entry is sealed or a close allows it."
)]
struct Cli {
    /// The city, when GC_CITY does not name it.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    ExitCode::from(run(cli.city, &env) as u8)
}
