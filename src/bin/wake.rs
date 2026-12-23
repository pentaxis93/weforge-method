//! Tell the Mayor when work stops.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use weforge_method::wake::{Args, Command, Prompt, run, run_lost, run_prompt};

#[derive(Parser)]
#[command(
    name = "weforge-wake",
    version = weforge_method::version::commit_and_version(),
    about = "Tell the Mayor when work stops."
)]
struct Cli {
    #[command(subcommand)]
    command: Wake,
    /// The city, when GC_CITY does not name it.
    #[arg(long, global = true, value_name = "PATH")]
    city: Option<PathBuf>,
}

#[derive(Subcommand)]
enum Wake {
    Closed {
        /// Only say whether there is a close to report: exit 0 when there
        /// is, or when the check failed, and 1 when there is not.
        #[arg(long)]
        due: bool,
    },
    Sweep,
    /// Read every waiting proposal on its forge, close what its owner merged
    /// and mail the Mayor each verdict.
    Waits,
    /// Run `gc doctor`'s checks that bear on the watch, and the finished-build
    /// wake's cursor, and mail the Mayor for each that fails.
    Doctor,
    /// The sessions that wait on a prompt, and the answer to one.
    Prompt {
        #[command(subcommand)]
        command: Asked,
    },
    /// List the mail no session will take and the waits that name nothing.
    Lost {
        /// Print JSON.
        #[arg(long)]
        json: bool,
    },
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
    let (command, due) = match cli.command {
        Wake::Closed { due } => (Command::Closed, due),
        Wake::Sweep => (Command::Sweep, false),
        Wake::Waits => return ExitCode::from(weforge_method::waits::run(cli.city, &env) as u8),
        Wake::Doctor => (Command::Doctor, false),
        Wake::Lost { json } => return ExitCode::from(run_lost(json, cli.city, &env) as u8),
        Wake::Prompt { command } => {
            let command = match command {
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
            return ExitCode::from(run_prompt(command, cli.city, &env) as u8);
        }
    };
    ExitCode::from(run(
        Args {
            command,
            city: cli.city,
            due,
        },
        &env,
    ) as u8)
}
