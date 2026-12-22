//! `weforge-identity`: write the factory's commit identity into a repository
//! whose project is on GitHub.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::identity;

#[derive(Parser)]
#[command(
    name = "weforge-identity",
    version = weforge_method::version::commit_and_version(),
    about = "Sign the factory's commits on GitHub as its App's bot."
)]
struct Cli {
    /// The repository whose configuration is written.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env: HashMap<OsString, OsString> = std::env::vars_os().collect();
    match identity::write(&cli.repo, &env) {
        Ok(Some((name, email))) => {
            println!("identity: {name} <{email}>");
            ExitCode::SUCCESS
        }
        Ok(None) => {
            println!("identity: this project is not on GitHub; nothing written");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("weforge-identity: {error}");
            ExitCode::from(1)
        }
    }
}
