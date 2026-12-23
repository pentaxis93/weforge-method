//! `weforge-github-send`: the factory's sender, run once for each connection
//! to its socket, which is its standard input and output.

use std::io::{self, Write};
use std::process::ExitCode;

use clap::Parser;
use weforge_method::github_send;

#[derive(Parser)]
#[command(
    name = "weforge-github-send",
    version = weforge_method::version::commit_and_version(),
    about = "Send to GitHub what the project's check passes, one request a run."
)]
struct Cli {}

fn main() -> ExitCode {
    Cli::parse();
    let (reply, journal) = github_send::serve(&mut io::stdin().lock());
    // The journal's line first, so that a request is in it although its asker
    // is gone and the answer cannot be written.
    eprintln!("{journal}");
    let mut out = io::stdout().lock();
    match out
        .write_all(reply.line().as_bytes())
        .and_then(|()| out.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(1),
    }
}
