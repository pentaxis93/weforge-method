//! `weforge-github-send`: the factory's sender, run once for each connection
//! to its socket, which is its standard input and output, and by git as the
//! hook of the sender's mirrors.

use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::PathBuf;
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
    let name = std::env::args_os().next().map(PathBuf::from);
    if name.is_some_and(|name| name.file_name() == Some(OsStr::new(github_send::HOOK))) {
        return ExitCode::from(u8::from(!github_send::hook(&mut io::stdin().lock())));
    }
    Cli::parse();
    let (answer, journal) = github_send::serve(&mut io::stdin().lock());
    // The journal's line first, so that a request is in it although its asker
    // is gone and the answer cannot be written.
    eprintln!("{journal}");
    let mut out = io::stdout().lock();
    match out.write_all(answer.as_bytes()).and_then(|()| out.flush()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(1),
    }
}
