//! `weforge-github-token`: mint a token of the App's installation and leave it
//! in the token file; on a machine with a sender, a token that only reads
//! there and one that writes for the sender. It runs as the minter's account.

use std::collections::HashMap;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use clap::Parser;
use serde_json::Value;
use weforge_method::clock::Utc;
use weforge_method::github_settings::{Settings, VARIABLE};
use weforge_method::github_token::{
    CURL_ARGS, PERMISSIONS, READ_PERMISSIONS, Token, WIDER, apart, child_env, curl_config,
    curl_reply, jwt, leave_mark, mark, marked, mint_body, minter_home, refuse_named_places,
    send_dir, send_token_file, sender_gone, token_of, withdraw, within, write_token,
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

/// What the calls of one run are made with.
struct Asking {
    home: PathBuf,
    env: HashMap<OsString, OsString>,
    jwt: String,
    installation_id: u64,
}

impl Asking {
    fn new(home: PathBuf, settings: &Settings, installation_id: u64) -> Result<Asking, String> {
        let own: HashMap<OsString, OsString> = std::env::vars_os().collect();
        let now = Utc::now(&own).map_err(|error| error.to_string())?;
        let env = child_env(&home)?;
        let jwt = jwt(&settings.client_id, &settings.key_path, now, &env)?;
        Ok(Asking {
            home,
            env,
            jwt,
            installation_id,
        })
    }

    /// A token of the installation with `permissions`, and GitHub's answer.
    fn ask(&self, permissions: &[(&str, &str)]) -> Result<(Token, Value), String> {
        let request = curl_config(
            "POST",
            &format!("app/installations/{}/access_tokens", self.installation_id),
            Some(&self.jwt),
            Some(&mint_body(permissions)),
        );
        let args = CURL_ARGS.map(OsString::from);
        let all: Vec<i32> = (1..=255).collect();
        let output = process::run_bounded(
            OsStr::new("curl"),
            &args,
            &self.home,
            &self.env,
            &all,
            Some(request.as_bytes()),
            Duration::from_secs(90),
        )
        .map_err(|error| format!("curl could not run: {}", error.output))?;
        let (status, body) = curl_reply(&output, &self.jwt)?;
        let token = token_of(&body).filter(|_| status == 201).ok_or_else(|| {
            let message = body["message"].as_str().unwrap_or("no message");
            format!(
                "GitHub gave no token: {} (HTTP {status})",
                message.replace(&self.jwt, "<secret>")
            )
        })?;
        Ok((token, body))
    }

    /// A token [`within`] `permissions`, written to `file`.
    fn leave(&self, permissions: &[(&str, &str)], file: &Path) -> Result<Utc, String> {
        let (token, body) = self.ask(permissions)?;
        if !within(&body, permissions) {
            return Err(WIDER.into());
        }
        write_token(file, &token)?;
        Ok(token.expires_at)
    }
}

/// `why`, after the sessions' token has been taken away.
fn withdrawn(token_file: &Path, why: String) -> String {
    match withdraw(token_file) {
        Ok(()) => why,
        Err(kept) => format!("{why}; and {kept}"),
    }
}

fn mint() -> Result<Minted, String> {
    refuse_named_places()?;
    let home = minter_home()?;
    let send = send_dir();
    if matches!(send, Ok(None)) && marked(&home)? {
        return Err(sender_gone(&mark(&home)));
    }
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
        // What stands where the sessions read may be a token that writes.
        if !matches!(send, Ok(None)) {
            withdraw(&settings.token_file)?;
        }
        return unfinished("installation_id is missing");
    };

    if matches!(send, Ok(None)) {
        let asking = Asking::new(home, &settings, installation_id)?;
        let (token, _) = asking.ask(&PERMISSIONS)?;
        write_token(&settings.token_file, &token)?;
        return Ok(Minted::Until(token.expires_at));
    }

    // With a sender, or a file that may say there is one, the sessions get a
    // token that only reads or none.
    let sessions = || -> Result<(Asking, PathBuf, Utc), String> {
        let dir = send?.ok_or("there is no sender's directory")?;
        apart(&dir, &settings.token_file)?;
        let asking = Asking::new(home.clone(), &settings, installation_id)?;
        let expiry = asking.leave(&READ_PERMISSIONS, &settings.token_file)?;
        Ok((asking, dir, expiry))
    };
    let (asking, dir, expiry) = sessions().map_err(|why| withdrawn(&settings.token_file, why))?;
    asking.leave(&PERMISSIONS, &send_token_file(&dir))?;
    leave_mark(&home)?;
    Ok(Minted::Until(expiry))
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
