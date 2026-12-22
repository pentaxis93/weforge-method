//! `weforge-github-token`: mint a token of the App's installation and leave it
//! in the token file. It runs as the minter's account.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use weforge_method::clock::Utc;
use weforge_method::github_settings::{Settings, VARIABLE};
use weforge_method::github_token::{
    CURL_ARGS, child_env, curl_config, curl_reply, jwt, mint_body, minter_home, token_of,
    write_token,
};
use weforge_method::process;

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

fn mint() -> Result<Minted, String> {
    let home = minter_home()?;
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
    let Some(installation_id) = settings.installation_id else {
        return unfinished("installation_id is missing");
    };
    let own: HashMap<OsString, OsString> = std::env::vars_os().collect();
    let now = Utc::now(&own).map_err(|error| error.to_string())?;
    let env = child_env(&home)?;
    let jwt = jwt(&settings.client_id, &settings.key_path, now, &env)?;
    let request = curl_config(
        "POST",
        &format!("app/installations/{installation_id}/access_tokens"),
        Some(&jwt),
        Some(&mint_body()),
    );
    let args = CURL_ARGS.map(OsString::from);
    let all: Vec<i32> = (1..=255).collect();
    let output = process::run_bounded(
        OsStr::new("curl"),
        &args,
        &home,
        &env,
        &all,
        Some(request.as_bytes()),
        Duration::from_secs(90),
    )
    .map_err(|error| format!("curl could not run: {}", error.output))?;
    let (status, body) = curl_reply(&output, &jwt)?;
    let token = token_of(&body).filter(|_| status == 201).ok_or_else(|| {
        let message = body["message"].as_str().unwrap_or("no message");
        format!(
            "GitHub gave no token: {} (HTTP {status})",
            message.replace(&jwt, "<secret>")
        )
    })?;
    write_token(&settings.token_file, &token)?;
    Ok(Minted::Until(token.expires_at))
}

fn main() -> ExitCode {
    Cli::parse();
    match mint() {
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
