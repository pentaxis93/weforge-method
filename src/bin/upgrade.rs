//! Upgrade the account's installed factory at its owner's command.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{ArgGroup, Parser};
use weforge_method::upgrade::{Args, Request, run};

#[derive(Parser)]
#[command(
    name = "weforge-upgrade",
    version = weforge_method::version::commit_and_version(),
    about = "Upgrade the account's installed factory to the revision you give.",
    group = ArgGroup::new("asked").required(true).args(["revision", "rollback", "check"])
)]
struct Cli {
    /// A flake reference that names a revision (rev= or a full commit), or the
    /// store path of a built factory.
    revision: Option<String>,
    /// Go back to the generation before the installed one.
    #[arg(long)]
    rollback: bool,
    /// Say whether an upgrade waits, and change nothing.
    #[arg(long)]
    check: bool,
    /// Taken and ignored: the upgrade is the account's, not a city's.
    #[arg(long, value_name = "PATH", hide = true)]
    city: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let request = match cli.revision {
        Some(revision) => Request::To(revision),
        None if cli.rollback => Request::Rollback,
        None => Request::Check,
    };
    let status = run(Args { request }, &env);
    ExitCode::from(status as u8)
}
