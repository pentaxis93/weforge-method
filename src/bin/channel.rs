//! `weforge-channel`: the Mayor's escalation program. Its subcommand
//! `escalate` is the same escalation as the Mayor's tool, for a caller that is
//! not a session.

use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use weforge_method::channel::message::{Choice, CommandArgs, Proposal};
use weforge_method::channel::{Context, PING_VARIABLE, SendError, mcp, send};
use weforge_method::{clock, settings};

const ESCALATE_LONG: &str = "\
Send a proposal to the operator, as the Mayor's `escalate` tool does, from a caller that is not a session.

This is for the lifecycle's drill and for nothing else: a hand sends nothing to the operator. Through gc:

  gc weforge-method escalate --slug <slug> ...

The ping file is the one WEFORGE_CHANNEL_ESCALATION_PING names, else [channel] escalation_ping in the city's weforge.toml; with neither, the proposal is recorded and nothing is pinged. The ping URL is read from the file it names, handed to curl on standard input, and never printed.

Silence is consent only where the city's weforge.toml sets [autonomy] proposal_deadline: without it every proposal waits for the operator, and a deadline that is asked for is dropped, never refused.

The proposal's rules are the tool's: two options at least (the first is the proposal) and a reason unless --waits; a deadline of the city's proposal_deadline unless shortened, to no less than 24 hours and with --deadline-reason; a proposal that waits has no deadline, options or reason needed. --deadline-minutes is below the tool's 24-hour floor and is used only by the operator's decision; it needs --deadline-reason and excludes --deadline-hours and --waits.

On standard output, one line each:

  bead: <id>
  deadline: <UTC time> | none
  delivery: delivered | queued | liaison | recorded

`queued` is a recorded proposal whose ping failed; the watchdog delivers it. `liaison` is a recorded proposal mailed to the running liaison, which settles it or delivers it; nothing was pinged. Asking again for the same proposal makes no second bead, mails the liaison no second time and pings nothing once it was delivered. `recorded` is a proposal recorded and sent to no one: the city names no ping file, or the item was closed before it could be sent.

Exit status:

  0  delivered, queued, mailed to the liaison or recorded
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
    /// The Mayor's session loads it from the pack's declaration for the Mayor's
    /// agent. The tool is given only to a session whose GC_ALIAS is `mayor`, or
    /// whose GC_TEMPLATE is `mayor` or ends `.mayor`; the city is
    /// GC_CITY, and WEFORGE_CHANNEL_ESCALATION_PING, or else weforge.toml,
    /// names the file that holds the ping URL, which is never printed. Nothing but JSON-RPC goes to
    /// standard output.
    Serve,
}

#[derive(Args)]
struct Escalate {
    /// The feature this proposal is about, as one branch name.
    #[arg(long, value_name = "SLUG")]
    slug: String,
    /// Where the feature stands: which part, what stands, what waits.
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
    /// Hours until silence is consent, 24 up to the city's proposal_deadline (its default).
    #[arg(long, value_name = "HOURS", allow_negative_numbers = true)]
    deadline_hours: Option<i64>,
    /// Minutes until silence is consent, below the 24-hour floor: by the operator's decision only.
    #[arg(long, value_name = "MINUTES", allow_negative_numbers = true)]
    deadline_minutes: Option<i64>,
    /// Why the deadline is shortened; required with --deadline-minutes or fewer hours than the city's proposal_deadline.
    #[arg(long, value_name = "TEXT")]
    deadline_reason: Option<String>,
    /// The proposal waits for an act only a hand outside the city can do: no deadline.
    #[arg(long)]
    waits: bool,
    /// What it needs of the operator; a hand requires --waits. Without it, a hand where it waits, else a word.
    #[arg(long, value_name = "word|hand")]
    needs: Option<String>,
    /// About how many minutes of the operator's it takes, 1 or more.
    #[arg(long, value_name = "MINUTES", allow_negative_numbers = true)]
    takes_minutes: Option<i64>,
    /// Why it comes to the operator, as a kebab-case tag.
    #[arg(long, value_name = "TAG")]
    cause: Option<String>,
    /// When the act is worth nothing any more, YYYY-MM-DDTHH:MM:SSZ; the bead's due date.
    #[arg(long, value_name = "UTC TIME")]
    lapses_at: Option<String>,
    /// One line: what the operator must paste back, and why the city cannot read it.
    #[arg(long, value_name = "TEXT")]
    send_back: Option<String>,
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
    let non_empty = |name: &str| {
        env.get(&OsString::from(name))
            .filter(|value| !value.is_empty())
            .cloned()
    };
    let city = args
        .city
        .or_else(|| non_empty("GC_CITY").map(PathBuf::from));
    // In a city with no line a deadline that is asked for is dropped before it
    // could be refused.
    let unclocked = city.as_deref().is_some_and(|city| {
        settings::load_or_report(city)
            .autonomy
            .proposal_deadline
            .is_none()
    });
    let proposal = match Proposal::from_command(&CommandArgs {
        slug: args.slug,
        position: args.position,
        proposal: args.proposal,
        options,
        reason: args.reason,
        deadline_hours: args.deadline_hours.filter(|_| !unclocked),
        deadline_minutes: args.deadline_minutes.filter(|_| !unclocked),
        deadline_reason: args.deadline_reason.filter(|_| !unclocked),
        waits: args.waits,
        needs: args.needs,
        takes_minutes: args.takes_minutes,
        cause: args.cause,
        lapses_at: args.lapses_at,
        send_back: args.send_back,
    }) {
        Ok(proposal) => proposal,
        Err(invalid) => return fail(2, format!("invalid proposal: {invalid}")),
    };

    let Some(city) = city else {
        return fail(2, "no city: give --city or set GC_CITY");
    };
    let settings = settings::load_or_report(&city);
    let from_file = settings.channel.escalation_ping.as_ref();
    let ping_file = settings::integration(&env, PING_VARIABLE, from_file);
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
        Err(SendError::Invalid(invalid)) => {
            return fail(2, format!("invalid proposal: {invalid}"));
        }
        Err(error) => return fail(1, error),
    };
    println!("bead: {}", receipt.bead);
    println!("deadline: {}", receipt.deadline_text());
    println!("delivery: {}", receipt.delivery);
    0
}
