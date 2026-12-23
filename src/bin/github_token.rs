//! `weforge-github-token`: mint a token of the App's installation and leave it
//! in the token file; on a machine with a sender, a token that only reads
//! there and one that writes for the sender. It runs as the minter's account.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use weforge_method::clock::Utc;
use weforge_method::github_settings::{Settings, VARIABLE};
use weforge_method::github_token::{mint, minter_home, refuse_named_places, send_dir, withdraw};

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
    Unfinished(String),
}

fn run() -> Result<Minted, String> {
    refuse_named_places()?;
    let home = minter_home()?;
    let send = send_dir();
    let file: PathBuf = std::env::var_os(VARIABLE)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join("public/github.toml"));
    let unfinished = |what: &str| {
        Ok(Minted::Unfinished(format!(
            "the registration is not finished: {what} in {}; nothing written",
            file.display()
        )))
    };
    let Some(settings) = Settings::partial(&file).map_err(|error| error.0)? else {
        return unfinished("there are no settings");
    };
    if settings.installation_id.is_none() {
        // What stands where the sessions read may be a token that writes.
        if !matches!(send, Ok(None)) {
            withdraw(&settings.token_file)?;
        }
        return unfinished("installation_id is missing");
    }
    Ok(Minted::Until(mint(&home, &settings, send)?.expires_at))
}

fn main() -> ExitCode {
    Cli::parse();
    match run() {
        Ok(Minted::Until(expiry)) => {
            println!("{expiry}");
            ExitCode::SUCCESS
        }
        Ok(Minted::Unfinished(why)) => {
            println!("weforge-github-token: {why}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("weforge-github-token: {error}");
            ExitCode::from(1)
        }
    }
}
