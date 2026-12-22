//! `weforge-channel`: the Mayor's escalation program. Its subcommand
//! `escalate` is the same escalation as the Mayor's tool, for a caller that is
//! not a session.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use weforge_method::channel::message::{Choice, CommandArgs, Proposal};
use weforge_method::channel::{Context, Delivery, PING_VARIABLE, mcp, send};
use weforge_method::{clock, settings};

const ESCALATE_LONG: &str = "\
Send a proposal to the operator, as the Mayor's `escalate` tool does, from a caller that is not a session.

This is for the lifecycle's drill and for nothing else: a hand sends nothing to the operator. Through gc:

  WEFORGE_CHANNEL_ESCALATION_PING=/run/secrets/pings/mayor-escalation gc weforge-method escalate --slug <slug> ...

The ping file is the one WEFORGE_CHANNEL_ESCALATION_PING names, else [channel] escalation_ping in the city's weforge.toml. The ping URL is read from the file it names, handed to curl on standard input, and never printed.

The proposal's rules are the tool's: two options at least (the first is the proposal) and a reason unless --waits; a deadline of 24 to 72 hours (72 unless shortened, and shortening needs --deadline-reason); a proposal that waits has no deadline, options or reason needed. --deadline-minutes is below the tool's 24-hour floor and is used only by the operator's decision; it needs --deadline-reason and excludes --deadline-hours and --waits.

On standard output, one line each:

  bead: <id>
  deadline: <UTC time> | none
  delivery: delivered | queued | liaison

`queued` is a recorded proposal whose ping failed; the watchdog delivers it. `liaison` is a recorded proposal mailed to the running liaison, which settles it or delivers it; nothing was pinged. Asking again for the same proposal makes no second bead, mails the liaison no second time and pings nothing once it was delivered.

Exit status:

  0  delivered, queued or mailed to the liaison
  1  failed: the ping file or the city's store, or WEFORGE_NOW
  2  invalid arguments, or no city

WEFORGE_NOW (YYYY-MM-DDTHH:MM:SSZ) fixes the clock; it is for tests.";

#[derive(Parser)]
#[command(
    name = "weforge-channel",
    version = weforge_method::version::commit_and_version(),
    about = "The Mayor's escalation program.",
    term_width = 0
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Send a proposal to the operator: for the lifecycle's drill, and nothing else.
    #[command(long_about = ESCALATE_LONG, term_width = 0)]
    Escalate(Box<Escalate>),
    /// Serve the Mayor's `escalate` tool over MCP on standard input and output.
    ///
    /// The Mayor's session loads it from the city's .mcp.json. The tool is
    /// given only to a session whose GC_TEMPLATE is `mayor`; the city is
    /// GC_CITY, and WEFORGE_CHANNEL_ESCALATION_PING, or else weforge.toml,
    /// names the file that holds the ping URL, which is never printed. Nothing but JSON-RPC goes to
    /// standard output.
    Serve,
}

#[derive(Args)]
struct Escalate {
    /// The change this proposal is about, as one branch name.
    #[arg(long, value_name = "SLUG")]
    slug: String,
    /// Where the change stands: which part, what stands, what waits.
    #[arg(long, value_name = "TEXT")]
    position: String,
    /// What the Mayor intends to do; its first line is the preview.
    #[arg(long, value_name = "TEXT")]
    proposal: String,
    /// An option, as "<label>: <trade-off>" (split at the first ": "); repeat it. The first is the proposal.
    #[arg(long, value_name = "LABEL: TRADE-OFF")]
    option: Vec<String>,
    /// Why the first option is the default; required unless --waits.
    #[arg(long, value_name = "TEXT")]
    reason: Option<String>,
    /// Hours until silence is consent, 24 to 72 (default 72).
    #[arg(long, value_name = "HOURS", allow_negative_numbers = true)]
    deadline_hours: Option<i64>,
    /// Minutes until silence is consent, below the 24-hour floor: by the operator's decision only.
    #[arg(long, value_name = "MINUTES", allow_negative_numbers = true)]
    deadline_minutes: Option<i64>,
    /// Why the deadline is shortened; required with --deadline-minutes or hours below 72.
    #[arg(long, value_name = "TEXT")]
    deadline_reason: Option<String>,
    /// The proposal waits for an act only a hand outside the city can do: no deadline.
    #[arg(long)]
    waits: bool,
    /// The city, when GC_CITY (which gc sets for a pack command) does not name it.
    #[arg(long, value_name = "PATH")]
    city: Option<PathBuf>,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let env: HashMap<OsString, OsString> = std::env::vars_os().collect();
    let status = match cli.command {
        Command::Escalate(args) => escalate(*args, env),
        Command::Serve => match mcp::serve(std::io::stdin().lock(), std::io::stdout().lock(), &env)
        {
            Ok(()) => 0,
            Err(error) => fail(1, error),
        },
    };
    ExitCode::from(status)
}

fn fail(status: u8, message: impl std::fmt::Display) -> u8 {
    eprintln!("weforge-channel: {message}");
    status
}

/// Split each `--option` at its first ": ".
fn choices(options: &[String]) -> Result<Vec<Choice>, String> {
    options
        .iter()
        .map(|text| {
            text.split_once(": ")
                .map(|(label, tradeoff)| Choice {
                    label: label.trim().to_string(),
                    tradeoff: tradeoff.trim().to_string(),
                })
                .ok_or_else(|| format!("option: {text:?} must read \"<label>: <trade-off>\""))
        })
        .collect()
}

fn escalate(args: Escalate, env: HashMap<OsString, OsString>) -> u8 {
    let options = match choices(&args.option) {
        Ok(options) => options,
        Err(message) => return fail(2, format!("invalid proposal: {message}")),
    };
    let proposal = match Proposal::from_command(&CommandArgs {
        slug: args.slug,
        position: args.position,
        proposal: args.proposal,
        options,
        reason: args.reason,
        deadline_hours: args.deadline_hours,
        deadline_minutes: args.deadline_minutes,
        deadline_reason: args.deadline_reason,
        waits: args.waits,
    }) {
        Ok(proposal) => proposal,
        Err(invalid) => return fail(2, format!("invalid proposal: {invalid}")),
    };

    let non_empty = |name: &str| {
        env.get(&OsString::from(name))
            .filter(|value| !value.is_empty())
            .cloned()
    };
    let Some(city) = args
        .city
        .or_else(|| non_empty("GC_CITY").map(PathBuf::from))
    else {
        return fail(2, "no city: give --city or set GC_CITY");
    };
    let settings = settings::load_or_report(&city);
    let from_file = settings.channel.escalation_ping.as_ref();
    let Some(ping_file) = settings::integration(&env, PING_VARIABLE, from_file) else {
        return fail(
            1,
            format!(
                "{PING_VARIABLE} is not set and weforge.toml sets no [channel] escalation_ping: they name the ping file"
            ),
        );
    };
    let now = match clock::now(&env) {
        Ok(now) => now,
        Err(error) => return fail(1, error),
    };

    let receipt = match send(
        &proposal,
        &Context {
            city,
            ping_file,
            env,
            now,
        },
    ) {
        Ok(receipt) => receipt,
        Err(error) => return fail(1, error),
    };
    println!("bead: {}", receipt.bead);
    match receipt.deadline {
        Some(deadline) => println!("deadline: {deadline}"),
        None => println!("deadline: none"),
    }
    println!(
        "delivery: {}",
        match receipt.delivery {
            Delivery::Delivered => "delivered",
            Delivery::Queued => "queued",
            Delivery::Liaison => "liaison",
        }
    );
    0
}
