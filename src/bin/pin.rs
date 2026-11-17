//! Bring the city's pin level with the pack.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::pin::{Args, run};

#[derive(Parser)]
#[command(
    name = "weforge-pin",
    version = weforge_method::version::commit_and_version(),
    about = "Bring the city's pin level with weforge-method whenever its programs are installed."
)]
struct Cli {
    /// Read the pin, the head and the installed build, print, and change nothing.
    #[arg(long)]
    check: bool,
    /// The city, when GC_CITY does not name it.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let status = run(
        Args {
            check: cli.check,
            city: cli.city,
        },
        &env,
    );
    ExitCode::from(status as u8)
}
