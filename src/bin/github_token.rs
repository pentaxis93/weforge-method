//! `weforge-github-token`: mint a token of the App's installation and leave it
//! in the token file; on a machine with a sender, a token that only reads
//! there and one that writes for the sender. It runs as the minter's account.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::clock::Utc;
use weforge_method::github_settings::{Settings, VARIABLE};
use weforge_method::github_token::{mint, minter_home, refuse_named_places, send_dir, withdrawn};

#[derive(Parser)]
#[command(
    name = "weforge-github-token",
    version = weforge_method::version::commit_and_version(),
    about = "Mint a token of the factory's GitHub App for the sessions to use."
)]
struct Cli {}

/// What happened: a token until its expiry, or nothing to do.
enum Minted {
    Until(Utc),
    /// There are no settings in this file.
    Nothing(PathBuf),
}

fn run() -> Result<Minted, String> {
    refuse_named_places()?;
    let home = minter_home()?;
    let send = send_dir();
    let file: PathBuf = std::env::var_os(VARIABLE)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("public/github.toml"));
    let settings = match Settings::find(&file) {
        Ok(Some(settings)) => settings,
        Ok(None) => return Ok(Minted::Nothing(file)),
        // What stands where the sessions read may be a token that writes, and
        // a file that is not whole may still say where that is.
        Err(error) => {
            return Err(match Settings::token_file(&file) {
                Some(token_file) if !matches!(send, Ok(None)) => withdrawn(&token_file, error.0),
                _ => error.0,
            });
        }
    };
    Ok(Minted::Until(mint(&home, &settings, send)?.expires_at))
}

fn main() -> ExitCode {
    Cli::parse();
    match run() {
        Ok(Minted::Until(expiry)) => {
            println!("{expiry}");
            ExitCode::SUCCESS
        }
        Ok(Minted::Nothing(file)) => {
            println!(
                "weforge-github-token: there are no settings in {}; nothing written",
                file.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("weforge-github-token: {error}");
            ExitCode::from(1)
        }
    }
}
