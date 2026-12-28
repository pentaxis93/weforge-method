//! Show the sessions that wait on a prompt, and answer one.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::prompt::{Prompt, run};

#[derive(Parser)]
#[command(
    name = "weforge-prompt",
    version = weforge_method::version::commit_and_version(),
    about = "The sessions that wait on a prompt, and the answer to one."
)]
struct Cli {
    #[command(subcommand)]
    command: Asked,
    /// The city, when GC_CITY does not name it.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Asked {
    /// Show each session that waits on a prompt: its kind, the request, the
    /// options and the last lines of its pane.
    List {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
    /// Answer the prompt of a session, by the request's ID.
    Answer {
        /// The session's alias, as `list` prints it.
        alias: String,
        #[arg(value_parser = ["approve", "deny"])]
        action: String,
        /// The request ID of the prompt the answer is for.
        #[arg(long, value_name = "ID")]
        request: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env = std::env::vars_os().collect::<HashMap<_, _>>();
    let command = match cli.command {
        Asked::List { json } => Prompt::List { json },
        Asked::Answer {
            alias,
            action,
            request,
        } => Prompt::Answer {
            alias,
            action,
            request,
        },
    };
    ExitCode::from(run(command, cli.city, &env) as u8)
}
